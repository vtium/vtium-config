//! The flow's commands (ADR-1403 D8): `flow`, `diff`, `install`,
//! `set`, `get`, `revert`, `new`, `rule`, `display-group`, `route`,
//! `label`, `look`, `draft`, `history`, `restore`, `library`, `edit`,
//! `copy-frit`, `rename-frit`, `edit-frit` and `scheme`. Each that changes the
//! configuration reads the draft and the devices afresh, makes its change
//! through [`crate::ops`], writes the draft whatever the check says, and
//! prints what `vtium check-config` finds in it; `--dry-run` prints the
//! change as a difference and the check's verdict and writes nothing, and
//! `--install` then installs the draft. Every command asks nothing but
//! sudo's password, and that only when it installs, apart from `install`
//! at a terminal, which asks before it installs a draft with no complete
//! route and before it starts and restarts vtium after the install
//! ([`crate::vts`]). The exit codes are [`Fail`]'s.

mod font;
pub(crate) mod live;
mod restore;
mod undo;
pub mod words;

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use vtium_platform::listing::Roots;
use vtium_settings::Of;
use vtium_settings::looks::BuiltinLook;

use crate::anyway;
use crate::apply::Ask;
use crate::drafts::{Checked, From, Over, Session, State, Unrouted, Verdict, diff};
use crate::flowmodel::{self, Present};
use crate::ops::{self, RuleChange, To};
use crate::outcome::Fail;
use crate::places::Paths;
use crate::route;
use crate::store::{Store, valid_name};

/// Where the devices present are read: sysfs and udev's database, and
/// udev's control socket.
#[derive(Clone, Debug)]
pub struct Devices {
    pub roots: Roots,
    pub control: PathBuf,
}

/// A command's words split into its arguments and its options, each
/// option of `valued` taking the word after it.
struct Args {
    words: Vec<String>,
    options: BTreeMap<String, Option<String>>,
    /// Every value of each valued option, in the order given, for an
    /// option that may come more than once, such as `--display`.
    all: BTreeMap<String, Vec<String>>,
}

impl Args {
    fn parse(words: &[String], switches: &[&str], valued: &[&str]) -> Result<Args, Fail> {
        let mut out = Args {
            words: Vec::new(),
            options: BTreeMap::new(),
            all: BTreeMap::new(),
        };
        let mut it = words.iter();
        while let Some(w) = it.next() {
            if valued.contains(&w.as_str()) {
                let v = it
                    .next()
                    .ok_or_else(|| Fail::Usage(words::needs_a_value(w)))?;
                out.options.insert(w.clone(), Some(v.clone()));
                out.all.entry(w.clone()).or_default().push(v.clone());
            } else if switches.contains(&w.as_str()) {
                out.options.insert(w.clone(), None);
            } else if w.starts_with("--") {
                return Err(Fail::Usage(words::unknown_option(w)));
            } else {
                out.words.push(w.clone());
            }
        }
        Ok(out)
    }

    fn edit_frit(words: &[String]) -> Result<Args, Fail> {
        let valued: Vec<&str> = EDIT_FRIT_ROLES
            .iter()
            .map(|(o, _)| *o)
            .chain(EDIT_FRIT_LINES)
            .collect();
        let args = Args::parse(words, &[], &valued)?;
        for option in EDIT_FRIT_LINES {
            if option.starts_with("--glyph-source-")
                && let Some(value) = args.value(option)
                && !value.is_empty()
                && vtium_font::Source::parse(value).is_none()
            {
                return Err(Fail::Usage(vtium_font_helper::words::glyph_source_choices(
                    option,
                )));
            }
        }
        Ok(args)
    }

    fn frit_lines(&self) -> Vec<(&'static str, String)> {
        EDIT_FRIT_LINES
            .into_iter()
            .filter_map(|option| Some((option.strip_prefix("--")?, self.value(option)?.to_owned())))
            .collect()
    }

    fn has(&self, name: &str) -> bool {
        self.options.contains_key(name)
    }

    fn value(&self, name: &str) -> Option<&str> {
        self.options.get(name).and_then(|v| v.as_deref())
    }

    /// Every value given to the option `name`, in order.
    fn values(&self, name: &str) -> &[String] {
        self.all.get(name).map_or(&[], Vec::as_slice)
    }
}

/// A rule's number as a command takes it.
fn number(word: &str) -> Result<usize, Fail> {
    word.parse::<usize>()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| Fail::Usage(words::not_a_rule_number(word)))
}

/// `edit-frit`'s option for each role of a font set, in the order of
/// the font set form's rows: the text font and its styled faces, the
/// scripts, the symbols and icons, the emoji and the fallback.
const EDIT_FRIT_ROLES: [(&str, crate::fontset::roles::Place); 8] = {
    use crate::fontset::SetRole;
    use crate::fontset::roles::{Place, Style};
    [
        ("--text", Place::Role(SetRole::Text)),
        ("--bold", Place::Styled(Style::Bold)),
        ("--italic", Place::Styled(Style::Italic)),
        ("--bold-italic", Place::Styled(Style::BoldItalic)),
        ("--script", Place::Role(SetRole::Scripts)),
        ("--symbols", Place::Role(SetRole::Symbols)),
        ("--emoji", Place::Role(SetRole::Emoji)),
        ("--fallback", Place::Role(SetRole::Fallback)),
    ]
};

/// Options that set a key for the whole font set.
const EDIT_FRIT_LINES: [&str; 8] = [
    "--cell",
    "--size",
    "--glyph-source-box",
    "--glyph-source-block",
    "--glyph-source-braille",
    "--glyph-source-sextants",
    "--glyph-source-octants",
    "--glyph-source-legacy",
];

/// The options every command that changes the configuration takes.
const CHANGE: [&str; 2] = ["--dry-run", "--install"];

/// The option of `look set` that gives a look a font by its name.
const FONT_OPTION: &str = "--font";

/// The word that names a display group in the commands: the command
/// `display-group`, and the kind that `library add`, `take` and `rm`
/// take.
const DISPLAY_GROUP: &str = "display-group";

/// The word that [`DISPLAY_GROUP`] replaced, which still runs for one
/// release.
const OLD_DISPLAY_GROUP: &str = "head";

/// The library's commands that take a kind word after them.
const LIBRARY_VERBS: [&str; 3] = ["add", "take", "rm"];

/// Writes the old word of a renamed command in `words`, a command line's
/// words after vtium-config's own options, as the new word: `head` as
/// `display-group`, and `library add head` as `library add display-group`,
/// as with `take` and `rm`. Gives the note to print on standard error,
/// which names the new command, or `None` where `words` holds no old word.
/// A `help`, `--help` or `-h` before the command is passed over, so the
/// old words ask for the new command's card too.
///
/// References:
/// - ADR-1520 D8, "The migration": for one release the old word still
///   runs, and it prints a warning that names the new word.
pub fn respell(words: &mut [String]) -> Option<String> {
    let start = words
        .iter()
        .position(|w| !matches!(w.as_str(), "help" | "--help" | "-h"))?;
    match words.get_mut(start..)? {
        [first, ..] if first == OLD_DISPLAY_GROUP => {
            DISPLAY_GROUP.clone_into(first);
            Some(words::old_command(OLD_DISPLAY_GROUP, DISPLAY_GROUP))
        }
        [library, verb, kind, ..]
            if library == "library"
                && LIBRARY_VERBS.contains(&verb.as_str())
                && kind == OLD_DISPLAY_GROUP =>
        {
            DISPLAY_GROUP.clone_into(kind);
            let named = |kind: &str| [library.as_str(), verb.as_str(), kind].join(" ");
            Some(words::old_command(
                &named(OLD_DISPLAY_GROUP),
                &named(DISPLAY_GROUP),
            ))
        }
        _ => None,
    }
}

/// Runs the flow command `command` with its words, the devices read from
/// `devices`; returns the exit status.
pub fn run(
    command: &str,
    words: &[String],
    paths: &Paths,
    devices: &Devices,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let store = match Store::system() {
        Ok(store) => store,
        Err(fail) => return report(&fail, err),
    };
    let session = Session { store, paths };
    let cmd = Command {
        session: &session,
        devices,
        out,
    };
    match cmd.dispatch(command, words) {
        Ok(()) => 0,
        Err(fail) => report(&fail, err),
    }
}

/// A change to one font set that `new-frit` and `remove-frit` keep in the
/// current draft's font set folder ([`font_set`]).
pub enum FontSetChange {
    /// The draft adds or replaces the frit, whose whole text this is.
    Keep(String),
    /// The draft removes the installed frit, or no longer adds the frit.
    Remove,
}

/// Runs `new-frit` or `remove-frit` once the command has checked its
/// words: keeps `change` to the frit `frit` in the current draft's font
/// set folder; returns the exit status.
pub fn font_set(
    frit: &str,
    change: FontSetChange,
    paths: &Paths,
    devices: &Devices,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let store = match Store::system() {
        Ok(store) => store,
        Err(fail) => return report(&fail, err),
    };
    let session = Session { store, paths };
    let mut cmd = Command {
        session: &session,
        devices,
        out,
    };
    match cmd.font_set(frit, change) {
        Ok(()) => 0,
        Err(fail) => report(&fail, err),
    }
}

/// Prints `fail` and gives its exit code.
fn report(fail: &Fail, err: &mut dyn Write) -> u8 {
    let _ = writeln!(err, "{}", crate::words::program_error(fail.text()));
    if fail.code() == 2 {
        let _ = writeln!(err, "{}", crate::words::TRY_HELP);
    }
    fail.code()
}

struct Command<'a, 'b> {
    session: &'a Session<'a>,
    devices: &'a Devices,
    out: &'b mut dyn Write,
}

impl Command<'_, '_> {
    fn say(&mut self, line: &str) {
        let _ = writeln!(self.out, "{line}");
    }

    fn dispatch(mut self, command: &str, words: &[String]) -> Result<(), Fail> {
        match command {
            "flow" => self.flow(words),
            "diff" => self.diff(words),
            "install" => self.install(words),
            "get" => self.get(words),
            "set" => self.set(words),
            "revert" | "new" => self.reset(command, words),
            "undo" => self.step(undo::Way::Undo, words),
            "redo" => self.step(undo::Way::Redo, words),
            "rule" => self.rule(words),
            DISPLAY_GROUP => self.head(words),
            "route" => self.route(words),
            "label" => self.label(words),
            "look" => self.look(words),
            "draft" => self.draft(words),
            "history" => self.history(words),
            "restore" => self.restore(words),
            "library" => self.library(words),
            "edit" => self.edit(words),
            "copy-frit" | "rename-frit" | "edit-frit" => self.frit(command, words),
            "scheme" => self.scheme(words),
            other => Err(Fail::Usage(crate::help::words::not_a_command(
                other,
                crate::complete::NAMES[0],
            ))),
        }
    }

