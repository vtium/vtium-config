//! The command line (ADR-1200 D4): non-interactive, one line a result,
//! and exit 0 on success, 1 on a failure and 2 on a usage error.

use std::ffi::OsString;
use std::io::{IsTerminal, Write};
use std::path::PathBuf;

use vtium_config_core::complete;
use vtium_config_terminal::env::Env;
use vtium_config_terminal::probe::{self, Support};
use vtium_config_widgets::contract;

use crate::help::card::{self, Ask};
use crate::help::{self, Command};
use crate::words;

// The table of options and the directory of vtium.conf, which the
// configuration's modules use too, at the paths they had in this module.
#[doc(inline)]
pub use crate::options::{VALUE_OPTIONS, ValueOption};
#[doc(inline)]
pub use crate::places::default_configdir;

/// What the command line asked for.
#[derive(Debug, Default, PartialEq, Eq)]
struct Options {
    configdir: Option<PathBuf>,
    sudo: Option<String>,
    vtium: Option<String>,
    frits: Option<PathBuf>,
    kbd_dirs: Vec<PathBuf>,
    font_dirs: Vec<PathBuf>,
    vconsole_conf: Option<PathBuf>,
    kernel_cmdline: Option<PathBuf>,
    sys: Option<PathBuf>,
    udev_data: Option<PathBuf>,
    helper: Option<PathBuf>,
    root: Option<PathBuf>,
    words: Vec<String>,
    /// How many of [`Options::words`] came before `--`: the words after it
    /// are the command's own, so `help`, `--help` and `-h` there ask for
    /// nothing.
    before_dashes: Option<usize>,
    /// The note that [`Options::words`] named a renamed command by its old
    /// word, which they now name by the new one.
    old_word: Option<String>,
}

impl Options {
    /// Takes `value` for the option `name` of [`VALUE_OPTIONS`].
    fn set(&mut self, name: &str, value: String) {
        match name {
            "--configdir" => self.configdir = Some(value.into()),
            "--sudo" => self.sudo = Some(value),
            "--vtium" => self.vtium = Some(value),
            "--frits" => self.frits = Some(value.into()),
            "--kbd-dir" => self.kbd_dirs.push(value.into()),
            "--font-dir" => self.font_dirs.push(value.into()),
            "--vconsole-conf" => self.vconsole_conf = Some(value.into()),
            "--kernel-cmdline" => self.kernel_cmdline = Some(value.into()),
            "--sys" => self.sys = Some(value.into()),
            "--udev-data" => self.udev_data = Some(value.into()),
            "--helper" => self.helper = Some(value.into()),
            "--root" => self.root = Some(value.into()),
            // the table's test reads every name, so none lands here
            _ => {}
        }
    }

    /// Where the TUI and `apply` read and write, as the options name them.
    fn paths(&self) -> crate::places::Paths {
        let configdir = self.configdir.clone().unwrap_or_else(default_configdir);
        crate::places::Paths {
            frits: self
                .frits
                .clone()
                .map_or_else(|| crate::switch::frits_dir(&configdir), Ok),
            configdir,
            drafts: crate::places::default_drafts(),
            sudo: self
                .sudo
                .clone()
                .unwrap_or_else(|| "sudo".to_owned())
                .into(),
            vtium: self
                .vtium
                .clone()
                .unwrap_or_else(|| crate::apply::VTIUM.to_owned())
                .into(),
            helper: self.helper(),
            sys: self.sys.clone().unwrap_or_else(|| PathBuf::from("/sys")),
        }
    }

    /// Where the flow's commands read the devices present: sysfs and
    /// udev's database as the options name them, and the control socket
    /// beside the database that names a running udev daemon.
    fn devices(&self) -> crate::flowcli::Devices {
        let system = vtium_platform::listing::Roots::system();
        let control = match &self.udev_data {
            Some(data) => data
                .parent()
                .map_or_else(|| PathBuf::from("control"), |p| p.join("control")),
            None => PathBuf::from(vtium_devices::UDEV_CONTROL),
        };
        crate::flowcli::Devices {
            roots: vtium_platform::listing::Roots {
                sys: self.sys.clone().unwrap_or(system.sys),
                udev_data: self.udev_data.clone().unwrap_or(system.udev_data),
            },
            control,
        }
    }

    /// The font helper, `vtium-font-helper` beside this binary unless
    /// `--helper` names another, finding sources where the options name
    /// them.
    fn helper(&self) -> crate::specimen::Helper {
        let program = self
            .helper
            .clone()
            .unwrap_or_else(crate::places::font_helper);
        let mut options: Vec<OsString> = Vec::new();
        for dir in &self.kbd_dirs {
            options.extend(["--kbd-dir".into(), dir.into()]);
        }
        for dir in &self.font_dirs {
            options.extend(["--font-dir".into(), dir.into()]);
        }
        if let Some(f) = &self.vconsole_conf {
            options.extend(["--vconsole-conf".into(), f.into()]);
        }
        if let Some(f) = &self.kernel_cmdline {
            options.extend(["--kernel-cmdline".into(), f.into()]);
        }
        crate::specimen::Helper { program, options }
    }
}

