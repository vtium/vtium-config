//! The levels of the interface tree and the key table's rows that act in
//! each: what kind of place a node is, and which row of the node a key
//! chooses.
//!
//! References:
//! - ADR-1206 D3: the navigation module reads the compiled tables and
//!   looks up each key's row for the node that is open.
//! - ADR-1403 D10: the kinds of level, and the rows that are the same
//!   everywhere.

use vtium_config_widgets::contract::{self, Row};
use vtium_config_widgets::keys::Key;

/// What kind of place a node of the interface tree is, which decides the
/// rows that are the same everywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A tab with nothing open over it, such as `fonts`.
    View,
    /// A level open over a tab, such as a detail, a card or a list.
    Layer,
    /// A value or a pattern being typed.
    Typing,
    /// A menu, or a submenu, open over a tab.
    Menu,
    /// A question over everything.
    Question,
    /// The screen below the minimum size.
    TooSmall,
}

/// The kind of the node `id`.
pub fn kind(id: &str) -> Kind {
    match id {
        "any.too-small" => Kind::TooSmall,
        "any.search" | "any.search.list" | "any.find" => Kind::Typing,
        _ if id.starts_with("any.question.") => Kind::Question,
        _ if id.starts_with("any.menu.") && !id.starts_with("any.menu.file.manage") => Kind::Menu,
        _ if id.ends_with(".typing") => Kind::Typing,
        _ if !id.contains('.') => Kind::View,
        _ => Kind::Layer,
    }
}

/// The row of the node `node` that `key` chooses: the first row whose key
/// column names the key, then a row for any letter where the key is a
/// character typed, then a row for any other key. `None` where the node
/// has no row for the key, so the key does nothing there.
///
/// An Alt letter matches regardless of case, so Caps Lock and Shift change
/// nothing. The rows of the top row's Alt letters are the shell's to read
/// against the tabs' letters, so they never match here (see
/// [`super::Nav::key`]).
pub fn row_for(node: &str, key: &Key) -> Option<&'static Row> {
    let node = contract::node(node)?;
    let rows: Vec<&'static Row> = node.rows().filter(|r| r.supported).collect();
    rows.iter()
        .copied()
        .find(|r| names(r.key, key))
        .or_else(|| {
            key.typed()
                .and_then(|_| rows.iter().copied().find(|r| r.key == "any letter")) // not on screen: a key of ADR-1403's key table
        })
        .or_else(|| rows.iter().copied().find(|r| r.key == "any other key")) // not on screen: a key of ADR-1403's key table
}

/// The row whose action opens Save's review: Ctrl+S on a tab, and on
/// every place [`saves_from`] names.
pub const SAVE: &str = "ctrl-s.view";

/// The row that a level or a sheet lists for Ctrl+S where it opens
/// Save's review as [`SAVE`] does on a tab. It is not a row of the
/// node's own, so [`saves_from`] catches Ctrl+S there before the sheet,
/// card or form sees the key.
const SAVE_HERE: &str = "ctrl-s.layer";

/// Whether the node `node` lists the top row's row `name`, such as
/// `alt-tab` for a tab's Alt letter or `click-menu` for a click on a
/// menu's name: a tab lists the row of the view, `alt-tab.view`, and a
/// card, form or list open over a tab lists the row of the level,
/// `alt-tab.layer`. A sheet, a question, a menu and a value being typed
/// list neither, so the top row's keys and clicks do nothing there.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 11:
///   a key on the top row works at once, and a tab's key, or a click on
///   a tab, works from a card or a form.
pub fn top_row(node: &str, name: &str) -> bool {
    contract::node(node).is_some_and(|n| {
        n.rows().any(|r| {
            r.id.strip_prefix(name)
                .is_some_and(|rest| rest == ".view" || rest == ".layer")
        })
    })
}

/// Whether Ctrl+S on the node `node`, a tab's, a level's open over it
/// or a sheet's, opens Save's review through [`SAVE`]: such as a look's
/// card, a display group's card, a form, a font's line, a Settings group,
/// Manage configurations, a snapshot of History, Problems, Find, New…
/// and F1's help. A node that lists a row of its own for Ctrl+S keeps
/// it, as a tab, Show changes and Save's review do. A question, a menu, a
/// value of the configuration being typed, the screen below the minimum
/// size, Save's own screens and the levels that take every key do not
/// open it. Two lines take typed letters and still open it, since neither
/// holds a value of the configuration: Find's line, a pattern it searches
/// for, and New…'s name, which Save does not read. Ctrl+S is caught
/// before New… sees it, although the row `other.layer.new` of ADR-1403's
/// key table still says that every other key is unavailable while that
/// sheet is open.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 2:
///   Ctrl+S opens Save's review from any screen, with no Escape first.
pub fn saves_from(node: &str) -> bool {
    let place = matches!(kind(node), Kind::View | Kind::Layer) || node == "any.find";
    let own = contract::node(node).is_some_and(|n| {
        n.rows()
            .any(|r| r.id != SAVE_HERE && r.key.split(", ").any(|k| k == "Ctrl-S"))
    });
    place && !own && !node.starts_with("any.save") && !TAKES_EVERY_KEY.contains(&node)
}