    fn present(&self) -> Present {
        flowmodel::present(&self.devices.roots, &self.devices.control)
    }

    /// The draft's flow and its check: the flow, the check, and what a
    /// complete route still lacks.
    fn judged(&self, name: &str, text: &str) -> Result<(crate::flow::Flow, State, Checked), Fail> {
        let state = self.session.state(name, text)?;
        let checked = self
            .session
            .check(name, text, &self.session.store.draft_path(name)?)?;
        let (added, removed) = state.counts();
        let draft = crate::flow::Draft {
            name: name.to_owned(),
            changes: added.max(removed),
            problems: checked.count(),
        };
        Ok((
            flowmodel::build(text, &self.present(), Some(draft)),
            state,
            checked,
        ))
    }

    /// `flow [--json]`.
    fn flow(&mut self, words: &[String]) -> Result<(), Fail> {
        let args = Args::parse(words, &["--json"], &[])?;
        if !args.words.is_empty() {
            return Err(Fail::Usage(words::FLOW_TAKES.to_owned()));
        }
        let (name, text) = self.session.current()?;
        let (flow, state, checked) = self.judged(&name, &text)?;
        let missing = missing(&checked);
        let printed = if args.has("--json") {
            let (frits, _) = self.session.frit_changes(&name)?;
            let schemes = self.session.scheme_changes(&name)?;
            flowmodel::json(&flow, &name, &state, &checked, &missing, (&frits, &schemes))
        } else {
            flowmodel::text(
                &flow,
                &flowmodel::state_line(&name, &state, self.beside(&name)?, checked.count()),
                &missing,
            )
        };
        let _ = write!(self.out, "{printed}");
        Ok(())
    }

    /// `diff [--verbose]`: the installed file to the draft, then, when
    /// the draft changes the active resources, one line for each kind of
    /// resource that counts them, such as "4 font activations", as Save's
    /// review counts them, then each font set and color scheme change.
    /// With `--verbose`, the installed batch file to the one the draft's
    /// install writes, in place of the counts.
    ///
    /// References:
    /// - ADR-1403 D8: `diff` shows the changes that wait beside the draft too.
    /// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 20: one line stands for the changes that follow from an action, and `--verbose` prints the rest.
    fn diff(&mut self, words: &[String]) -> Result<(), Fail> {
        let args = Args::parse(words, &["--verbose"], &[])?;
        if !args.words.is_empty() {
            return Err(Fail::Usage(words::DIFF_TAKES.to_owned()));
        }
        let (name, text) = self.session.current()?;
        let installed = self.session.installed()?.unwrap_or_default();
        let shown = diff(
            &self.session.installed_path().to_string_lossy(),
            &installed,
            &self.session.store.draft_path(&name)?.to_string_lossy(),
            &text,
        );
        let _ = write!(self.out, "{shown}");
        if let Some(edit) = self.session.batch_edit(&name)? {
            if let crate::batch::Installed::Refused(why) = self.session.installed_batch() {
                let _ = writeln!(self.out, "{why}");
            }
            if args.has("--verbose") {
                let path = edit.path.to_string_lossy();
                let shown = diff(
                    &path,
                    edit.old.as_deref().unwrap_or_default(),
                    &words::after_install(&path),
                    &edit.new,
                );
                let _ = write!(self.out, "{shown}");
            } else {
                let review = crate::document::Review {
                    active: self
                        .session
                        .store
                        .batch_changes(&name)?
                        .iter()
                        .map(|(path, change)| (path.to_path_buf(), change))
                        .collect(),
                    ..crate::document::Review::default()
                };
                for line in crate::document::told::activations(&review) {
                    self.say(&line);
                }
            }
        }
        // each font set change, under the frit's path in the frits'
        // directory, then each color scheme change, under the scheme's path
        // in the palette folder: a new file as added lines, a replaced one
        // as its difference from the installed file, a removed one as
        // removed lines
        let (frits, notes) = self.session.frit_changes(&name)?;
        let schemes = self.session.scheme_changes(&name)?;
        let files = frits
            .iter()
            .map(|c| (&c.path, &c.old, &c.new))
            .chain(schemes.iter().map(|c| (&c.path, &c.old, &c.new)));
        for (path, old, new) in files {
            let path = path.to_string_lossy();
            let old = old
                .as_deref()
                .map(String::from_utf8_lossy)
                .unwrap_or_default();
            let shown = diff(
                &path,
                &old,
                &words::after_install(&path),
                new.as_deref().unwrap_or_default(),
            );
            let _ = write!(self.out, "{shown}");
        }
        for note in notes {
            let _ = writeln!(self.out, "{note}");
        }
        Ok(())
    }

    /// What waits beside the draft `name`, as the state line counts it:
    /// its changes to the active resources, its font set changes and its
    /// color scheme changes.
    fn beside(&self, name: &str) -> Result<crate::drafts::Beside, Fail> {
        self.session.beside(name)
    }

    /// `install [--force]`: installs the draft. A draft the check finds
    /// problems in installs with `--force`, or after a yes to the one
    /// question at a terminal; with neither it is refused, exit 1.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 19: an install asks "Install anyway, with 2 problems?", and with no terminal refuses and names `--force`.
    fn install(&mut self, words: &[String]) -> Result<(), Fail> {
        let args = Args::parse(words, &["--force"], &[])?;
        if !args.words.is_empty() {
            return Err(Fail::Usage(words::INSTALL_TAKES.to_owned()));
        }
        let (name, text) = self.session.current_respelled()?;
        self.unused_looks(&text);
        self.install_draft(&name, &text, args.has("--force"), Over::Refuse)
    }

    /// Installs the draft `name`, `text`, as `install` does
    /// ([`install_asking`]), and at a terminal asks afterwards whether to
    /// start and restart vtium. `over` says what it does with a draft made
    /// before the installed file changed on disk: `install` refuses it,
    /// and `restore N --apply` installs over that change, which the
    /// history then keeps.
    fn install_draft(
        &mut self,
        name: &str,
        text: &str,
        force: bool,
        over: Over,
    ) -> Result<(), Fail> {
        install_asking(self.session, name, text, force, over, true, self.out)
    }

    /// Prints a note for each look of [`unused_looks`] in the draft
    /// `text`. Such a look changes nothing on screen, which a person who
    /// just made it or set it would not otherwise learn; the note gives the
    /// command that gives it to the first head vtium runs.
    fn unused_looks(&mut self, text: &str) {
        let head = ops::heads_run(text).first().map(|h| h.name.clone());
        for look in unused_looks(text) {
            self.say(&crate::words::no_head_uses(&look, head.as_deref()));
        }
    }

    /// `get KEY`: the key, its value in the draft's top level and where it
    /// comes from, the draft or the default. `policy` gives the policy the
    /// draft runs under.
    fn get(&mut self, words: &[String]) -> Result<(), Fail> {
        let [key] = words else {
            return Err(Fail::Usage(words::GET_TAKES.to_owned()));
        };
        let (name, (value, set)) = if key == crate::commands::POLICY {
            let (_, text) = self.session.current()?;
            (key.as_str(), crate::commands::policy_text(&text))
        } else {
            let key = crate::commands::conf_key(key).map_err(Fail::Usage)?;
            let (_, text) = self.session.current()?;
            (key.name, crate::commands::value_text(key, Some(&text)))
        };
        let from = if set { "draft" } else { "default" };
        self.say(&format!("{name}\t{value}\t{from}"));
        Ok(())
    }

    /// `set KEY VALUE` and `set --unset KEY`.
    fn set(&mut self, words: &[String]) -> Result<(), Fail> {
        let args = Args::parse(words, &[&CHANGE[..], &["--unset"]].concat(), &[])?;
        match (args.has("--unset"), args.words.as_slice()) {
            (true, [key]) => self.change(&args, |t| ops::unset_top(t, key)),
            (false, [key, value]) => {
                if key == vtium_settings::keys::FONT_NAME.name
                    && !self.names_a_set(value)?
                    && self.font_name(&args, font::Named::Top, value)?
                {
                    return Ok(());
                }
                self.change(&args, |t| ops::set_top(t, key, value))
            }
            _ => Err(Fail::Usage(words::SET_TAKES.to_owned())),
        }
    }

    /// Makes `op`'s change to the current draft, as every changing command
    /// does: with `--dry-run` it prints the difference and the check's
    /// verdict and writes nothing; otherwise it writes the draft whatever
    /// the check finds, prints what the check finds, and with `--install`
    /// installs it.
    fn change(
        &mut self,
        args: &Args,
        op: impl FnOnce(&str) -> Result<String, Fail>,
    ) -> Result<(), Fail> {
        let (name, text) = self.session.current()?;
        let new = op(&text)?;
        self.write(
            &name,
            &text,
            &new,
            args.has("--dry-run"),
            args.has("--install"),
        )
    }

    /// Writes `new` over the draft `name`, which was `old`; with
    /// `dry_run`, shows the change and writes nothing ([`Self::dry_run`]).
    fn write(
        &mut self,
        name: &str,
        old: &str,
        new: &str,
        dry_run: bool,
        install: bool,
    ) -> Result<(), Fail> {
        if dry_run {
            return self.dry_run(name, old, new, &[]);
        }
        let path = self.session.store.draft_path(name)?;
        if new == old {
            self.say(&words::unchanged(name));
        } else {
            self.session.store.write_draft(name, new)?;
            self.say(&words::wrote(path.display()));
        }
        self.after_write(name, new, install)
    }

    /// What a change would do to the draft `name`, which is `old` and
    /// would be `new`, and writes nothing: the difference to vtium.conf,
    /// then each scheme file of `schemes` before and after, then what the
    /// check finds in `new` and its verdict.
    fn dry_run(
        &mut self,
        name: &str,
        old: &str,
        new: &str,
        schemes: &[crate::schemes::session::SchemeFile],
    ) -> Result<(), Fail> {
        let path = self.session.store.draft_path(name)?;
        let draft = path.to_string_lossy();
        let files = schemes.iter().map(|f| {
            let path = f.path.to_string_lossy().into_owned();
            let (old, new) = (f.old.as_deref(), f.new.as_deref());
            (path, old.unwrap_or_default(), new.unwrap_or_default())
        });
        for (shown, old, new) in std::iter::once((draft.into_owned(), old, new)).chain(files) {
            let after = words::after(&shown);
            let _ = write!(self.out, "{}", diff(&shown, old, &after, new));
        }
        let checked = self.session.check(name, new, &path)?;
        self.print_check(&checked);
        self.say(if checked.verdict == Verdict::Passed {
            words::DRY_RUN_PASSES
        } else {
            words::DRY_RUN_PROBLEMS
        });
        Ok(())
    }