/// Why vtium-config, run with the effective uid `euid`, refuses
/// `args`: a path or program option of [`VALUE_OPTIONS`], the step that releases the
/// TUI's signals and runs another program, `tui` with or without a macro
/// to play and `new-frit` with nothing after it, which open the TUI, or a command that runs as the
/// user: `check`, `fonts`, `preview` and `new-frit --from`, which read files the user names or
/// start the glyph helper, which refuses root, or `report --save` in any
/// form, since root's report writes no file; `None` when it takes them.
/// It refuses only as root, an effective uid of 0; `main` runs it first.
pub fn root_refusal(euid: u32, args: &[OsString]) -> Option<String> {
    if euid != 0 {
        return None;
    }
    let named = args.iter().find_map(|a| {
        let a = a.to_string_lossy();
        let named = VALUE_OPTIONS
            .iter()
            .filter(|o| o.path)
            .map(|o| o.name)
            .find(|o| a == *o || a.strip_prefix(*o).is_some_and(|r| r.starts_with('=')));
        match named {
            Some(option) => Some(words::option_as_root(option)),
            None if a == vtium_config_tui::port::signals::UNBLOCK_ARG => {
                Some(words::internal_step_as_root(&a))
            }
            None => None,
        }
    });
    // the TUI runs as the user from start to end (ADR-1201 D5); `tui` opens
    // it, with or without a macro to play, and `new-frit` alone opens it too
    let tui = parse_args(args)
        .is_ok_and(|o| match o.words.as_slice() {
            [w] => w == "tui" || w == "new-frit",
            [w, ..] => w == "tui",
            _ => false,
        })
        .then(|| words::TUI_NOT_AS_ROOT.to_owned());
    // a command that reads a file the user names, or runs the glyph helper,
    // which refuses root, runs as the user: as root it would read any file
    // and could print what is in it
    let own = parse_args(args).ok().and_then(|o| {
        let user_only = match o.words.as_slice() {
            [c, ..] if matches!(c.as_str(), "check" | "fonts" | "preview") => Some(c.clone()),
            [c, rest @ ..] if c == "new-frit" && rest.iter().any(|w| w.starts_with("--from")) => {
                Some("new-frit --from".to_owned())
            }
            _ => None,
        };
        user_only.map(|c| words::command_as_root(&c))
    });
    // root's report writes no file: what it prints, the user's own shell
    // saves (ADR-1200 D24)
    let save = parse_args(args)
        .ok()
        .and_then(|o| match o.words.split_first() {
            Some((c, rest)) if c == "report" && crate::report::saves(rest) => {
                Some(crate::report::words::ROOT_SAVES_NOTHING.to_owned())
            }
            _ => None,
        });
    named.or(tui).or(own).or(save)
}

/// A usage error's message.
#[derive(Debug)]
struct Usage(String);

fn parse_args(args: &[OsString]) -> Result<Options, Usage> {
    let mut o = Options::default();
    let mut it = args.iter();
    let text = |a: &OsString| {
        a.to_str()
            .map(str::to_owned)
            .ok_or_else(|| Usage(words::not_utf8(&a.to_string_lossy())))
    };
    while let Some(arg) = it.next() {
        let arg = text(arg)?;
        let mut value = |name: &str| {
            it.next()
                .ok_or_else(|| Usage(words::needs_value(name)))
                .and_then(text)
        };
        if let Some(option) = VALUE_OPTIONS.iter().find(|v| v.name == arg) {
            let v = value(option.name)?;
            o.set(option.name, v);
            continue;
        }
        match arg.as_str() {
            // It once turned the banner off; it does nothing now, and scripts still pass it.
            crate::banner::OFF => {}
            "--" => {
                o.before_dashes = Some(o.words.len());
                for rest in it.by_ref() {
                    o.words.push(text(rest)?);
                }
            }
            // after the command, an option this table does not name is the
            // command's own, as `new-frit --name`
            a if a.starts_with('-')
                && a != "-"
                && o.words.is_empty()
                && !matches!(a, "--help" | "-h" | "--version") =>
            {
                return Err(Usage(words::unknown_option(a)));
            }
            _ => o.words.push(arg),
        }
    }
    o.old_word = crate::flowcli::respell(&mut o.words);
    Ok(o)
}

/// Where a command line's words lead: what [`run`] does with them.
#[derive(Debug, PartialEq, Eq)]
enum Route {
    /// Help: a node's card, a topic, or the words that name no node.
    Help(Ask),
    /// `--version`.
    Version,
    /// A command: the node of the command tree the words reached, as
    /// `library.take.look`, the command whose function runs it, and the
    /// words after the command's name, which the function reads.
    Run {
        node: &'static str,
        command: Command,
        words: Vec<String>,
    },
    /// A first word that names no command.
    Unknown(String),
}

/// Whether `word` asks for help wherever it stands among a node's words.
fn is_help_option(word: &str) -> bool {
    matches!(word, "--help" | "-h")
}

/// Where `words`, the command line's words after its options, lead, when
/// the first `before_dashes` of them came before `--`. No words, or an
/// empty first word as a script's empty `"$CMD"` gives, ask for the root
/// card. `--help` or `-h` among the words before `--`, `help` first, or
/// `help` right after the words that name a node ask for a card: the card
/// of the node the other words name. Otherwise the command line walks
/// the command tree word by word, as far as the words name nodes. A leaf
/// runs the function the tree binds it to. A node with children that the
/// words stop at runs its top command's function, which says what it
/// lacks, as a word of the command did before the tree.
///
/// References:
/// - ADR-1407 D1, "What the tree gives": dispatch walks the tree word by
///   word and runs the node it ends on.
/// - ADR-1407 D2: the ways to ask for a card, and `help` as a word only
///   where a command would be.
fn route(words: &[String], before_dashes: Option<usize>) -> Route {
    let root = || {
        contract::command_root().map_or_else(
            || Route::Unknown(String::new()),
            |r| Route::Help(Ask::Card(r)),
        )
    };
    let help = |path: &[String]| card::find(path).map_or_else(root, Route::Help);
    let open = before_dashes.unwrap_or(words.len()).min(words.len());
    let Some((first, rest)) = words.split_first() else {
        return root();
    };
    match first.as_str() {
        "--version" => return Route::Version,
        "" => return root(),
        _ => {}
    }
    if words.iter().take(open).any(|w| is_help_option(w)) {
        let path: Vec<String> = words
            .iter()
            .enumerate()
            .filter(|&(i, w)| i >= open || !is_help_option(w))
            .map(|(_, w)| w.clone())
            .collect();
        return help(&path);
    }
    if first == "help" {
        return help(rest);
    }
    let walked = contract::walk(words).filter(|&(_, taken)| taken > 0);
    if let Some((node, taken)) = walked
        && taken < open
        && words.get(taken).is_some_and(|w| w == "help")
    {
        return Route::Help(Ask::Card(node));
    }
    let run = walked.and_then(|(node, _)| {
        let top = node.id.split('.').next().unwrap_or(node.id);
        let command = help::tree::runs(node.id).or_else(|| Command::from_name(top))?;
        Some(Route::Run {
            node: node.id,
            command,
            words: rest.to_vec(),
        })
    });
    run.unwrap_or_else(|| Route::Unknown(first.clone()))
}

