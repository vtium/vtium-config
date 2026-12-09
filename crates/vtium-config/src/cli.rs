//! The command line (ADR-1200 D4): non-interactive, one line a result,
//! and exit 0 on success, 1 on a failure and 2 on a usage error.

use std::ffi::OsString;
use std::io::{IsTerminal, Write};
use std::path::PathBuf;

use vtium_config_widgets::contract;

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
                for rest in it.by_ref() {
                    o.words.push(text(rest)?);
                }
            }
            // after the command, an option this table does not name is the
            // command's own, as `new-frit --name`
            a if a.starts_with('-')
                && a != "-"
                && o.words.is_empty()
                && !matches!(a, "--help" | "--version") =>
            {
                return Err(Usage(words::unknown_option(a)));
            }
            _ => o.words.push(arg),
        }
    }
    Ok(o)
}

/// Where a command line's words lead: what [`run`] does with them.
#[derive(Debug, PartialEq, Eq)]
enum Route {
    /// No command: the usage.
    Usage,
    /// `--help`, with the topic after it if one is named.
    Help(Option<String>),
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

/// Where `words`, the command line's words after its options, lead. The
/// command line walks the command tree word by word, as far as the words
/// name nodes. A leaf runs the function the tree binds it to. A node with
/// children that the words stop at runs its top command's function, which
/// says what it lacks, as a word of the command did before the tree.
///
/// References:
/// - ADR-1407 D1, "What the tree gives": dispatch walks the tree word by
///   word and runs the node it ends on.
fn route(words: &[String]) -> Route {
    let Some((first, rest)) = words.split_first() else {
        return Route::Usage;
    };
    match first.as_str() {
        "--help" => return Route::Help(rest.first().cloned()),
        "--version" => return Route::Version,
        "" => return Route::Usage,
        _ => {}
    }
    let walked = contract::walk(words).filter(|&(_, taken)| taken > 0);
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

/// Runs the command line `args` (the program's name left out), writing to
/// `out` and `err`; returns the exit status.
pub fn run(args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let o = match parse_args(args) {
        Ok(o) => o,
        Err(Usage(why)) => return usage_error(err, &why),
    };
    let mut cli = Cli { o: &o, out, err };
    match route(&o.words) {
        Route::Usage | Route::Help(None) => cli.say(crate::help::usage().trim_end()),
        Route::Help(Some(topic)) => match crate::help::topic(&topic, cli.out) {
            Ok(()) => 0,
            Err(why) => {
                let _ = writeln!(cli.err, "{}", words::says(&why));
                2
            }
        },
        Route::Version => cli.say(concat!("vtium-config ", env!("CARGO_PKG_VERSION"))),
        Route::Run { command, words, .. } => cli.command(command, &words),
        Route::Unknown(other) => cli.usage(&words::unknown_command(&other)),
    }
}

impl Cli<'_> {
    /// Runs `command` with its arguments `rest`.
    fn command(mut self, command: Command, rest: &[String]) -> u8 {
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
            Command::UseFrit => match o.paths().frits {
                Ok(frits) => crate::switch::command(rest, &frits, self.out, self.err),
                Err(why) => {
                    let _ = writeln!(self.err, "{}", words::says(&why));
                    1
                }
            },
            Command::Apply => {
                let paths = o.paths();
                crate::apply::command(rest, &paths.targets(), &paths.helper, self.out, self.err)
            }
            Command::ActivateShipped => {
                vtium_config_core::batch::shipped::command(rest, self.out, self.err)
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
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::*;
    use vtium_config_core::help::words as forms;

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
        (forms::FLOW_FORM, "flow --json", "flow"),
        (forms::FLOW_FORM, "flow", "flow"),
        (forms::DIFF_FORM, "diff", "diff"),
        (
            forms::INSTALL_FORM,
            "install --force --overwrite",
            "install",
        ),
        (forms::INSTALL_FORM, "install", "install"),
        (forms::UPDATE_FORM, "update --dry-run", "update"),
        (forms::GET_FORM, "get font-size", "get"),
        (forms::SET_FORM, "set font-size 12", "set"),
        (forms::SET_UNSET_FORM, "set --unset font-size", "set"),
        (forms::REVERT_FORM, "revert --dry-run", "revert"),
        (forms::NEW_FORM, "new --dry-run", "new"),
        (
            forms::RULE_ADD_FORM,
            "rule add --before 2 'display * -> main'",
            "rule.add",
        ),
        (
            forms::RULE_SET_FORM,
            "rule set 1 'display * -> main'",
            "rule.set",
        ),
        (
            forms::RULE_SET_PARTS_FORM,
            "rule set 1 --selector S --target T",
            "rule.set",
        ),
        (forms::RULE_MOVE_FORM, "rule move 2 --before 1", "rule.move"),
        (forms::RULE_MOVE_FORM, "rule move 2 --last", "rule.move"),
        (forms::RULE_RM_FORM, "rule rm 1", "rule.rm"),
        (forms::HEAD_ADD_FORM, "head add main --look big", "head.add"),
        (
            forms::HEAD_SET_FORM,
            "head set main --name m --look L --consoles 2 --login sh --when-display-lost V --isolated yes --switch-on-enter no",
            "head.set",
        ),
        (forms::HEAD_RM_FORM, "head rm main", "head.rm"),
        (forms::HEAD_ACTIVE_FORM, "head active main", "head.active"),
        (
            forms::LOOK_ADD_FORM,
            "look add big --frit F --size 12 --cell 8x16",
            "look.add",
        ),
        (
            forms::LOOK_SET_FORM,
            "look set big --name b --size 14 --palette P --vtlook V",
            "look.set",
        ),
        (forms::LOOK_RM_FORM, "look rm big --force", "look.rm"),
        (forms::DRAFT_LIST_FORM, forms::DRAFT_LIST_FORM, "draft.list"),
        (
            forms::DRAFT_NEW_FORM,
            "draft new work --from empty",
            "draft.new",
        ),
        (forms::DRAFT_NEW_FORM, "draft new", "draft.new"),
        (
            forms::DRAFT_SWITCH_FORM,
            "draft switch work",
            "draft.switch",
        ),
        (
            forms::DRAFT_RENAME_FORM,
            "draft rename work home",
            "draft.rename",
        ),
        (forms::DRAFT_RM_FORM, "draft rm work", "draft.rm"),
        (forms::DRAFT_RM_FORM, "draft rm", "draft.rm"),
        (forms::HISTORY_FORM, "history", "history"),
        (
            forms::RESTORE_FORM,
            "restore 2 --apply --dry-run",
            "restore",
        ),
        (
            forms::RESTORE_DEFAULT_FORM,
            "restore --default --yes --dry-run",
            "restore",
        ),
        (
            forms::LIBRARY_LIST_FORM,
            forms::LIBRARY_LIST_FORM,
            "library.list",
        ),
        (
            forms::LIBRARY_ADD_FORM,
            "library add look big",
            "library.add.look",
        ),
        (
            forms::LIBRARY_ADD_FORM,
            "library add head main",
            "library.add.head",
        ),
        (
            forms::LIBRARY_TAKE_FORM,
            "library take look big",
            "library.take.look",
        ),
        (
            forms::LIBRARY_TAKE_FORM,
            "library take head main",
            "library.take.head",
        ),
        (
            forms::LIBRARY_RM_FORM,
            "library rm look big",
            "library.rm.look",
        ),
        (
            forms::LIBRARY_RM_FORM,
            "library rm head main",
            "library.rm.head",
        ),
        (
            forms::LIBRARY_RM_FORM,
            "library rm rule 1",
            "library.rm.rule",
        ),
        (forms::EDIT_FORM, "edit --install", "edit"),
        (forms::FONTS_FORM, "fonts", "fonts"),
        (forms::FONTS_FILES_FORM, "fonts --files", "fonts"),
        (
            forms::FONTS_INSTALL_SYSTEM_FORM,
            "fonts --install-system a.ttf --replace",
            "fonts",
        ),
        (forms::CHECK_FORM, "check x.vtfrit", "check"),
        (
            forms::NEW_FRIT_FORM,
            "new-frit a.ttf b.ttf --name N --cell 8x16 --size 12 --layer L",
            "new-frit",
        ),
        (
            forms::NEW_FRIT_FROM_FORM,
            "new-frit --from f.vtfrit --name N",
            "new-frit",
        ),
        (
            forms::NEW_FRIT_TEMPLATE_FORM,
            "new-frit --template",
            "new-frit",
        ),
        (forms::NEW_FRIT_ASK_FORM, "new-frit", "new-frit"),
        (forms::TUI_FORM, "tui", "tui"),
        (
            forms::TUI_MACRO_FORM,
            "tui --macro m.vtmacro --macro-debug d",
            "tui",
        ),
        (forms::TUI_MACRO_INPUT_FORM, "tui --macro -", "tui"),
        (
            forms::TUI_MACRO_LIVE_FORM,
            "tui --macro m.vtmacro --live",
            "tui",
        ),
        (forms::REMOVE_FRIT_FORM, "remove-frit F", "remove-frit"),
        (
            forms::ACTIVATE_FORM,
            "activate a.ttf b.ttf --dry-run --install",
            "activate",
        ),
        (
            forms::ACTIVATE_NEEDED_FORM,
            "activate --needed --dry-run --install",
            "activate",
        ),
        (
            forms::DEACTIVATE_FORM,
            "deactivate a.ttf --dry-run --install",
            "deactivate",
        ),
        (forms::ACTIVE_FORM, "active", "active"),
        (forms::PREVIEW_FORM, "preview a.ttf --size 12", "preview"),
        (forms::USE_FRIT_FORM, "use-frit F", "use-frit"),
        (forms::APPLY_FORM, "apply /tmp/d", "apply"),
        (
            forms::ACTIVATE_SHIPPED_FORM,
            "activate-shipped",
            "activate-shipped",
        ),
        (
            forms::REPORT_FORM,
            "report --save=x.txt --lines 5 --previous-boot",
            "report",
        ),
        (forms::REPORT_FORM, "report --save", "report"),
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
    ];

    /// Where today's parser sent a command line: the command its first
    /// word names, with every word after it, which the command's own
    /// function read.
    fn today(args: &[OsString]) -> (Command, Vec<String>) {
        let o = parse_args(args).unwrap();
        let (first, rest) = o.words.split_first().unwrap();
        (Command::from_name(first).unwrap(), rest.to_vec())
    }

    /// Every form today's help lists parses to the command it ran before,
    /// which gets the same words, the global options before it included.
    ///
    /// References:
    /// - ADR-1407 D1, "The checks", and D10: no command line changes
    ///   meaning.
    #[test]
    fn every_form_today_s_help_lists_parses_as_it_did() {
        for topic in crate::help::topics() {
            for f in topic.forms {
                assert!(
                    FORMS.iter().any(|(form, ..)| *form == f.synopsis),
                    "no command line for the form {}",
                    f.synopsis
                );
            }
        }
        for (form, line, want) in FORMS {
            for options in ["", "--configdir /c --sudo doas "] {
                let args = split(&format!("{options}{line}"));
                let o = parse_args(&args).unwrap_or_else(|Usage(why)| panic!("{line}: {why}"));
                let Route::Run {
                    node,
                    command,
                    words,
                } = route(&o.words)
                else {
                    panic!("{form}: {line} runs no command");
                };
                assert_eq!((command, words), today(&args), "{form}: {line}");
                assert_eq!(node, *want, "{form}: {line}");
            }
        }
        let route_of = |line: &str| route(&parse_args(&split(line)).unwrap().words);
        assert_eq!(route_of(""), Route::Usage);
        // an empty first word, as a script's empty "$CMD" gives, says the
        // usage, as it did
        assert_eq!(route_of("''"), Route::Usage);
        assert_eq!(route_of("'' flow"), Route::Usage);
        assert_eq!(route_of("--help"), Route::Help(None));
        assert_eq!(
            route_of("--help library"),
            Route::Help(Some("library".to_owned()))
        );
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