    /// After a change to the draft `name`, whose text is now `new`, was
    /// written: prints what the check finds, the state line and a note for
    /// each look that no head uses, and with `install` installs the draft. A check that cannot run is printed
    /// and fails nothing, since the change is written whatever the check
    /// says, unless the draft is to be installed.
    fn after_write(&mut self, name: &str, new: &str, install: bool) -> Result<(), Fail> {
        let path = self.session.store.draft_path(name)?;
        let checked = match self.session.check(name, new, &path) {
            Ok(checked) => checked,
            // the draft is written whatever the check says, even when it
            // cannot run
            Err(fail) if !install => {
                self.say(fail.text());
                return Ok(());
            }
            Err(fail) => return Err(fail),
        };
        for line in self.session.report(name, new, &checked)? {
            self.say(&line);
        }
        self.unused_looks(new);
        if install {
            install_asking(
                self.session,
                name,
                new,
                false,
                Over::Refuse,
                false,
                self.out,
            )?;
        }
        Ok(())
    }

    /// `new-frit` and `remove-frit`: keeps `change` to the frit `frit` in
    /// the current draft's font set folder, then prints what the check of
    /// the draft finds and the state line. A removal of an installed frit
    /// writes `FRIT.removed`, and a removal of a frit that only the draft
    /// adds takes the addition back.
    /// A removal of a frit that is neither installed nor in the folder is
    /// refused, exit 1.
    ///
    /// References:
    /// - ADR-1403 D8, "Every font set change is kept at once": `new-frit` and `remove-frit` write the current draft's folder and install nothing.
    fn font_set(&mut self, frit: &str, change: FontSetChange) -> Result<(), Fail> {
        let (name, text) = self.session.current()?;
        let store = &self.session.store;
        let dir = store.frits_path(&name)?;
        let file = |ending: &str| dir.join(format!("{frit}{ending}")).display().to_string();
        match change {
            FontSetChange::Keep(frit_text) => {
                store.keep_frit(&name, frit, &frit_text)?;
                self.say(&words::wrote(file(".vtfrit")));
            }
            FontSetChange::Remove => {
                let frits = self
                    .session
                    .paths
                    .frits
                    .as_ref()
                    .map_err(|e| Fail::File(e.clone()))?;
                if frits.join(format!("{frit}.vtfrit")).is_file() {
                    store.keep_removal(&name, frit)?;
                    self.say(&words::wrote(file(".removed")));
                } else if store.frit_changes(&name)?.kept.contains_key(frit) {
                    store.forget_frit(&name, frit)?;
                    self.say(&words::removed(file(".vtfrit")));
                } else {
                    return Err(Fail::Check(words::nothing_to_remove(frit, &name)));
                }
            }
        }
        self.after_write(&name, &text, false)
    }

    fn print_check(&mut self, checked: &Checked) {
        for line in checked.problems.iter().chain(&checked.notes) {
            self.say(line);
        }
    }

    /// `revert` and `new`: the draft back to the installed file, or emptied
    /// to the top level at its defaults and one empty look. The draft
    /// starts over, so its changes to the active resources, its font set
    /// changes and its color scheme changes go, and with them the folders
    /// that kept them, where nothing else is left in them. Each is one change through
    /// the change function the TUI's changes pass, so its undo step has a
    /// name: `revert` is Revert to saved, the TUI's change.
    fn reset(&mut self, command: &str, words: &[String]) -> Result<(), Fail> {
        let args = Args::parse(words, &["--dry-run"], &[])?;
        if !args.words.is_empty() {
            return Err(Fail::Usage(words::takes_only_dry_run(command)));
        }
        let (name, text) = self.session.current()?;
        let installed = self.session.installed()?;
        let new = match command {
            "revert" => installed
                .clone()
                .unwrap_or_else(|| crate::drafts::HEADER.to_owned()),
            _ => crate::drafts::default_text(),
        };
        if args.has("--dry-run") {
            let (added, removed) = crate::drafts::counts(&new, &text);
            let beside = self.beside(&name)?.words();
            self.say(&words::would_lose(
                command,
                &crate::drafts::lines(added, removed),
                &name,
                &beside,
            ));
            return Ok(());
        }
        let change = match command {
            "revert" => crate::versions::revert::revert(installed.as_deref()),
            _ => crate::document::Change::new(
                words::NEW_FROM_DEFAULTS,
                crate::document::Edit::All(vec![
                    crate::document::Edit::Text(new),
                    crate::document::Edit::Drop,
                ]),
            ),
        };
        let said = words::wrote(self.session.store.draft_path(&name)?.display());
        let document = crate::document::OnDisk::open(self.session)?;
        self.change_on(&args, document, None, |_, _| {
            Ok(Some(crate::document::Made { change, said }))
        })?;
        // the change leaves the font set folder and the color scheme folder
        // empty, and an empty folder holds no change, so they go
        let store = &self.session.store;
        for dir in [store.frits_path(&name)?, store.schemes_path(&name)?] {
            let _ = std::fs::remove_dir(dir);
        }
        Ok(())
    }

    /// `rule add`, `rule set`, `rule move` and `rule rm`.
    fn rule(&mut self, words: &[String]) -> Result<(), Fail> {
        let (sub, rest) = words
            .split_first()
            .ok_or_else(|| Fail::Usage(words::RULE_TAKES.to_owned()))?;
        match sub.as_str() {
            "add" => {
                let args = Args::parse(rest, &CHANGE, &["--before"])?;
                let [rule] = args.words.as_slice() else {
                    return Err(Fail::Usage(words::RULE_ADD_TAKES.to_owned()));
                };
                let before = args.value("--before").map(number).transpose()?;
                self.change(&args, |t| ops::rule_add(t, rule, before))
            }
            "set" => {
                let args = Args::parse(rest, &CHANGE, &["--selector", "--target"])?;
                let change = match args.words.as_slice() {
                    [_, rule] if !args.has("--selector") && !args.has("--target") => {
                        RuleChange::Whole(rule.clone())
                    }
                    [_] if args.has("--selector") || args.has("--target") => RuleChange::Parts {
                        selector: args.value("--selector").map(str::to_owned),
                        target: args.value("--target").map(str::to_owned),
                    },
                    _ => {
                        return Err(Fail::Usage(words::RULE_SET_TAKES.to_owned()));
                    }
                };
                let n = number(args.words.first().map_or("", String::as_str))?;
                self.change(&args, |t| ops::rule_set(t, n, &change))
            }
            "move" => {
                let args = Args::parse(rest, &[&CHANGE[..], &["--last"]].concat(), &["--before"])?;
                let [n] = args.words.as_slice() else {
                    return Err(Fail::Usage(words::RULE_MOVE_TAKES.to_owned()));
                };
                let n = number(n)?;
                let to = match (args.value("--before"), args.has("--last")) {
                    (Some(m), false) => To::Before(number(m)?),
                    (None, true) => To::Last,
                    _ => {
                        return Err(Fail::Usage(words::RULE_MOVE_WHERE.to_owned()));
                    }
                };
                self.change(&args, |t| ops::rule_move(t, n, to))
            }
            "rm" => {
                let args = Args::parse(rest, &CHANGE, &[])?;
                let [n] = args.words.as_slice() else {
                    return Err(Fail::Usage(words::RULE_RM_TAKES.to_owned()));
                };
                let n = number(n)?;
                self.change(&args, |t| ops::rule_rm(t, n))
            }
            other => Err(Fail::Usage(words::rule_not(other))),
        }
    }

    /// `display-group add`, `display-group set`, `display-group rm` and
    /// `display-group active`.
    fn head(&mut self, words: &[String]) -> Result<(), Fail> {
        let (sub, rest) = words
            .split_first()
            .ok_or_else(|| Fail::Usage(words::HEAD_TAKES.to_owned()))?;
        match sub.as_str() {
            "add" => {
                let args = Args::parse(rest, &CHANGE, &["--look"])?;
                let [name] = args.words.as_slice() else {
                    return Err(Fail::Usage(words::HEAD_ADD_TAKES.to_owned()));
                };
                let look = args.value("--look").map(str::to_owned);
                self.change(&args, |t| ops::head_add(t, name, look.as_deref()))
            }
            "set" => {
                const KEYS: [(&str, &str); 7] = [
                    ("--look", "look"),
                    ("--display-dpi", "display-dpi"),
                    ("--consoles", "consoles"),
                    ("--login", "login"),
                    ("--when-display-lost", "when-display-lost"),
                    ("--isolated", "isolated"),
                    ("--switch-on-enter", "switch-on-enter"),
                ];
                let valued: Vec<&str> = KEYS.iter().map(|(o, _)| *o).chain(["--name"]).collect();
                let args = Args::parse(rest, &CHANGE, &valued)?;
                let [name] = args.words.as_slice() else {
                    return Err(Fail::Usage(words::HEAD_SET_TAKES.to_owned()));
                };
                let mut keys = Vec::new();
                for (option, key) in KEYS {
                    let Some(value) = args.value(option) else {
                        continue;
                    };
                    let setting = match (key, value) {
                        ("display-dpi", "inherit") | ("switch-on-enter", "no") => None,
                        ("display-dpi", dpi) => {
                            vtium_settings::table_value(&vtium_settings::keys::DISPLAY_DPI, dpi)
                                .map_err(|problem| Fail::Usage(problem.to_string()))?;
                            Some(dpi)
                        }
                        ("switch-on-enter", "yes") => Some("yes"),
                        ("switch-on-enter", other) => {
                            return Err(Fail::Usage(words::yes_or_no(other)));
                        }
                        _ => Some(value),
                    };
                    keys.push((key, setting));
                }
                let rename = args.value("--name").map(str::to_owned);
                if keys.is_empty() && rename.is_none() {
                    return Err(Fail::Usage(words::HEAD_SET_NEEDS.to_owned()));
                }
                self.change(&args, |t| {
                    let set = ops::head_keys(t, name, &keys)?;
                    match &rename {
                        Some(new) => ops::rename(&set, Of::Head(name), new),
                        None => Ok(set),
                    }
                })
            }
            "rm" => {
                let args = Args::parse(rest, &CHANGE, &[])?;
                let [name] = args.words.as_slice() else {
                    return Err(Fail::Usage(words::HEAD_RM_TAKES.to_owned()));
                };
                let (_, text) = self.session.current()?;
                let broken = ops::rules_to(&text, name);
                if !broken.is_empty() && !args.has("--dry-run") {
                    let shown: Vec<String> = broken.iter().map(usize::to_string).collect();
                    self.say(&words::rules_still_send(&shown.join(", "), name));
                }
                self.change(&args, |t| ops::head_rm(t, name))
            }
            "active" => Err(Fail::Usage(words::HEAD_ACTIVE_NOT_YET.to_owned())),
            other => Err(Fail::Usage(words::head_not(other))),
        }
    }

