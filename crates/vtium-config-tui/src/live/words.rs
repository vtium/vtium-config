//! The words the live console's module puts on the screen: the line while
//! vtium's banner asks whether to keep a look that Use tries, Use's
//! refusals and its offers of Save first, what an older console's answer
//! showed, the font put back below the minimum size, the results of the
//! Actions menu's items and of reading the fonts again, and the reasons
//! beside a greyed item. Each message is one line at 80 columns, and the
//! rest of it moves behind F1. The words of a trial's outcome live in
//! vtium-config-core's `using`.
//!
//! References:
//! - ADR-1201 D3: below the minimum size the screen shows only what it needs.
//! - crates/AGENTS.md, "Strings on screen", rules 7 and 8: one line where
//!   a paragraph was, and keys in brackets.
//! - The UI spec's rules on every screen, rule 4 (docs/design-notes/vtium-config/ui-spec/every-screen.md): vtium's banner asks, and vtium-config asks nothing of its own.
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

use vtium_config_core::ui::Message;

// Use's refusals and its offers of Save first, which `vtium-config look
// use` says too, at the paths they had here.
pub use vtium_config_core::using::words::{
    check_problem, font_untrusted, fonts_not_active, no_answer, no_head, off, older_console,
    save_first, scheme_after_save, use_after_save,
};

/// Install as a system font…, greyed where the highlighted item is not a
/// font file from the person's own folders.
pub const NOT_OWN: &str = "on a font of your own";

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

/// What `u` says on the screen below the minimum size where vtium-config
/// has not changed the console's font since it started or last saved, so
/// there is nothing to put back.
pub const NOTHING_TO_PUT_BACK: &str = "The console font is unchanged. There is nothing to restore.";

/// The line once the console shows `font` again after Use went back.
pub fn put_back(font: &str) -> Message {
    let font = shown(font);
    Message {
        line: format!("The console shows {font} again."),
        more: None,
    }
}

/// What a macro's live run logs before Use asks vtium for the trial of
/// the look `look`.
pub fn use_command(look: &str) -> String {
    format!("Use, which asks vtium to try the look {look} on the console")
}

/// The message row while vtium's banner on the console asks whether to
/// keep the look `look`, which vtium-config asked vtium to try.
pub fn trying(look: &str) -> Message {
    Message {
        line: format!("The console tries the look {look}. [k] in vtium's banner keeps it."),
        more: Some(format!(
            "vtium's banner counts down at the top of the display. [k] there keeps the look {look} until you log out, and the configuration gives it to the console's display group. Any other key, or the end of the countdown, puts the console back."
        )),
    }
}

/// The line when `u` asks to use the look `look` while a macro plays on a
/// scratch copy, where Use acts on nothing.
pub fn scratch_use(look: &str) -> Message {
    Message {
        line: format!("On a scratch copy, Use does not apply the look {look}."),
        more: None,
    }
}

/// The line after Read devices again: what came and what went.
pub fn devices(came: &[String], went: &[String]) -> Message {
    let (connected, disconnected) = (came.join(", "), went.join(", "));
    let line = match (came.is_empty(), went.is_empty()) {
        (true, true) => {
            "Device scan complete. No devices connected or disconnected since the last scan."
                .to_owned()
        }
        (false, true) => format!("Device scan complete. Newly connected devices: {connected}."),
        (true, false) => format!("Device scan complete. Disconnected devices: {disconnected}."),
        (false, false) => {
            format!("Device scan complete. Connected: {connected}. Disconnected: {disconnected}.")
        }
    };
    Message { line, more: None }
}

/// The line after `[F5]` on the Fonts tab read the font folders again,
/// with how many font files `came` and `went` since they were read last.
pub fn fonts_read(came: usize, went: usize) -> Message {
    let line = match (came, went) {
        (0, 0) => "Font scan complete. No files added or removed.".to_owned(),
        (1, 0) => "Font scan complete. 1 file added.".to_owned(),
        (came, 0) => format!("Font scan complete. {came} files added."),
        (0, 1) => "Font scan complete. 1 file removed.".to_owned(),
        (0, went) => format!("Font scan complete. {went} files removed."),
        (1, 1) => "Font scan complete. 1 file added, 1 removed.".to_owned(),
        (1, went) => format!("Font scan complete. 1 file added, {went} removed."),
        (came, 1) => format!("Font scan complete. {came} files added, 1 removed."),
        (came, went) => {
            format!("Font scan complete. {came} files added, {went} removed.")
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

/// The title of the sheet before a system font is installed.
pub const SYSTEM_FONT_TITLE: &str = "Install as a system font";

/// The last line of that sheet: when the copy of the `n` fonts happens,
/// and how to take the change back before then.
pub fn system_font_save(n: usize) -> String {
    match n {
        1 => "Nothing is copied yet. [Ctrl+S] Save copies the font with sudo. Before then, [Ctrl+Z] undoes the change.".to_owned(),
        n => format!("Nothing is copied yet. [Ctrl+S] Save copies the {n} fonts with sudo. Before then, [Ctrl+Z] undoes the change."),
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
    font_copy(
        &ready.source,
        &ready.target,
        ready.placement == vtium_config_core::apply::Placement::Replaces,
    )
}

/// The pending copy in the Save review or the explicit install question.
pub(crate) fn font_copy(
    source: &std::path::Path,
    target: &std::path::Path,
    replaces: bool,
) -> String {
    let source = source.display().to_string();
    let source = shown(&source);
    let target = target.display();
    if replaces {
        format!("Replace {target} with {source}.")
    } else {
        format!("Copy {source} to {target}.")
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
        line: format!("This font is already installed at {target}."),
        more: None,
    }
}

/// The line when the install of a system font failed, and why.
pub fn system_font_failed(why: &str) -> Message {
    Message {
        line: "Font installation failed. [F1] Details".to_owned(),
        more: Some(why.to_owned()),
    }
}

/// Why a machine with no check of its own checks nothing.
pub const NO_CHECK: &str = "vtium-config cannot run vtium check-config here.";

/// Why a machine with nothing to read or install cannot ready a font.
pub const NO_INSTALL: &str = "vtium-config cannot install fonts here.";

/// Why Flow's `p` cannot start a live trial of a route here: the loop has
/// no root step.
pub const NO_PREVIEW: &str = "vtium-config cannot ask root for a live trial of a route here.";

/// Why no live trial ran when the root step printed nothing.
pub const PREVIEW_SAID_NOTHING: &str = "No live trial ran: the root step said nothing.";

/// Why no live trial ran when sudo still asked for the password on the
/// terminal handed back to it, as when the person gave none.
pub const PREVIEW_NO_PASSWORD: &str = "No live trial ran: sudo did not get the password.";

/// The question before Use of the look `look` whose font set `set` names
/// the fonts `fonts`, which this machine lacks: what is missing and in
/// which font set, in one line on the message row. Enter uses the look
/// anyway, and the console then draws its text from the set's other
/// fonts.
pub fn use_lacks(look: &str, set: &str, fonts: &[String]) -> String {
    match fonts {
        [rest @ .., last] if !rest.is_empty() => {
            let rest = rest.join(", ");
            format!(
                "Font set {set} names {rest} and {last}, which are not installed. Use {look} anyway?"
            )
        }
        _ => {
            let font = fonts.join(", ");
            format!("Font {font} in font set {set} is not installed. Use {look} anyway?")
        }
    }
}
