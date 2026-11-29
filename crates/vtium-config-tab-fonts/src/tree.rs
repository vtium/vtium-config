//! The tree the list shows the fonts in: bitmap or outline, then the
//! class, such as Monospace or Serif, then the family, then the family's
//! styles, each a file. The fonts built into vtium sit under Bitmap, in
//! their own class, and the fonts a font set names that the scan did not
//! find sit at the first level, under Not installed or Outside the font
//! folders.
//!
//! The tree is built in two parts, each once. [`Layout`] places every
//! font file and built-in font, sorts them, and lays out their nodes. It
//! reads only the fonts found and what the font helper said of them, so
//! it is built again only when the scan or the font helper changes them,
//! never on a key and never on a change to the document. The tab's
//! [`crate::states::Known`] adds the fonts a font set names that no file
//! was found for, whose nodes follow the layout's, and the counts of each
//! node, for each state of the document. [`layouts`] counts the layout's
//! builds, which the tests check stays put while the person activates,
//! opens, filters and types.
//!
//! The tree is a list of entries in the order the list shows them, each
//! node followed by everything under it, so the rows a key shows come
//! from one walk of the entries that steps over each closed node's
//! entries ([`Tree::rows`]).
//!
//! References:
//! - ADR-1205 D2: the Fonts tab's tree, and Space at a family or a style.
//! - ADR-1206 D10: nothing scans the font folders on a keypress, and a
//!   list of thousands of fonts filters as the person types.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use vtium_config_core::found::families::{self, Class, Kind};
use vtium_config_core::ui::Shared;

use crate::states::Item;

/// The first level of the tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Top {
    /// Bitmap or outline fonts.
    Kind(Kind),
    /// The fonts a font set names that no file is installed for.
    NotInstalled,
    /// The files a font set names outside the folders the scan reads.
    Elsewhere,
    /// Every font the configuration presents to vtium, by family and
    /// style, below a divider at the tree's end: each font a second time,
    /// beside the place it has above.
    Active,
}

impl Top {
    /// The node's name in the list.
    pub fn name(self) -> &'static str {
        match self {
            Top::Kind(k) => k.name(),
            Top::NotInstalled => "Not installed",
            Top::Elsewhere => "Outside the font folders",
            Top::Active => crate::words::ACTIVE_FONTS,
        }
    }
}

/// Where one font of the list sits in the tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub top: Top,
    /// Its class, for a font under bitmap or outline.
    pub class: Option<Class>,
    /// Its family, for a font file.
    pub family: Option<String>,
    /// Its style, as its row names it; empty where it states none.
    pub style: String,
}

impl Spot {
    /// The spot of a font found: a file where the font helper places it,
    /// and a built-in font in the bitmap class of its own.
    pub fn of(shared: &Shared, item: Item) -> Spot {
        match item {
            Item::File(i) => match shared.found.fonts.files().get(i) {
                Some(f) => {
                    let p = families::place(f);
                    Spot {
                        top: Top::Kind(p.kind),
                        class: Some(p.class),
                        family: Some(p.family),
                        style: p.style,
                    }
                }
                None => Spot::at_top(Top::NotInstalled),
            },
            Item::BuiltIn(_) => Spot {
                top: Top::Kind(Kind::Bitmap),
                class: Some(Class::BuiltIn),
                family: None,
                style: String::new(),
            },
            Item::Named(_) => Spot::at_top(Top::NotInstalled),
        }
    }

    /// A font straight under a first-level node.
    pub fn at_top(top: Top) -> Spot {
        Spot {
            top,
            class: None,
            family: None,
            style: String::new(),
        }
    }

    /// The steps from the tree's root to the node the font sits in.
    fn path(&self) -> Vec<Step> {
        let mut out = vec![Step::Top(self.top)];
        if let Some(c) = self.class {
            out.push(Step::Class(c));
        }
        if let Some(f) = &self.family {
            out.push(Step::Family(f.clone()));
        }
        out
    }
}