    /// The draft's flow, read with the devices present, and its routes.
    fn routes(&self, text: &str) -> (crate::flow::Flow, route::paths::Doc) {
        let flow = flowmodel::build(text, &self.present(), None);
        let doc = route::paths::read(&flow);
        (flow, doc)
    }

    /// `route add`, `route set`, `route rm` and `route use`: each makes
    /// its change through [`crate::route`], the code the Flow tab's `a`,
    /// `e`, Delete and `p` run, and says what the Flow tab says.
    ///
    /// References:
    /// - The UI spec's rules on every screen, rule 9
    ///   (docs/design-notes/vtium-config/ui-spec/every-screen.md): every
    ///   action has a command, and both run the same code.
    fn route(&mut self, words: &[String]) -> Result<(), Fail> {
        const PARTS: [&str; 4] = ["--display", "--input", "--name", "--look"];
        let (sub, rest) = words
            .split_first()
            .ok_or_else(|| Fail::Usage(words::ROUTE_TAKES.to_owned()))?;
        let (name, text) = self.session.current()?;
        let (flow, doc) = self.routes(&text);
        match sub.as_str() {
            sub @ ("add" | "use") => {
                let changes: &[&str] = if sub == "add" { &CHANGE } else { &[] };
                let args = Args::parse(rest, changes, &PARTS)?;
                if !args.words.is_empty() {
                    return Err(Fail::Usage(words::route_parts_take(sub)));
                }
                let new = route::paths::Path {
                    name: args.value("--name").map(str::to_owned),
                    look: args.value("--look").map(str::to_owned),
                    ..route::paths::Path::default()
                };
                let new = route::pick(
                    &flow,
                    &doc,
                    new,
                    args.values("--display"),
                    args.values("--input"),
                )
                .map_err(Fail::Usage)?;
                let added = route::add(&flow, &doc, &new, None).map_err(Fail::Check)?;
                if sub == "use" {
                    return self.route_use(&name, &text, (&doc, &new), &added);
                }
                self.route_write(&args, &name, &text, &added.edits, &added.said)
            }
            "set" => {
                let args = Args::parse(rest, &CHANGE, &PARTS)?;
                let [group] = args.words.as_slice() else {
                    return Err(Fail::Usage(words::ROUTE_SET_TAKES.to_owned()));
                };
                if PARTS.iter().all(|o| !args.has(o)) {
                    return Err(Fail::Usage(words::ROUTE_SET_NEEDS.to_owned()));
                }
                let revising = route::plan::Revising::Path(group.clone());
                let (rest, mut new) = route::plan::revise(&doc, &revising)
                    .ok_or_else(|| Fail::Usage(route::words::no_route(group)))?;
                // the parts an option names take the place of the route's
                // parts of that kind, and the others stay
                if args.has("--display") {
                    new.displays.clear();
                }
                if args.has("--input") {
                    new.inputs.clear();
                }
                if let Some(n) = args.value("--name") {
                    new.name = Some(n.to_owned());
                }
                if let Some(l) = args.value("--look") {
                    new.look = Some(l.to_owned());
                }
                let new = route::pick(
                    &flow,
                    &rest,
                    new,
                    args.values("--display"),
                    args.values("--input"),
                )
                .map_err(Fail::Usage)?;
                let added = route::add(&flow, &rest, &new, Some(&revising)).map_err(Fail::Check)?;
                self.route_write(&args, &name, &text, &added.edits, &added.said)
            }
            "rm" => {
                let args = Args::parse(rest, &CHANGE, &[])?;
                let [group] = args.words.as_slice() else {
                    return Err(Fail::Usage(words::ROUTE_RM_TAKES.to_owned()));
                };
                let removal = route::remove(&flow, &doc, group)
                    .ok_or_else(|| Fail::Usage(route::words::no_route(group)))?;
                let said = route::words::path_removed(group, &removal.lost);
                self.route_write(&args, &name, &text, &removal.edits, &said)
            }
            other => Err(Fail::Usage(words::route_not(other))),
        }
    }

    /// Writes the draft `name`, which was `text`, with `edits` made, as
    /// every changing command writes it, and says `said` first, the
    /// Flow tab's sentence for the change, unless the command only shows
    /// the change.
    fn route_write(
        &mut self,
        args: &Args,
        name: &str,
        text: &str,
        edits: &[crate::document::ConfEdit],
        said: &str,
    ) -> Result<(), Fail> {
        let new = crate::document::conf::apply_all(text, edits)
            .map_err(|f| Fail::Check(f.text().to_owned()))?;
        if !args.has("--dry-run") {
            self.say(said);
        }
        self.write(
            name,
            text,
            &new,
            args.has("--dry-run"),
            args.has("--install"),
        )
    }

    /// `route use`: asks root, through sudo, to try the draft `name`, which
    /// is `text`, with the route `added` on the running vtium, as `p` on
    /// the Flow tab asks, and shows each line `apply` prints. `tried` is
    /// the draft's routes before the trial and the route `new` that
    /// `added` adds. When `k` keeps the route on the console, reads the
    /// draft again, since the person may have changed it while the trial
    /// ran, and writes it with the route added, as `route add` writes it
    /// ([`route::add_after_trial`]). Where the route's own sections
    /// changed meanwhile, says so, writes nothing and exits 1. A route the
    /// draft holds already is not tried, and a trial that ends without
    /// `k` writes nothing and exits 1. A draft that needs Save first, for
    /// a font set, a color scheme or a font that only its changes install,
    /// is not tried either: the command offers Save first in the Flow
    /// tab's words, asks root for nothing, and exits 1
    /// ([`route::guard`]).
    ///
    /// References:
    /// - The UI spec's rules on every screen, rule 4: a route reaches other
    ///   display groups, so its trial goes through sudo.
    /// - The UI spec's rules on every screen, rule 4: a route the person
    ///   keeps with `k` runs in their session until they log out.
    /// - The UI spec's rules on every screen, rule 5: the client makes the
    ///   change in the draft.
    fn route_use(
        &mut self,
        name: &str,
        text: &str,
        (before, new): (&route::paths::Doc, &route::paths::Path),
        added: &route::Addition,
    ) -> Result<(), Fail> {
        if added.added.is_none() {
            return Err(Fail::Check(added.said.clone()));
        }
        let tried = crate::document::conf::apply_all(text, &added.edits)
            .map_err(|f| Fail::Check(f.text().to_owned()))?;
        // a draft that needs Save first is not tried, as on the Flow tab
        let shared = crate::using::command::opened(self.session, self.devices)?;
        if let Some(offer) = route::guard::save_first(&shared) {
            return Err(Fail::Check(crate::using::command::said(&offer)));
        }
        let program = crate::places::this_program()
            .unwrap_or_else(|| std::path::PathBuf::from(crate::complete::NAMES[0]));
        let ask = crate::apply::preview::ask(self.session, name, &tried, &program)
            .map_err(Fail::Check)?;
        let ran = live::installing(self.out, |run, out| {
            let ran = run(&ask.argv);
            if let Ok((_, said)) = &ran {
                let _ = write!(out, "{said}");
            }
            ran
        });
        let said = ran
            .map_err(|e| Fail::Privilege(format!("{} {e}", route::words::TRIAL_NOT_RUN)))?
            .1;
        match crate::apply::preview::Previewed::read(&said) {
            Some(end) if end.kept() => {
                // the draft as it is now, with what the person changed
                // while the trial ran
                let now = self.session.store.read_draft(name)?.unwrap_or_default();
                let (flow, doc) = self.routes(&now);
                let again =
                    route::add_after_trial(before, &flow, &doc, new, added).map_err(Fail::Check)?;
                let kept = crate::document::conf::apply_all(&now, &again.edits)
                    .map_err(|f| Fail::Check(f.text().to_owned()))?;
                self.say(route::words::TRIAL_KEPT);
                self.write(name, &now, &kept, false, false)
            }
            // apply printed how the trial ended above
            Some(_) => Err(Fail::Check(route::words::TRIAL_NOT_KEPT.to_owned())),
            None => Err(Fail::Privilege(format!(
                "{} {}",
                route::words::TRIAL_NOT_RUN,
                said.trim_end()
            ))),
        }
    }

    /// `label [--display | --input] PART LABEL`: gives the part a label,
    /// or takes its label away when LABEL is empty, through the code that
    /// Enter on a part's Label on the Flow tab runs.
    fn label(&mut self, words: &[String]) -> Result<(), Fail> {
        let args = Args::parse(
            words,
            &[&CHANGE[..], &["--display", "--input"]].concat(),
            &[],
        )?;
        let [part, label] = args.words.as_slice() else {
            return Err(Fail::Usage(words::LABEL_TAKES.to_owned()));
        };
        let kinds: &[crate::flow::Kind] = match (args.has("--display"), args.has("--input")) {
            (true, true) => return Err(Fail::Usage(words::LABEL_ONE_KIND.to_owned())),
            (true, false) => &[crate::flow::Kind::Display],
            (false, true) => &[crate::flow::Kind::Input],
            (false, false) => &[crate::flow::Kind::Display, crate::flow::Kind::Input],
        };
        let (name, text) = self.session.current()?;
        let (flow, doc) = self.routes(&text);
        let found: Vec<(crate::flow::Kind, String)> = kinds
            .iter()
            .filter_map(|k| route::find(&flow, &doc, *k, part).map(|sel| (*k, sel)))
            .collect();
        let (kind, sel) = match found.as_slice() {
            [one] => one.clone(),
            [] => return Err(Fail::Usage(route::words::no_part(part))),
            _ => return Err(Fail::Usage(route::words::part_twice(part))),
        };
        let (edits, said) = route::label(&flow, &doc, kind, &sel, label).map_err(Fail::Usage)?;
        self.route_write(&args, &name, &text, &edits, &said)
    }

