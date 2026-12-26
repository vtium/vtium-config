//! The shared state: what every tab reads and no tab changes itself. A tab
//! asks for a change with a [`super::Command`], and update makes it here.
//!
//! It also holds what the Problems list lists: what `vtium check-config`
//! found in the open document ([`Check`]), kept with the document it
//! judged, so a change that fixes a problem takes the problem off the list
//! at once, and Undo brings back what the check said of the document as it
//! was; and the font states every screen reads ([`FontStates`]), which
//! [`Shared::refresh_fonts`] works out again after each change.
//!
//! It holds the half of the previews' facts that comes from the machine
//! ([`crate::preview::Machine`]), and names the type a tab's preview is
//! ([`Previews`]), so the shell asks the open tab what to preview through
//! the `Tab` trait, and the type a problem's fix is ([`Fixes`]), so the
//! shell asks the open tab for the fix of the problem its screen shows.
//!
//! References:
//! - ADR-1206 D2: the model's four parts, and what `shared` holds: the document and its changes not saved, the live console's state, the queue of askers, the pictures, the pending installs and the message line.
//! - ADR-1206 D3, "The undo history lives in `shared`": one history for each document open while vtium-config runs.
//! - ADR-1403 D11, "The frame": the Problems list lists each problem the check finds, and the problems that stop Save come first.
//! - ADR-1205 D4, "Fonts a configuration uses but has not activated": the walk, its five states, and walking again after each change, never on a keypress.
//! - ADR-1206 D2, its note of 2026-11-28: `shared` holds the font states, and one step of update recomputes them.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::PathBuf;
use vtium_font_helper::outline::family_key;

use vtium_config_widgets::tab::{Fixes, Previews};

use crate::document::{self, Documents};
use crate::drafts::Checked;
use crate::fontuse::FontStates;
pub use crate::preview::Pictures;

/// What every tab reads.
#[derive(Debug)]
pub struct Shared {
    /// The open document, its undo history, the histories of the
    /// documents opened before it, and the desk its draft is written
    /// through.
    pub documents: Documents,
    /// The live console's state.
    pub console: Console,
    /// The queries sent to the terminal and not yet answered, each with
    /// who asked it.
    pub askers: Askers,
    /// The pictures of the console the font helper draws: what was asked,
    /// what shows, and the line beside it.
    pub pictures: Pictures,
    /// What the previews read of the machine: the density, the locale, the
    /// size the displays share and the console's terminal.
    pub machine: crate::preview::Machine,
    /// The installs under way or waiting.
    pub installs: Installs,
    /// What the status line shows. Each command still goes through sudo.
    pub sudo_available: bool,
    /// The machine's hostname, made into a configuration's name, which
    /// File › New… offers as the new configuration's name. A fixture names
    /// a host of its own, so its screens are the same on whichever machine
    /// the tests run.
    pub hostname: String,
    /// The line for the person on the viewer's last row.
    pub message: Option<Message>,
    /// The devices present, which the Flow tab places on the document.
    pub present: crate::flowmodel::Present,
    /// The fonts, effects, color schemes and pointer themes found on the
    /// machine, read once the TUI's first screen shows and again on Read
    /// devices again.
    pub found: crate::found::Found,
    /// What the check last found, and in which document.
    pub check: Option<Check>,
    /// The state of every font, the users of each font the open document
    /// uses, and the counts, worked out once for each state of the
    /// document and of the machine, which every tab, sheet and question
    /// reads.
    pub fonts: FontStates,
    /// The sources each installed font set lacks or refuses, or why it
    /// draws nothing here, by the font set's name, as the font helper
    /// found them through the console's active fonts once vtium-config
    /// started.
    pub sources: BTreeMap<String, crate::specimen::Sources>,
    /// Each `font-name` of a draft that names no font set, by its look,
    /// `None` for the top level, and its value, that the TUI made the pick
    /// of the font it names, or said why not, once each, so an undo of the
    /// pick leaves the value as the person wrote it.
    named: BTreeSet<crate::fontpick::shared::FontName>,
    /// The console's `cluster-width` rule, which decides whether a
    /// syllable with a spacing vowel sign takes one character cell or two.
    /// vtium reads the key only when it starts, so this is read once, from
    /// the installed vtium.conf that vtium-config starts with, and nothing
    /// changes it: a Save that changes the key leaves the console on the
    /// old rule until vtium starts again, and vtium-config measures text by
    /// that rule until it starts again too. No reply of the console
    /// reports its rule.
    cluster_width: vtium_term::ClusterWidth,
}

