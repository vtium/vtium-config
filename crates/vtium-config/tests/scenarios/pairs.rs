//! Each key of the TUI that names a command of the command line does what
//! that command does. ADR-1403's key table names, in its `command` column,
//! the commands each row does the same as, such as `install` for
//! [Ctrl+S] Save. For each such link, this test starts two copies of one
//! machine with the same draft: it plays the key on one copy, through the
//! TUI with the stand-ins of `sim.rs` as the macros play, and runs the
//! command on the other, through vtium-config's binary. Then it compares
//! what each copy's store holds: every draft's vtium.conf, font set
//! changes, color scheme changes and changes to the active resources,
//! which draft is current, and the installed vtium.conf, which a save
//! changes.
//!
//! A key that asks first is answered yes, and a form is played with what
//! it proposes, such as the name of a new configuration; the command is
//! given the same values. Every link of the key table has its pair here,
//! or is listed in [`APART`] with the reason it has nothing to compare,
//! and the test fails on a link that is neither. A pair whose key changes
//! nothing fails too, since it would prove nothing. A link may have a
//! second pair on a machine of its own, as Save has for a vtium.conf that
//! changed on disk after the draft was made.
//!
//! Beside a link's pair, [`REFUSED`] may list a change that the key and
//! the command both refuse, such as the removal of a font set of vtium's
//! catalog. There each copy's store stays as it was, and the text that F1
//! opens behind the message line says why in the words the command writes
//! to its standard error.
//!
//! References:
//! - ADR-1407 D1, "The same operation reads the same in both": a command
//!   and a row that pair up change a draft the same way.
//! - ADR-1407 D11, C4: the test that applies each pair to one draft.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use vtium_config_core::batch::View;
use vtium_config_core::discover::{Described, Place};
use vtium_config_core::document::{Documents, OnDisk};
use vtium_config_core::drafts::Session;
use vtium_config_core::fixture;
use vtium_config_core::found::fonts::FontFile;
use vtium_config_core::found::{Fonts, Kind, Origin, Resource};
use vtium_config_core::places::Paths;
use vtium_config_core::store::Store;
use vtium_config_core::ui::Shared;
use vtium_config_tui::player::{Options, Outcome, Pace, Player};
use vtium_config_tui::port::{Next, Source};
use vtium_config_widgets::contract;
use vtium_font_helper::describe::{Description, Face, Format};

use crate::sim::{Machine, Sim, Term};
use crate::use_cases::checker;

const BIN: &str = env!("CARGO_BIN_EXE_vtium-config");

/// The installed vtium.conf both copies start from: one look that the
/// console uses, as the how-to guide's own configuration has it.
const INSTALLED: &str = include_str!("../../../../docs/scenarios/my-look.conf");

/// The draft both copies start with, made current.
const DRAFT: &str = "desk";

/// The installed vtium.conf after a hand edit made while the draft was
/// open: a setting added above `version = 1`, on lines the draft's own
/// change does not touch.
const HAND_EDITED: &str = include_str!("pairs/hand-edited.conf");

/// The font file the pairs that activate a font act on. It lies in a
/// folder the two copies of a pair share, so it has one path in both, and
/// it belongs to the person, whom the trust rule trusts for a
/// configuration folder of their own.
const FONT: &str = "PairMono-Regular.ttf";

/// The family the TUI lists [`FONT`] under, as the font helper would
/// describe it.
const FAMILY: &str = "Pair Mono";

/// The color map the pairs that activate a resource act on, beside
/// [`FONT`].
const MAP: &str = "pair.cube";

/// The font set `a-pair`, whose one source is [`FONT`]. It lies in the
/// font sets' folder itself, outside the catalog's category folders, so
/// `remove-frit` and [r] can remove it, where both refuse to remove a set
/// of the catalog, and its name sorts before the catalog's, so it is the
/// first font set the Looks tab lists.
fn a_pair(font: &Path) -> String {
    format!("name=a-pair\nsource=outline:{}\n", font.display())
}

/// The stand-in editor for `edit`: it adds the line that the stand-in
/// editor of `sim.rs` adds for Edit as text, and the check passes.
const EDITOR: &str = "#!/bin/sh\nprintf '# edited as text\\n' >> \"$1\"\n";

/// The size the TUI plays at.
const SIZE: (u16, u16) = (100, 30);

/// One step that makes the machine a pair starts from, done the same way
/// on both copies before the pair's key and command.
#[derive(Clone, Copy, Debug)]
enum Seed {
    /// Runs vtium-config's binary with these words.
    Run(&'static [&'static str]),
    /// Writes this text as the installed vtium.conf, as a hand edit does.
    Installed(&'static str),
}