    /// `look add`, `look set`, `look copy`, `look rm` and `look use`.
    /// `look copy` makes the copy through [`crate::look::copy`], the code
    /// `c` on the Looks tab runs, and `look set --unset KEY` clears each
    /// key it names through [`crate::look::unset`], the change of the
    /// first choice of the key's line on the look's card. `look set`
    /// refuses a key that it is asked both to set and to unset, exit 2.
    /// `look add --font` and `look set --font` give the look a font by its name through the
    /// font picker ([`font`]) and take only `--size` with it. A
    /// change to a built-in look goes into a copy of the person's own
    /// ([`Command::built_in_copy`]). `look use` is the Looks tab's `u`
    /// ([`crate::using::command`]).
    fn look(&mut self, words: &[String]) -> Result<(), Fail> {
        let (sub, rest) = words
            .split_first()
            .ok_or_else(|| Fail::Usage(words::LOOK_TAKES.to_owned()))?;
        match sub.as_str() {
            "add" => {
                let valued: Vec<&str> = ops::LOOK_KEYS
                    .iter()
                    .map(|(_, o)| *o)
                    .chain([VTLOOK_OPTION, FONT_OPTION])
                    .collect();
                let args = Args::parse(rest, &CHANGE, &valued)?;
                let [name] = args.words.as_slice() else {
                    return Err(Fail::Usage(words::LOOK_ADD_TAKES.to_owned()));
                };
                if self.pick_look_font(&args, font::Named::NewLook(name))? {
                    return Ok(());
                }
                self.font_found(name, &args)?;
                let keys = look_keys(&args);
                self.change(&args, |t| ops::look_add(t, name, &keys))
            }
            "set" => {
                let valued: Vec<&str> = ops::LOOK_KEYS
                    .iter()
                    .map(|(_, o)| *o)
                    .chain([VTLOOK_OPTION, "--name", UNSET_OPTION, FONT_OPTION])
                    .collect();
                let args = Args::parse(rest, &CHANGE, &valued)?;
                let [name] = args.words.as_slice() else {
                    return Err(Fail::Usage(words::LOOK_SET_TAKES.to_owned()));
                };
                let keys = look_keys(&args);
                let unset = args
                    .values(UNSET_OPTION)
                    .iter()
                    .map(|k| look_key(k))
                    .collect::<Result<Vec<&'static str>, Fail>>()?;
                // a key both given a value and unset has no one reading
                if let Some((key, _)) = keys.iter().find(|(k, _)| unset.contains(k)) {
                    let option = ops::look_option(key).unwrap_or(VTLOOK_OPTION);
                    return Err(Fail::Usage(words::given_and_unset(key, option)));
                }
                if self.pick_look_font(&args, font::Named::Look(name))? {
                    return Ok(());
                }
                self.font_found(name, &args)?;
                let rename = args.value("--name").map(str::to_owned);
                if keys.is_empty() && unset.is_empty() && rename.is_none() {
                    return Err(Fail::Usage(words::LOOK_SET_NEEDS.to_owned()));
                }
                let copy = self.built_in_copy(name)?;
                let target = copy.as_ref().map_or(name.as_str(), |c| c.name.as_str());
                let changed = self.change(&args, |t| {
                    let start = match &copy {
                        Some(c) => crate::document::conf::apply_all(t, &c.edits)?,
                        None => t.to_owned(),
                    };
                    let set = ops::section_keys(&start, Of::Look(target), &keys)?;
                    let set = crate::look::unset(&set, target, &unset).map_err(Fail::Check)?;
                    match &rename {
                        Some(new) => ops::rename(&set, Of::Look(target), new),
                        None => Ok(set),
                    }
                });
                if changed.is_ok()
                    && let Some(copy) = &copy
                {
                    self.say(&crate::fontpick::words::built_in_copied(
                        name,
                        rename.as_deref().unwrap_or(&copy.name),
                        copy.console.as_deref(),
                    ));
                }
                changed
            }
            "copy" => {
                let args = Args::parse(rest, &CHANGE, &[])?;
                let [from, name] = args.words.as_slice() else {
                    return Err(Fail::Usage(words::LOOK_COPY_TAKES.to_owned()));
                };
                self.document_change(&args, |document, _| {
                    crate::look::copy(document.text(), from, name).map(Some)
                })
            }
            "rm" => {
                let args = Args::parse(rest, &[&CHANGE[..], &["--force"]].concat(), &[])?;
                let [name] = args.words.as_slice() else {
                    return Err(Fail::Usage(words::LOOK_RM_TAKES.to_owned()));
                };
                let force = args.has("--force");
                self.change(&args, |t| ops::look_rm(t, name, force))
            }
            "use" => {
                let args = Args::parse(rest, &[], &[])?;
                let [name] = args.words.as_slice() else {
                    return Err(Fail::Usage(words::LOOK_USE_TAKES.to_owned()));
                };
                crate::using::command::run(self.session, self.devices, name, self.out)
            }
            other => Err(Fail::Usage(words::look_not(other))),
        }
    }

    /// `scheme add NAME`, `scheme copy NAME NEW`, `scheme rename NAME
    /// NEW`, `scheme rm NAME`, `scheme keep NAME` and `scheme set NAME
    /// [--color N=#rrggbb]... [--foreground #rrggbb] [--background
    /// #rrggbb] [--cursor #rrggbb] [--selection #rrggbb]`: each makes its
    /// change through [`crate::schemes::change::Schemes`], the code the
    /// Looks tab's `n`, `c`, F2, `r` and the scheme's editor run, and says
    /// what the Looks tab says. `keep` takes back the mark of `rm`, as `r`
    /// on a marked scheme does. `set` sets each color it names in one
    /// change, and an empty value of `--cursor` or `--selection` leaves
    /// that color unset. A `keep` or a `set` that changes nothing says the
    /// scheme is unchanged and writes nothing.
    ///
    /// References:
    /// - The UI spec's rules on every screen, rule 9
    ///   (docs/design-notes/vtium-config/ui-spec/every-screen.md): every
    ///   action has a command, and both run the same code.
    fn scheme(&mut self, words: &[String]) -> Result<(), Fail> {
        use crate::schemes::change::Slot;
        let (sub, rest) = words
            .split_first()
            .ok_or_else(|| Fail::Usage(words::SCHEME_TAKES.to_owned()))?;
        let usage = |text: &str| Fail::Usage(text.to_owned());
        match sub.as_str() {
            "add" => {
                let args = Args::parse(rest, &CHANGE, &[])?;
                let [name] = args.words.as_slice() else {
                    return Err(usage(words::SCHEME_ADD_TAKES));
                };
                self.scheme_change(&args, None, |s| s.add(name).map(Some))
            }
            "copy" => {
                let args = Args::parse(rest, &CHANGE, &[])?;
                let [from, name] = args.words.as_slice() else {
                    return Err(usage(words::SCHEME_COPY_TAKES));
                };
                self.scheme_change(&args, None, |s| s.copy(from, name).map(Some))
            }
            "rename" => {
                let args = Args::parse(rest, &CHANGE, &[])?;
                let [old, new] = args.words.as_slice() else {
                    return Err(usage(words::SCHEME_RENAME_TAKES));
                };
                self.scheme_change(&args, None, |s| s.rename(old, new))
            }
            "rm" => {
                let args = Args::parse(rest, &CHANGE, &[])?;
                let [name] = args.words.as_slice() else {
                    return Err(usage(words::SCHEME_RM_TAKES));
                };
                self.scheme_change(&args, None, |s| s.remove(name).map(Some))
            }
            "keep" => {
                let args = Args::parse(rest, &CHANGE, &[])?;
                let [name] = args.words.as_slice() else {
                    return Err(usage(words::SCHEME_KEEP_TAKES));
                };
                let unchanged = crate::schemes::words::unchanged(name);
                self.scheme_change(&args, Some(unchanged), |s| s.kept(name))
            }
            "set" => {
                let named = [
                    ("--foreground", Slot::Foreground),
                    ("--background", Slot::Background),
                    ("--cursor", Slot::Cursor),
                    ("--selection", Slot::Selection),
                ];
                let valued: Vec<&str> = std::iter::once("--color")
                    .chain(named.iter().map(|(o, _)| *o))
                    .collect();
                let args = Args::parse(rest, &CHANGE, &valued)?;
                let [name] = args.words.as_slice() else {
                    return Err(usage(words::SCHEME_SET_TAKES));
                };
                let mut colors = Vec::new();
                for value in args.values("--color") {
                    colors.push(numbered_color(value)?);
                }
                for (option, slot) in named {
                    let Some(value) = args.value(option) else {
                        continue;
                    };
                    let rgb = match value {
                        "" if slot.unsettable() => None,
                        v => Some(
                            crate::schemes::change::typed_color(v)
                                .ok_or_else(|| Fail::Usage(words::not_a_color(option, v)))?,
                        ),
                    };
                    colors.push((slot, rgb));
                }
                if colors.is_empty() {
                    return Err(usage(words::SCHEME_SET_TAKES));
                }
                let unchanged = crate::schemes::words::unchanged(name);
                self.scheme_change(&args, Some(unchanged), |s| s.set(name, &colors))
            }
            other => Err(Fail::Usage(words::scheme_not(other))),
        }
    }

    /// Makes the scheme change `make` gives on the current draft, opened as
    /// the TUI opens it, with the color schemes found in the folders an
    /// install of the draft reads, as `document_change` makes a change. A
    /// configuration directory that names no palette folder refuses every
    /// scheme change with the reason, exit 1 ([`crate::schemes::folder`]).
    fn scheme_change(
        &mut self,
        args: &Args,
        unchanged: Option<String>,
        make: impl FnOnce(
            crate::schemes::change::Schemes<'_>,
        ) -> Result<Option<crate::document::Made>, String>,
    ) -> Result<(), Fail> {
        let paths = self.session.paths;
        let targets = paths.targets();
        crate::schemes::folder(&targets).map_err(Fail::Check)?;
        let document = crate::document::OnDisk::open(self.session)?;
        let places = crate::found::Places::system(
            Some(document.text()),
            crate::batch::rule_user(&targets, &paths.sudo),
            &targets,
        );
        let found = crate::found::scheme_files(&places);
        self.change_on(args, document, unchanged, |document, _| {
            make(crate::schemes::change::Schemes::new(document, &found))
        })
    }

    /// `copy-frit NAME NEW`, `rename-frit NAME NEW` and `edit-frit NAME
    /// [--text FONT] [--bold FONT] [--italic FONT] [--bold-italic FONT]
    /// [--script FONT]... [--symbols FONT] [--emoji FONT] [--fallback FONT]
    /// [--cell WxH] [--size POINTS]`: each makes its change through
    /// [`crate::fontset::change`], the code the Looks tab's `c`, F2 and
    /// the font set form's last row run, and says what the Looks tab
    /// says. `edit-frit` changes the font of each role it names and the
    /// set's cell and size, and keeps every other line of the set as it
    /// is ([`crate::fontset::roles`]). Each font is an active one, as the
    /// form offers only active fonts, and an empty FONT leaves its role
    /// empty. An edit that changes nothing says the set is unchanged, as
    /// the form does, and writes nothing.
    ///
    /// References:
    /// - The UI spec's rules on every screen, rule 9
    ///   (docs/design-notes/vtium-config/ui-spec/every-screen.md): every
    ///   action has a command, and both run the same code.
    fn frit(&mut self, command: &str, words: &[String]) -> Result<(), Fail> {
        if command == "edit-frit" {
            return self.edit_frit(words);
        }
        let args = Args::parse(words, &[], &[])?;
        let [from, to] = args.words.as_slice() else {
            return Err(Fail::Usage(
                if command == "copy-frit" {
                    words::COPY_FRIT_TAKES
                } else {
                    words::RENAME_FRIT_TAKES
                }
                .to_owned(),
            ));
        };
        self.document_change(&args, |document, frits| {
            let sets = crate::fontset::change::Sets::new(document, frits);
            if command == "copy-frit" {
                sets.copy(from, to).map(Some)
            } else {
                sets.rename(from, to)
            }
        })
    }