impl Shared {
    /// A reserved family stays visible even if the user hid it earlier.
    pub fn font_reserved(&self, name: &str) -> bool {
        self.reserved_key(&family_key(name))
    }

    fn reserved_key(&self, name: &str) -> bool {
        let families = self.documents.font_visibility.always_show.as_ref();
        families.is_some_and(|f| f.contains(name))
            || (families.is_none_or(|f| f.contains("@shipped"))
                && self.found.fonts.shipped_family(name))
    }

    /// Whether to hide a family in Fonts and in the font picker.
    pub fn font_hidden(&self, name: &str) -> bool {
        let hidden = self.documents.hidden_font_keys();
        if hidden.is_empty() {
            return false;
        }
        let key = family_key(name);
        hidden.contains(&key) && !self.reserved_key(&key)
    }

    /// The shared state at start: `documents`, with the devices `present`,
    /// and the terminal not yet asked what it is.
    pub fn new(documents: Documents, present: crate::flowmodel::Present) -> Shared {
        let cluster_width = cluster_width(documents.document().installed().text.as_deref());
        Shared {
            documents,
            console: Console::default(),
            askers: Askers::default(),
            pictures: Pictures::default(),
            machine: crate::preview::Machine::default(),
            installs: Installs::default(),
            sudo_available: false,
            hostname: crate::store::hostname(),
            message: None,
            present,
            found: crate::found::Found::default(),
            check: None,
            fonts: FontStates::default(),
            sources: BTreeMap::new(),
            named: BTreeSet::new(),
            cluster_width,
        }
    }

    /// Measures text by the console's `cluster-width` rule, the one the
    /// installed vtium.conf set when vtium-config started, until the
    /// returned guard drops. The shell's update handles each event, and
    /// its view draws each frame, inside this guard, so every row a tab or
    /// sheet lays out counts the cells the console gives each character.
    pub fn measure(&self) -> vtium_config_widgets::canvas::MeasureBy {
        vtium_config_widgets::canvas::measure_by(self.cluster_width)
    }

    /// The console's `cluster-width` rule, as [`Shared::measure`] measures
    /// by it, which a script card lays its sentences out under.
    pub fn cluster_width(&self) -> vtium_term::ClusterWidth {
        self.cluster_width
    }

    /// The open document.
    pub fn document(&self) -> &document::Document {
        self.documents.document()
    }

    /// Makes `change` on the open document through the one change
    /// function. A refused change leaves the document as it was, and its
    /// reason goes on the message line too.
    pub fn change(&mut self, change: document::Change) -> Result<document::Done, String> {
        let done = self.documents.change(change);
        if let Err(why) = &done {
            self.say(why.clone());
        }
        self.refresh_fonts();
        done
    }

    /// Ctrl+Z: takes the last change back and says what it undid, or that
    /// there is nothing to undo.
    pub fn undo(&mut self) {
        let said = match self.documents.undo() {
            Ok(Some(step)) => document::words::undid(&step),
            Ok(None) => document::words::NOTHING_TO_UNDO.to_owned(),
            Err(why) => why,
        };
        self.refresh_fonts();
        self.say(said);
    }

    /// Ctrl+Y: makes again the change the last undo took back and says
    /// what it redid, or that there is nothing to redo.
    pub fn redo(&mut self) {
        let said = match self.documents.redo() {
            Ok(Some(step)) => document::words::redid(&step),
            Ok(None) => document::words::NOTHING_TO_REDO.to_owned(),
            Err(why) => why,
        };
        self.refresh_fonts();
        self.say(said);
    }

    /// Puts `line` on the message line, with nothing behind it.
    pub fn say(&mut self, line: String) {
        self.message = Some(Message { line, more: None });
    }

