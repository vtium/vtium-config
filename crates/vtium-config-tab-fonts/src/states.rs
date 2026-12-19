//! Where every font the tab lists stands, as the shared state's font
//! states hold it, and the tree the tab builds over them.
//!
//! The tab lists three kinds of font: the files the scan found, the fonts
//! built into vtium, and the fonts a font set of the configuration names
//! that the scan did not find, such as a family no file is installed for.
//! Each carries one of vtium-config-core's five states
//! ([`vtium_config_core::fontuse::State`]), or the built-in fonts' own
//! `● always active`, so the list, the facts and the detail mark a font in
//! the same words as every other screen.
//!
//! The shared state works every font's state out once, after each message
//! that changes what the states judge from ([`Shared::fonts`]), and the
//! tab judges no font itself. [`Known`] holds those states, the one value
//! the shared state holds and not a copy, and adds to the tree's layout
//! the fonts a font set names that the scan did not find, and counts each
//! node's fonts and active fonts. It is built again only when the shared
//! state's font states were worked out again, never on a key that only
//! moves, opens a node, filters or searches. `builds` counts the
//! builds, which the tests check stays put while the person types.
//!
//! References:
//! - ADR-1205 D4, "Fonts a configuration uses but has not activated": the
//!   five states, how each is found, and that a walk reads no font
//!   folder.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated":
//!   every place a font appears marks it in the same words.
//! - ADR-1206 D10: nothing scans the font folders on a keypress.
//! - ADR-1206 D2, its note of 2026-11-28: the tab reads the font states from `shared` and keeps no copy.

use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use vtium_config_core::fontuse::{self, Counts, State, Table, Used};
use vtium_config_core::found::fonts::FontFile;
use vtium_config_core::ui::Shared;

use vtium_config_core::found::families;

use crate::active::{self, Source};
use crate::tree::{self, Entry, Layout, Node, NodeId, Spot, Top, Tree};

/// One font of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    /// The file numbered so among the files the scan found.
    File(usize),
    /// A font built into vtium, by its name.
    BuiltIn(&'static str),
    /// The font numbered so among the fonts the configuration uses, which
    /// the scan did not find.
    Named(usize),
}

/// What the tab knows of each font, for one working out of the shared
/// state's font states.
#[derive(Clone, Debug, Default)]
pub struct Known {
    /// The revision of the font states it was built for, `None` before
    /// the first build.
    revision: Option<u64>,
    /// The shared state's font states: each file's state, the fonts the
    /// configuration uses with their states and users, and the counts.
    pub fonts: Arc<Table>,
    /// The tree of the fonts found, which this adds to.
    pub layout: Rc<Layout>,
    /// The whole tree: the layout's entries, then those of the fonts a
    /// font set names that were not found.
    pub tree: Tree,
    /// Every font of the list, in the tree's order: the layout's, then
    /// those a font set names that were not found.
    pub items: Vec<Item>,
    /// The spots of the fonts after the layout's.
    pub more: Vec<Spot>,
    /// Each item's family and file name, which the search matches.
    pub fields: Vec<[String; 2]>,
    /// Where each active item's activation comes from; `None` for an
    /// item that is not active.
    pub sources: Vec<Option<Source>>,
    /// How many fonts are under each entry of the tree, and how many of
    /// them are active.
    pub counts_of: Vec<(usize, usize)>,
    /// The fonts for text, one row for each family, the list the tab
    /// opens on.
    pub text: Vec<crate::text::TextRow>,
}

thread_local! {
    static BUILDS: Cell<usize> = const { Cell::new(0) };
}

/// How many times this thread has built what the tab knows: the tree over
/// the font states, and each node's counts.
#[cfg(any(test, feature = "test-hooks"))]
pub fn builds() -> usize {
    BUILDS.with(Cell::get)
}

impl Known {
    /// Whether this was built for the font states `shared` holds now.
    pub fn holds(&self, shared: &Shared) -> bool {
        self.revision == Some(shared.fonts.revision())
    }