/// One line of a pair's tape: a line of the macro that does the row's key,
/// or a check of the TUI where the macro's lines before it have brought
/// it to rest. The macro itself only acts, and the test checks the screen
/// between its lines.
#[derive(Clone, Copy, Debug)]
enum Tape {
    /// A line of the macro.
    Act(&'static str),
    /// The screen shows this text, read with one space between each word.
    Shows(&'static str),
    /// The screen shows the text that a words item gives, called with the
    /// TUI's state where the text counts something of it.
    ShowsWords(fn(&Shared) -> String),
    /// No change waits to be saved.
    Saved,
}

use Tape::{Act, Saved, Shows, ShowsWords};

/// One link of the key table: its row, the command it names, the machine
/// it starts from, the macro that does the row's key in the TUI with the
/// checks between its lines, and the words that run the command.
struct Pair {
    row: &'static str,
    command: &'static str,
    seed: &'static [Seed],
    tape: &'static [Tape],
    words: &'static [&'static str],
}

/// The links that this test checks, each with its macro and its command.
const PAIRS: &[Pair] = &[
    Pair {
        row: "enter.layer.settings-section",
        command: "set",
        seed: &[],
        tape: &[
            Act("Alt+S"),
            Act("Expect At settings"),
            Act("Enter"),
            Act("Expect At settings.section"),
            Act("Enter"),
            Act("Expect At settings.section.typing"),
            Act("Type \"cullet-mono\""),
            Act("Enter"),
        ],
        words: &["set", "font-name", "cullet-mono"],
    },
    Pair {
        row: "n.view.looks",
        command: "look.add",
        seed: &[],
        tape: &[
            Act("Alt+L"),
            Act("Expect At looks"),
            Act("n"),
            Act("Expect At looks.look.typing"),
            Act("Enter"),
            Act("Expect At looks.look"),
            Act("Escape"),
        ],
        words: &["look", "add", "new-look"],
    },
    Pair {
        row: "n.view.looks",
        command: "new-frit",
        seed: &[],
        tape: &[
            Act("Alt+L"),
            Act("Expect At looks"),
            Shows("my-look"),
            Act("Click \"a-pair\""),
            Shows("Font set a-pair"),
            Act("n"),
            Shows(vtium_config_tab_fonts::words::NEW_FONT_SET),
            Act("Enter"),
            Shows("○ Other…"),
            Act("Enter"),
            Act("Type \"outline:{font}\""),
            Act("Enter"),
            // the set has its default name from the moment the form opens
            Shows("Name new-font-set"),
            Act("Click \"Add this font set\""),
            Act("Enter"),
            // the list marks the new set in a column of its own, on the
            // set's own line, and the card beside it names the set
            Shows("Font set new-font-set"),
            Shows("new-font-set new, not saved"),
        ],
        words: &["new-frit", "outline:{font}", "--name", "new-font-set"],
    },
    Pair {
        row: "r.view.looks",
        command: "look.rm",
        seed: &[],
        tape: &[
            Act("Alt+L"),
            Act("Expect At looks"),
            Shows("my-look"),
            Act("r"),
            Shows("Delete the look my-look?"),
            Act("y"),
        ],
        words: &["look", "rm", "my-look", "--force"],
    },
    Pair {
        row: "r.view.looks",
        command: "remove-frit",
        seed: &[],
        tape: &[
            Act("Alt+L"),
            Act("Expect At looks"),
            Shows("my-look"),
            Act("Click \"a-pair\""),
            Shows("Font set a-pair"),
            Act("r"),
            ShowsWords(|_| vtium_config_tab_looks::forms::words::removal_marked("a-pair")),
        ],
        words: &["remove-frit", "a-pair"],
    },
    // Delete on the Flow tab removes the console's route, its display
    // group and its rules, as route rm does
    Pair {
        row: "delete.view.flow",
        command: "route.rm",
        seed: &[],
        tape: &[
            Act("Alt+O"),
            Act("Expect At flow"),
            Act("Click \"console\""),
            Act("Delete"),
            Shows("Remove console?"),
            Act("y"),
        ],
        words: &["route", "rm", "console"],
    },
    // c on the Flow tab sets the policy to closed, as set policy closed
    // does
    Pair {
        row: "c.view.flow",
        command: "set",
        seed: &[],
        tape: &[
            Act("Alt+O"),
            Act("Expect At flow"),
            Act("c"),
            Act("Expect At flow.policy"),
            Act("Down"),
            Act("Enter"),
            Shows("policy closed"),
        ],
        words: &["set", "policy", "closed"],
    },
    Pair {
        row: "ctrl-s.view",
        command: "install",
        seed: &[Seed::Run(&["set", "font-size", "14"])],
        tape: &[
            Act("Ctrl+S"),
            Act("Expect At any.save"),
            Act("Ctrl+S"),
            Saved,
        ],
        words: &["install"],
    },
    // Ctrl+Z takes back the step a command made, as undo does: the steps
    // are kept beside the draft, so the TUI and the command read the same
    Pair {
        row: "ctrl-z.view",
        command: "undo",
        seed: &[Seed::Run(&["set", "font-size", "14"])],
        tape: &[Act("Ctrl+Z"), Shows("Undone: The setting font-size is 14.")],
        words: &["undo"],
    },
    Pair {
        row: "ctrl-y.view",
        command: "redo",
        seed: &[Seed::Run(&["set", "font-size", "14"]), Seed::Run(&["undo"])],
        tape: &[Act("Ctrl+Y"), Shows("Redone: The setting font-size is 14.")],
        words: &["redo"],
    },
    // Save over a file changed on disk installs what vtium-config shows,
    // as install --overwrite does: a second pair of the same link, on a
    // machine whose vtium.conf changed after the draft was made
    Pair {
        row: "ctrl-s.view",
        command: "install",
        seed: &[
            Seed::Run(&["set", "font-size", "14"]),
            Seed::Installed(HAND_EDITED),
        ],
        tape: &[
            Act("Ctrl+S"),
            Act("Expect At any.save"),
            Act("Ctrl+S"),
            Saved,
        ],
        words: &["install", "--overwrite"],
    },
    Pair {
        row: "e.layer.changes",
        command: "edit",
        seed: &[Seed::Run(&["set", "font-size", "14"])],
        tape: &[
            Act("Alt+F"),
            Act("Expect At any.menu.file"),
            Act("Click \"Show changes\""),
            Act("Expect At any.changes"),
            Act("e"),
            Shows("Edit as text: 1 line added"),
        ],
        words: &["edit"],
    },
    Pair {
        row: "enter.layer.menu.open",
        command: "draft.switch",
        seed: &[
            Seed::Run(&["draft", "new", "spare"]),
            Seed::Run(&["draft", "switch", "desk"]),
        ],
        tape: &[
            Act("Alt+F"),
            Act("Expect At any.menu.file"),
            Act("Click \"Open\""),
            Shows("spare"),
            Act("Down"),
            Act("Enter"),
            Shows("Opened spare."),
        ],
        words: &["draft", "switch", "spare"],
    },
    Pair {
        row: "enter.layer.manage",
        command: "draft.switch",
        seed: &[
            Seed::Run(&["draft", "new", "spare"]),
            Seed::Run(&["draft", "switch", "desk"]),
        ],
        tape: &[
            Act("Alt+F"),
            Act("Expect At any.menu.file"),
            Act("Click \"Open\""),
            Act("Up"),
            Act("Enter"),
            Act("Expect At any.menu.file.manage"),
            Act("Down"),
            Act("Enter"),
            Shows("Opened spare."),
        ],
        words: &["draft", "switch", "spare"],
    },
    Pair {
        row: "f2.layer.manage",
        command: "draft.rename",
        seed: &[
            Seed::Run(&["draft", "new", "spare"]),
            Seed::Run(&["draft", "switch", "desk"]),
        ],
        tape: &[
            Act("Alt+F"),
            Act("Expect At any.menu.file"),
            Act("Click \"Open\""),
            Act("Up"),
            Act("Enter"),
            Act("Expect At any.menu.file.manage"),
            Act("Down"),
            Act("F2"),
            Shows("spare_"),
            Act("Backspace 5"),
            Act("Type \"other\""),
            Act("Enter"),
            Shows("other"),
        ],
        words: &["draft", "rename", "spare", "other"],
    },
    Pair {
        row: "delete.layer.manage",
        command: "draft.rm",
        seed: &[
            Seed::Run(&["draft", "new", "spare"]),
            Seed::Run(&["draft", "switch", "desk"]),
        ],
        tape: &[
            Act("Alt+F"),
            Act("Expect At any.menu.file"),
            Act("Click \"Open\""),
            Act("Up"),
            Act("Enter"),
            Act("Expect At any.menu.file.manage"),
            Act("Down"),
            Act("Delete"),
            ShowsWords(|_| vtium_config_tui::sheets::words::delete("spare", 0)),
            Act("y"),
        ],
        words: &["draft", "rm", "spare"],
    },
    Pair {
        row: "a.layer.history-version",
        command: "restore",
        seed: &[
            Seed::Run(&["set", "font-size", "14"]),
            Seed::Run(&["install"]),
        ],
        tape: &[
            Act("Alt+F"),
            Act("Expect At any.menu.file"),
            Act("h"),
            Act("Expect At any.menu.file.history"),
            Act("Enter"),
            Act("Expect At any.history.version"),
            Act("a"),
        ],
        words: &["restore"],
    },
    Pair {
        row: "enter.layer.new",
        command: "draft.new",
        seed: &[],
        tape: &[
            Act("Alt+F"),
            Act("Expect At any.menu.file"),
            Act("Enter"),
            Act("Expect At any.new"),
            Shows("Name north"),
            Shows("● from the installed configuration"),
            Act("Enter"),
        ],
        words: &["draft", "new", "north"],
    },
    Pair {
        row: "space.view.fonts",
        command: "activate",
        seed: &[],
        tape: &[
            Act("Alt+N"),
            Act("Expect At fonts"),
            Act("Type \"?\""),
            Act("Type \"Pair Mono\""),
            Act("Enter"),
            Act("Click \"Pair Mono\""),
            ShowsWords(|_| vtium_config_tab_fonts::words::family_hint(false).to_owned()),
            Act("Space"),
            ShowsWords(|_| vtium_config_tab_fonts::words::family_hint(true).to_owned()),
        ],
        words: &["activate", "{font}"],
    },
    Pair {
        row: "space.view.fonts",
        command: "deactivate",
        seed: &[Seed::Run(&["activate", "{font}"]), Seed::Run(&["install"])],
        tape: &[
            Act("Alt+N"),
            Act("Expect At fonts"),
            Act("Type \"?\""),
            Act("Type \"Pair Mono\""),
            Act("Enter"),
            Act("Click \"Pair Mono\""),
            ShowsWords(|_| vtium_config_tab_fonts::words::family_hint(true).to_owned()),
            Act("Space"),
            ShowsWords(|_| vtium_config_tab_fonts::words::family_hint(false).to_owned()),
        ],
        words: &["deactivate", "{font}"],
    },
    Pair {
        row: "shift-a.view.fonts",
        command: "activate",
        seed: &[Seed::Run(&["look", "set", "my-look", "--frit", "a-pair"])],
        tape: &[
            Act("Alt+N"),
            Act("Expect At fonts"),
            Act("A"),
            ShowsWords(|_| vtium_config_core::fontuse::activate::words::activated(1)),
        ],
        words: &["activate", "--needed"],
    },
    Pair {
        row: "shift-a.layer.look",
        command: "activate",
        seed: &[Seed::Run(&["look", "set", "my-look", "--frit", "a-pair"])],
        tape: &[
            Act("Alt+L"),
            Act("Expect At looks"),
            Act("Enter"),
            Act("Expect At looks.look"),
            Act("Click \"More details\""),
            Act("Enter"),
            Shows("1 font not active"),
            Act("A"),
            Shows(vtium_config_tab_looks::words::ALL_ACTIVE),
        ],
        words: &["activate", "--needed"],
    },
    Pair {
        row: "space.view.resources",
        command: "activate",
        seed: &[],
        tape: &[
            Act("Alt+E"),
            Act("Expect At effects"),
            Act("Click \"pair.cube\""),
            Shows("pair.cube ○ not active"),
            Act("Space"),
            Shows("pair.cube ● active"),
        ],
        words: &["activate", "{map}"],
    },
    Pair {
        row: "space.view.resources",
        command: "deactivate",
        seed: &[Seed::Run(&["activate", "{map}"]), Seed::Run(&["install"])],
        tape: &[
            Act("Alt+E"),
            Act("Expect At effects"),
            Act("Click \"pair.cube\""),
            Shows("pair.cube ● active"),
            Act("Space"),
            Shows("pair.cube ○ not active"),
        ],
        words: &["deactivate", "{map}"],
    },
    Pair {
        row: "file.revert",
        command: "revert",
        seed: &[Seed::Run(&["set", "font-size", "14"])],
        tape: &[
            Act("Alt+F"),
            Act("Expect At any.menu.file"),
            Act("Click \"Revert to saved\""),
            Shows(vtium_config_core::versions::words::REVERT_QUESTION),
            Act("y"),
        ],
        words: &["revert"],
    },
];

/// The changes whose key and command both refuse them, each beside the
/// pair in [`PAIRS`] of its link. A refusal's tape ends with the row's
/// key, which the test presses itself once the macro before it has played,
/// since the player's report of the macro takes the message line where
/// the key says why. `cullet-mono` is a set of vtium's
/// catalog, which a category folder of the font sets' folder holds, and an
/// install removes a set only from the font sets' folder itself, so its
/// removal would remove nothing.
///
/// References:
/// - ADR-1403 D8, "Every font set change is kept at once": the changes vtium-config refuses.
const REFUSED: &[Pair] = &[Pair {
    row: "r.view.looks",
    command: "remove-frit",
    seed: &[],
    tape: &[
        Act("Alt+L"),
        Act("Expect At looks"),
        Shows("my-look"),
        Act("Click \"cullet-mono\""),
        Shows("Font set cullet-mono"),
        Act("r"),
    ],
    words: &["remove-frit", "cullet-mono"],
}];

/// The links whose key and command change nothing, each with the reason,
/// so the store holds nothing to compare, and the links that this test
/// cannot play, each with the reason and where they are checked instead.
const APART: &[(&str, &str, &str)] = &[
    (
        "a.view.flow",
        "route.add",
        "the pairs' machine has no display or input device for PARTS to offer; route add's test in tests/flow.rs checks the command's change and words",
    ),
    (
        "e.view.flow",
        "route.set",
        "the pairs' machine has no display or input device for PARTS to offer; heads-and-rules/change-the-parts-of-a-route runs the key and the command on one machine",
    ),
    (
        "enter.layer.flow-detail",
        "label",
        "the pairs' machine has no display or input device to label; heads-and-rules/label-a-keyboard runs the key and the command on one machine",
    ),
    (
        "p.view.flow",
        "route.use",
        "the live trial of a route runs on a console through sudo, which the pairs' machine lacks; heads-and-rules/try-a-route-before-adding-it runs the key and the command on the stand-in console",
    ),
    (
        "file.changes",
        "diff",
        "Show changes and diff each show how the draft differs from the installed vtium.conf, and change nothing",
    ),
    (
        "file.history",
        "history",
        "History's submenu and history each list the vtium.conf files that installs replaced, and change nothing",
    ),
];

/// One copy of the machine: the configuration folder, the person's home
/// and the stand-in console, under a folder of its own.
struct Home {
    dir: PathBuf,
}

impl Home {
    /// A fresh copy for the pair `name`, its side `side`, with
    /// [`INSTALLED`] installed, the catalog's font sets in its font sets'
    /// folder, and the draft [`DRAFT`] made from it and current.
    fn new(name: &str, side: &str) -> Home {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("pairs")
            .join(name)
            .join(side);
        let _ = std::fs::remove_dir_all(&dir);
        for d in ["etc/fonts", "home", "sys", "udev/data", "machine", "bin"] {
            std::fs::create_dir_all(dir.join(d)).expect("the copy's folders");
        }
        std::fs::write(dir.join("etc/vtium.conf"), INSTALLED).expect("vtium.conf");
        let catalog = fixture::fresh::layers();
        copy(
            catalog.parent().expect("the catalog"),
            &dir.join("etc/fonts"),
        );
        vtium_testscript::executable(&dir.join("bin/vtium"), checker::CHECKER);
        vtium_testscript::executable(&dir.join("bin/editor"), EDITOR);
        let home = Home { dir };
        let shared = home.shared();
        std::fs::create_dir_all(&shared).expect("the shared folder");
        std::fs::write(home.font(), "a font\n").expect("the font");
        std::fs::write(home.map(), "a color map\n").expect("the color map");
        std::fs::write(home.path("etc/fonts/a-pair.vtfrit"), a_pair(&home.font()))
            .expect("a font set");
        home.must(&["draft", "new", DRAFT]);
        home
    }