    /// Records `checked`, what `vtium check-config` found in the open
    /// document as it stands now, whose lines name the draft as `shown`.
    /// Whoever performs the desk's [`super::Op::Check`] calls this with
    /// its answer.
    pub fn checked(&mut self, checked: Checked, shown: PathBuf) {
        self.check = Some(Check {
            judged: self.document().clone(),
            shown,
            checked,
        });
    }

    /// What the check found in the open document as it stands now, each
    /// problem once; `None` when the check has not judged the document as
    /// it stands, as before its first run and after a change.
    pub fn findings(&self) -> Option<Vec<Finding>> {
        let check = self.check.as_ref()?;
        (&check.judged == self.document()).then(|| check.findings())
    }

    /// Puts `reads`, what the loop read of the machine for the font
    /// states, in place of what they judged from, and works them out
    /// again. The loop hands it at start and again after each read of the
    /// batch, since the scan's trust marks and the batch stand in the
    /// states.
    pub fn read_fonts(&mut self, reads: FontReads) {
        self.fonts.read(reads);
        self.refresh_fonts();
    }

    /// Works the font states out again where the open document, the fonts
    /// found or what the loop read of the machine changed since they were
    /// last worked out, and returns whether they were. Update calls this
    /// once after each message, and the one change function after each
    /// change, Undo and Redo, so every screen that reads the states after
    /// the message reads them as the message left the document.
    ///
    /// While the folders are still to be read ([`Found::pending`]), the
    /// states stay as they are, empty at start: worked out against lists
    /// that hold nothing yet, they would show each font the document uses
    /// as missing, and the work would delay the first screen.
    ///
    /// [`Found::pending`]: crate::found::Found::pending
    ///
    /// Once they are worked out again, each `font-name` of the document
    /// that names an installed font and no font set gets the pick of that
    /// font, as `set font-name` makes it.
    pub fn refresh_fonts(&mut self) -> bool {
        if self.found.pending() {
            return false;
        }
        let worked = self.fonts.refresh(&self.documents, &self.found);
        // A file name alone cannot tell which faces belong together.
        // Wait for the helper before turning a draft name into a set.
        if worked && self.found.fonts.waiting().next().is_none() {
            self.pick_named_fonts();
        }
        worked
    }

    /// Makes, as one change each, the pick of the font that each
    /// `font-name` of the open document names where it names an installed
    /// font and no font set, as a draft written by hand or by `set
    /// font-name` in an older vtium-config can, and says what it did; or
    /// says why not, as where more than one installed font has the name.
    /// Each value gets this once while vtium-config runs.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "Font names": a name resolves as the picker resolves it, and vtium-config picks for the person only where the name matches a single family exactly.
    fn pick_named_fonts(&mut self) {
        while let Some((named, made)) = crate::fontpick::shared::named_font(self, &self.named) {
            self.named.insert(named);
            let said = made.and_then(|made| {
                self.documents.change(made.change)?;
                Ok(made.said)
            });
            self.say(said.unwrap_or_else(|why| why));
            self.fonts.refresh(&self.documents, &self.found);
        }
    }

    /// The batch the system holds, with the packages' and root's lists,
    /// as the loop last read it; `None` until it has.
    pub fn batch(&self) -> Option<&crate::batch::View> {
        self.fonts.batch()
    }

    /// The state of the font file at `path` for the open document: a file
    /// the scan found, or one a font set of the document names, as the
    /// font states hold it; `None` for any other.
    pub fn font_state(&self, path: &std::path::Path) -> Option<&crate::fontuse::State> {
        let table = self.fonts.table();
        if let Some(u) = table.used_at(path) {
            return table.used.fonts.get(u).map(|f| &f.state);
        }
        let i = self.found.fonts.position(path)?;
        table.file(i)
    }
}

/// A tab's preview is what it previews and where, borrowing the effect it
/// applies from the shared state.
impl Previews for Shared {
    type Preview<'a> = crate::preview::Previewed<'a>;
    type Cards = Vec<crate::preview::Card>;
}

/// A problem's fix, which a tab whose screen shows the problem answers, is
/// the problem's kind and the item it concerns.
impl Fixes for Shared {
    type Fix = crate::fixes::Fix;
}