    /// Everything the tab knows for `shared` as it is now, over the
    /// tree `layout` laid out for its fonts.
    pub fn of(shared: &Shared, layout: Rc<Layout>) -> Known {
        BUILDS.with(|b| b.set(b.get().saturating_add(1)));
        let fonts = &shared.found.fonts;
        let table = Arc::clone(shared.fonts.table());
        let used = &table.used;
        let mut items: Vec<Item> = layout.fonts.iter().map(|(item, _)| *item).collect();
        // the fonts a font set names that the scan did not find, those not
        // installed first
        let mut named: Vec<(Top, usize)> = used
            .fonts
            .iter()
            .enumerate()
            .filter(|(_, font)| {
                !font
                    .path
                    .as_deref()
                    .is_some_and(|p| fonts.file(p).is_some())
            })
            .map(|(u, font)| {
                let top = if font.state == State::Missing {
                    Top::NotInstalled
                } else {
                    Top::Elsewhere
                };
                (top, u)
            })
            .collect();
        named.sort_by_key(|(top, _)| *top);
        let more: Vec<Spot> = named.iter().map(|(top, _)| Spot::at_top(*top)).collect();
        items.extend(named.iter().map(|(_, u)| Item::Named(*u)));
        let first = layout.fonts.len();
        let spots: Vec<&Spot> = more.iter().collect();
        let mut entries = tree::build(&spots, first, layout.entries.len());
        let fields: Vec<[String; 2]> = items
            .iter()
            .map(|item| fields_of(shared, used, *item))
            .collect();
        let sources: Vec<Option<Source>> = items
            .iter()
            .map(|item| {
                let active = state_of(&table, *item).is_none_or(|s| *s == State::Active);
                active.then(|| active::source(shared, used, *item))
            })
            .collect();
        // every active font a second time, under Active fonts at the end
        let base = layout.entries.len().saturating_add(entries.len());
        let listed = active_spots(&layout, &more, &items, &fields, &sources);
        let refs: Vec<(&Spot, usize)> = listed.iter().map(|(s, at)| (s, *at)).collect();
        entries.extend(tree::build_of(&refs, base));
        let tree = Tree::new(&layout, entries, items.len());
        let mut known = Known {
            revision: Some(shared.fonts.revision()),
            fonts: table,
            items,
            more,
            fields,
            sources,
            counts_of: Vec::new(),
            text: Vec::new(),
            layout,
            tree,
        };
        known.counts_of = known.count_nodes();
        known.text = crate::text::rows(&known, shared);
        known
    }

    /// The fonts the configuration uses, with their states and users.
    pub fn used(&self) -> &Used {
        &self.fonts.used
    }

    /// How many fonts the configuration uses in each state but active.
    pub fn counts(&self) -> Counts {
        self.fonts.counts
    }

    /// How many font files are under each entry, and how many of them are
    /// active, from one walk of the tree's fonts. The built-in font has no
    /// file, so it counts nowhere, and the File types filter's count of
    /// files is the same number as the files its groups count.
    fn count_nodes(&self) -> Vec<(usize, usize)> {
        let mut out = vec![(0usize, 0usize); self.tree.len()];
        let listed = self.tree.active_of.iter().enumerate();
        let entries = self
            .tree
            .leaf_of
            .iter()
            .copied()
            .enumerate()
            .chain(listed.filter_map(|(at, e)| e.map(|e| (at, e))));
        for (at, e) in entries {
            if matches!(self.items.get(at), Some(Item::BuiltIn(_))) {
                continue;
            }
            let active = usize::from(self.active(at));
            let mut up = Some(e);
            while let Some(x) = up {
                if let Some((n, a)) = out.get_mut(x) {
                    *n = n.saturating_add(1);
                    *a = a.saturating_add(active);
                }
                up = self.tree.entry(&self.layout, x).and_then(Entry::parent);
            }
        }
        out
    }

    /// The entry numbered `e` of the tree.
    pub fn entry(&self, e: usize) -> Option<&Entry> {
        self.tree.entry(&self.layout, e)
    }

    /// The node numbered `e` of the tree.
    pub fn node(&self, e: usize) -> Option<&Node> {
        self.tree.node(&self.layout, e)
    }

    /// A family shows its first face. The built-in heading stands for
    /// its single face, which has neither a family node nor a file.
    pub(super) fn node_sample(&self, e: usize) -> Option<Item> {
        if !matches!(
            self.node(e)?.level,
            tree::Level::Family | tree::Level::Class(families::Class::BuiltIn)
        ) {
            return None;
        }
        let first = self.tree.under(&self.layout, e).into_iter().next()?;
        self.items.get(first).copied()
    }

    /// The entry of the node named `id`.
    pub fn node_entry(&self, id: NodeId) -> Option<usize> {
        self.tree.nodes.get(&id).copied()
    }

    /// The row among the fonts for text of the family node named `id`.
    pub fn text_row(&self, id: NodeId) -> Option<&crate::text::TextRow> {
        let e = self.node_entry(id)?;
        self.text.iter().find(|r| r.entry == e)
    }

    /// The row among the fonts for text that holds the font at `at`.
    pub fn text_row_of(&self, at: usize) -> Option<&crate::text::TextRow> {
        self.text.iter().find(|r| r.items.contains(&at))
    }

    /// The entry of `item`: its place in the tree above the divider.
    pub fn item_entry(&self, item: Item) -> Option<usize> {
        self.tree.leaf_of.get(self.position(item)?).copied()
    }

    /// The entry of `item` under Active fonts, where it is listed there.
    pub fn active_entry(&self, item: Item) -> Option<usize> {
        self.tree
            .active_of
            .get(self.position(item)?)
            .copied()
            .flatten()
    }

    /// Where the activation of the item at `at` comes from, where it is
    /// active.
    pub fn source(&self, at: usize) -> Option<&Source> {
        self.sources.get(at).and_then(Option::as_ref)
    }

    /// The spot of the font at `at` in the list.
    pub fn spot(&self, at: usize) -> Option<&Spot> {
        match at.checked_sub(self.layout.fonts.len()) {
            Some(m) => self.more.get(m),
            None => self.layout.fonts.get(at).map(|(_, s)| s),
        }
    }

