//! The fonts for text, the list the Fonts tab opens on: one row for each
//! family that can fill a look's text role, as the font picker lists the
//! families, with the monospaced families first. Each row stands on the
//! family's node of the tree, so Space, the facts and the preview act on
//! the family as they do in the tree by file type, and names the family's
//! state in the one word the picker gives it.
//!
//! The rows are worked out with the rest of what the tab knows, once for
//! each change of the document or of the fonts found, from the states the
//! tab already holds for each file, so a key reads no folder.
//!
//! References:
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, decision 7: the Fonts tab opens on the fonts that can draw text, the monospaced fonts first, and the tree by file type stays as a filter.
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "The screens", the Fonts tab: one line for each family, with its state in one word.

use std::collections::BTreeMap;

use vtium_config_core::fontpick::{Family, FontState, names};
use vtium_config_core::ui::Shared;

use crate::states::{Item, Known};
use crate::tree::{Entry, Level};

/// One family among the fonts for text.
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
    /// The positions among the list's fonts of the family's files, which
    /// the search matches.
    pub items: Vec<usize>,
}

impl TextRow {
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

/// The fonts for text that `known` holds for `shared`: each family's text face
/// covers printable ASCII. Monospaced families come first, then the rest
/// in order by name. A family the tree does not place stays out.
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
    for (family, state) in names::text_families(shared, &named) {
        let placed: Vec<(usize, usize)> = family.files.iter().filter_map(|p| place(p)).collect();
        let monospaced = placed
            .iter()
            .filter_map(|(i, _)| fonts.files().get(*i))
            .flat_map(|f| f.faces())
            .any(|f| f.monospaced);
        let Some(entry) = placed.first().and_then(|(_, at)| family_node(known, *at)) else {
            continue;
        };
        out.push(TextRow {
            entry,
            state,
            monospaced,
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
