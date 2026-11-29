//! The fonts each look uses and where each stands, the rows of a card's
//! "Fonts by role", what a look still misses, Activate for one look, and
//! the fix of the problem a look's card or a font set's detail shows.
//!
//! vtium-config-core's walk lists every font file a font set of the
//! document would draw, each with its state and the looks that use it, so
//! the tab marks a gap before the console draws without the font. The
//! walk judges each file against the batch, the list of active resources,
//! as the shared state holds it once the loop has read it, and against an
//! empty batch before then. Once the loop has read the batch, the tab
//! takes the shared state's own walk, which the Fonts tab and the Problems
//! list read too, so a look's Activate and theirs agree. The walk reads a
//! font set's layers and a kbd
//! console font's file, so the tab walks again only after the document,
//! the fonts found or the batch change, never on a key that only moves
//! the highlight.
//!
//! Activate puts the look's fonts that are installed and trusted but not
//! active into the document's batch as one change, which Undo takes back
//! and Save makes real. A font turned off on purpose stays off, and a
//! font that fails the trust rule or is missing is never activated.
//!
//! The fix of a card's or a detail's problem is a row of vtium-config-core's
//! fixes table, which the shell plays as the Problems list plays its
//! lines' fixes. Fonts that are not active come first, since their fix
//! makes the change; a font that is not installed or fails the trust rule
//! has a fix that goes to its place.
//!
//! References:
//! - ADR-1403 D11, "Problems and their fixes": a look's card and a font set's detail offer `[f] Fix` while they show a problem.
//! - ADR-1205 D4, "Fonts a configuration uses but has not activated": the walk, the five states, and Activate missing.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated": the marks and their roles, a look's own mark and its card's `[A] Activate`.
//! - ADR-1205 D8: a look's card says what it still misses, by role.

use std::path::{Path, PathBuf};

use vtium_config_core::batch::{Folders, Start, View};
use vtium_config_core::document::Content;
use vtium_config_core::fixes::{Fix, Kind};
use vtium_config_core::fontuse::{self, Activated, Counts, Font, Machine, State, Used, User};
use vtium_config_core::ui::{Change as UiChange, Command, Shared};
use vtium_config_widgets::roles::Role;

use crate::words;

/// The fonts the document uses, with what the walk read them against, so
/// the tab walks again only when one of them changes.
#[derive(Clone, Debug, Default)]
pub struct Walked {
    content: Content,
    fonts: usize,
    batch: Option<View>,
    pub used: Used,
}

impl Walked {
    /// The walk of `shared`'s document, or `self` again where the
    /// document, the fonts found and the batch are as they were when it
    /// was made.
    pub fn of(shared: &Shared, last: Option<Walked>) -> Walked {
        let content = shared.document().content();
        let fonts = shared.found.fonts.files().len();
        let batch = shared.batch();
        if let Some(last) =
            last.filter(|w| w.fonts == fonts && w.content == *content && w.batch.as_ref() == batch)
        {
            return last;
        }
        Walked {
            content: content.clone(),
            fonts,
            batch: batch.cloned(),
            used: walk(shared, batch),
        }
    }
}

/// Every font the document uses: the shared state's walk once the loop
/// has read `batch` with the layers' folder and kbd's folders, so the tab
/// judges each font as the Fonts tab and the Problems list do. Before
/// then, every font is judged against an empty batch, so each one that is
/// installed shows as not active.
fn walk(shared: &Shared, batch: Option<&View>) -> Used {
    match batch {
        Some(_) => shared.fonts_used(),
        None => walk_unread(shared),
    }
}

/// The walk before the loop has read the batch: against an empty batch,
/// with no layers, and with kbd's folders on this machine.
fn walk_unread(shared: &Shared) -> Used {
    let empty = empty_batch();
    let kbd = fontuse::kbd_dirs();
    let euid = shared.found.places.as_ref().map_or(0, |p| p.euid);
    let judge = |path: &Path| vtium_config_core::batch::trusted(path, euid);
    let machine = Machine {
        fonts: &shared.found.fonts,
        view: &empty,
        layers: None,
        kbd_dirs: &kbd,
        judge: &judge,
    };
    Used::of(shared.document(), &machine)
}

/// The batch of a machine whose batch the loop has not read: no batch
/// file, a fresh install's list that holds nothing, and no folder of
/// lists, so it activates nothing and reads no file.
fn empty_batch() -> View {
    let start = Start {
        fresh: vtium_settings::batch::Batch::default(),
        folders: Folders {
            package: PathBuf::new(),
            admin: PathBuf::new(),
        },
        trust: vtium_settings::Trust::running_as(0),
    };
    View::new(None, &start)
}

/// How many of the fonts `look` uses are in each state but active.
pub fn counts(used: &Used, look: &str) -> Counts {
    used.of_look(Some(look)).counts()
}