/// What `vtium check-config` found in one state of the open document.
///
/// References:
/// - ADR-1403 D8, "What `install` does": the check, its exit status, and the one problem Install lets the person accept, a configuration that wires no complete route.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    /// The document it judged, as it stood: its name, what it held, and
    /// what was installed beside it.
    judged: document::Document,
    /// The path the check's lines name the draft by.
    shown: PathBuf,
    checked: Checked,
}

impl Check {
    /// The check's answer as it came.
    pub fn checked(&self) -> &Checked {
        &self.checked
    }

    /// Each problem the check counts, in the check's order. A line that
    /// says what the error before it drops goes with that error, as its
    /// `more`. With any problem that stops Save, every problem stops it,
    /// since the check's exit status judges the file and not each line.
    /// A check that finds only fonts this machine lacks, or only that no
    /// complete route is wired, stops nothing: Save saves the one and asks
    /// about the other.
    pub fn findings(&self) -> Vec<Finding> {
        let shown = self.shown.to_string_lossy();
        let checked = &self.checked;
        let stops = !checked.clears() && !checked.no_route_only(&shown);
        let mut out: Vec<Finding> = Vec::new();
        for line in &checked.problems {
            let (file, at, text) = locate(line, &shown);
            if drops(text) {
                if let Some(last) = out.last_mut() {
                    let more = last.more.get_or_insert_with(String::new);
                    if !more.is_empty() {
                        more.push('\n');
                    }
                    more.push_str(text);
                }
                continue;
            }
            let route = file.is_none() && at.is_none() && crate::drafts::says_no_route(text);
            out.push(Finding {
                stops,
                file,
                line: at,
                text: text.to_owned(),
                more: None,
                route,
            });
        }
        out
    }
}

/// Whether `text` is one of vtium's own sentences for what an error drops.
fn drops(text: &str) -> bool {
    vtium_settings::Drops::ALL
        .iter()
        .any(|d| text.ends_with(&d.to_string()))
}

/// Where the check's `line` is: the file it names, `None` for the draft
/// at `shown`, the line of that file, and the problem's words. The check
/// writes `PATH:LINE: words`, or `PATH: words` for the file as a whole. A
/// line in no such form is the draft's, as a whole.
fn locate<'a>(line: &'a str, shown: &str) -> (Option<String>, Option<usize>, &'a str) {
    let (file, rest) = match line.strip_prefix(shown) {
        Some(rest) if rest.starts_with(':') => (None, rest),
        _ => match line.find(": ") {
            Some(at) => {
                let (head, rest) = line.split_at(at);
                match head.rsplit_once(':') {
                    Some((path, n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => (
                        Some(path.to_owned()),
                        line.get(path.len()..).unwrap_or(rest),
                    ),
                    _ => (Some(head.to_owned()), rest),
                }
            }
            None => return (None, None, line),
        },
    };
    if let Some(words) = rest.strip_prefix(": ") {
        return (file, None, words);
    }
    let numbered = rest.strip_prefix(':').and_then(|r| r.split_once(": "));
    match numbered {
        Some((n, words)) => match n.parse() {
            Ok(n) => (file, Some(n), words),
            Err(_) => (file, None, rest),
        },
        None => (file, None, rest),
    }
}

/// One problem the check found, as the Problems list and Save's review
/// list it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// Whether the problem stops Save, rather than only warning.
    pub stops: bool,
    /// The file the problem is in where it is not the draft's vtium.conf,
    /// such as a font set's file, by the path the check names.
    pub file: Option<String>,
    /// The line of the file the problem names, `None` for the file as a
    /// whole.
    pub line: Option<usize>,
    /// The problem, in the check's words.
    pub text: String,
    /// What the check says the error drops, from the lines that follow it.
    pub more: Option<String>,
    /// Whether the problem says the configuration wires no complete
    /// route, which the Flow tab is where to fix.
    pub route: bool,
}

/// What the walk of the fonts in use reads besides the document and the
/// scan in [`Shared::found`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontReads {
    /// The batch the system holds, with the packages' and root's lists.
    pub view: crate::batch::View,
    /// The layers' folder beside the font sets, `None` where there is no
    /// font sets' directory.
    pub layers: Option<PathBuf>,
    /// The font sets' directory, whose category folders hold the sets
    /// vtium ships, `None` where there is none.
    pub frits: Option<PathBuf>,
    /// kbd's data folders, where a `kbd:` source is looked up.
    pub kbd_dirs: Vec<PathBuf>,
    /// The system fonts folder that Install as a system font copies a
    /// font of the person's own into, where a file of the same name and
    /// bytes makes the font one installed already; `None` where none is
    /// looked at.
    pub system_fonts: Option<PathBuf>,
    /// The user vtium-config runs as, whose trust rule judges a font file
    /// the scan did not find.
    pub euid: u32,
}