    fn path(&self, p: &str) -> PathBuf {
        self.dir.join(p)
    }

    /// `text` with this copy's folder written `{copy}`, so the words that
    /// name a file of one copy read as those that name it on the other.
    fn unrooted(&self, text: &str) -> String {
        text.replace(&self.dir.display().to_string(), "{copy}")
    }

    /// The folder beside the pair's two copies that both name by one path.
    fn shared(&self) -> PathBuf {
        self.dir.parent().expect("the pair's folder").join("shared")
    }

    fn font(&self) -> PathBuf {
        self.shared().join(FONT)
    }

    fn map(&self) -> PathBuf {
        self.shared().join(MAP)
    }

    /// `words` with `{font}` and `{map}` in place of [`FONT`]'s and
    /// [`MAP`]'s paths.
    fn words(&self, words: &[&str]) -> Vec<String> {
        let font = self.font().display().to_string();
        let map = self.map().display().to_string();
        words
            .iter()
            .map(|w| w.replace("{font}", &font).replace("{map}", &map))
            .collect()
    }

    /// The variables the binary runs with, and the store is found from.
    fn vars(&self) -> Vec<(&'static str, OsString)> {
        vec![
            ("HOME", self.path("home").into()),
            ("XDG_CONFIG_HOME", self.path("home/config").into()),
            ("XDG_STATE_HOME", self.path("home/state").into()),
            ("XDG_CACHE_HOME", self.path("home/cache").into()),
            ("XDG_DATA_HOME", self.path("home/share").into()),
            (
                vtium_config_core::places::SYSTEM_ROOT,
                self.path("machine").into(),
            ),
        ]
    }