/// The width a help card wraps to on standard output: the terminal's
/// width up to 80 columns, or 78 when standard output is no terminal.
fn card_width() -> usize {
    let stdout = std::io::stdout();
    let columns = stdout
        .is_terminal()
        .then(|| rustix::termios::tcgetwinsize(&stdout).ok())
        .flatten()
        .map(|w| usize::from(w.ws_col));
    card::width(columns)
}

/// What a help card may use on the terminal that standard output goes
/// to: vtium-config asks the terminal once, before it writes the card, so
/// the card's bytes never mix with the queries. With standard output a
/// pipe or a file, nothing is asked and the card is plain.
///
/// References:
/// - ADR-1407 D5: when vtium-config probes, and once per run.
/// - ADR-1407 D7: the card styled by the level.
fn card_support() -> Support {
    probe::probe(&Env::current())
}

/// The options typed before the word being completed, which say where
/// `complete` reads the names it offers, as `--configdir DIR` does; the
/// defaults when the typed words do not parse, since a Tab never shows an
/// error.
///
/// References:
/// - ADR-1407 D8, "What complete never does".
fn completing_with(typed: &[String]) -> Options {
    let before: Vec<OsString> = typed
        .split_last()
        .map_or(&[][..], |(_, before)| before)
        .iter()
        .map(OsString::from)
        .collect();
    parse_args(&before).unwrap_or_default()
}

/// Runs the command line `args` (the program's name left out), writing to
/// `out` and `err`; returns the exit status. A usage error ends with the
/// line that names the card of the deepest node the words reached.
pub fn run(args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let root = contract::command_root();
    let o = match parse_args(args) {
        Ok(o) => o,
        Err(Usage(why)) => {
            let mut err = TryLine::new(err, root);
            return usage_error(&mut err, &why);
        }
    };
    if let Some(note) = &o.old_word {
        let _ = writeln!(err, "{note}");
    }
    let route = route(&o.words, o.before_dashes);
    let reached = match &route {
        Route::Run { node, .. } => contract::command(node),
        _ => root,
    };
    let mut err = TryLine::new(err, reached);
    let mut cli = Cli {
        o: &o,
        out,
        err: &mut err,
    };
    match route {
        Route::Help(Ask::Card(node)) => {
            let support = card_support();
            cli.say(card::styled(node, card_width(), support).trim_end())
        }
        Route::Help(Ask::Topic(card::Topic::About)) => {
            help::about(cli.out);
            0
        }
        Route::Help(Ask::Topic(topic)) => {
            let support = card_support();
            let text = card::styled_topic(topic, card_width(), support).unwrap_or_default();
            cli.say(text.trim_end())
        }
        Route::Help(Ask::NoCommand { reached, word }) => cli.no_command(reached, &word),
        Route::Version => cli.say(concat!("vtium-config ", env!("CARGO_PKG_VERSION"))),
        Route::Run { command, words, .. } => cli.command(command, &words),
        Route::Unknown(word) => match contract::command_root() {
            Some(root) => cli.no_command(root, &word),
            None => cli.usage(&help::words::not_a_command(&word, complete::NAMES[0])),
        },
    }
}

/// The lines that end a usage error, as each command's own words write
/// them: each says to try `--help`. [`TryLine`] puts the line that names
/// a card in their place.
const TRY_HELP_LINES: [&str; 3] = [
    words::TRY_HELP,
    vtium_config_core::words::TRY_HELP,
    crate::report::words::TRY_HELP,
];

/// Standard error as the commands write to it, with each line of
/// [`TRY_HELP_LINES`] written as the line that names the card of the
/// node the command line reached, as `Try vtium-config library take
/// help.`. Only a whole line is replaced: the same words after a part of
/// a line, such as a question waiting for its answer, pass on as they
/// are. Every other byte passes through as it comes, so a question shows
/// at once; only the start of a line that could still become one of
/// those lines waits for the rest of the line.
///
/// A flush keeps that start of a line, so the line is still replaced once
/// it is whole. What it keeps is a part of a line to replace and so never
/// a question, which every flush still shows whole, and dropping the
/// writer at the end of the command writes it out, so nothing is lost.
///
/// References:
/// - ADR-1407 D2, "A usage error names the card".
struct TryLine<'a> {
    inner: &'a mut dyn Write,
    try_line: Option<String>,
    /// Whether the line being written began at the start of a line, and
    /// so could still be one to replace; false once a byte of the line
    /// has passed through.
    line_start: bool,
    /// The start of the line being written, while it could still become
    /// one of [`TRY_HELP_LINES`].
    held: Vec<u8>,
}

impl<'a> TryLine<'a> {
    fn new(inner: &'a mut dyn Write, node: Option<&contract::CommandNode>) -> Self {
        TryLine {
            inner,
            try_line: node.map(card::try_line),
            line_start: true,
            held: Vec::new(),
        }
    }

    /// Takes `part`, the rest of `buf` up to and with the end of a line,
    /// or all of it: holds it while the line could still be one to
    /// replace, writes a whole line replaced where it is one, and passes
    /// anything else through.
    fn take(&mut self, part: &[u8]) -> std::io::Result<()> {
        let ends_line = part.ends_with(b"\n");
        if !self.line_start {
            self.inner.write_all(part)?;
            self.line_start = ends_line;
            return Ok(());
        }
        self.held.extend_from_slice(part);
        if ends_line {
            let line = std::mem::take(&mut self.held);
            let text = line.strip_suffix(b"\n").unwrap_or_default();
            match &self.try_line {
                Some(t) if TRY_HELP_LINES.iter().any(|l| l.as_bytes() == text) => {
                    self.inner.write_all(t.as_bytes())?;
                    self.inner.write_all(b"\n")
                }
                _ => self.inner.write_all(&line),
            }
        } else if TRY_HELP_LINES
            .iter()
            .any(|l| l.as_bytes().starts_with(&self.held))
        {
            Ok(())
        } else {
            self.line_start = false;
            let start = std::mem::take(&mut self.held);
            self.inner.write_all(&start)
        }
    }
}

impl Write for TryLine<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let mut rest = buf;
        while !rest.is_empty() {
            let end = rest.iter().position(|&b| b == b'\n');
            let (part, after) = rest.split_at(end.map_or(rest.len(), |e| e + 1));
            self.take(part)?;
            rest = after;
        }
        Ok(buf.len())
    }

    /// Flushes everything but a held start of a line to replace, which
    /// waits for the rest of its line or for the drop.
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