impl FontReads {
    /// What the walk reads on this machine, for an install to the
    /// directories `paths` names, with vtium-config running as `euid`:
    /// the installed batch under the trust rule of the user that install
    /// accepts files from, the font sets' `layers/` folder, and kbd's
    /// folders.
    pub fn read(paths: &crate::places::Paths, euid: u32) -> FontReads {
        FontReads::read_after(paths, euid, &crate::batch::Changes::default())
    }

    /// What the walk reads, as [`FontReads::read`] reads it, with the
    /// batch as an install of `saved`, changes to the active resources,
    /// would leave it. A macro's scratch copy reads the batch this way
    /// after its Save, which installs nothing.
    ///
    /// References:
    /// - ADR-1208 D5: on a scratch copy, Save marks the document saved
    ///   and changes nothing on the machine.
    pub fn read_after(
        paths: &crate::places::Paths,
        euid: u32,
        saved: &crate::batch::Changes,
    ) -> FontReads {
        let targets = paths.targets();
        let file = crate::batch::batch_file(&targets);
        let installed =
            crate::batch::Installed::read(&file, crate::batch::rule_user(&targets, &paths.sudo));
        let start = crate::batch::start(paths);
        let after = match installed.text(&file) {
            Ok(text) if !saved.is_empty() => crate::batch::applied(text, &start, saved),
            _ => None,
        };
        let view = match after {
            Some(text) => crate::batch::View::new(Some(text.as_bytes()), &start),
            None => installed.view(&start),
        };
        FontReads {
            view,
            layers: paths
                .frits
                .as_ref()
                .ok()
                .map(|f| f.join(vtium_font::set::layer::DIR)),
            frits: paths.frits.as_ref().ok().cloned(),
            kbd_dirs: crate::fontuse::kbd_dirs(),
            system_fonts: Some(crate::apply::local_fonts(&targets)),
            euid,
        }
    }
}

/// The `cluster-width` rule that the vtium.conf `conf` sets at its top
/// level, as vtium reads it when it starts: `single` where the key says so,
/// and `double`, the default, otherwise or where no vtium.conf is
/// installed.
fn cluster_width(conf: Option<&str>) -> vtium_term::ClusterWidth {
    match conf
        .and_then(|c| vtium_settings::setting(c, "cluster-width"))
        .as_deref()
    {
        Some("single") => vtium_term::ClusterWidth::Single,
        _ => vtium_term::ClusterWidth::Double,
    }
}

/// A line on the message line, and the full text behind it, which F1
/// opens, where the line could not say everything.
///
/// References:
/// - ADR-1206 D3, "The navigation module owns F1's help and Find": F1 asks first whether the message line holds a message with more to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub line: String,
    pub more: Option<String>,
}

/// What the TUI found the terminal to be.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Live {
    /// The answers at start have not all come.
    #[default]
    Asking,
    /// A vtium console that answered the font query: font sets are tried
    /// live, and the answer is the font to give back.
    On,
    /// A vtium console with `allow-font-ops` off.
    OpsOff,
    /// Another terminal, which the TUI never asks to switch its font.
    NotVtium,
}