/// One step of a font's path in the tree.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Step {
    Top(Top),
    Class(Class),
    Family(String),
}

/// What a node groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// Bitmap, outline, or the fonts a font set names that were not
    /// found.
    Top(Top),
    /// A class under bitmap or outline.
    Class(Class),
    /// A family, whose styles are under it.
    Family,
}

impl Level {
    /// Whether a node of this level is open until the person closes it:
    /// a first-level node of the tree is, and Active fonts, every class
    /// and every family is closed until the person opens it.
    pub fn open_by_default(self) -> bool {
        matches!(self, Level::Top(t) if t != Top::Active)
    }
}

/// A node's name for the highlight and the open nodes, the same for the
/// same node in every build of the tree: a digest of its path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(u64);

/// A node of the tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub id: NodeId,
    pub level: Level,
    /// The name its row shows.
    pub name: String,
    /// How many levels are over it: none for a first-level node.
    pub depth: usize,
    /// The entry of the node it is in.
    pub parent: Option<usize>,
    /// The entry after everything under it.
    pub end: usize,
    /// The families under it, for a first-level node or a class.
    pub families: usize,
    /// A family's styles, each once, in their order.
    pub styles: Vec<String>,
}

/// One entry of the tree, in the list's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Node(Node),
    /// The font numbered so among the tab's fonts.
    Leaf {
        at: usize,
        depth: usize,
        parent: Option<usize>,
    },
}

impl Entry {
    /// The entry's depth: the levels over it.
    pub fn depth(&self) -> usize {
        match self {
            Entry::Node(n) => n.depth,
            Entry::Leaf { depth, .. } => *depth,
        }
    }

    /// The entry of the node it is in.
    pub fn parent(&self) -> Option<usize> {
        match self {
            Entry::Node(n) => n.parent,
            Entry::Leaf { parent, .. } => *parent,
        }
    }
}

/// The entries of the fonts at `spots`, numbered from `base`: each font
/// numbered `first` and on, in order, which must already be sorted by
/// their paths. A node opens where a font's path first differs from the
/// one before it.
pub fn build(spots: &[&Spot], first: usize, base: usize) -> Vec<Entry> {
    let fonts: Vec<(&Spot, usize)> = spots
        .iter()
        .enumerate()
        .map(|(k, s)| (*s, first.saturating_add(k)))
        .collect();
    build_of(&fonts, base)
}

/// The entries of `fonts`, each a spot and the font's number among the
/// tab's fonts, numbered from `base`, as [`build`] lays them out. The
/// numbers may come in any order, so the Active fonts category lists
/// fonts the tree already holds above it.
pub fn build_of(fonts: &[(&Spot, usize)], base: usize) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    // the open nodes, outermost first: their step and their entry
    let mut open: Vec<(Step, usize)> = Vec::new();
    for &(spot, at) in fonts {
        let path = spot.path();
        let same = open
            .iter()
            .zip(&path)
            .take_while(|((s, _), p)| s == *p)
            .count();
        let end = base.saturating_add(out.len());
        while open.len() > same {
            if let Some((_, e)) = open.pop()
                && let Some(Entry::Node(n)) = out.get_mut(e.saturating_sub(base))
            {
                n.end = end;
            }
        }
        for step in path.iter().skip(same) {
            let parent = open.last().map(|(_, e)| *e);
            let mut h = DefaultHasher::new();
            for (s, _) in &open {
                s.hash(&mut h);
            }
            step.hash(&mut h);
            let id = NodeId(h.finish());
            let (level, name) = match step {
                Step::Top(t) => (Level::Top(*t), t.name().to_owned()),
                Step::Class(c) => (Level::Class(*c), c.name().to_owned()),
                Step::Family(f) => (Level::Family, f.clone()),
            };
            if level == Level::Family {
                for (_, e) in &open {
                    if let Some(Entry::Node(n)) = out.get_mut(e.saturating_sub(base)) {
                        n.families = n.families.saturating_add(1);
                    }
                }
            }
            let e = base.saturating_add(out.len());
            out.push(Entry::Node(Node {
                id,
                level,
                name,
                depth: open.len(),
                parent,
                end: e,
                families: 0,
                styles: Vec::new(),
            }));
            open.push((step.clone(), e));
        }
        if let Some((Step::Family(_), e)) = open.last()
            && !spot.style.is_empty()
            && let Some(Entry::Node(n)) = out.get_mut(e.saturating_sub(base))
            && !n.styles.contains(&spot.style)
        {
            n.styles.push(spot.style.clone());
        }
        out.push(Entry::Leaf {
            at,
            depth: open.len(),
            parent: open.last().map(|(_, e)| *e),
        });
    }
    let end = base.saturating_add(out.len());
    for (_, e) in open {
        if let Some(Entry::Node(n)) = out.get_mut(e.saturating_sub(base)) {
            n.end = end;
        }
    }
    out
}