    /// `edit-frit NAME` with an option for each role it changes; see
    /// `frit`. The fonts the draft makes active are read from the
    /// font folders, and the font helper describes them and the files the
    /// set names, so a family finds its file and each of the set's
    /// sources its role, as the form finds them.
    fn edit_frit(&mut self, words: &[String]) -> Result<(), Fail> {
        use crate::fontset::roles::{self, Place, RoleFonts};
        let args = Args::edit_frit(words)?;
        let [name] = args.words.as_slice() else {
            return Err(Fail::Usage(words::EDIT_FRIT_TAKES.to_owned()));
        };
        let named: Vec<(Place, Vec<&str>)> = EDIT_FRIT_ROLES
            .iter()
            .filter(|(option, _)| args.has(option))
            .map(|(option, place)| {
                let given: Vec<&str> = match place {
                    Place::Role(crate::fontset::SetRole::Scripts) => {
                        args.values(option).iter().map(String::as_str).collect()
                    }
                    _ => args.value(option).into_iter().collect(),
                };
                (
                    *place,
                    given.into_iter().filter(|f| !f.is_empty()).collect(),
                )
            })
            .collect();
        let lines = args.frit_lines();
        if named.is_empty() && lines.is_empty() {
            return Err(Fail::Usage(words::EDIT_FRIT_TAKES.to_owned()));
        }
        let text = Place::Role(crate::fontset::SetRole::Text);
        if named.iter().any(|(p, f)| *p == text && f.is_empty()) {
            return Err(Fail::Usage(crate::fontset::words::NEEDS_TEXT.to_owned()));
        }
        let document = crate::document::OnDisk::open(self.session)?;
        let fonts = self.described_fonts(
            &document,
            name,
            named.iter().flat_map(|(_, values)| values.iter().copied()),
        )?;
        let active = crate::fontset::active_fonts(&fonts, &document.content().active);
        let mut role_fonts = RoleFonts {
            roles: Vec::new(),
            lines,
        };
        for (place, given) in named {
            let spellings = given
                .into_iter()
                .map(|f| roles::spelling(f, place, &active, &fonts.built_in))
                .collect::<Result<Vec<String>, String>>()
                .map_err(Fail::Usage)?;
            role_fonts.roles.push((place, spellings));
        }
        let unchanged = crate::fontset::words::unchanged(name);
        self.change_on(&args, document, Some(unchanged), |document, frits| {
            crate::fontset::change::Sets::new(document, frits).edit_roles(
                name,
                &role_fonts,
                |spelling| crate::fontset::draft_face(&fonts, &document.content().active, spelling),
            )
        })
    }

