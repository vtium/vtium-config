//! The words the live console's module puts on the screen: the trial's
//! wait for the console's answer, its countdown and its end, its refusals,
//! what the console's answer showed where the trial did not run, the line while vtium-config gives
//! the console its font back, the results of the Actions menu's items and
//! of reading the fonts again, and the reasons beside a greyed item. Each message is one line at 80
//! columns, and the rest of it moves behind F1.
//!
//! References:
//! - crates/AGENTS.md, "Strings on screen", rules 7 and 8: one line where
//!   a paragraph was, and keys in brackets.
//! - ADR-1201 D4, "The live trial, on a key": the countdown, `k`, and the
//!   font put back.
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

use vtium_config_core::ui::Message;

/// Try live, greyed in a terminal that is not a vtium console.
pub const NOT_VTIUM: &str = "not a vtium console";

/// Try live, greyed on a vtium console with `allow-font-ops` off.
pub const OPS_OFF: &str = "allow-font-ops is off";

/// Try live, greyed while this terminal has not answered the questions
/// at start.
pub const ASKING: &str = "still asking this terminal";

/// Try live, greyed on a screen with nothing to try.
pub const NOTHING_TO_TRY: &str = "nothing to try here";

/// Install as a system font…, greyed where the highlighted item is not a
/// font file from the person's own folders.
pub const NOT_OWN: &str = "on a font of your own";

/// The line while vtium-config gives the console its font back as it
/// leaves.
pub const LEAVING: &str = "Giving the console its font back…";

/// How a font reads on the screen: a font file by its file's name, and a
/// font set or a built-in font by its name. Each line here that names a
/// font names it through this.
fn shown(font: &str) -> &str {
    if font.starts_with('/') {
        font.rsplit('/').next().unwrap_or(font)
    } else {
        font
    }
}

/// Why `t` cannot try anything in this terminal, as the message line says
/// it, where it cannot.
pub fn off(live: vtium_config_core::ui::Live) -> Option<Message> {
    use vtium_config_core::ui::Live;
    let (line, more) = match live {
        Live::On => return None,
        Live::Asking => (
            "Try live waits for this terminal's answers. Try again in a moment.",
            "vtium-config asks this terminal what it is when it starts, and waits at most one second for the answers.",
        ),
        Live::NotVtium => (
            "Try live is off: this terminal is not a vtium console. [F1] says more.",
            "Only a vtium console switches its font when vtium-config asks. You can still save fonts and looks. The console takes a changed look when vtium starts again, and a font you activate at its next login. Run vtium-config on the vtium console to try a font there.",
        ),
        Live::OpsOff => (
            "Try live is off: allow-font-ops is off. Settings › Running vtium turns it on.",
            "A vtium console switches its font for vtium-config only while allow-font-ops is on. Turn it on in Settings › Running vtium, save, then start vtium and vtium-config again.",
        ),
    };
    Some(Message {
        line: line.to_owned(),
        more: Some(more.to_owned()),
    })
}

/// The countdown of the trial of `what` with `left` seconds to go.
pub fn countdown(what: &str, left: u8) -> Message {
    Message {
        line: format!("Trying {what} on this console: {left} s left."),
        more: Some(
            "[k] keeps it for this session; any other key, or the end, puts it back.".to_owned(),
        ),
    }
}

/// What a trial is of: a font, or a look and its font set.
pub fn trial_of(font: &str, look: Option<&str>) -> String {
    match look {
        Some(look) => {
            let font = shown(font);
            format!("{look} ({font})")
        }
        None => shown(font).to_owned(),
    }
}

/// The line after `k` kept the font `font`.
pub fn kept(font: &str) -> Message {
    let font = shown(font);
    Message {
        line: format!(
            "The console keeps {font} until you quit. To keep it after, choose it and save."
        ),
        more: None,
    }
}