thread_local! {
    static LAYOUTS: Cell<usize> = const { Cell::new(0) };
}

/// How many times this thread has laid out the tree: placed and sorted
/// every font found.
pub fn layouts() -> usize {
    LAYOUTS.with(Cell::get)
}

/// The tree of the fonts found: every font file and built-in font, in the
/// tree's order, with their spots and their entries.
#[derive(Clone, Debug, Default)]
pub struct Layout {
    /// The fonts found it was laid out for, `None` before the first.
    key: Option<u64>,
    /// Each font, in the tree's order, with its spot.
    pub fonts: Vec<(Item, Spot)>,
    /// The entries of the fonts, numbered from 0.
    pub entries: Vec<Entry>,
}

impl Layout {
    /// Whether this was laid out for the fonts `shared` holds now.
    pub fn holds(&self, shared: &Shared) -> bool {
        self.key == Some(key(shared))
    }

    /// The tree of the fonts `shared` holds: each file placed by what
    /// the font helper said of it, then sorted by its path in the tree,
    /// its family's name regardless of case, its style's order and its
    /// file's name.
    pub fn of(shared: &Shared) -> Layout {
        LAYOUTS.with(|b| b.set(b.get().saturating_add(1)));
        let fonts = &shared.found.fonts;
        let mut placed: Vec<(Item, Spot, String)> = fonts
            .files()
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let item = Item::File(i);
                (item, Spot::of(shared, item), f.resource.name())
            })
            .chain(fonts.built_in.iter().map(|name| {
                let item = Item::BuiltIn(name);
                (item, Spot::of(shared, item), (*name).to_owned())
            }))
            .collect();
        placed.sort_by_cached_key(|(_, s, name)| {
            (
                s.top,
                s.class,
                s.family.as_deref().map(str::to_lowercase),
                s.family.clone(),
                families::style_order(&s.style),
                s.style.clone(),
                name.clone(),
            )
        });
        let fonts: Vec<(Item, Spot)> = placed.into_iter().map(|(i, s, _)| (i, s)).collect();
        let spots: Vec<&Spot> = fonts.iter().map(|(_, s)| s).collect();
        let entries = build(&spots, 0, 0);
        Layout {
            key: Some(key(shared)),
            fonts,
            entries,
        }
    }
}

/// A digest of what the layout depends on: the fonts found and how many
/// the font helper has still to describe.
fn key(shared: &Shared) -> u64 {
    let mut h = DefaultHasher::new();
    let fonts = &shared.found.fonts;
    fonts.files().len().hash(&mut h);
    fonts.waiting().count().hash(&mut h);
    fonts.built_in.hash(&mut h);
    for f in fonts.files() {
        f.path().hash(&mut h);
    }
    h.finish()
}