/// How many fonts `counts` counts as not active, whatever the reason.
pub fn not_active(counts: &Counts) -> usize {
    counts
        .not_active
        .saturating_add(counts.turned_off)
        .saturating_add(counts.cannot())
}

/// The mark beside a look whose fonts are not all active, as in `2 fonts
/// not active`; `None` where all are.
pub fn mark(used: &Used, look: &str) -> Option<String> {
    let counts = counts(used, look);
    (!counts.all_active()).then(|| fontuse::activate::words::not_active(not_active(&counts)))
}

/// One row of "Fonts by role": the role, the font, and the font's state,
/// `None` for a row that names no font file, such as a built-in font.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoleRow {
    pub role: String,
    pub font: String,
    pub state: Option<State>,
    /// Every font file the row stands for, which the detail lists.
    pub files: Vec<Font>,
}

/// The rows of "Fonts by role" for `look` in `used`: one for each way a
/// font set names a font, in the walk's order, the set's own sources as
/// Text and a layer's under the layer's name. A row of several files, such
/// as a family's faces, shows the state of the one furthest from active.
pub fn roles(used: &Used, look: &str) -> Vec<RoleRow> {
    rows_where(used, |u| u.look.as_deref() == Some(look))
}

/// The rows of "Fonts by role" for the font set `set`, as [`roles`] gives
/// a look's: empty where no look uses the set, so the walk did not reach
/// it.
pub fn set_roles(used: &Used, set: &str) -> Vec<RoleRow> {
    rows_where(used, |u| u.font_set == set)
}

/// The rows of the fonts whose first user `keep` keeps.
fn rows_where(used: &Used, keep: impl Fn(&User) -> bool) -> Vec<RoleRow> {
    let mut out: Vec<RoleRow> = Vec::new();
    for font in &used.fonts {
        let Some(user) = font.users.iter().find(|u| keep(u)) else {
            continue;
        };
        let role = user
            .layer
            .as_deref()
            .map_or_else(|| words::ROLE_TEXT.to_owned(), words::layer_role);
        let shown = words::named(&font.named);
        match out.iter_mut().find(|r| r.role == role && r.font == shown) {
            Some(row) => {
                if severity(&font.state) > row.state.as_ref().map_or(0, severity) {
                    row.state = Some(font.state.clone());
                }
                row.files.push(font.clone());
            }
            None => out.push(RoleRow {
                role,
                font: shown,
                state: Some(font.state.clone()),
                files: vec![font.clone()],
            }),
        }
    }
    out
}

/// How far a state is from active, for the row of several files.
fn severity(state: &State) -> u8 {
    match state {
        State::Active => 0,
        State::TurnedOff(_) => 1,
        State::NotActive => 2,
        State::FailsTrust { .. } => 3,
        State::Missing => 4,
    }
}

/// The mark of `state` in its parts, each in its role.
pub fn state_mark(state: &State) -> Vec<(String, Role)> {
    state
        .mark()
        .into_iter()
        .map(|(w, r)| (w.to_owned(), r))
        .collect()
}

/// The lines of what `look` still misses, behind Enter on its card: for
/// each font that is not active, its role, its name and why, in one line
/// each; and one line where nothing is missing.
pub fn misses(used: &Used, look: &str) -> Vec<String> {
    misses_of(&roles(used, look))
}

/// What the font set `set` still misses, as [`misses`] says it for a look.
pub fn set_misses(used: &Used, set: &str) -> Vec<String> {
    misses_of(&set_roles(used, set))
}

/// The lines of what the fonts of `rows` miss.
fn misses_of(rows: &[RoleRow]) -> Vec<String> {
    let mut out = Vec::new();
    for row in rows {
        for font in &row.files {
            let why = match &font.state {
                State::Active => continue,
                State::NotActive => words::MISS_NOT_ACTIVE.to_owned(),
                State::TurnedOff(_) => words::MISS_TURNED_OFF.to_owned(),
                State::FailsTrust { check, .. } => words::miss_trust(check),
                State::Missing => format!(
                    "{} {}",
                    words::MISS_NOT_INSTALLED,
                    vtium_config_core::packages::advice(&font.named)
                ),
            };
            out.push(words::miss(&row.role, &words::named(&font.name()), &why));
        }
    }
    if out.is_empty() {
        out.push(words::MISSES_NOTHING.to_owned());
    }
    out
}

/// The fix of the problem `look`'s card shows, which `[f] Fix` plays:
/// Activate on the card while a font of the look is installed and trusted
/// but not active, else the fix of a font that is not installed, which
/// goes to the look's font set `set`, else that of a font that fails the
/// trust rule. `None` where the look's fonts show no problem.
pub fn look_fix(used: &Used, look: &str, set: Option<&str>) -> Option<Fix> {
    fix_of(
        &roles(used, look),
        Fix::with(Kind::LookFontsNotActive, look),
        set,
    )
}