/// The line once the console shows `font` again after a trial.
pub fn put_back(font: &str) -> Message {
    let font = shown(font);
    Message {
        line: format!("The console shows {font} again."),
        more: None,
    }
}

/// The trial's sheet while vtium-config waits for the console's answer to
/// the trial of `what`, before the countdown starts.
pub fn asking(what: &str) -> Message {
    Message {
        line: format!("Asking the console to try {what}…"),
        more: Some("The countdown starts once the console answers.".to_owned()),
    }
}

/// The line when the console's answer shows it kept its font `kept` and
/// did not take `tried`.
pub fn kept_its_font(kept: &str, tried: &str) -> Message {
    let (kept, tried) = (shown(kept), shown(tried));
    Message {
        line: format!("The console kept {kept} and did not take {tried}. [F1] says more."),
        more: Some(
            "The console takes only fonts that root installed and trusts, in the folders it reads fonts from. Its log names the check the font failed."
                .to_owned(),
        ),
    }
}

/// The line when the console's answer shows it tries `font` but cannot
/// draw it at `points`, the size the look sets, so the trial ends.
pub fn size_kept(font: &str, points: u32) -> Message {
    let font = shown(font);
    let line = match points {
        0 => format!("The console cannot draw {font} at the automatic size, so it kept its font."),
        points => format!("The console cannot draw {font} at {points} pt, so it kept its font."),
    };
    Message {
        line,
        more: Some(
            "The console draws a font only at a size the font has characters for. Its log names the size it was asked for."
                .to_owned(),
        ),
    }
}

/// The line when the console on this VT runs a vtium older than Try live's
/// forms: it left the trial's query unanswered.
pub fn older_console() -> Message {
    Message {
        line: "The console on this VT runs an older vtium. [F1] says how to restart it.".to_owned(),
        more: Some(
            "The console still runs the vtium from before an update, which does not know how vtium-config tries looks. Restart it to try looks: log out and in again, or [Ctrl+S] Save and answer [y] to restart vtium on this VT."
                .to_owned(),
        ),
    }
}

/// The line when the console gave no answer to a trial within a second,
/// so the trial stopped.
pub fn no_answer() -> Message {
    Message {
        line: "The console gave no answer in time, so Try live stopped. [t] tries again."
            .to_owned(),
        more: Some(
            "vtium-config waits one second for the console to answer. If it never answers, restart vtium on this VT."
                .to_owned(),
        ),
    }
}

/// What a macro's live run logs before Try live switches the console to
/// `font`: the font as the switch names it, a font file by its full path.
pub fn trial_command(font: &str) -> String {
    format!("Try live, which switches the console's font to {font}")
}

/// The line when `t` asks for a trial of `what` while a macro plays on a
/// scratch copy, where Try live acts on nothing.
pub fn scratch_trial(what: &str) -> Message {
    Message {
        line: format!("Try live would try {what}, but a scratch copy changes nothing."),
        more: None,
    }
}

/// What a trial that the configuration refuses is of, as its words name
/// it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tried<'a> {
    /// A look, by its name.
    Look(&'a str),
    /// A font set, by its name.
    FontSet(&'a str),
}

impl Tried<'_> {
    /// The trial's subject, as a sentence names it: "the look big" or "the
    /// font set terminus".
    fn subject(&self) -> String {
        match self {
            Tried::Look(look) => format!("the look {look}"),
            Tried::FontSet(set) => format!("the font set {set}"),
        }
    }

    /// Where `[f] Fix` resolves the trial's problem.
    fn fix_place(&self) -> &'static str {
        match self {
            Tried::Look(_) => "on the look's card",
            Tried::FontSet(_) => "in the font set's detail",
        }
    }
}

/// The line when `t` tries the font set `name`, which only the document
/// holds, so the console cannot read it until Save installs it.
pub fn try_after_save(name: &str) -> Message {
    Message {
        line: format!("{name} can be tried after [Ctrl+S] Save, which installs it."),
        more: None,
    }
}