    /// The fonts the configuration uses that Activate needed fonts activates.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn to_activate(&self) -> Vec<std::path::PathBuf> {
        self.fonts.used.to_activate()
    }

    /// The users of the file at `path`, where the configuration uses it.
    pub fn users_of(&self, path: &Path) -> &[fontuse::User] {
        self.fonts.users(path)
    }

    /// The users of `item`.
    pub fn users(&self, shared: &Shared, item: Item) -> &[fontuse::User] {
        match item {
            Item::File(i) => shared
                .found
                .fonts
                .files()
                .get(i)
                .map_or(&[], |f| self.users_of(f.path())),
            Item::Named(u) => self
                .fonts
                .used
                .fonts
                .get(u)
                .map_or(&[], |f| f.users.as_slice()),
            Item::BuiltIn(_) => &[],
        }
    }

    /// Whether the console draws `item` now: the font built into vtium
    /// that the console said it draws, or a file of the font set it said
    /// it draws. A terminal that is not a vtium console names no font, so
    /// there it draws none of them.
    pub fn console_draws(&self, shared: &Shared, item: Item) -> bool {
        let Some(shown) = shared.console.shown_font.as_deref() else {
            return false;
        };
        match item {
            Item::BuiltIn(name) => name == shown,
            Item::File(_) => self.users(shared, item).iter().any(|u| u.font_set == shown),
            Item::Named(_) => false,
        }
    }

    /// The position of `item` in the list.
    pub fn position(&self, item: Item) -> Option<usize> {
        self.items.iter().position(|i| *i == item)
    }

    /// The state of the item at `at` in the list; `None` for a built-in
    /// font.
    pub fn state(&self, at: usize) -> Option<&State> {
        state_of(&self.fonts, *self.items.get(at)?)
    }

    /// Whether the item at `at` is active, the built-in fonts included.
    pub fn active(&self, at: usize) -> bool {
        match self.items.get(at) {
            Some(Item::BuiltIn(_)) => true,
            Some(item) => state_of(&self.fonts, *item).is_some_and(|s| *s == State::Active),
            None => false,
        }
    }
}

/// The state of `item` in the font states `table`: a file's by its place
/// among the files the scan found, a named font's by its place among the
/// fonts the configuration uses, and none for a built-in font.
fn state_of(table: &Table, item: Item) -> Option<&State> {
    match item {
        Item::File(i) => table.file(i),
        Item::Named(u) => table.used.fonts.get(u).map(|f| &f.state),
        Item::BuiltIn(_) => None,
    }
}

/// The spots under Active fonts of the items that `sources` marks active,
/// each with its number among the tab's fonts, sorted as the tree sorts
/// its fonts: the fonts built into vtium, which have no family, first,
/// then by family regardless of case, by style and by file name. A file
/// keeps the family and style of its place in the tree, and a font no
/// file was found for goes by the name the font set gives it.
fn active_spots(
    layout: &Layout,
    more: &[Spot],
    items: &[Item],
    fields: &[[String; 2]],
    sources: &[Option<Source>],
) -> Vec<(Spot, usize)> {
    let place = |at: usize| match at.checked_sub(layout.fonts.len()) {
        Some(m) => more.get(m),
        None => layout.fonts.get(at).map(|(_, s)| s),
    };
    let mut listed: Vec<(Spot, usize, String)> = Vec::new();
    for (at, item) in items.iter().enumerate() {
        if sources.get(at).is_none_or(Option::is_none) {
            continue;
        }
        let [family, file] = fields.get(at).cloned().unwrap_or_default();
        let (family, style) = match item {
            Item::BuiltIn(_) => (None, String::new()),
            Item::File(_) => place(at).map_or((Some(family), String::new()), |s| {
                (s.family.clone(), s.style.clone())
            }),
            Item::Named(_) => (Some(family), String::new()),
        };
        let spot = Spot {
            top: Top::Active,
            class: None,
            family,
            style,
        };
        listed.push((spot, at, file));
    }
    listed.sort_by_cached_key(|(s, _, file)| {
        (
            s.family.as_deref().map(str::to_lowercase),
            s.family.clone(),
            families::style_order(&s.style),
            s.style.clone(),
            file.clone(),
        )
    });
    listed.into_iter().map(|(s, at, _)| (s, at)).collect()
}

/// The family and file name of `item`, which the `?` search matches.
fn fields_of(shared: &Shared, used: &Used, item: Item) -> [String; 2] {
    match item {
        Item::File(i) => {
            let f = shared.found.fonts.files().get(i);
            let family = f.and_then(FontFile::family).unwrap_or_default();
            let file = f.map(|f| f.resource.name()).unwrap_or_default();
            [family.to_owned(), file]
        }
        Item::BuiltIn(name) => [name.to_owned(), name.to_owned()],
        Item::Named(u) => {
            let font = used.fonts.get(u);
            let named = font.map(|f| f.named.clone()).unwrap_or_default();
            let family = named
                .strip_prefix("font:")
                .map_or_else(|| named.clone(), str::to_owned);
            let file = font
                .and_then(|f| f.path.as_deref())
                .and_then(Path::file_name)
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            [family, file]
        }
    }
}