impl Drop for TryLine<'_> {
    /// Writes a start of a line still held when the command ends.
    fn drop(&mut self) {
        let _ = self.inner.write_all(&self.held);
        let _ = self.inner.flush();
    }
}

impl Cli<'_> {
    /// Runs `command` with its arguments `rest`, and records the change it
    /// made to the current draft as one undo step, where it changes the
    /// draft ([`vtium_config_core::document::command_step`]).
    ///
    /// References:
    /// - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): every change to the draft is a step that `vtium-config undo` takes back.
    fn command(self, command: Command, rest: &[String]) -> u8 {
        let paths = self.o.paths();
        let session = vtium_config_core::store::Store::system()
            .ok()
            .filter(|_| makes_steps(command))
            .map(|store| vtium_config_core::drafts::Session {
                store,
                paths: &paths,
            });
        let before = session.as_ref().map(|s| {
            vtium_config_core::document::command_step::Before::read(s, installs(command, rest))
        });
        let status = self.run(command, rest);
        if let (Some(session), Some(before)) = (&session, before) {
            let words: Vec<String> = std::iter::once(command.name().to_owned())
                .chain(rest.iter().cloned())
                .collect();
            before.record(session, status, &words);
        }
        status
    }

    /// Runs `command` with its arguments `rest`.
    fn run(mut self, command: Command, rest: &[String]) -> u8 {
        let o = self.o;
        match command {
            Command::Fonts => crate::commands::fonts(rest, &o.paths(), self.out, self.err),
            Command::Check => crate::commands::check(rest, &o.paths(), self.out, self.err),
            Command::RemoveFrit => {
                crate::commands::remove_frit(rest, &o.paths(), &o.devices(), self.out, self.err)
            }
            Command::Activate | Command::Deactivate | Command::Active => {
                crate::batch::command(command, rest, &o.paths(), self.out, self.err)
            }
            // update, install --overwrite and draft rename
            c if vtium_config_core::versions::command::takes(c, rest) => {
                vtium_config_core::versions::command::run(c, rest, &o.paths(), self.out, self.err)
            }
            c if c.flow() => {
                crate::flowcli::run(c.name(), rest, &o.paths(), &o.devices(), self.out, self.err)
            }
            Command::NewFrit if rest.is_empty() => {
                if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
                    crate::start::run(
                        &o.paths(),
                        o.devices(),
                        crate::start::Start::NewFrit,
                        self.err,
                    )
                } else {
                    self.usage(&words::fonts_away_from_terminal(command.name()))
                }
            }
            Command::NewFrit => {
                crate::commands::new(rest, &o.paths(), &o.devices(), self.out, self.err)
            }
            Command::Preview => crate::preview::command(rest, &o.paths(), self.out, self.err),
            Command::Apply => {
                let paths = o.paths();
                crate::apply::command(rest, &paths.targets(), &paths.helper, self.out, self.err)
            }
            Command::ActivateShipped => {
                vtium_config_core::batch::shipped::command(rest, self.out, self.err)
            }
            Command::Completion => match complete::Shell::from_words(rest) {
                Ok(shell) => {
                    let _ = self.out.write_all(shell.script().as_bytes());
                    0
                }
                Err(why) => self.usage(&why),
            },
            Command::Complete => {
                let sources = complete::Sources::of(&completing_with(rest).paths());
                let _ = complete::answer(rest, &sources).write(self.out);
                0
            }
            Command::Report => crate::report::command(
                rest,
                o.root.as_deref(),
                rustix::process::geteuid().as_raw(),
                self.out,
                self.err,
            ),
            // `tui --macro FILE` plays a macro, on the controlling terminal
            // or with none at all
            Command::Tui if !rest.is_empty() => match crate::macros::parse(rest) {
                Ok(Some(asked)) => {
                    crate::macros::run(&asked, &o.paths(), &o.devices(), self.out, self.err)
                }
                Ok(None) => self.usage(words::TUI_TAKES_NO_ARGUMENT),
                Err(why) => self.usage(&why),
            },
            Command::Tui if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() => {
                crate::start::run(&o.paths(), o.devices(), crate::start::Start::Tabs, self.err)
            }
            Command::Tui => self.usage(words::TUI_NEEDS_TERMINAL),
            // the flow's commands are dispatched above
            _ => self.usage(words::WORKS_ON_DRAFT),
        }
    }
}

/// Whether a run of `command` can change the current draft as a step of
/// its own. The TUI records its own steps, `undo` and `redo` move along
/// them, `draft` changes which draft is current, and the rest change no
/// draft or run as root.
fn makes_steps(command: Command) -> bool {
    !matches!(
        command,
        Command::Tui
            | Command::Undo
            | Command::Redo
            | Command::Draft
            | Command::Apply
            | Command::ActivateShipped
            | Command::Completion
            | Command::Complete
            | Command::Report
    )
}

/// Whether a run of `command` with `rest` installs the current draft once
/// it has changed it, which ends the draft's undo steps: `install`, and a
/// command given `--install` or `--apply`.
fn installs(command: Command, rest: &[String]) -> bool {
    command == Command::Install || rest.iter().any(|w| w == "--install" || w == "--apply")
}

/// Writes the usage error `why` on `err`, with the line that points at
/// the help, and returns the exit status of a usage error.
pub(crate) fn usage_error(err: &mut dyn Write, why: &str) -> u8 {
    let _ = writeln!(err, "{}", words::says(why));
    let _ = writeln!(err, "{}", words::TRY_HELP);
    2
}

struct Cli<'a> {
    o: &'a Options,
    out: &'a mut dyn Write,
    err: &'a mut dyn Write,
}