/// The line when the check of the configuration finds the problem `text`
/// in what `t` would try, with the rest of what the check says, `more`.
pub fn check_problem(text: &str, more: Option<&str>) -> Message {
    let fix = "[Alt+P] Problems shows the problem with its [f] Fix.";
    Message {
        line: format!("Try live waits for a problem to be fixed: {text}"),
        more: Some(match more {
            Some(more) => format!("{text} {more} {fix}"),
            None => format!("{text} {fix}"),
        }),
    }
}

/// The line when `n` fonts that `what` draws with are not active in the
/// document.
pub fn fonts_not_active(what: Tried<'_>, n: usize) -> Message {
    let (fonts, are) = match n {
        1 => ("1 font".to_owned(), "is"),
        n => (format!("{n} fonts"), "are"),
    };
    Message {
        line: format!(
            "{fonts} of {subject} {are} not active. [f] Fix {place} activates them.",
            subject = what.subject(),
            place = what.fix_place()
        ),
        more: Some(format!(
            "Try live draws {subject} only with the fonts the configuration activates. Once they are active, Try live tries it before you save.",
            subject = what.subject()
        )),
    }
}

/// The line when the font `font`, which `what` draws with, fails the trust
/// rule for the reason `check`; `own` for a font in the person's own
/// folders.
pub fn font_untrusted(what: Tried<'_>, font: &str, check: &str, own: bool) -> Message {
    let line = if own {
        format!(
            "{font} is in your own folder, so Try live cannot draw {subject}. [F1] says more.",
            subject = what.subject()
        )
    } else {
        format!(
            "{font} fails the trust rule, so Try live cannot draw {subject}. [F1] says why.",
            subject = what.subject()
        )
    };
    Message {
        line,
        more: Some(format!(
            "{check} The console draws only fonts that root installed in a folder that only root can change. [f] Fix {place} says what to do.",
            place = what.fix_place()
        )),
    }
}

/// The line when a tab asks to try a size alone, which the live trial does
/// not try: a look's trial tries its size with its font.
pub fn size_not_built() -> Message {
    Message {
        line: "Trying a size live is not built yet. The preview shows it.".to_owned(),
        more: None,
    }
}

/// The line after Read devices again: what came and what went.
pub fn devices(came: &[String], went: &[String]) -> Message {
    let (connected, disconnected) = (came.join(", "), went.join(", "));
    let line = match (came.is_empty(), went.is_empty()) {
        (true, true) => "Read devices again: nothing came or went.".to_owned(),
        (false, true) => format!("Read devices again: connected {connected}."),
        (true, false) => format!("Read devices again: disconnected {disconnected}."),
        (false, false) => {
            format!("Read devices again: connected {connected}; disconnected {disconnected}.")
        }
    };
    Message { line, more: None }
}

/// The line after `[F5]` on the Fonts tab read the font folders again,
/// with how many font files `came` and `went` since they were read last.
pub fn fonts_read(came: usize, went: usize) -> Message {
    let line = match (came, went) {
        (0, 0) => "Read fonts again: no font file came or went.".to_owned(),
        (1, 0) => "Read fonts again: 1 font file is new.".to_owned(),
        (came, 0) => format!("Read fonts again: {came} font files are new."),
        (0, 1) => "Read fonts again: 1 font file is gone.".to_owned(),
        (0, went) => format!("Read fonts again: {went} font files are gone."),
        (1, 1) => "Read fonts again: 1 font file is new, and 1 is gone.".to_owned(),
        (1, went) => format!("Read fonts again: 1 font file is new, and {went} are gone."),
        (came, 1) => format!("Read fonts again: {came} font files are new, and 1 is gone."),
        (came, went) => {
            format!("Read fonts again: {came} font files are new, and {went} are gone.")
        }
    };
    Message { line, more: None }
}

