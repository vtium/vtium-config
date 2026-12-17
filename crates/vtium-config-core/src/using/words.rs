//! The words of Use of a look, which the TUI's message line says: the
//! change that gives the look to the console's display group, and each
//! outcome that vtium reports, and its refusals and offers of Save
//! first. `vtium-config look use` says the same words.

use crate::ui::Message;

/// The change that gives the look `look` to the display group `head`, as
/// the message line says it once the person kept the look, and as Undo
/// and History name it.
pub fn changed(look: &str, head: &str) -> String {
    format!("The look of display group {head} changed to {look}.")
}

/// What the message line says once the person kept the look `look`,
/// which the display group `head` has already, so the configuration does
/// not change.
pub fn kept_as_is(look: &str, head: &str) -> String {
    format!("The console keeps the look {look}, which display group {head} has already.")
}

/// What the message line says once the person pressed another key than k
/// in vtium's banner, which put the console back.
pub fn reverted(head: &str) -> String {
    format!("The console went back. The look of display group {head} did not change.")
}

/// What the message line says once vtium's banner counted down with no
/// key pressed, which put the console back.
pub const TIMED_OUT: &str = "The console went back: no key answered vtium's banner.";

/// What the message line says when vtium refused the trial of the look
/// `look`, which needs a font, a font set or a color scheme that is not
/// active on the console.
pub fn inactive(look: &str) -> String {
    format!("The console did not try {look}: it needs a resource that is not active.")
}

/// What the message line says when vtium refused the trial of the look
/// `look`, which it cannot read as a look.
pub fn invalid(look: &str) -> String {
    format!("The console cannot read the look {look}, so it did not try it.")
}

/// What the message line says when vtium refused the trial because
/// another trial runs on the console.
pub fn busy() -> String {
    "The console runs another trial. Answer its banner, then try again.".to_owned()
}

/// Why a look cannot go to the console: its section of vtium.conf passes
/// the `max` bytes that the request carries.
pub fn too_long(look: &str, max: usize) -> String {
    format!("The look {look} is too long to try: its section passes {max} bytes.")
}

/// Why `u` cannot use a look in this terminal, as the message line says
/// it, where it cannot.
pub fn off(live: crate::ui::Live) -> Option<Message> {
    use crate::ui::Live;
    let (line, more) = match live {
        Live::On | Live::OpsOff => return None,
        Live::Asking => (
            "Use waits for this terminal's answers. Try again in a moment.",
            "At start, vtium-config asks this terminal what kind of terminal it is. vtium-config waits at most one second for the answers.",
        ),
        Live::NotVtium => (
            "Use requires a vtium console. This terminal is not one. [F1] Details",
            "Only a vtium console tries a look when vtium-config asks. You can still change looks and save them. When you save, the console takes the saved looks and the fonts that you activate. To use a look at once, run vtium-config on the vtium console.",
        ),
    };
    Some(Message {
        line: line.to_owned(),
        more: Some(more.to_owned()),
    })
}

/// The line when the open configuration has several display groups and
/// none is known to be this console's, so Use has no display group to give
/// the look.
pub fn no_head() -> Message {
    Message {
        line: "Use cannot identify this console's display group. [F1] Details".to_owned(),
        more: Some(
            "The configuration has several display groups. vtium did not say which display group this console belongs to. Give the look to a display group on the Flow tab's card. Then save."
                .to_owned(),
        ),
    }
}

/// The line when the console on this VT runs a vtium older than the forms
/// Use sends: it left the trial's query unanswered.
pub fn older_console() -> Message {
    Message {
        line: "This VT runs an older version of vtium. [F1] Restart instructions".to_owned(),
        more: Some(
            "The console still runs vtium from before an update. That version of vtium does not know how vtium-config uses looks. To use looks, restart the console: log out and in again. Or press [Ctrl+S] Save and answer [y] to restart vtium on this VT."
                .to_owned(),
        ),
    }
}