/// The live console's state.
///
/// References:
/// - ADR-1201 D4: Use's switch of the console, and finding out what the terminal is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Console {
    pub live: Live,
    /// What the terminal said it is, in its answer to XTVERSION.
    pub version: Option<String>,
    /// The terminal answered the kitty graphics query.
    pub graphics: bool,
    /// The font to give back when the TUI leaves: the answer at start, or
    /// what a save made the console's.
    pub start_font: Option<String>,
    /// The font the console last said it draws.
    pub shown_font: Option<String>,
    /// The font the console is to draw, which a switch is sent for once
    /// no other is in flight: Use's, or the one that puts the console back.
    pub want: Option<String>,
    /// The switch sent whose answer has not come.
    pub in_flight: Option<String>,
    /// The font sets the console refused, each marked in its list.
    pub refused: BTreeSet<String>,
}

/// A query the TUI sends the terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Query {
    /// XTVERSION, which says what the terminal is.
    Version,
    /// OSC 50's query, which names the font in use.
    Font,
    /// OSC 50's `trial:?`, which says how the last trial of a look that a
    /// vtium console ran went: running, kept, reverted, timed out, or why
    /// vtium refused it. A console that predates the trial's forms leaves
    /// it unanswered.
    Trial,
    /// kitty graphics' query, which says whether the terminal shows
    /// pictures.
    Graphics,
    /// XTWINOPS 14, the text area's size in pixels.
    TextArea,
    /// DA1, which ends every batch of queries.
    Attributes,
}

/// The part of the TUI that asked a query.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asker {
    /// The requests at start, which find out what the terminal is.
    Start,
    /// Use's request for the trial of a look and its queries, or the font
    /// switch that puts the console's font back below the minimum size.
    Switch,
    /// The question of a vtium console's text area after a resize.
    TextArea,
    /// A tab, by its node's id.
    Tab(&'static str),
}

/// The queue of who asked the terminal what, oldest first. A terminal's
/// reply does not name the query it answers, and every terminal of the
/// VT100 line answers in the order of the queries, so each reply goes to
/// the asker at the front. The shell's live console module sends the
/// queries and settles them.
///
/// References:
/// - ADR-1206 D2, "Replies go back to whoever asked" and "Every batch of queries ends with DA1".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Askers {
    waiting: VecDeque<(Asker, Query)>,
}

impl Askers {
    /// Puts `asker`'s `query` at the back of the queue.
    pub fn push(&mut self, asker: Asker, query: Query) {
        self.waiting.push_back((asker, query));
    }

    /// Takes the oldest query off the queue.
    pub fn pop(&mut self) -> Option<(Asker, Query)> {
        self.waiting.pop_front()
    }

    /// Whether a query is outstanding, while which the decoder keeps an
    /// ESC that ends a read, since it may begin a reply.
    pub fn awaiting(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// Forgets every query, for a terminal that did not answer DA1 by the
    /// deadline at start.
    pub fn clear(&mut self) {
        self.waiting.clear();
    }

    /// Forgets every query of `asker`, whose bytes never went to the
    /// terminal, so no reply is due for them.
    pub fn forget(&mut self, asker: Asker) {
        self.waiting.retain(|(a, _)| *a != asker);
    }

    /// How many queries are outstanding.
    pub fn len(&self) -> usize {
        self.waiting.len()
    }

    pub fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }
}

/// Where a save installs vtium.conf, and the installs under way or
/// waiting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installs {
    /// The vtium.conf a save writes: `/etc/vtium/vtium.conf`, or the one
    /// in the directory that `--configdir` names.
    pub target: std::path::PathBuf,
    /// The user vtium-config runs as. Save runs sudo only for a user
    /// other than root, so Save's review says that sudo asks for the
    /// password only then. A fixture names a user of its own, so its
    /// screens are the same whoever runs the tests.
    pub euid: u32,
    /// Whether vtium-config runs away from the console, as over
    /// ssh, where no key of the person's reaches vtium's banner:
    /// Save's review then says that Save installs with no trial
    /// ([`crate::apply::at_console`]). A fixture runs on the console, so
    /// its screens are the same wherever the tests run.
    pub away: bool,
    /// The privileged step is running.
    pub running: bool,
    /// A save that waits for the terminal's answers still due, which the
    /// loop runs once no query is outstanding.
    pub waiting: Option<crate::draft::Plan>,
}

