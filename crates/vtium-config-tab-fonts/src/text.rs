//! One row per family in Fonts. Each group refers to the same row, so
//! activating a family under one writing system updates all its entries.
//! The file tree supplies the family's node for the preview and details.
//! Group membership comes from the font helper's descriptions and stays
//! with the row while the person moves around the list.
//!
//! References:
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "The screens", the Fonts tab: one line for each family, with its state in one word.

use std::collections::{BTreeMap, BTreeSet};

use vtium_config_core::fontpick::{Family, FontState, names};
use vtium_config_core::found::fonts::Filter;
use vtium_config_core::ui::Shared;

use crate::states::{Item, Known};
use crate::tree::{Entry, Level};

/// A family in the Fonts tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextRow {
    /// The family's node in the tree, which the row stands on.
    pub entry: usize,
    /// The family as the font picker lists it, which a pick takes.
    pub family: Family,
    /// The family's state in one word, from the files a pick takes.
    pub state: FontState,
    /// Whether a face of the family is monospaced.
    pub monospaced: bool,
    /// Whether the family can serve as Regular in a look.
    pub regular: bool,
    /// The kinds and writing systems this family's files cover.
    pub groups: Vec<Filter>,
    /// Memberships per file. An intersection must hold for the same
    /// file, even in a family with bitmap and outline variants.
    by_file: Vec<Vec<Filter>>,
    /// The positions among the list's fonts of the family's files, which
    /// the search matches.
    pub items: Vec<usize>,
}

impl TextRow {
    /// The styles that have both properties of the chosen branch.
    pub(super) fn matching(
        &self,
        root: Filter,
        child: Option<Filter>,
    ) -> impl Iterator<Item = usize> + '_ {
        self.items
            .iter()
            .copied()
            .zip(&self.by_file)
            .filter_map(move |(at, groups)| {
                (groups.contains(&root) && child.is_none_or(|g| groups.contains(&g))).then_some(at)
            })
    }

    /// A family can span several branches of the file tree.
    pub(super) fn styles(&self, known: &Known) -> String {
        let mut styles: Vec<_> = self
            .items
            .iter()
            .filter_map(|&at| known.layout.fonts.get(at))
            .map(|(_, spot)| spot.style.as_str())
            .filter(|s| !s.is_empty())
            .collect();
        styles.sort_by_key(|&s| (vtium_config_core::found::families::style_order(s), s));
        styles.dedup();
        styles.join(", ")
    }

    /// Hiding a family changes the list only. Its files keep their states.
    pub(super) fn hidden(&self, shared: &Shared) -> bool {
        shared.font_hidden(&self.family.name)
    }

    pub(super) fn reserved(&self, shared: &Shared) -> bool {
        shared.font_reserved(&self.family.name)
    }

    /// The short label and explanation share the same pending copy.
    pub(super) fn label(&self, shared: &Shared) -> &'static str {
        self.pending_copy(shared)
            .map_or_else(|| self.state.word(), |(label, _)| label)
    }

    /// Install alone leaves the font inactive. Space stages both steps.
    pub(super) fn pending_copy(&self, shared: &Shared) -> Option<(&'static str, &'static str)> {
        let changes = &shared.document().content().active;
        if !self
            .family
            .files
            .iter()
            .any(|p| changes.install_of(p).is_some())
        {
            return None;
        }
        match self.state {
            FontState::Ready => {
                Some((crate::words::ACTIVE_ON_SAVE, crate::words::AFTER_ACTIVATION))
            }
            FontState::NotActive => Some((crate::words::COPY_ON_SAVE, crate::words::AFTER_INSTALL)),
            _ => None,
        }
    }
}

/// The described families in the tree, monospaced first, then the rest
/// in order by name.
pub fn rows(known: &Known, shared: &Shared) -> Vec<TextRow> {
    let fonts = &shared.found.fonts;
    let named = names::named_files(fonts, &|_| Vec::new());
    // each file's place among the list's fonts
    let at_of: BTreeMap<usize, usize> = known
        .items
        .iter()
        .enumerate()
        .filter_map(|(at, item)| match item {
            Item::File(i) => Some((*i, at)),
            _ => None,
        })
        .collect();
    let place = |path: &std::path::Path| {
        fonts
            .position(path)
            .and_then(|i| at_of.get(&i).copied().map(|at| (i, at)))
    };
    let mut out: Vec<TextRow> = Vec::new();
    for (family, state, regular) in names::catalog(shared, &named) {
        let placed: Vec<(usize, usize)> = family.files.iter().filter_map(|p| place(p)).collect();
        let by_file: Vec<_> = placed
            .iter()
            .filter_map(|(i, _)| fonts.files().get(*i))
            .map(Filter::groups)
            .collect();
        let groups: Vec<_> = by_file
            .iter()
            .flatten()
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let Some(entry) = placed.first().and_then(|(_, at)| family_node(known, *at)) else {
            continue;
        };
        out.push(TextRow {
            entry,
            state,
            monospaced: groups.contains(&Filter::Monospaced),
            regular,
            groups,
            by_file,
            items: placed.iter().map(|(_, at)| *at).collect(),
            family,
        });
    }
    out.sort_by(|a, b| {
        b.monospaced.cmp(&a.monospaced).then(
            a.family
                .name
                .to_lowercase()
                .cmp(&b.family.name.to_lowercase()),
        )
    });
    out
}

/// The family node over the font at `at` in the tree, above the divider.
fn family_node(known: &Known, at: usize) -> Option<usize> {
    let leaf = known.tree.leaf_of.get(at).copied()?;
    let parent = known.entry(leaf).and_then(Entry::parent)?;
    (known.node(parent)?.level == Level::Family).then_some(parent)
}