    /// Runs the binary with `words` after the options that name this
    /// copy's folders; its exit status, standard output and standard error.
    fn run(&self, words: &[&str]) -> (i32, String, String) {
        let words = self.words(words);
        let mut c = Command::new(BIN);
        c.env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .envs(self.vars())
            .env("VISUAL", self.path("bin/editor"))
            .arg("--configdir")
            .arg(self.path("etc"))
            .arg("--frits")
            .arg(self.path("etc/fonts"))
            .arg("--vtium")
            .arg(self.path("bin/vtium"))
            .arg("--sys")
            .arg(self.path("sys"))
            .arg("--udev-data")
            .arg(self.path("udev/data"))
            .args(&words)
            .stdin(std::process::Stdio::null());
        let o = c.output().expect("the binary runs");
        (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        )
    }

    /// Runs the binary with `words` and fails unless it exits 0.
    fn must(&self, words: &[&str]) {
        let (status, out, err) = self.run(words);
        assert_eq!(status, 0, "vtium-config {}: {out}{err}", words.join(" "));
    }

    fn seed(&self, seed: &[Seed]) {
        for s in seed {
            match s {
                Seed::Run(words) => self.must(words),
                Seed::Installed(text) => {
                    std::fs::write(self.path("etc/vtium.conf"), text).expect("vtium.conf");
                }
            }
        }
    }