/// The fix of the problem the font set `set`'s detail shows, as
/// [`look_fix`] gives a look's, where the fix of fonts that are not active
/// is the Fonts tab's Activate missing.
pub fn set_fix(used: &Used, set: &str) -> Option<Fix> {
    fix_of(
        &set_roles(used, set),
        Fix::new(Kind::FontsNotActive),
        Some(set),
    )
}

/// The fix of the first problem among the fonts of `rows`, in the order a
/// fix takes them: fonts it can activate, whose fix is `activate`; a font
/// that is not installed, whose fix goes to the font set `set`; and a font
/// that fails the trust rule, in the person's own folders or elsewhere. A
/// font turned off on purpose is no problem, so it has no fix.
fn fix_of(rows: &[RoleRow], activate: Fix, set: Option<&str>) -> Option<Fix> {
    let states: Vec<&State> = rows
        .iter()
        .flat_map(|r| r.files.iter().map(|f| &f.state))
        .collect();
    if states.iter().any(|s| matches!(s, State::NotActive)) {
        return Some(activate);
    }
    if let Some(set) = set
        && states.iter().any(|s| matches!(s, State::Missing))
    {
        return Some(Fix::with(Kind::FontMissing, set));
    }
    states.iter().find_map(|s| match s {
        State::FailsTrust { own: true, .. } => Some(Fix::new(Kind::FontOwnFolder)),
        State::FailsTrust { own: false, .. } => Some(Fix::new(Kind::FontFailsTrust)),
        _ => None,
    })
}

/// What Activate on `look`'s card does: the change that activates its
/// fonts that are installed and trusted but not active, as one step, and
/// the message that says what it did and what it could not do. With
/// nothing to activate, only the message.
pub fn activate(used: &Used, look: &str) -> Vec<Command> {
    let done = Activated::of(&used.of_look(Some(look)));
    let mut out = Vec::new();
    if let Some(change) = done.change() {
        out.push(Command::Change(UiChange::Document(change)));
    }
    out.push(Command::Change(UiChange::Say(done.message())));
    out
}

#[cfg(test)]
#[expect(clippy::expect_used, reason = "a test fails by panicking")]
mod tests {
    use vtium_config_core::document::{Change, Edit};
    use vtium_config_core::fixture::fresh;
    use vtium_config_core::ui::{Change as UiChange, Command};

    use super::{Walked, activate, misses};
    use vtium_config_core::fontuse::{Font, State, Used, User};

    /// A font a look's font set names and that is not installed says so,
    /// then what to do: make the font files available, and the package
    /// that installs them where vtium's catalog names the font.
    #[test]
    fn a_missing_font_says_what_to_do_and_names_its_package() {
        let missing = |named: &str| Font {
            path: None,
            named: named.to_owned(),
            state: State::Missing,
            users: vec![User {
                look: Some("big".to_owned()),
                font_set: "jetbrains-mono".to_owned(),
                layer: None,
            }],
        };
        let used = Used {
            fonts: vec![missing("font:JetBrains Mono")],
        };
        assert_eq!(
            misses(&used, "big"),
            [
                "Text: JetBrains Mono is ✗ missing: it is not installed. To resolve this, make the font files available on this machine. Install the package ttf-jetbrains-mono."
            ]
        );
        let used = Used {
            fonts: vec![missing("font:Nothing Like It")],
        };
        assert_eq!(
            misses(&used, "big"),
            [
                "Text: Nothing Like It is ✗ missing: it is not installed. To resolve this, make the font files available on this machine."
            ]
        );
    }

    /// A look's Activate on a fresh machine activates the fonts its font
    /// set's layers name, as the Fonts tab's Activate missing does, so no
    /// font waits after it.
    #[test]
    fn a_look_s_activate_takes_its_layers_fonts_as_the_fonts_tab_does() {
        let mut shared = fresh::shared();
        let text = format!(
            "{}version = 1\n[look console]\nfont-name = cullet-mono\n",
            vtium_config_core::drafts::HEADER
        );
        shared
            .change(Change::new("a look", Edit::Text(text)))
            .expect("the change");
        let used = Walked::of(&shared, None).used;
        assert_eq!(used, shared.fonts_used());
        let waiting = shared.fonts_used().to_activate();
        assert!(!waiting.is_empty(), "the emoji layer's font waits");
        for command in activate(&used, "console") {
            if let Command::Change(UiChange::Document(change)) = command {
                shared.change(change).expect("the change");
            }
        }
        assert_eq!(
            shared.fonts_used().to_activate(),
            Vec::<std::path::PathBuf>::new()
        );
    }
}