impl Cli<'_> {
    fn say(self, text: &str) -> u8 {
        let _ = writeln!(self.out, "{text}");
        0
    }

    fn usage(&mut self, why: &str) -> u8 {
        usage_error(self.err, why)
    }

    /// The usage error for `word`, which names no command of `reached`,
    /// whether it came after `help` or in a command's place: the word, the
    /// commands of `reached`, and the line that names its card.
    fn no_command(&mut self, reached: &contract::CommandNode, word: &str) -> u8 {
        let _ = writeln!(
            self.err,
            "{}",
            words::says(&card::no_command(reached, word))
        );
        let _ = writeln!(self.err, "{}", card::try_line(reached));
        2
    }
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::*;

    /// Every option the table lists is read by the parser, so the table
    /// root's refusal is built from is the parser's own.
    #[test]
    fn every_option_in_the_table_is_read() {
        for option in VALUE_OPTIONS {
            let parsed = parse_args(&[option.name.into(), "/x".into()]);
            let o = parsed.unwrap_or_else(|Usage(why)| panic!("{}: {why}", option.name));
            assert_ne!(o, Options::default(), "{} sets nothing", option.name);
            assert!(o.words.is_empty(), "{}", option.name);
        }
        assert!(parse_args(&["--no-such".into(), "/x".into()]).is_err());
        let _ = parse_args(&[]).unwrap();
    }

    /// A command line written as a shell splits it: words apart at
    /// spaces, and a quoted part one word.
    fn split(line: &str) -> Vec<OsString> {
        let mut out = Vec::new();
        let mut rest = line;
        while let Some(start) = rest.find(|c: char| c != ' ') {
            rest = rest.get(start..).unwrap_or_default();
            let (word, after) = match rest.strip_prefix('\'') {
                Some(quoted) => quoted.split_once('\'').unwrap_or((quoted, "")),
                None => rest.split_once(' ').unwrap_or((rest, "")),
            };
            out.push(OsString::from(word));
            rest = after;
        }
        out
    }

    /// One command line for each form today's help lists, keyed by the
    /// form, with the id of the command tree's node its words reach; the
    /// two library forms the help leaves out come last.
    ///
    /// References:
    /// - ADR-1407 D1, "The checks": every usage form parses as it did.
    const FORMS: &[(&str, &str, &str)] = &[
        ("flow [--json]", "flow --json", "flow"),
        ("flow [--json]", "flow", "flow"),
        ("diff", "diff", "diff"),
        (
            "install [--force] [--overwrite]",
            "install --force --overwrite",
            "install",
        ),
        ("install [--force] [--overwrite]", "install", "install"),
        ("update [--dry-run]", "update --dry-run", "update"),
        ("get KEY", "get font-size", "get"),
        ("set KEY VALUE", "set font-size 12", "set"),
        ("set --unset KEY", "set --unset font-size", "set"),
        ("revert [--dry-run]", "revert --dry-run", "revert"),
        ("undo", "undo", "undo"),
        ("redo", "redo", "redo"),
        ("new [--dry-run]", "new --dry-run", "new"),
        (
            "rule add [--before N] 'KIND MATCH -> TARGET'",
            "rule add --before 2 'display * -> main'",
            "rule.add",
        ),
        (
            "rule set N 'KIND MATCH -> TARGET'",
            "rule set 1 'display * -> main'",
            "rule.set",
        ),
        (
            "rule set N [--selector S] [--target T]",
            "rule set 1 --selector S --target T",
            "rule.set",
        ),
        (
            "rule move N --before M | --last",
            "rule move 2 --before 1",
            "rule.move",
        ),
        (
            "rule move N --before M | --last",
            "rule move 2 --last",
            "rule.move",
        ),
        ("rule rm N", "rule rm 1", "rule.rm"),
        (
            "display-group add NAME [--look L]",
            "display-group add main --look big",
            "display-group.add",
        ),
        (
            "display-group set NAME [--name NEW] [--look L] [--consoles N] [--login CMD] [--when-display-lost V] [--isolated yes|no] [--switch-on-enter yes|no]",
            "display-group set main --name m --look L --consoles 2 --login sh --when-display-lost V --isolated yes --switch-on-enter no",
            "display-group.set",
        ),
        (
            "display-group rm NAME",
            "display-group rm main",
            "display-group.rm",
        ),
        (
            "display-group active NAME",
            "display-group active main",
            "display-group.active",
        ),
        (
            "route add [--display NAME]... [--input NAME]... [--name NAME] [--look L]",
            "route add --display HDMI-A-1 --input kbd --name side --look L",
            "route.add",
        ),
        (
            "route set NAME [--display NAME]... [--input NAME]... [--name NEW] [--look L]",
            "route set side --display DP-1",
            "route.set",
        ),
        ("route rm NAME", "route rm side", "route.rm"),
        (
            "route use [--display NAME]... [--input NAME]...",
            "route use --display HDMI-A-1 --input kbd",
            "route.use",
        ),
        (
            "label [--display | --input] PART LABEL",
            "label --display HDMI-A-1 Left",
            "label",
        ),
        (
            "look add NAME [--frit F] [--size PT] [--cell WxH]",
            "look add big --frit F --size 12 --cell 8x16",
            "look.add",
        ),
        (
            "look set NAME [--name NEW] [--frit F] [--size PT] [--cell WxH] [--engine E] [--hinting H] [--line-spacing PCT] [--ligatures L] [--display-depth D] [--display-dpi DPI] [--login-image FILE] [--login-image-fit FIT] [--login-image-rows N] [--login-image-position P] [--login-image-scale PCT] [--palette NAME] [--pointer-theme PATH] [--smooth-scroll S] [--partial-row P] [--vtlook NAME] [--unset KEY]...",
            "look set big --name b --size 14 --palette P --vtlook V --unset cell",
            "look.set",
        ),
        (
            "look copy NAME NEW [--dry-run] [--install]",
            "look copy big large --dry-run",
            "look.copy",
        ),
        ("look rm NAME [--force]", "look rm big --force", "look.rm"),
        ("look use NAME", "look use big", "look.use"),
        ("draft list", "draft list", "draft.list"),
        (
            "draft new [NAME] [--from installed|empty|DRAFT]",
            "draft new work --from empty",
            "draft.new",
        ),
        (
            "draft new [NAME] [--from installed|empty|DRAFT]",
            "draft new",
            "draft.new",
        ),
        ("draft switch NAME", "draft switch work", "draft.switch"),
        (
            "draft rename NAME NEW",
            "draft rename work home",
            "draft.rename",
        ),
        ("draft rm [NAME]", "draft rm work", "draft.rm"),
        ("draft rm [NAME]", "draft rm", "draft.rm"),
        ("history", "history", "history"),
        (
            "restore [N] [--apply] [--dry-run]",
            "restore 2 --apply --dry-run",
            "restore",
        ),
        (
            "restore --default [--yes] [--dry-run]",
            "restore --default --yes --dry-run",
            "restore",
        ),
        ("library list", "library list", "library.list"),
        (
            "library add look|display-group NAME",
            "library add look big",
            "library.add.look",
        ),
        (
            "library add look|display-group NAME",
            "library add display-group main",
            "library.add.display-group",
        ),
        (
            "library take look|display-group NAME",
            "library take look big",
            "library.take.look",
        ),
        (
            "library take look|display-group NAME",
            "library take display-group main",
            "library.take.display-group",
        ),
        (
            "library rm look|display-group|rule NAME",
            "library rm look big",
            "library.rm.look",
        ),
        (
            "library rm look|display-group|rule NAME",
            "library rm display-group main",
            "library.rm.display-group",
        ),
        (
            "library rm look|display-group|rule NAME",
            "library rm rule 1",
            "library.rm.rule",
        ),
        ("edit [--install]", "edit --install", "edit"),
        ("fonts", "fonts", "fonts"),
        ("fonts --files", "fonts --files", "fonts"),
        (
            "fonts --install-system FILE [--replace]",
            "fonts --install-system a.ttf --replace",
            "fonts",
        ),
        ("check FILE", "check x.vtfrit", "check"),
        (
            "new-frit FONT... [--name NAME] [--cell WxH] [--size POINTS] [--layer NAME]...",
            "new-frit a.ttf b.ttf --name N --cell 8x16 --size 12 --layer L",
            "new-frit",
        ),
        (
            "new-frit --from FILE [--name NAME]",
            "new-frit --from f.vtfrit --name N",
            "new-frit",
        ),
        ("new-frit --template", "new-frit --template", "new-frit"),
        ("new-frit", "new-frit", "new-frit"),
        ("tui", "tui", "tui"),
        (
            "tui --macro FILE [--macro-debug DIR]",
            "tui --macro m.vtmacro --macro-debug d",
            "tui",
        ),
        ("tui --macro -", "tui --macro -", "tui"),
        (
            "tui --macro FILE --live",
            "tui --macro m.vtmacro --live",
            "tui",
        ),
        ("remove-frit NAME", "remove-frit F", "remove-frit"),
        ("copy-frit NAME NEW", "copy-frit F G", "copy-frit"),
        ("rename-frit NAME NEW", "rename-frit F G", "rename-frit"),
        (
            "edit-frit NAME [--text FONT] [--bold FONT] [--italic FONT] [--bold-italic FONT] [--script FONT]... [--symbols FONT] [--emoji FONT] [--fallback FONT] [--cell WxH] [--size POINTS]",
            "edit-frit F --text a.ttf --bold b.ttf --italic c.ttf --bold-italic d.ttf --script e.ttf --script f.ttf --symbols g.ttf --emoji h.ttf --fallback i.ttf --cell 8x16 --size 12",
            "edit-frit",
        ),
        ("scheme add NAME", "scheme add mine --dry-run", "scheme.add"),
        (
            "scheme copy NAME NEW",
            "scheme copy nord mine",
            "scheme.copy",
        ),
        (
            "scheme rename NAME NEW",
            "scheme rename mine ours",
            "scheme.rename",
        ),
        ("scheme rm NAME", "scheme rm mine --install", "scheme.rm"),
        (
            "scheme keep NAME",
            "scheme keep mine --dry-run",
            "scheme.keep",
        ),
        (
            "scheme set NAME [--color N=COLOR]... [--foreground COLOR] [--background COLOR] [--cursor COLOR] [--selection COLOR]",
            "scheme set mine --color 1=#ff5555 --foreground #ffffff --background #000000 --cursor '' --selection #333333",
            "scheme.set",
        ),
        (
            "activate PATH... [--dry-run] [--install]",
            "activate a.ttf b.ttf --dry-run --install",
            "activate",
        ),
        (
            "activate --needed [--dry-run] [--install]",
            "activate --needed --dry-run --install",
            "activate",
        ),
        (
            "deactivate PATH... [--dry-run] [--install]",
            "deactivate a.ttf --dry-run --install",
            "deactivate",
        ),
        ("active", "active", "active"),
        (
            "preview FONT... [--size POINTS]",
            "preview a.ttf --size 12",
            "preview",
        ),
        ("apply DIR", "apply /tmp/d", "apply"),
        ("activate-shipped", "activate-shipped", "activate-shipped"),
        (
            "report [--save[=PATH]] [--lines N] [--previous-boot]",
            "report --save=x.txt --lines 5 --previous-boot",
            "report",
        ),
        (
            "report [--save[=PATH]] [--lines N] [--previous-boot]",
            "report --save",
            "report",
        ),
        (
            "library add rule N",
            "library add rule 2",
            "library.add.rule",
        ),
        (
            "library take rule N",
            "library take rule 1",
            "library.take.rule",
        ),
        // the two commands of shell completion, which came after the tree
        ("completion SHELL", "completion zsh", "completion"),
        (
            "complete [WORD]...",
            "complete -- library take ''",
            "complete",
        ),
    ];

    /// Where today's parser sent a command line: the command its first
    /// word names, with every word after it, which the command's own
    /// function read.
    fn today(args: &[OsString]) -> (Command, Vec<String>) {
        let o = parse_args(args).unwrap();
        let (first, rest) = o.words.split_first().unwrap();
        (Command::from_name(first).unwrap(), rest.to_vec())
    }

    /// Every form the help listed before the tree parses to the command
    /// it ran before, which gets the same words, the global options before
    /// it included, and every leaf of the tree is reached by one of them.
    ///
    /// References:
    /// - ADR-1407 D1, "The checks", and D10: no command line changes
    ///   meaning.
    #[test]
    fn every_form_today_s_help_lists_parses_as_it_did() {
        for leaf in contract::commands().iter().filter(|n| n.is_leaf()) {
            assert!(
                FORMS.iter().any(|(_, _, node)| *node == leaf.id),
                "no command line reaches {}",
                leaf.id
            );
        }
        for (form, line, want) in FORMS {
            for options in ["", "--configdir /c --sudo doas "] {
                let args = split(&format!("{options}{line}"));
                let o = parse_args(&args).unwrap_or_else(|Usage(why)| panic!("{line}: {why}"));
                let Route::Run {
                    node,
                    command,
                    words,
                } = route(&o.words, o.before_dashes)
                else {
                    panic!("{form}: {line} runs no command");
                };
                assert_eq!((command, words), today(&args), "{form}: {line}");
                assert_eq!(node, *want, "{form}: {line}");
            }
        }
        let route_of = |line: &str| {
            let o = parse_args(&split(line)).unwrap();
            route(&o.words, o.before_dashes)
        };
        let root = Route::Help(Ask::Card(contract::command_root().unwrap()));
        assert_eq!(route_of(""), root);
        // an empty first word, as a script's empty "$CMD" gives, asks for
        // the root card, as it asked for the usage
        assert_eq!(route_of("''"), root);
        assert_eq!(route_of("'' flow"), root);
        assert_eq!(route_of("--version"), Route::Version);
        assert_eq!(route_of("libary list"), Route::Unknown("libary".to_owned()));
        // a node with children that the words stop at runs its command's
        // function, which says what is missing, as it did
        for (line, node, command) in [
            ("library", "library", Command::Library),
            ("library take", "library.take", Command::Library),
            ("library tkae look big", "library", Command::Library),
            ("rule frob 1", "rule", Command::Rule),
        ] {
            let Route::Run {
                node: n,
                command: c,
                words,
            } = route_of(line)
            else {
                panic!("{line} runs no command");
            };
            assert_eq!((n, c), (node, command), "{line}");
            assert_eq!(
                Some(words),
                split(line)
                    .get(1..)
                    .map(|w| w.iter().map(|w| w.to_string_lossy().into_owned()).collect())
            );
        }
    }
    // ADR-1520 D8: for one release the old words of the renamed commands
    // still run.

    /// Each old form of a renamed command parses to the route of its new
    /// form, a card's included, and keeps the note that names the new
    /// command, which `run` prints on standard error.
    #[test]
    fn the_old_words_of_a_renamed_command_route_as_the_new_words() {
        let route_of = |line: &str| {
            let o = parse_args(&split(line)).unwrap();
            (route(&o.words, o.before_dashes), o.old_word)
        };
        let head = crate::flowcli::words::old_command("head", "display-group");
        for (old, new, note) in [
            (
                "head add main --look big",
                "display-group add main --look big",
                head.clone(),
            ),
            ("head rm main", "display-group rm main", head.clone()),
            (
                "--configdir /c head active main",
                "--configdir /c display-group active main",
                head.clone(),
            ),
            ("help head set", "help display-group set", head.clone()),
            ("head set --help", "display-group set --help", head),
            (
                "library add head main",
                "library add display-group main",
                crate::flowcli::words::old_command("library add head", "library add display-group"),
            ),
            (
                "library take head main",
                "library take display-group main",
                crate::flowcli::words::old_command(
                    "library take head",
                    "library take display-group",
                ),
            ),
            (
                "library rm head main",
                "library rm display-group main",
                crate::flowcli::words::old_command("library rm head", "library rm display-group"),
            ),
        ] {
            let (old_route, old_note) = route_of(old);
            assert_eq!(route_of(new), (old_route, None), "{old}");
            assert_eq!(old_note, Some(note), "{old}");
        }
        // head as a name, after the command's own words, is only a name
        assert_eq!(route_of("look add head").1, None);
        assert_eq!(route_of("display-group add head").1, None);
    }

    /// Each way of asking for help reaches the card of the node that the
    /// other words name, at every depth: `help` after the node's path or
    /// before it, and `--help` or `-h` anywhere before `--`. `help` after
    /// `--` or after a command's arguments is a word of the command's own.
    ///
    /// References:
    /// - ADR-1407 D2: the ways to ask, `help` as a word only where a
    ///   command would be, the topics, and a path that names no node.
    #[test]
    fn every_way_to_ask_for_help_reaches_the_node_s_card() {
        let route_of = |line: &str| {
            let o = parse_args(&split(line)).unwrap();
            route(&o.words, o.before_dashes)
        };
        let node = |id: &str| contract::command(id).unwrap();
        for (line, id) in [
            ("", "vtium-config"),
            ("help", "vtium-config"),
            ("--help", "vtium-config"),
            ("-h", "vtium-config"),
            ("--configdir /c help", "vtium-config"),
            ("library help", "library"),
            ("--help library", "library"),
            ("-h library", "library"),
            ("library list help", "library.list"),
            ("library take help", "library.take"),
            ("library take look help", "library.take.look"),
            ("help library take look", "library.take.look"),
            ("library take look --help", "library.take.look"),
            ("library take look -h", "library.take.look"),
            ("--help library take look", "library.take.look"),
            ("library --help take look", "library.take.look"),
            ("library take look big --help", "library.take.look"),
            ("--configdir /c library take look help", "library.take.look"),
            ("look add help", "look.add"),
            ("look add big --frit F -h", "look.add"),
            ("set help", "set"),
            ("apply help", "apply"),
        ] {
            assert_eq!(route_of(line), Route::Help(Ask::Card(node(id))), "{line}");
        }
        for (line, topic) in [
            ("help options", card::Topic::Options),
            ("--help options", card::Topic::Options),
            ("help exit-status", card::Topic::ExitStatus),
            ("help about", card::Topic::About),
            ("--help about", card::Topic::About),
        ] {
            assert_eq!(route_of(line), Route::Help(Ask::Topic(topic)), "{line}");
        }
        for (line, reached, word) in [
            ("help libary", "vtium-config", "libary"),
            ("--help libary", "vtium-config", "libary"),
            ("help library tkae look", "library", "tkae"),
        ] {
            assert_eq!(
                route_of(line),
                Route::Help(Ask::NoCommand {
                    reached: node(reached),
                    word: word.to_owned()
                }),
                "{line}"
            );
        }
        for (line, id, words) in [
            ("look add -- help", "look.add", &["add", "help"][..]),
            ("look add -- --help", "look.add", &["add", "--help"]),
            (
                "library take look big help",
                "library.take.look",
                &["take", "look", "big", "help"],
            ),
        ] {
            let Route::Run { node, words: w, .. } = route_of(line) else {
                panic!("{line} runs no command");
            };
            assert_eq!(node, id, "{line}");
            assert_eq!(w, words.to_vec(), "{line}");
        }
    }

    /// Standard error names the card the words reached in place of each
    /// command's line that says to try `--help`, whether that line comes
    /// in one write or in pieces, and passes every other byte on as it
    /// comes, so a question waiting for its answer shows at once.
    ///
    /// References:
    /// - ADR-1407 D2, "A usage error names the card".
    #[test]
    fn standard_error_names_the_card_and_holds_back_nothing_else() {
        let node = contract::command("library.take");
        let mut out = Vec::new();
        {
            let mut err = TryLine::new(&mut out, node);
            err.write_all(b"vtium-config: library takes look\n")
                .unwrap();
            err.write_all(b"Try vtium-config").unwrap();
            err.write_all(b" --help.\n").unwrap();
            err.write_all(crate::report::words::TRY_HELP.as_bytes())
                .unwrap();
            err.write_all(b"\nInstall anyway? [y/N] ").unwrap();
        }
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "vtium-config: library takes look\nTry vtium-config library take help.\n\
             Try vtium-config library take help.\nInstall anyway? [y/N] "
        );
        // a question passes on before its answer, with nothing held back,
        // and what follows it on the same line is no line to replace
        let mut out = Vec::new();
        let mut err = TryLine::new(&mut out, node);
        err.write_all(b"Install anyway? [y/N] ").unwrap();
        assert!(err.held.is_empty(), "{:?}", err.held);
        err.write_all(b"Try").unwrap();
        assert!(err.held.is_empty(), "{:?}", err.held);
    }

    /// The words that say to try `--help` are replaced only when they are
    /// a whole line: after a part of a line, such as a name and a colon or
    /// a question waiting for its answer, they pass on as they come.
    ///
    /// References:
    /// - ADR-1407 D2, "A usage error names the card".
    #[test]
    fn standard_error_replaces_only_a_whole_line() {
        let node = contract::command("library.take");
        let (head, tail) = words::TRY_HELP.split_at(3);
        for before in ["x: ", "Install anyway? [y/N] "] {
            let mut out = Vec::new();
            {
                let mut err = TryLine::new(&mut out, node);
                err.write_all(before.as_bytes()).unwrap();
                err.write_all(head.as_bytes()).unwrap();
                assert!(err.held.is_empty(), "{before:?}: {:?}", err.held);
                err.write_all(tail.as_bytes()).unwrap();
                err.write_all(b"\n").unwrap();
            }
            assert_eq!(
                String::from_utf8(out).unwrap(),
                format!("{before}{}\n", words::TRY_HELP),
            );
        }
    }

    /// A flush in the middle of the line that says to try `--help` keeps
    /// the part written so far until the line is whole, so the line still
    /// names the card; a part still held when the command ends is written
    /// as it is.
    ///
    /// References:
    /// - ADR-1407 D2, "A usage error names the card".
    #[test]
    fn standard_error_flushed_mid_line_still_names_the_card() {
        let node = contract::command("library.take");
        let (head, tail) = words::TRY_HELP.split_at(9);
        let mut out = Vec::new();
        {
            let mut err = TryLine::new(&mut out, node);
            err.write_all(head.as_bytes()).unwrap();
            err.flush().unwrap();
            err.write_all(tail.as_bytes()).unwrap();
            err.write_all(b"\n").unwrap();
            err.write_all(head.as_bytes()).unwrap();
            err.flush().unwrap();
        }
        assert_eq!(
            String::from_utf8(out).unwrap(),
            format!("{}\n{head}", card::try_line(node.unwrap())),
        );
    }

    /// Root runs `report` and its parts that only root reads, but never
    /// under a stand-in root, whose programs it would run.
    #[test]
    fn root_runs_report_but_refuses_a_stand_in_root() {
        let args = |w: &[&str]| w.iter().map(OsString::from).collect::<Vec<_>>();
        assert_eq!(root_refusal(0, &args(&["report", "--lines", "9"])), None);
        for refused in [
            &["--root", "/tmp/x", "report"][..],
            &["report", "--root=/tmp/x"],
        ] {
            let why = root_refusal(0, &args(refused)).unwrap();
            assert!(why.contains("--root"), "{refused:?}: {why}");
        }
        assert_eq!(
            root_refusal(1000, &args(&["--root", "/tmp/x", "report"])),
            None
        );
    }

    /// Root never plays a macro: `tui` with a macro to play opens the TUI
    /// as `tui` alone does, and the TUI runs as the user.
    #[test]
    fn root_plays_no_macro() {
        let args = |w: &[&str]| w.iter().map(OsString::from).collect::<Vec<_>>();
        for refused in [
            &["tui", "--macro", "m.vtmacro"][..],
            &["tui", "--macro", "-"],
            &["tui", "--macro", "m.vtmacro", "--live"],
        ] {
            let why =
                root_refusal(0, &args(refused)).unwrap_or_else(|| panic!("root takes {refused:?}"));
            assert_eq!(why, words::TUI_NOT_AS_ROOT, "{refused:?}");
        }
        assert_eq!(
            root_refusal(1000, &args(&["tui", "--macro", "m.vtmacro"])),
            None
        );
    }

    /// Root's report writes no file, wherever `--save` names: a rule that
    /// lets a user run the report as root would otherwise let that user
    /// create a file anywhere root can, such as /etc/ld.so.preload.
    #[test]
    fn root_saves_no_report() {
        let args = |w: &[&str]| w.iter().map(OsString::from).collect::<Vec<_>>();
        for refused in [
            &["report", "--save"][..],
            &["report", "--save=/etc/ld.so.preload"],
            &["report", "--lines", "5", "--save=x.txt"],
        ] {
            let why =
                root_refusal(0, &args(refused)).unwrap_or_else(|| panic!("root takes {refused:?}"));
            assert!(
                why.contains("sudo vtium-config report > vtium-report.txt"),
                "{refused:?}: {why}"
            );
        }
        assert_eq!(root_refusal(1000, &args(&["report", "--save=x.txt"])), None);
        assert_eq!(root_refusal(0, &args(&["report"])), None);
    }
}