    /// This copy's store of drafts.
    fn store(&self) -> Store {
        let vars = self.vars();
        Store::locate(
            rustix::process::geteuid().as_raw(),
            |name| {
                vars.iter()
                    .find(|(n, _)| *n == name)
                    .map(|(_, v)| v.clone())
            },
            |_| None,
        )
        .expect("the copy's store")
    }

    /// Where the TUI reads and saves on this copy, as the binary's
    /// options name them.
    fn paths(&self) -> Paths {
        Paths {
            configdir: self.path("etc"),
            frits: Ok(self.path("etc/fonts")),
            drafts: self.path("home/state/vtium/drafts"),
            sudo: "false".into(),
            vtium: self.path("bin/vtium").into(),
            helper: vtium_config_core::specimen::Helper {
                program: PathBuf::from("false"),
                options: Vec::new(),
            },
            sys: self.path("sys"),
        }
    }

    /// What this copy's store holds, with the installed vtium.conf.
    fn held(&self) -> Held {
        let store = self.store();
        let installed = std::fs::read_to_string(self.path("etc/vtium.conf")).ok();
        held(&store, installed)
    }
}

/// What a copy's store holds once a pair has run: each draft's files, by
/// name, which draft is current, and the installed vtium.conf.
#[derive(Debug, PartialEq, Eq)]
struct Held {
    drafts: BTreeMap<String, Draft>,
    current: Option<String>,
    installed: Option<String>,
}

/// A draft's files, as the store keeps them beside its vtium.conf.
#[derive(Debug, PartialEq, Eq)]
struct Draft {
    text: String,
    font_sets: BTreeMap<String, String>,
    removed_sets: BTreeSet<String>,
    schemes: BTreeMap<String, String>,
    removed_schemes: BTreeSet<String>,
    active: String,
}

fn held(store: &Store, installed: Option<String>) -> Held {
    let mut drafts = BTreeMap::new();
    for name in store.drafts().expect("the drafts") {
        let text = store
            .read_draft(&name)
            .expect("the draft")
            .unwrap_or_default();
        let sets = store.frit_changes(&name).expect("its font sets");
        let schemes = store.scheme_changes(&name).expect("its schemes");
        let active = store
            .batch_path(&name)
            .ok()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .unwrap_or_default();
        drafts.insert(
            name,
            Draft {
                text,
                font_sets: sets
                    .kept
                    .into_iter()
                    .map(|(name, text)| (name, uncommented(&text)))
                    .collect(),
                removed_sets: sets.removed,
                schemes: schemes.kept,
                removed_schemes: schemes.removed,
                active,
            },
        );
    }
    Held {
        drafts,
        current: store.settings().expect("the settings").draft,
        installed,
    }
}

/// A font set file's text without its comment lines. The first line of a
/// font set that vtium-config makes names what made it, the new font set
/// form or `new-frit`, so the two differ there by design.
fn uncommented(text: &str) -> String {
    text.lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .map(|l| format!("{l}\n"))
        .collect()
}

/// Copies the folder `from` into `to`, with its folders.
fn copy(from: &Path, to: &Path) {
    for entry in std::fs::read_dir(from).expect("the catalog") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("its type").is_dir() {
            std::fs::create_dir_all(&target).expect("a folder");
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("a file");
        }
    }
}