    /// The font files the font folders hold, with the faces the font helper
    /// described for the files that `document`'s draft makes active and
    /// for those the font set `set` names by their paths. The edit needs
    /// an answer for each file to choose the faces for its roles.
    fn described_fonts<'a>(
        &self,
        document: &crate::document::Document,
        set: &str,
        given: impl Iterator<Item = &'a str>,
    ) -> Result<crate::found::Fonts, Fail> {
        let paths = self.session.paths;
        let targets = paths.targets();
        let places = crate::found::Places::system(
            Some(document.text()),
            crate::batch::rule_user(&targets, &paths.sudo),
            &targets,
        );
        let mut fonts = crate::found::font_files(&places);
        let mut named: Vec<String> =
            crate::fontset::change::Sets::new(document, paths.frits.as_deref().ok())
                .text(set)
                .and_then(|b| std::str::from_utf8(b).ok())
                .map(|text| {
                    crate::fontset::parts(text)
                        .blocks
                        .into_iter()
                        .filter_map(|b| match b {
                            crate::fontset::Block::Source { spelling, .. } => Some(spelling),
                            crate::fontset::Block::Layer(_) => None,
                        })
                        .collect()
                })
                .unwrap_or_default();
        let mut ask: Vec<PathBuf> =
            crate::fontset::active_fonts(&fonts, &document.content().active)
                .into_iter()
                .map(|(p, _, _)| {
                    crate::fontset::original(&document.content().active, p).to_path_buf()
                })
                .collect();
        let mut families = Vec::new();
        let mut explicit = Vec::new();
        named.extend(given.map(str::to_owned));
        for value in named.iter().map(String::as_str) {
            if value.starts_with('/') {
                explicit.push(Path::new(value));
                continue;
            }
            match value.split_once(':') {
                Some(("file" | "bdf" | "hex" | "outline", path)) => explicit.push(Path::new(path)),
                Some(("font", family)) => families.push(family),
                Some(_) => {}
                None if !fonts.built_in.contains(&value) => families.push(value),
                None => {}
            }
        }
        for path in &explicit {
            if fonts.file(path).is_some() && !ask.iter().any(|p| p == path) {
                ask.push(path.to_path_buf());
            }
        }
        let answers =
            crate::discover::walk_descriptions(&paths.helper, &ask).map_err(Fail::Check)?;
        fonts.describe(ask.into_iter().zip(answers).collect());
        let missing = crate::fontpick::names::Unanswered::of(&fonts);
        for path in explicit {
            missing.file(path).map_err(Fail::Check)?;
        }
        let active = crate::fontset::active_fonts(&fonts, &document.content().active);
        for family in families {
            let key = crate::fontset::squashed(family);
            let found = active.iter().any(|(_, faces, _)| {
                faces
                    .iter()
                    .any(|face| crate::fontset::squashed(&face.family) == key)
            });
            missing.family(family, found, &[]).map_err(Fail::Check)?;
        }
        Ok(fonts)
    }

    /// Makes the change `make` gives on the current draft, opened as the
    /// TUI opens it, through the one change function that writes the
    /// draft for the TUI, so the command and the TUI write the same
    /// draft. Says the sentence `make` gives with the change, then what
    /// the check finds, as every changing command does. With `--dry-run`
    /// it prints the difference to vtium.conf and the check's verdict and
    /// writes nothing; with `--install` it installs the draft. A change
    /// `make` refuses exits 1 with its reason, and one that changes
    /// nothing says that the draft is unchanged.
    fn document_change(
        &mut self,
        args: &Args,
        make: impl FnOnce(
            &crate::document::Document,
            Option<&Path>,
        ) -> Result<Option<crate::document::Made>, String>,
    ) -> Result<(), Fail> {
        let document = crate::document::OnDisk::open(self.session)?;
        self.change_on(args, document, None, make)
    }

    /// What `document_change` does, on `document`, the current draft opened
    /// as the TUI opens it. Where `make` gives no change, it says
    /// `unchanged` where one is given, else that the draft is unchanged.
    fn change_on(
        &mut self,
        args: &Args,
        document: crate::document::Document,
        unchanged: Option<String>,
        make: impl FnOnce(
            &crate::document::Document,
            Option<&Path>,
        ) -> Result<Option<crate::document::Made>, String>,
    ) -> Result<(), Fail> {
        use crate::document::{Documents, Done, OnDisk};
        let session = self.session;
        let name = document.name().to_owned();
        let old = document.text().to_owned();
        let frits = session.paths.frits.as_deref().ok();
        let Some(made) = make(&document, frits).map_err(Fail::Check)? else {
            self.say(&unchanged.unwrap_or_else(|| words::unchanged(&name)));
            return Ok(());
        };
        if args.has("--dry-run") {
            let after = document
                .content()
                .edited(&made.change.edit, document.installed())
                .map_err(Fail::Check)?;
            let schemes =
                session.scheme_files_moved(&document.content().schemes, &after.schemes)?;
            return self.dry_run(&name, &old, &after.text, &schemes);
        }
        let desk = OnDisk::new(session.store.clone(), session.installed_path());
        let mut documents = Documents::new(document, Box::new(desk));
        match documents.change(made.change).map_err(Fail::Check)? {
            Done::Same => self.say(&words::unchanged(&name)),
            Done::Made => self.say(&made.said),
        }
        let new = documents.document().text().to_owned();
        self.after_write(&name, &new, args.has("--install"))
    }

    /// The copy of the built-in look `name` that a change to it goes into,
    /// with the edits that make it, from the current draft, as the TUI's
    /// card and a font pick find it ([`crate::look::copy_for`]): the copy a
    /// change made in this draft, or the first of `name-2`, `name-3` and on
    /// that no look has. `None` for a look the person wrote.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, decision 10: the first change to a built-in look copies it under a name of the person's own.
    fn built_in_copy(&self, name: &str) -> Result<Option<crate::look::Copy>, Fail> {
        if crate::look::builtin(name).is_none() {
            return Ok(None);
        }
        let document = crate::document::OnDisk::open(self.session)?;
        let console =
            crate::using::console_head_in(document.text(), crate::using::named_head().as_deref());
        crate::look::copy_for(
            document.text(),
            document.content().base.text.as_deref(),
            name,
            console.as_deref(),
        )
        .map_err(Fail::Check)
    }

    /// Whether the value `value` of a `font-name` names a font that the
    /// console loads with the current draft's font set changes
    /// ([`crate::switch::font_found`]).
    fn names_a_set(&self, value: &str) -> Result<bool, Fail> {
        let (name, _) = self.session.current()?;
        let draft = self.session.store.frit_changes(&name)?;
        let frits = self.session.paths.frits.as_deref().ok();
        let kbd = crate::places::system_batch_places().console_font_folders;
        Ok(crate::switch::font_found(value, frits, &draft, &kbd))
    }

    /// Both commands pick an installed family for `--font`. With `--frit`,
    /// a font set takes precedence. Return false to let the caller handle
    /// a set or report an unknown name.
    fn pick_look_font(&mut self, args: &Args, whose: font::Named<'_>) -> Result<bool, Fail> {
        if let Some(font) = args.value(FONT_OPTION) {
            if let Some(other) = args
                .options
                .keys()
                .find(|o| !font::WITH_FONT.contains(&o.as_str()))
            {
                return Err(Fail::Usage(words::not_with_font(other)));
            }
            self.look_font(args, whose, font)?;
            return Ok(true);
        }
        let Some(value) = args.value("--frit") else {
            return Ok(false);
        };
        if self.names_a_set(value)? {
            return Ok(false);
        }
        let takes = |o: &str| o == "--frit" || font::WITH_FONT.contains(&o);
        if let Some(other) = args.options.keys().find(|o| !takes(o)) {
            return Err(Fail::Usage(words::not_with_font_name(value, other)));
        }
        self.font_name(args, whose, value)
    }

    /// Refuses the `--frit` of `args` for the look `look` where it names no
    /// font that the console loads with the current draft's font set
    /// changes ([`crate::switch::font_found`]): `vtium check-config` warns
    /// of such a look, and the console draws it in its built-in font. The
    /// refusal names the places looked in, and exits 2, as the command's
    /// refusal of a value its key cannot take does.
    fn font_found(&self, look: &str, args: &Args) -> Result<(), Fail> {
        let Some(font) = args.value("--frit") else {
            return Ok(());
        };
        if self.names_a_set(font)? {
            return Ok(());
        }
        let frits = self.session.paths.frits.as_deref().ok();
        let kbd = crate::places::system_batch_places().console_font_folders;
        let kbd: Vec<String> = kbd.iter().map(|f| f.display().to_string()).collect();
        Err(Fail::Usage(words::no_such_font(
            look,
            font,
            frits.map(Path::display),
            &kbd.join(", "),
        )))
    }

    /// `draft list`, `draft new`, `draft switch` and `draft rm`.
    fn draft(&mut self, words: &[String]) -> Result<(), Fail> {
        let store = &self.session.store;
        let (sub, rest) = words
            .split_first()
            .ok_or_else(|| Fail::Usage(words::DRAFT_TAKES.to_owned()))?;
        match (sub.as_str(), rest) {
            ("list", []) => {
                let current = store.settings()?.draft;
                for name in store.drafts()? {
                    let text = store.read_draft(&name)?.unwrap_or_default();
                    let state = self.session.state(&name, &text)?;
                    let mark = if current.as_deref() == Some(name.as_str()) {
                        '*'
                    } else {
                        ' '
                    };
                    self.say(&format!("{mark} {name}\t{}", state.words()));
                }
                Ok(())
            }
            ("new", _) => {
                let args = Args::parse(rest, &[], &["--from"])?;
                let name = match args.words.as_slice() {
                    [] => store.free_name(&crate::store::hostname())?,
                    [name] if !valid_name(name) => {
                        return Err(Fail::Usage(words::bad_draft_name(name)));
                    }
                    [name] if store.read_draft(name)?.is_some() => {
                        return Err(Fail::Usage(crate::words::draft_exists(name)));
                    }
                    [name] => name.clone(),
                    _ => return Err(Fail::Usage(words::DRAFT_NEW_TAKES.to_owned())),
                };
                let from = match args.value("--from") {
                    None | Some("installed") => From::Installed,
                    Some("empty") => From::Empty,
                    Some(other) => From::Draft(other.to_owned()),
                };
                self.session.make(&name, from)?;
                self.say(&words::wrote(store.draft_path(&name)?.display()));
                self.say(&words::now_current(&name));
                Ok(())
            }
            ("switch", [name]) => {
                if store.read_draft(name)?.is_none() {
                    return Err(Fail::Usage(crate::words::no_draft(name)));
                }
                self.session.seen(name)?;
                store.set_current(Some(name))?;
                self.say(&words::now_current(name));
                Ok(())
            }
            ("rm", [] | [_]) => {
                let current = store.settings()?.draft;
                let name = match rest.first().or(current.as_ref()) {
                    Some(name) => name.clone(),
                    None => return Err(Fail::Usage(words::NO_CURRENT_DRAFT.to_owned())),
                };
                if store.read_draft(&name)?.is_none() {
                    return Err(Fail::Usage(crate::words::no_draft(&name)));
                }
                store.remove_draft(&name)?;
                if current.as_deref() == Some(name.as_str()) {
                    store.set_current(None)?;
                }
                self.say(&words::removed_draft(&name));
                Ok(())
            }
            _ => Err(Fail::Usage(words::DRAFT_FORMS.to_owned())),
        }
    }

    /// `library list`, `library add`, `library take` and `library rm`.
    fn library(&mut self, words: &[String]) -> Result<(), Fail> {
        let path = self.session.store.library_path();
        let library = crate::places::read_conf(&path)
            .map_err(Fail::File)?
            .unwrap_or_default();
        let (sub, rest) = words
            .split_first()
            .ok_or_else(|| Fail::Usage(words::LIBRARY_TAKES.to_owned()))?;
        match (
            sub.as_str(),
            rest.iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
                .as_slice(),
        ) {
            ("list", []) => {
                for line in crate::library::list(&library) {
                    self.say(&line);
                }
                Ok(())
            }
            ("add", [kind @ ("look" | DISPLAY_GROUP), name]) => {
                let (_, text) = self.session.current()?;
                let of = of(kind, name);
                let new = crate::library::copy(&text, &library, of)?;
                write_library(&path, &new)?;
                self.say(&words::wrote(path.display()));
                Ok(())
            }
            ("take", [kind @ ("look" | DISPLAY_GROUP), name]) => {
                let (draft, text) = self.session.current()?;
                let new = crate::library::copy(&library, &text, of(kind, name))?;
                self.write(&draft, &text, &new, false, false)
            }
            ("add", ["rule", n]) => {
                let (_, text) = self.session.current()?;
                let rule = ops::rule_text(&text, number(n)?)?;
                let new = vtium_settings::add_rule(&library, &rule.line(), None)
                    .map_err(|e| Fail::Usage(e.to_string()))?;
                write_library(&path, &new)?;
                self.say(&words::wrote(path.display()));
                Ok(())
            }
            ("take", ["rule", n]) => {
                let rule = ops::rule_text(&library, number(n)?)?;
                let (draft, text) = self.session.current()?;
                let new = ops::rule_add(&text, &rule.line(), None)?;
                self.write(&draft, &text, &new, false, false)
            }
            ("rm", [kind @ ("look" | DISPLAY_GROUP | "rule"), name]) => {
                let new = match *kind {
                    "rule" => vtium_settings::remove_rule(&library, number(name)?),
                    kind => vtium_settings::remove_section(&library, of(kind, name)),
                }
                .map_err(|e| Fail::Usage(e.to_string()))?;
                write_library(&path, &new)?;
                self.say(&words::wrote(path.display()));
                Ok(())
            }
            _ => Err(Fail::Usage(words::LIBRARY_FORMS.to_owned())),
        }
    }

    /// `edit [--install]`: the draft in the user's editor, as visudo edits
    /// sudoers. When the check finds problems in what the editor left, it
    /// asks the one question at a terminal, as an install does: `e` edits
    /// again, and `y` installs the draft with its problems. Without
    /// `--install`, a no keeps the draft as the editor left it; with
    /// `--install`, a no installs nothing, exit 1. With no terminal it asks
    /// nothing, which is a no: with `--install`, the install refuses the
    /// draft and names `--force`, exit 1.
    ///
    /// References:
    /// - ADR-1403 D8, "`vtium config edit`, the way visudo edits sudoers": the editor and the check.
    /// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 19: `vtium-config edit` asks the one question.
    fn edit(&mut self, words: &[String]) -> Result<(), Fail> {
        let args = Args::parse(words, &["--install"], &[])?;
        if !args.words.is_empty() {
            return Err(Fail::Usage(words::EDIT_TAKES.to_owned()));
        }
        let install = args.has("--install");
        let session = self.session;
        let (name, text) = session.current()?;
        let Some(mut draft) = edited(session, &name, &text, self.out)? else {
            self.say(&words::unchanged(&name));
            return Ok(());
        };
        let path = session.store.draft_path(&name)?;
        let checked = session.check(&name, &draft, &path)?;
        self.print_check(&checked);
        let found = anyway::Found::of(&checked);
        if !found.clear() && !crate::vts::at_terminal() {
            return match install {
                true => Err(Fail::Check(crate::words::problems_force(&name))),
                false => Ok(()),
            };
        }
        let stdin = std::io::stdin();
        let asked = anyway::ask(
            anyway::Verb::Install,
            found,
            &mut stdin.lock(),
            self.out,
            &mut |out| {
                if let Some(again) = edited(session, &name, &draft, out)? {
                    draft = again;
                }
                let checked = session.check(&name, &draft, &path)?;
                for line in checked.problems.iter().chain(&checked.notes) {
                    let _ = writeln!(out, "{line}");
                }
                Ok(anyway::Found::of(&checked))
            },
        )?;
        let unrouted = match asked {
            anyway::Asked::Yes => Unrouted::Anyway,
            anyway::Asked::Clear if install => Unrouted::Refuse,
            anyway::Asked::No if install => {
                return Err(Fail::Check(crate::words::check_found_problems(&name)));
            }
            anyway::Asked::Clear | anyway::Asked::No => return Ok(()),
        };
        live::installing(self.out, |run, out| {
            session.install(&name, &draft, unrouted, run, None, out)
        })
    }
}

/// Installs the draft `name`, `text`, as every command that installs does:
/// `install`, each command's `--install` and `restore N --apply`. Where the
/// check finds problems, it asks the one question at a terminal, `Install
/// anyway, with 2 problems? [y/N/p/e]`: `p` prints the problems, `e` edits
/// the draft in the person's editor and checks it again, and a yes
/// installs it with its problems. `force` installs it with its problems
/// and asks nothing. With no terminal and no `force`, the install refuses
/// the draft and names `--force`, exit 1. With `restart`, at a terminal it
/// then asks whether to start and restart vtium, and away from one prints
/// the commands that would. `over` says what it does with a draft made
/// before the installed file changed on disk ([`Over`]).
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 19: the commands that install ask the one question, and with no terminal refuse and name `--force`.
/// - ADR-1403 D8: what `install` checks and refuses, and the step after it.
pub(crate) fn install_asking(
    session: &Session<'_>,
    name: &str,
    text: &str,
    force: bool,
    over: Over,
    restart: bool,
    out: &mut dyn Write,
) -> Result<(), Fail> {
    let terminal = crate::vts::at_terminal();
    let mut text = text.to_owned();
    let unrouted = if force {
        Unrouted::Anyway
    } else if terminal {
        let path = session.store.draft_path(name)?;
        let found = anyway::Found::of(&session.check(name, &text, &path)?);
        let stdin = std::io::stdin();
        let asked = anyway::ask(
            anyway::Verb::Install,
            found,
            &mut stdin.lock(),
            out,
            &mut |out| {
                if let Some(again) = edited(session, name, &text, out)? {
                    text = again;
                }
                Ok(anyway::Found::of(&session.check(name, &text, &path)?))
            },
        )?;
        match asked {
            anyway::Asked::Yes => Unrouted::Anyway,
            anyway::Asked::Clear => Unrouted::Refuse,
            anyway::Asked::No => {
                return Err(Fail::Check(crate::words::INSTALL_CANCELED.to_owned()));
            }
        }
    } else {
        Unrouted::Refuse
    };
    let mut restart_line = crate::vts::ask_line;
    let ask: Option<Ask<'_>> = if terminal && restart {
        Some(&mut restart_line)
    } else {
        None
    };
    // at a terminal, the lines apply prints while it tries the install on
    // a running vtium are shown as they come
    live::installing(out, |run, out| {
        session.install_over(name, &text, over, unrouted, run, ask, out)
    })
}