/// The line when the devices cannot be read here.
pub fn devices_unread() -> Message {
    Message {
        line: "Read devices again: vtium-config cannot read the devices here.".to_owned(),
        more: None,
    }
}

/// Try live's name: the Actions menu's item, and the title of the
/// trial's sheet.
pub const TRIAL_TITLE: &str = "Try live";

/// The title of the sheet before a system font is installed.
pub const SYSTEM_FONT_TITLE: &str = "Install as a system font";

/// The last line of that sheet: when the copy of the `n` fonts happens,
/// and how to take the change back before then.
pub fn system_font_save(n: usize) -> String {
    match n {
        1 => "Nothing is copied yet. [Ctrl+S] Save copies the font with sudo, and [Ctrl+Z] takes this change back before then.".to_owned(),
        n => format!("Nothing is copied yet. [Ctrl+S] Save copies the {n} fonts with sudo, and [Ctrl+Z] takes this change back before then."),
    }
}

/// The question on the message row before the fonts of `name` are
/// installed as system fonts, `n` of them, while the sheet above it shows
/// what the install copies where.
pub fn system_font_question(name: &str, n: usize) -> String {
    match n {
        1 => {
            let font = shown(name);
            format!("Install {font} as a system font and activate it?")
        }
        n => format!("Install the {n} fonts of {name} as system fonts and activate them?"),
    }
}

/// A line of the sheet: what the install copies where.
pub fn system_font_copy(ready: &super::machine::Ready) -> String {
    let source = ready.source.display().to_string();
    let source = shown(&source);
    let target = ready.target.display();
    match ready.placement {
        vtium_config_core::apply::Placement::Replaces => {
            format!("Replace {target} with {source}.")
        }
        _ => format!("Copy {source} to {target}."),
    }
}

/// The sheet's line under the copies it has no room for: `n` more.
pub fn system_font_more(n: usize) -> String {
    match n {
        1 => "1 more font.".to_owned(),
        n => format!("{n} more fonts."),
    }
}

/// The change the question's yes makes, as Undo names it: the fonts of
/// `name`, `n` of them, installed and activated.
pub fn install_activate_step(name: &str, n: usize) -> String {
    match n {
        1 => {
            let font = shown(name);
            format!("Install and activate {font}")
        }
        n => format!("Install and activate {name} ({n} fonts)"),
    }
}

/// The change the question's `[n]` makes, as Undo names it: the fonts of
/// `name`, `n` of them, installed and left not active.
pub fn install_step(name: &str, n: usize) -> String {
    match n {
        1 => {
            let font = shown(name);
            format!("Install {font}")
        }
        n => format!("Install {name} ({n} fonts)"),
    }
}

/// The line after the question's yes: what Save then does.
pub fn install_activated(name: &str) -> Message {
    let font = shown(name);
    Message {
        line: format!("Save installs {font} as a system font and activates it."),
        more: None,
    }
}

/// The line after the question's `[n]`: what Save then does, and the key
/// that activates the font.
pub fn install_only(name: &str) -> Message {
    let font = shown(name);
    Message {
        line: format!("Save installs {font} as a system font. [Space] activates it."),
        more: None,
    }
}

/// The line when the font is already installed with the same bytes.
pub fn system_font_identical(target: &str) -> Message {
    Message {
        line: format!("{target} already holds this font, so nothing needs doing."),
        more: None,
    }
}

/// The line when the install of a system font failed, and why.
pub fn system_font_failed(why: &str) -> Message {
    Message {
        line: "The font was not installed. [F1] says why.".to_owned(),
        more: Some(why.to_owned()),
    }
}

/// Why a machine with no check of its own checks nothing.
pub const NO_CHECK: &str = "vtium-config cannot run vtium check-config here.";

/// Why a machine with nothing to read or install cannot ready a font.
pub const NO_INSTALL: &str = "vtium-config cannot install fonts here.";