/// The whole tree for one state of the document: the layout's entries,
/// then those of the fonts a font set names that were not found, with a
/// lookup of each node by its name and of each font's entry.
#[derive(Clone, Debug, Default)]
pub struct Tree {
    /// The entries after the layout's, numbered on from them.
    pub more: Vec<Entry>,
    /// The layout's entries' count, where `more` starts.
    pub base: usize,
    /// Each node's entry, by its name.
    pub nodes: BTreeMap<NodeId, usize>,
    /// Each font's entry, by its number among the tab's fonts: its place
    /// above the divider.
    pub leaf_of: Vec<usize>,
    /// Each font's entry under Active fonts, where it is listed there.
    pub active_of: Vec<Option<usize>>,
}

impl Tree {
    /// The tree of `layout`'s entries and `more`, which follow them.
    pub fn new(layout: &Layout, more: Vec<Entry>, fonts: usize) -> Tree {
        let base = layout.entries.len();
        let mut tree = Tree {
            more,
            base,
            nodes: BTreeMap::new(),
            leaf_of: vec![0; fonts],
            active_of: vec![None; fonts],
        };
        let mut placed = vec![false; fonts];
        for (e, entry) in layout.entries.iter().chain(tree.more.iter()).enumerate() {
            match entry {
                Entry::Node(n) => {
                    tree.nodes.insert(n.id, e);
                }
                // a font's first entry is its place in the tree, and a
                // second is its row under Active fonts
                Entry::Leaf { at, .. } => match placed.get_mut(*at) {
                    Some(seen) if !*seen => {
                        *seen = true;
                        if let Some(slot) = tree.leaf_of.get_mut(*at) {
                            *slot = e;
                        }
                    }
                    _ => {
                        if let Some(slot) = tree.active_of.get_mut(*at) {
                            *slot = Some(e);
                        }
                    }
                },
            }
        }
        tree
    }

    /// Whether the entry `e` is under Active fonts, or is Active fonts.
    pub fn in_active(&self, layout: &Layout, e: usize) -> bool {
        let mut at = Some(e);
        while let Some(x) = at {
            match self.entry(layout, x) {
                Some(Entry::Node(n)) if n.level == Level::Top(Top::Active) => return true,
                Some(entry) => at = entry.parent(),
                None => return false,
            }
        }
        false
    }

    /// The entry numbered `e`.
    pub fn entry<'a>(&'a self, layout: &'a Layout, e: usize) -> Option<&'a Entry> {
        match e.checked_sub(self.base) {
            Some(m) => self.more.get(m),
            None => layout.entries.get(e),
        }
    }

    /// The node numbered `e`.
    pub fn node<'a>(&'a self, layout: &'a Layout, e: usize) -> Option<&'a Node> {
        match self.entry(layout, e)? {
            Entry::Node(n) => Some(n),
            Entry::Leaf { .. } => None,
        }
    }

    /// How many entries the tree has.
    pub fn len(&self) -> usize {
        self.base.saturating_add(self.more.len())
    }

    /// Whether the tree has no entry.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The entries the list shows, in order: each node that has a font
    /// `keep` keeps under it, and each kept font whose nodes are all
    /// open. `open` says whether a node is open; where `all_open`, as
    /// while a search filters the list, every node with a kept font is.
    pub fn rows(
        &self,
        layout: &Layout,
        keep: &dyn Fn(usize) -> bool,
        open: &dyn Fn(&Node) -> bool,
        all_open: bool,
    ) -> Vec<usize> {
        let len = self.len();
        let mut has = vec![false; len];
        for e in 0..len {
            let Some(Entry::Leaf { at, parent, .. }) = self.entry(layout, e) else {
                continue;
            };
            if !keep(*at) {
                continue;
            }
            if let Some(slot) = has.get_mut(e) {
                *slot = true;
            }
            let mut up = *parent;
            while let Some(p) = up {
                match has.get_mut(p) {
                    Some(slot) if !*slot => *slot = true,
                    _ => break,
                }
                up = self.entry(layout, p).and_then(Entry::parent);
            }
        }
        let mut out = Vec::new();
        let mut e = 0;
        while e < len {
            if !has.get(e).copied().unwrap_or(false) {
                e = match self.entry(layout, e) {
                    Some(Entry::Node(n)) => n.end.max(e.saturating_add(1)),
                    _ => e.saturating_add(1),
                };
                continue;
            }
            out.push(e);
            e = match self.entry(layout, e) {
                Some(Entry::Node(n)) if !(all_open || open(n)) => n.end.max(e.saturating_add(1)),
                _ => e.saturating_add(1),
            };
        }
        out
    }