/// Runs the person's editor on a copy of `text`, the draft `name`'s
/// vtium.conf, and writes what the editor left as the draft, saying so on
/// `out`. `None` where the editor left the text as it was.
fn edited(
    session: &Session<'_>,
    name: &str,
    text: &str,
    out: &mut dyn Write,
) -> Result<Option<String>, Fail> {
    let copy = session.store.edit_copy(name)?;
    let edited = run_editor(&copy, text)?;
    if edited == text {
        return Ok(None);
    }
    session.store.write_draft(name, &edited)?;
    let path = session.store.draft_path(name)?;
    let _ = writeln!(out, "{}", words::wrote(path.display()));
    Ok(Some(edited))
}

/// Writes `text` as `copy`, runs the editor [`editor`] names on it, reads
/// the copy back and removes it: `edit` and the one question's `e` run
/// it. While the editor has the terminal, vtium-config holds SIGINT and
/// SIGQUIT, as a shell does while a program it ran has the terminal, so a
/// Ctrl+C typed there reaches the editor and ends nothing of
/// vtium-config's ([`live::Held`]). It holds back SIGTERM and SIGHUP
/// until the copy is removed, and one that came then ends vtium-config as
/// it would have, so neither leaves the copy in the state folder
/// ([`live::Deferred`]).
fn run_editor(copy: &Path, text: &str) -> Result<String, Fail> {
    let editor = editor(|k| std::env::var(k).ok());
    let failed = |e: std::io::Error| Fail::File(format!("{editor}: {e}"));
    let [shell, args @ ..] = editor_argv(&editor, copy);
    let sh = crate::host::program(&shell).map_err(failed)?;
    let mut command = std::process::Command::new(sh);
    command.args(args);
    vtium_platform::pty::inherit_signal_mask(&mut command).map_err(failed)?;
    let deferred = live::Deferred::new(live::COPY_SIGNALS);
    let held = live::Held::new(live::EDITOR_SIGNALS);
    crate::store::write(copy, text)?;
    let child = command.spawn();
    let read = child.map_err(failed).and_then(|mut child| {
        let status = child.wait();
        drop(held);
        if !status.map_err(failed)?.success() {
            return Err(Fail::File(words::editor_failed(&editor)));
        }
        Ok(crate::places::read_conf(copy)
            .map_err(Fail::File)?
            .unwrap_or_default())
    });
    let _ = std::fs::remove_file(copy);
    drop(deferred);
    read
}

/// Writes `text` as the library at `path`, with each old spelling of
/// vtium.conf's words written as the new one, as Save writes vtium.conf.
///
/// References:
/// - ADR-1520 D8, "The migration": vtium-config writes the new spelling
///   over the old one.
fn write_library(path: &Path, text: &str) -> Result<(), Fail> {
    crate::store::write(path, &vtium_settings::respell(text))
}

/// The section a library command names.
fn of<'a>(kind: &str, name: &'a str) -> Of<'a> {
    if kind == "look" {
        Of::Look(name)
    } else {
        Of::Head(name)
    }
}

/// What a complete route lacks, from the check's lines that say so.
fn missing(checked: &Checked) -> Vec<String> {
    checked
        .problems
        .iter()
        .filter(|l| {
            vtium_settings::Missing::DEVICE_GAPS
                .iter()
                .any(|words| l.contains(words))
        })
        .cloned()
        .collect()
}

/// The editor `edit` opens: `$VISUAL`, else `$EDITOR`, else `vi`.
pub fn editor(var: impl Fn(&str) -> Option<String>) -> String {
    ["VISUAL", "EDITOR"]
        .into_iter()
        .find_map(|k| var(k).filter(|v| !v.trim().is_empty()))
        .unwrap_or_else(|| "vi".to_owned())
}

/// Run the editor with its arguments and pass the path separately as $1.
/// Some shells wait for the editor in the same process group. Catch the
/// keyboard signals there so that the shell reports the editor's exit
/// status. An external editor starts with caught signals reset to their
/// defaults, while it would inherit ignored signals.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 19: both interfaces recheck the file when the editor exits.
pub fn editor_argv(editor: &str, copy: &Path) -> [std::ffi::OsString; 5] {
    [
        "sh".into(),
        "-c".into(),
        format!("trap : INT QUIT; {editor} \"$1\"").into(), // not on screen: the shell command
        "sh".into(),
        copy.into(),
    ]
}

/// The option of `look add` and `look set` that sets a look's `vtlook`,
/// which the look card also sets. `vtlook` is not in [`ops::LOOK_KEYS`],
/// because a look's section takes it beside the key table, as a head
/// takes `look`.
///
/// References:
/// - ADR-1403 D8: every change the view makes is also a command.
const VTLOOK_OPTION: &str = "--vtlook";

/// The option of `look set` that clears a key of the look.
const UNSET_OPTION: &str = "--unset";

/// The key of a look that `look set --unset` names as `key`: a key of
/// [`ops::LOOK_KEYS`], or `vtlook`; else why not, exit 2.
fn look_key(key: &str) -> Result<&'static str, Fail> {
    ops::LOOK_KEYS
        .iter()
        .map(|(k, _)| *k)
        .chain(["vtlook"])
        .find(|k| *k == key)
        .ok_or_else(|| Fail::Usage(words::not_a_look_key(key)))
}

/// One color of `scheme set --color N=#rrggbb`: the color numbered N, 0 to
/// 15, and its value; else why not, exit 2.
fn numbered_color(
    value: &str,
) -> Result<(crate::schemes::change::Slot, Option<vtium_term::Rgb>), Fail> {
    let refused = || Fail::Usage(words::not_a_numbered_color(value));
    let (n, color) = value.split_once('=').ok_or_else(refused)?;
    let n = n
        .trim()
        .parse::<u8>()
        .ok()
        .filter(|n| *n < 16)
        .ok_or_else(refused)?;
    let rgb = crate::schemes::change::typed_color(color).ok_or_else(refused)?;
    Ok((crate::schemes::change::Slot::Color(n), Some(rgb)))
}

/// The look keys that `args` gives values to, in the order of
/// [`ops::LOOK_KEYS`], then `vtlook`.
fn look_keys(args: &Args) -> Vec<(&'static str, Option<&str>)> {
    ops::LOOK_KEYS
        .iter()
        .chain([&("vtlook", VTLOOK_OPTION)])
        .filter_map(|(k, o)| args.value(o).map(|v| (*k, Some(v))))
        .collect()
}

/// The looks of the draft `text` that no head vtium runs uses, in the
/// draft's order. A built-in look is never among them: it is vtium's own,
/// and a section of its name only adjusts it, so it stays there to choose
/// whether a head uses it or not.
///
/// References:
/// - ADR-1204 D16: the built-in looks `default`, `vt-console` and
///   `builtin`, and a section with one of their names.
fn unused_looks(text: &str) -> Vec<String> {
    let flow = flowmodel::build(text, &flowmodel::Present::default(), None);
    let heads = ops::heads_run(text);
    flow.looks
        .into_iter()
        .map(|l| l.name)
        .filter(|l| BuiltinLook::named(l).is_none())
        .filter(|l| !heads.iter().any(|h| h.look == *l))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_frit_takes_a_drawing_choice_or_an_empty_value_for_each_range() {
        for (range, _) in crate::frit::GLYPH_SOURCE_RANGES {
            let key = format!("glyph-source-{range}");
            for value in ["font", "sprites", "none", "auto", ""] {
                let words = ["desk".to_owned(), format!("--{key}"), value.to_owned()];
                assert_eq!(
                    Args::edit_frit(&words).map(|args| args.frit_lines()),
                    Ok(vec![(key.as_str(), value.to_owned())])
                );
            }
            assert!(
                Args::edit_frit(&["desk".to_owned(), format!("--{key}"), "unknown".to_owned()])
                    .is_err()
            );
        }
    }

    // a built-in look is vtium's, not the draft's: a section of its name
    // only adjusts it, so no head using it is no news (ADR-1204 D16)
    #[test]
    fn a_built_in_look_is_never_reported_as_unused() {
        let text = "version = 1\n[look big]\nfont-size = 20\n[look default]\nfont-size = 14\n[look vt-console]\nfont-size = 18\n[look builtin]\ncell = 8x16\n[display-group desk]\nlook = mine\n[rules]\ndisplay * -> desk\n";
        assert_eq!(unused_looks(text), ["big"]);
        let used = text.replace("look = mine", "look = big");
        assert!(unused_looks(&used).is_empty());
    }

    #[test]
    fn the_editor_is_visual_then_editor_then_vi() {
        assert_eq!(
            editor(|k| (k == "EDITOR").then(|| "nano".to_owned())),
            "nano"
        );
        assert_eq!(editor(|k| Some(k.to_lowercase())), "visual");
        assert_eq!(editor(|_| None), "vi");
    }

    // what a complete route lacks is read from vtium's own messages for
    // the gaps a connected device leaves, and from no other route message
    #[test]
    fn a_route_s_gaps_are_read_from_vtium_s_own_messages() {
        use vtium_settings::{Missing, Quoted};
        let q = |s: &str| Quoted::path(std::path::Path::new(s));
        let gaps = [
            Missing::NoDisplay {
                display: q("DP-8"),
                rule: Some(3),
            },
            Missing::NoDisplay {
                display: q("DP-8"),
                rule: None,
            },
            Missing::NoKeyboard {
                head: q("desk"),
                display: q("DP-8"),
            },
            Missing::Isolated { head: q("desk") },
        ];
        let others = [
            Missing::NoDisplayRule,
            Missing::NoKeyboardRule {
                head: q("desk"),
                rule: 2,
            },
        ];
        let line = |m: &Missing| format!("vtium.conf line 4: {m}");
        let checked = Checked {
            verdict: Verdict::Failed,
            problems: gaps.iter().chain(&others).map(line).collect(),
            notes: Vec::new(),
        };
        assert_eq!(missing(&checked), gaps.iter().map(line).collect::<Vec<_>>());
    }
}