/// The TUI over `home`'s current draft, as the binary starts it there,
/// with the fresh machine's fonts and devices.
fn tui(home: &Home) -> Sim {
    let paths = home.paths();
    let session = Session {
        store: home.store(),
        paths: &paths,
    };
    let document = OnDisk::open(&session).expect("the draft opens");
    let desk = OnDisk::new(home.store(), session.installed_path());
    let mut shared = fixture::fresh::shared();
    shared.documents = Documents::new(document, Box::new(desk));
    let batch = std::fs::read(home.path("etc/batch.conf")).ok();
    let origin = |path: &Path| {
        let listed = batch.as_deref().is_some_and(|b| {
            String::from_utf8_lossy(b)
                .lines()
                .any(|l| Path::new(l.trim()) == path)
        });
        if listed {
            Origin::BatchFile
        } else {
            Origin::Nothing
        }
    };
    let mut files = shared.found.fonts.files().to_vec();
    files.push(font_file(&home.font(), origin(&home.font())));
    shared.found.fonts = Fonts::new(files);
    shared.found.effects.maps.push(Resource {
        path: home.map(),
        kind: Kind::ColorMap,
        trust: Ok(()),
        own: false,
        hidden: false,
        origin: origin(&home.map()),
    });
    let mut reads = fixture::fresh::reads();
    if let Some(batch) = &batch {
        reads.view = View::new(Some(batch), &fixture::fresh::start());
    }
    let frits = home.path("etc/fonts");
    reads.layers = fixture::fresh::layers()
        .file_name()
        .map(|layers| frits.join(layers));
    reads.frits = Some(frits);
    shared.read_fonts(reads);
    fixture::fresh::checked(&mut shared);
    Sim::start_on(Term::Vtium, Machine::Map, shared, SIZE.0, SIZE.1, true)
}

/// [`FONT`] at `path`, found in the system's fonts folder, trusted, and
/// described as the font helper would: one regular face of [`FAMILY`].
fn font_file(path: &Path, origin: Origin) -> FontFile {
    let face = Face {
        family: FAMILY.to_owned(),
        style: "Regular".to_owned(),
        version: None,
        outline: true,
        monospaced: true,
        scripts: vec!["Latin"],
        groups: Vec::new(),
        strikes: Vec::new(),
        codepoints: 95,
        coverage: vec![(0x20, 0x7e)],
        coverage_cut: false,
    };
    FontFile {
        resource: Resource {
            path: path.to_path_buf(),
            kind: Kind::Font,
            trust: Ok(()),
            own: false,
            hidden: false,
            origin,
        },
        place: Place::System,
        duplicate: None,
        described: Some(Described::Font(Description {
            format: Format::OpenType,
            faces: vec![face],
        })),
        asked: true,
    }
}

/// Plays `tape` on `sim`, with `{font}` and `{map}` read as
/// [`Home::words`] reads them on `home`, until it ends, and makes each
/// check where it stands; the failure, with the screen, when a line does
/// not pass or a check fails. The lines between two checks play as one
/// macro, with a blank line in place of each line played before them, so
/// a failure names its line in the whole tape.
fn play(sim: &mut Sim, home: &Home, name: &str, tape: &[Tape]) -> Result<(), String> {
    sim.scratch_copy = true;
    let mut played = 0usize;
    let mut lines: Vec<&str> = Vec::new();
    for step in tape {
        match *step {
            Act(line) => lines.push(line),
            check => {
                play_lines(sim, home, name, played, &lines)?;
                played = played.saturating_add(lines.len());
                lines.clear();
                judge(sim, check).map_err(|why| {
                    format!(
                        "{name}, after line {played}: {why}\n{}",
                        sim.screen().join("\n")
                    )
                })?;
            }
        }
    }
    play_lines(sim, home, name, played, &lines)
}