/// The line when the console kept answering for another trial than
/// Use's, so Use stopped asking.
pub fn no_answer() -> Message {
    Message {
        line: "Use stopped: the console did not report the trial of the look. [u] tries again."
            .to_owned(),
        more: Some(
            "vtium-config asks the console how the trial goes, and the console answered only for another trial. If this happens again, restart vtium on this VT."
                .to_owned(),
        ),
    }
}

/// The line when the look `look` needs `n` fonts that only the changes
/// not saved activate. The console draws only active fonts, and Save
/// activates them, so Use offers Save first.
pub fn save_first(look: &str, n: usize) -> Message {
    let line = match n {
        1 => format!("The look {look} needs 1 font that Save activates. [Ctrl+S] Save first."),
        n => format!("The look {look} needs {n} fonts that Save activates. [Ctrl+S] Save first."),
    };
    Message {
        line,
        more: Some(format!(
            "The console draws only active fonts, and activating a font is an install, which Save does. [Ctrl+S] Save activates the fonts. Then [u] tries the look {look} on the console."
        )),
    }
}

/// The line when `u` uses a look whose font set `name` only the document
/// holds, so the console cannot read it until Save installs it.
pub fn use_after_save(name: &str) -> Message {
    Message {
        line: format!("[Ctrl+S] Save installs the font set {name}. Then [u] uses the look."),
        more: None,
    }
}

/// The line when `u` uses a look whose color scheme `name` the document
/// adds or changes, so the console cannot draw it as the draft has it
/// until Save installs it.
pub fn scheme_after_save(name: &str) -> Message {
    Message {
        line: format!("[Ctrl+S] Save installs the color scheme {name}. Then [u] uses the look."),
        more: None,
    }
}

/// The line when the check of the configuration finds the problem `text`
/// in the look `u` would use, with the rest of what the check says,
/// `more`.
pub fn check_problem(text: &str, more: Option<&str>) -> Message {
    let fix = "Press [Alt+P] to open Problems and see the suggested fix [f].";
    Message {
        line: format!("Use waits for you to fix a problem: {text}"),
        more: Some(match more {
            Some(more) => format!("{text} {more} {fix}"),
            None => format!("{text} {fix}"),
        }),
    }
}

/// The line when `n` fonts that the look `look` draws with are not active
/// in the document.
pub fn fonts_not_active(look: &str, n: usize) -> Message {
    let line = match n {
        1 => format!(
            "1 font of the look {look} is not active. [f] Fix on the look's card activates it."
        ),
        n => format!(
            "{n} fonts of the look {look} are not active. [f] Fix on the look's card activates them."
        ),
    };
    Message {
        line,
        more: Some(format!(
            "Use draws the look {look} only with fonts that are active, on the console or in the draft. [f] Fix activates the fonts in the draft, and then [u] uses the look. [Ctrl+S] Save makes the fonts active at every login."
        )),
    }
}

/// The line when the font `font`, which the look `look` draws with, fails
/// the trust rule for the reason `check`; `own` for a font in the person's
/// own folders.
pub fn font_untrusted(look: &str, font: &str, check: &str, own: bool) -> Message {
    let line = if own {
        format!("Use requires a trusted font. {font} for {look} is in your folder. [F1] Details")
    } else {
        format!("Cannot use look {look}. Font {font} failed the trust check. [F1] Details")
    };
    Message {
        line,
        more: Some(format!(
            "{check} The console draws only fonts that root installed in a folder that only root can change. [f] Fix on the look's card says what to do."
        )),
    }
}

/// What `vtium-config look use` says under the change once the person
/// kept the look: the change waits in the draft until an install.
pub const KEPT_NOT_SAVED: &str = "The change is not saved yet. vtium-config install saves it.";

/// Why `vtium-config look use` cannot ask: it has no terminal of its own
/// to write the request to, for the reason `e`.
pub fn needs_console(e: impl std::fmt::Display) -> String {
    format!("look use must run on a vtium console: /dev/tty: {e}")
}