    /// The entries of the nodes over the entry `e`, nearest first.
    pub fn over(&self, layout: &Layout, e: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut up = self.entry(layout, e).and_then(Entry::parent);
        while let Some(p) = up {
            out.push(p);
            up = self.entry(layout, p).and_then(Entry::parent);
        }
        out
    }

    /// The fonts under the entry `e`, by their numbers among the tab's
    /// fonts.
    pub fn under(&self, layout: &Layout, e: usize) -> Vec<usize> {
        let end = match self.entry(layout, e) {
            Some(Entry::Node(n)) => n.end,
            Some(Entry::Leaf { at, .. }) => return vec![*at],
            None => return Vec::new(),
        };
        (e.saturating_add(1)..end)
            .filter_map(|x| match self.entry(layout, x) {
                Some(Entry::Leaf { at, .. }) => Some(*at),
                _ => None,
            })
            .collect()
    }
}

#[cfg(test)]
#[expect(clippy::panic, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    fn file(kind: Kind, class: Class, family: &str, style: &str) -> Spot {
        Spot {
            top: Top::Kind(kind),
            class: Some(class),
            family: Some(family.to_owned()),
            style: style.to_owned(),
        }
    }

    #[test]
    fn each_node_holds_what_follows_it_up_to_its_end() {
        let spots = [
            file(Kind::Bitmap, Class::Console, "Terminus", "Regular"),
            file(Kind::Bitmap, Class::Console, "Terminus", "Bold"),
            file(Kind::Outline, Class::Monospace, "Noto Sans Mono", "Regular"),
            file(Kind::Outline, Class::Serif, "Noto Serif", "Regular"),
            file(Kind::Outline, Class::Serif, "Noto Serif", "Italic"),
            Spot::at_top(Top::NotInstalled),
        ];
        let refs: Vec<&Spot> = spots.iter().collect();
        let entries = build(&refs, 0, 0);
        let shape: Vec<(usize, String)> = entries
            .iter()
            .map(|e| match e {
                Entry::Node(n) => (n.depth, n.name.clone()),
                Entry::Leaf { at, depth, .. } => (*depth, format!("#{at}")),
            })
            .collect();
        let want = [
            (0, "Bitmap"),
            (1, "Console fonts (PSF)"),
            (2, "Terminus"),
            (3, "#0"),
            (3, "#1"),
            (0, "Outline"),
            (1, "Monospace"),
            (2, "Noto Sans Mono"),
            (3, "#2"),
            (1, "Serif"),
            (2, "Noto Serif"),
            (3, "#3"),
            (3, "#4"),
            (0, "Not installed"),
            (1, "#5"),
        ];
        let want: Vec<(usize, String)> = want.iter().map(|(d, n)| (*d, (*n).to_owned())).collect();
        assert_eq!(shape, want);
        let Some(Entry::Node(outline)) = entries.get(5) else {
            panic!("no outline node");
        };
        assert_eq!((outline.end, outline.families), (13, 2));
        let Some(Entry::Node(serif)) = entries.get(10) else {
            panic!("no serif family");
        };
        assert_eq!(serif.styles, ["Regular", "Italic"]);
        assert_eq!(serif.end, 13);
    }
}