/// Plays `lines`, the lines of a tape after the first `played`, as the
/// port's loop asks the player for each once the TUI rests. The player's
/// report of the end is not handed to the TUI, since it would take the
/// message line that a check reads.
fn play_lines(
    sim: &mut Sim,
    home: &Home,
    name: &str,
    played: usize,
    lines: &[&str],
) -> Result<(), String> {
    if lines.is_empty() {
        return Ok(());
    }
    let tape = format!("{}{}", "\n".repeat(played), lines.join("\n"));
    let tape = home.words(&[tape.as_str()]).concat();
    let m = vtium_config_macro::parse(&tape).map_err(|e| e.in_file(name).to_string())?;
    let mut player = Player::new(&m, Options::new(name, Pace::Off)).map_err(|r| r.why)?;
    player.start(&mut sim.app).map_err(|r| r.why)?;
    let mut n = 0usize;
    loop {
        n = n.saturating_add(1);
        assert!(n < 10_000, "{name} does not end");
        if let Some(status) = sim.exited {
            let _ = player.left(&sim.app, status);
            break;
        }
        match player.rested(&sim.app) {
            Next::Event(_) if *player.outcome() != Outcome::Playing => break,
            Next::Event(event) => {
                let _ = sim.hand(event);
            }
            Next::Pause(_) => {}
            Next::Idle | Next::Leave(_) => break,
        }
    }
    match player.outcome() {
        Outcome::Passed => Ok(()),
        Outcome::Failed { report, .. } => Err(format!("{report}\n{}", sim.screen().join("\n"))),
        other => Err(format!(
            "{other:?}, keys: {}\n{}",
            player.path(),
            sim.screen().join("\n")
        )),
    }
}

/// Whether the TUI, at rest, holds what `check` says, or why not.
fn judge(sim: &Sim, check: Tape) -> Result<(), String> {
    match check {
        Act(_) => Ok(()),
        Shows(text) if sim.shows(text) => Ok(()),
        Shows(text) => Err(format!("the screen does not show {text:?}")),
        ShowsWords(words) => match words(sim.app.shared()) {
            text if sim.shows(&text) => Ok(()),
            text => Err(format!("the screen does not show {text:?}")),
        },
        Saved => match sim.app.shared().document().count() {
            0 => Ok(()),
            n => Err(format!("{n} changes wait to be saved")),
        },
    }
}

/// Runs `pair` on two fresh copies; where they differ, why.
fn compare(pair: &Pair) -> Result<(), String> {
    let name = format!("{}--{}", pair.row, pair.words.join("-"));
    let by_key = Home::new(&name, "key");
    let by_command = Home::new(&name, "command");
    by_key.seed(pair.seed);
    by_command.seed(pair.seed);
    let before = by_key.held();
    let mut sim = tui(&by_key);
    play(&mut sim, &by_key, &name, pair.tape)?;
    let (status, out, err) = by_command.run(pair.words);
    if status != 0 {
        return Err(format!(
            "vtium-config {} exits {status}: {out}{err}",
            pair.words.join(" ")
        ));
    }
    // the stand-in machine of `sim.rs` keeps what Save installs
    let key = held(&by_key.store(), sim.bench.installed.text.clone());
    let command = by_command.held();
    if key == before {
        return Err(format!(
            "the key changes nothing, so the pair proves nothing\n{}",
            sim.screen().join("\n")
        ));
    }
    if key == command {
        Ok(())
    } else {
        Err(differ(&key, &command))
    }
}

/// Runs `pair`, a change that the key and the command both refuse, on two
/// fresh copies; why, where either copy's store changes, the command does
/// not exit 1, the text behind the key's message line and the command's
/// error differ, or F1 does not open that text.
fn refused(pair: &Pair) -> Result<(), String> {
    let name = format!("{}--{}--refused", pair.row, pair.command);
    let by_key = Home::new(&name, "key");
    let by_command = Home::new(&name, "command");
    by_key.seed(pair.seed);
    by_command.seed(pair.seed);
    let (key_before, command_before) = (by_key.held(), by_command.held());
    let mut sim = tui(&by_key);
    let Some((&Act(key), reach)) = pair.tape.split_last() else {
        return Err("the tape does not end with a key".to_owned());
    };
    play(&mut sim, &by_key, &name, reach)?;
    sim.press(crate::explore::press_of(key));
    let (status, out, err) = by_command.run(pair.words);
    let mut why = String::new();
    if status != 1 {
        why.push_str(&format!(
            "vtium-config {} exits {status}, not 1: {out}{err}\n",
            pair.words.join(" ")
        ));
    }
    let key = held(&by_key.store(), sim.bench.installed.text.clone());
    if key != key_before {
        why.push_str("the key changes the store:\n");
        why.push_str(&differ_as(("after", &key), ("before", &key_before)));
    }
    let command = by_command.held();
    if command != command_before {
        why.push_str("the command changes the store:\n");
        why.push_str(&differ_as(("after", &command), ("before", &command_before)));
    }
    let more = sim
        .app
        .shared()
        .message
        .as_ref()
        .and_then(|m| m.more.clone());
    let said = more.as_deref().map(|m| by_key.unrooted(m));
    let wrote = err
        .strip_prefix("vtium-config: ")
        .and_then(|e| e.strip_suffix('\n'))
        .map(|e| by_command.unrooted(e));
    if said.is_none() || said != wrote {
        why.push_str(&format!(
            "the text F1 opens behind the key's message is {said:?}, and the command says {wrote:?}\n"
        ));
    }
    sim.press(crate::explore::press_of("F1"));
    let sheet: String = sim.screen().concat().split_whitespace().collect();
    let behind: String = more.unwrap_or_default().split_whitespace().collect();
    if sim.app.node() != "any.about" || !sheet.replace('│', "").contains(&behind) {
        why.push_str(&format!(
            "F1 opens {} and not the text behind the message line\n",
            sim.app.node()
        ));
    }
    if why.is_empty() {
        Ok(())
    } else {
        Err(format!("{why}{}", sim.screen().join("\n")))
    }
}