/// Whether Ctrl+R on the node `node` opens History, the row
/// `ctrl-r.view` of ADR-1403's key table:
/// every tab, level and sheet where Ctrl+S opens Save's review, and the
/// places with a row of their own for Ctrl+S too, since none has a row
/// for Ctrl+R. A question, a menu, a value being typed, the screen below
/// the minimum size, Save's own screens, the levels that take every key
/// and History's own sheets do not: a snapshot's sheet and its view of
/// the changes are History already, and a second History over them would
/// stack a second snapshot's sheet over the first.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/gaps.md, installing and
///   putting back 1: History has a key that works from every screen.
pub fn history_from(node: &str) -> bool {
    let place = matches!(kind(node), Kind::View | Kind::Layer) || node == "any.find";
    place
        && !node.starts_with("any.save")
        && !node.starts_with("any.history")
        && !TAKES_EVERY_KEY.contains(&node)
}

/// The levels that take every key themselves: Use's countdown, and the
/// person's editor while it runs.
const TAKES_EVERY_KEY: [&str; 2] = ["any.use", "any.editor"];

/// The row of the node `node` whose id is `id`, where the node lists it.
pub fn listed(node: &str, id: &str) -> Option<&'static Row> {
    contract::node(node)?.rows().find(|r| r.id == id)
}

/// Whether the key column `column` names `key`: one of the keys it lists
/// after commas, such as `Ctrl-S, Enter`, or one of the letters it lists
/// after spaces, such as `n o u d s c e r h q`.
fn names(column: &str, key: &Key) -> bool {
    column.split(", ").any(|one| {
        if one.starts_with("Click") || one.starts_with("Wheel") || one.starts_with("any ") {
            return false;
        }
        if one.contains(' ') {
            return key
                .typed()
                .is_some_and(|c| one.split(' ').any(|l| l.chars().eq(std::iter::once(c))));
        }
        let Some(named) = Key::named(one) else {
            return false;
        };
        match named.alt_letter() {
            Some(letter) => key.is_alt(letter),
            None => named == *key,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use vtium_config_widgets::keys::{Code, Mods};

    #[test]
    fn each_node_id_has_its_kind() {
        assert_eq!(kind("fonts"), Kind::View);
        assert_eq!(kind("looks-resources"), Kind::View);
        assert_eq!(kind("fonts.font"), Kind::Layer);
        assert_eq!(kind("any.menu.file"), Kind::Menu);
        assert_eq!(kind("any.menu.file.open"), Kind::Menu);
        assert_eq!(kind("any.menu.file.manage"), Kind::Layer);
        assert_eq!(kind("any.menu.file.manage.typing"), Kind::Typing);
        assert_eq!(kind("any.question.confirm"), Kind::Question);
        assert_eq!(kind("any.search"), Kind::Typing);
        assert_eq!(kind("any.too-small"), Kind::TooSmall);
    }

    #[test]
    fn a_key_chooses_the_row_its_node_lists_for_it() {
        let id = |node, key| row_for(node, &key).map(|r| r.id);
        assert_eq!(id("fonts", Key::ctrl('z')), Some("ctrl-z.view"));
        for node in ["looks.new-frit.list", "any.search.list"] {
            assert_eq!(id(node, Key::ctrl('a')), Some("ctrl-a.layer.list"));
        }
        assert_eq!(id("looks.look.list", Key::ctrl('a')), None);
        assert_eq!(id("fonts.font", Key::ctrl('z')), Some("ctrl-z.layer"));
        assert_eq!(
            id("any.menu.file", Key::ctrl('z')),
            Some("ctrl-z.layer.menu")
        );
        assert_eq!(id("fonts", Key::char('q')), Some("q.view"));
        assert_eq!(
            id("fonts", Key::plain(Code::Tab).with(Mods::SHIFT)),
            Some("shift-tab.view")
        );
        assert_eq!(
            id("any.menu.file", Key::char('u')),
            Some("letters.layer.menu.file")
        );
        assert_eq!(id("any.menu.file", Key::char('x')), None);
        assert_eq!(
            id("any.question.confirm", Key::char('x')),
            Some("other.question")
        );
        assert_eq!(id("fonts", Key::plain(Code::F(10))), Some("f10.view"));
    }

    #[test]
    fn ctrl_s_opens_save_from_every_tab_level_and_sheet_but_not_from_save_or_a_question() {
        for node in [
            "fonts",
            "fonts.font",
            "looks",
            "looks.look",
            "flow.card",
            "settings.section",
            "any.menu.file.manage",
            "any.history.version",
            "any.history.view",
            "any.problems",
            "any.find",
            "any.about",
        ] {
            assert!(contract::node(node).is_some(), "{node}");
            let own = row_for(node, &Key::ctrl('s')).is_some_and(|r| r.id == SAVE);
            assert!(own || saves_from(node), "{node}");
        }
        // New… reads its keys itself, so the tree has no node for it
        assert!(saves_from(crate::sheets::new::NODE));
        for node in [
            "any.changes",
            "any.menu.file.manage.typing",
            "any.editor",
            "any.use",
            "settings.section.typing",
            "any.save",
            "any.save.done",
            "any.save.trial",
            "any.question.confirm",
            "any.menu.file",
            "any.search",
            "any.too-small",
        ] {
            assert!(!saves_from(node), "{node}");
        }
    }
}