impl Default for Installs {
    /// No install under way, saves going to the system's vtium.conf, and
    /// vtium-config running as the user it runs as now.
    fn default() -> Installs {
        Installs {
            target: crate::places::default_configdir().join("vtium.conf"),
            euid: rustix::process::geteuid().as_raw(),
            away: !crate::apply::runs_at_console(),
            running: false,
            waiting: None,
        }
    }
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::*;
    use crate::document::{Base, Change, Content, Document, Edit, InMemory, Installed};
    use crate::drafts::Verdict;
    use std::path::Path;

    const TEXT: &str = "version = 1\n[look big]\nfnot-size = 11\n";
    const SHOWN: &str = "/home/user/.config/vtium/drafts/north.conf";

    /// The shared state with north open, holding `TEXT`.
    fn north() -> Shared {
        let content = Content {
            text: TEXT.to_owned(),
            base: Base::of(Some(TEXT)),
            ..Content::default()
        };
        let desk = InMemory::new().with_draft("north", content.clone());
        let installed = Installed {
            text: Some(TEXT.to_owned()),
            frits: std::collections::BTreeMap::new(),
            schemes: Default::default(),
        };
        let document = Document::new("north", content, installed);
        Shared::new(
            Documents::new(document, Box::new(desk)),
            crate::flowmodel::Present::default(),
        )
    }

    /// What the check says, in its own words, of `TEXT` at `SHOWN`: the
    /// misspelt key and what that error drops, no display rule, and a
    /// line of a font set's file.
    fn failed() -> Checked {
        let key = vtium_settings::Problem::UnknownKey(vtium_settings::Quoted::path(Path::new(
            "fnot-size",
        )));
        Checked {
            verdict: Verdict::Failed,
            problems: vec![
                format!("{SHOWN}:3: {key}"),
                format!("{SHOWN}:3: {}", vtium_settings::Drops::Line),
                format!("{SHOWN}: {}", vtium_settings::Missing::NoDisplayRule),
                "/etc/vtium/fonts/proof.vtfrit:2: unknown source kind".to_owned(),
            ],
            notes: vec!["a note on standard output".to_owned()],
        }
    }

    #[test]
    fn each_line_the_check_counts_is_a_finding_with_its_place_and_what_it_drops() {
        let mut shared = north();
        assert_eq!(shared.findings(), None, "the check has not run");
        shared.checked(failed(), PathBuf::from(SHOWN));
        let found = shared.findings().unwrap();
        let places: Vec<(Option<&str>, Option<usize>, bool, bool)> = found
            .iter()
            .map(|f| (f.file.as_deref(), f.line, f.stops, f.route))
            .collect();
        assert_eq!(
            places,
            [
                (None, Some(3), true, false),
                (None, None, true, true),
                (Some("/etc/vtium/fonts/proof.vtfrit"), Some(2), true, false),
            ]
        );
        let first = &found[0];
        assert!(
            first.text.starts_with("This section has no key named"),
            "{}",
            first.text
        );
        assert_eq!(
            first.more.as_deref(),
            Some(vtium_settings::Drops::Line.to_string().as_str())
        );
        assert_eq!(found[2].text, "unknown source kind");
    }

    #[test]
    fn missing_fonts_and_a_route_alone_only_warn() {
        let mut shared = north();
        let missing = vtium_settings::fonts_report::missing(
            "proof",
            "JetBrains Mono",
            vtium_settings::fonts_report::Named::ByName,
        );
        let fonts = Checked {
            verdict: Verdict::MissingFonts,
            problems: vec![format!("{SHOWN}:2: {missing}")],
            notes: Vec::new(),
        };
        shared.checked(fonts, PathBuf::from(SHOWN));
        let found = shared.findings().unwrap();
        assert_eq!(found.len(), 1);
        assert!(!found[0].stops && !found[0].route);
        let route = Checked {
            verdict: Verdict::Failed,
            problems: vec![format!(
                "{SHOWN}: {}",
                vtium_settings::Missing::NoDisplayRule
            )],
            notes: Vec::new(),
        };
        shared.checked(route, PathBuf::from(SHOWN));
        let found = shared.findings().unwrap();
        assert_eq!(found.len(), 1);
        assert!(!found[0].stops, "Save asks before it saves with no route");
        assert!(found[0].route);
    }