/// What differs between `key`, what the key left, and `command`, what
/// the command left: each part that differs, with the lines only one of
/// them holds.
fn differ(key: &Held, command: &Held) -> String {
    differ_as(("key", key), ("command", command))
}

/// What differs between the two named stores: each part that differs,
/// with the lines only one of them holds, under its name.
fn differ_as((a_name, key): (&str, &Held), (b_name, command): (&str, &Held)) -> String {
    let (a_only, b_only) = (format!("{a_name} only:"), format!("{b_name} only:"));
    let mut out = String::new();
    let mut lines = |what: &str, a: &str, b: &str| {
        if a == b {
            return;
        }
        out.push_str(&format!("{what} differs:\n"));
        let (aa, bb): (BTreeSet<&str>, BTreeSet<&str>) = (a.lines().collect(), b.lines().collect());
        for l in aa.difference(&bb) {
            out.push_str(&format!("  {a_only:<14}{l}\n"));
        }
        for l in bb.difference(&aa) {
            out.push_str(&format!("  {b_only:<14}{l}\n"));
        }
        if aa == bb {
            out.push_str(&format!(
                "  {:<9}{a:?}\n  {:<9}{b:?}\n",
                format!("{a_name}:"),
                format!("{b_name}:")
            ));
        }
    };
    lines(
        "the current draft",
        key.current.as_deref().unwrap_or("none"),
        command.current.as_deref().unwrap_or("none"),
    );
    lines(
        "vtium.conf as installed",
        key.installed.as_deref().unwrap_or(""),
        command.installed.as_deref().unwrap_or(""),
    );
    let names: BTreeSet<&String> = key.drafts.keys().chain(command.drafts.keys()).collect();
    for name in names {
        match (key.drafts.get(name), command.drafts.get(name)) {
            (Some(a), Some(b)) => {
                lines(&format!("{name}.conf"), &a.text, &b.text);
                lines(&format!("{name}.batch"), &a.active, &b.active);
                lines(
                    &format!("{name}'s font sets"),
                    &format!("{:?} {:?}", a.font_sets, a.removed_sets),
                    &format!("{:?} {:?}", b.font_sets, b.removed_sets),
                );
                lines(
                    &format!("{name}'s color schemes"),
                    &format!("{:?} {:?}", a.schemes, a.removed_schemes),
                    &format!("{:?} {:?}", b.schemes, b.removed_schemes),
                );
            }
            (a, _) => lines(
                &format!("the draft {name}"),
                if a.is_some() { "kept" } else { "none" },
                if a.is_some() { "none" } else { "kept" },
            ),
        }
    }
    out
}

/// Each link of the key table changes the store as its command does, and
/// refuses the changes [`REFUSED`] lists as its command refuses them.
///
/// References:
/// - ADR-1407 D1, "The same operation reads the same in both".
/// - ADR-1407 D11, C4.
#[test]
fn each_key_that_names_a_command_does_what_the_command_does() {
    let mut links: BTreeSet<(&str, &str)> = BTreeSet::new();
    for row in contract::rows() {
        for command in row.commands {
            links.insert((row.id, command));
        }
    }
    // a link may have more than one pair, each on a machine of its own,
    // but a link set apart has none
    let mut paired: BTreeSet<(&str, &str)> = PAIRS.iter().map(|p| (p.row, p.command)).collect();
    for link in APART.iter().map(|(row, command, _)| (*row, *command)) {
        assert!(paired.insert(link), "{link:?} is paired twice");
    }
    for p in REFUSED {
        assert!(
            links.contains(&(p.row, p.command)),
            "a refusal the key table lacks: {:?}",
            (p.row, p.command)
        );
    }
    let runs: Vec<(&Pair, bool)> = PAIRS
        .iter()
        .map(|p| (p, false))
        .chain(REFUSED.iter().map(|p| (p, true)))
        .collect();
    let failed: Vec<String> = crate::par::map(&runs, |(p, refuses)| {
        let ran = if *refuses { refused(p) } else { compare(p) };
        ran.err().map(|why| {
            let refusal = if *refuses { " (refused)" } else { "" };
            format!("{} → {}{refusal}: {why}", p.row, p.command)
        })
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
    let unpaired: Vec<_> = links.difference(&paired).collect();
    let stale: Vec<_> = paired.difference(&links).collect();
    assert!(unpaired.is_empty(), "links with no pair: {unpaired:?}");
    assert!(stale.is_empty(), "pairs the key table lacks: {stale:?}");
}