    #[test]
    fn the_findings_hold_only_for_the_document_the_check_judged() {
        let mut shared = north();
        shared.checked(failed(), PathBuf::from(SHOWN));
        let fixed = TEXT.replace("fnot-size", "font-size");
        shared
            .change(Change::new("the key", Edit::Text(fixed)))
            .unwrap();
        assert_eq!(shared.findings(), None, "the change may have fixed them");
        shared.undo();
        assert_eq!(shared.findings().map(|f| f.len()), Some(3));
        let other = Document::new(
            "other",
            shared.document().content().clone(),
            Installed::default(),
        );
        shared.documents.switch(other).unwrap();
        assert_eq!(shared.findings(), None, "another configuration");
    }

    #[cfg(feature = "fixture")]
    #[test]
    fn a_file_no_font_set_names_is_judged_by_the_walk_s_rule_against_its_batch() {
        use crate::fontuse::State;
        let mut shared = crate::fixture::padnoir::shared();
        let batch = shared.batch().unwrap();
        let dejavu = Path::new("/usr/share/fonts/TTF/DejaVuSansMono.ttf");
        let cullet = Path::new("/usr/share/vtium/fonts/cullet-mono.otf");
        let terminus = Path::new("/usr/share/fonts/misc/ter-u16n.otb");
        assert!(batch.batch().holds(dejavu), "the batch file activates it");
        assert!(batch.batch().holds(cullet), "a package's list activates it");
        assert_eq!(shared.font_state(dejavu), Some(&State::Active));
        assert_eq!(shared.font_state(cullet), Some(&State::Active));
        assert_eq!(shared.font_state(terminus), Some(&State::NotActive));
        shared
            .change(Change::new(
                "deactivate",
                Edit::Active {
                    path: dejavu.to_path_buf(),
                    change: Some(crate::batch::Change::Deactivate),
                },
            ))
            .unwrap();
        assert_eq!(
            shared.font_state(dejavu),
            Some(&State::TurnedOff(crate::fontuse::Off::Document))
        );
        assert_eq!(
            shared.font_state(Path::new("/nowhere/gone.ttf")),
            None,
            "neither found nor used"
        );
        let bare = north();
        assert!(bare.batch().is_none());
        assert_eq!(bare.font_state(dejavu), None, "the batch is not read");
    }

    #[cfg(feature = "fixture")]
    #[test]
    fn the_fonts_in_use_are_walked_again_after_a_change() {
        use crate::fontuse::State;
        let mut shared = crate::fixture::padnoir::shared();
        let terminus = PathBuf::from("/usr/share/fonts/misc/ter-u16n.otb");
        let emoji = "/usr/local/share/fonts/NotoColorEmoji.ttf";
        let states = |shared: &Shared| -> Vec<(String, State)> {
            shared
                .fonts
                .used()
                .fonts
                .iter()
                .map(|f| (f.named.clone(), f.state.clone()))
                .collect()
        };
        assert_eq!(
            states(&shared),
            [("font:JetBrains Mono".to_owned(), State::Missing)],
            "the fixture's walk"
        );
        let set = format!(
            "source=outline:{}\nsource=outline:{emoji}\n",
            terminus.display()
        );
        shared
            .change(Change::new(
                "proof",
                Edit::FontSet {
                    frit: "proof".to_owned(),
                    edit: crate::document::FontSetEdit::Keep(set),
                },
            ))
            .unwrap();
        let walked = states(&shared);
        assert_eq!(walked.len(), 2, "{walked:?}");
        assert_eq!(walked[0].1, State::NotActive);
        assert!(matches!(walked[1].1, State::FailsTrust { own: false, .. }));
        shared
            .change(Change::new(
                "activate",
                Edit::Active {
                    path: terminus,
                    change: Some(crate::batch::Change::Activate),
                },
            ))
            .unwrap();
        assert_eq!(states(&shared)[0].1, State::Active);
        shared.undo();
        assert_eq!(states(&shared)[0].1, State::NotActive);
    }
}
