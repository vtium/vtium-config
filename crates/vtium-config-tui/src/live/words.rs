//! The words the live console's module puts on the screen: Use's wait for
//! the console's answer, its question and countdown, its end, its
//! refusals, what the console's answer showed where the look did not run,
//! the line while vtium-config gives the console its font back, the
//! results of the Actions menu's items and of reading the fonts again, and
//! the reasons beside a greyed item. Each message is one line at 80
//! columns, and the rest of it moves behind F1.
//!
//! References:
//! - ADR-1201 D3: below the minimum size the screen shows only what it needs, and Use's question says the grid the look gives.
//! - crates/AGENTS.md, "Strings on screen", rules 7 and 8: one line where
//!   a paragraph was, and keys in brackets.
//! - ADR-1201 D4, its note of 2026-11-29: Use's question on the message row, its countdown, and the console put back.
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

use vtium_config_core::ui::Message;

/// Install as a system font…, greyed where the highlighted item is not a
/// font file from the person's own folders.
pub const NOT_OWN: &str = "on a font of your own";

/// The line while vtium-config gives the console its font back as it
/// leaves.
pub const LEAVING: &str = "vtium-config gives the console its font back…";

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

/// Why `u` cannot use a look in this terminal, as the message line says
/// it, where it cannot.
pub fn off(live: vtium_config_core::ui::Live) -> Option<Message> {
    use vtium_config_core::ui::Live;
    let (line, more) = match live {
        Live::On => return None,
        Live::Asking => (
            "Use waits for this terminal's answers. Try again in a moment.",
            "At start, vtium-config asks this terminal what kind of terminal it is. vtium-config waits at most one second for the answers.",
        ),
        Live::NotVtium => (
            "Use requires a vtium console. This terminal is not one. [F1] Details",
            "Only a vtium console switches its font when vtium-config asks. You can still change looks and save them. When you save, the console takes the saved looks and the fonts that you activate. To use a look at once, run vtium-config on the vtium console.",
        ),
        Live::OpsOff => (
            "Use is off: allow-font-ops is off. Turn it on in Settings › Fonts and text.",
            "A vtium console switches its font for vtium-config only while allow-font-ops is on. Turn allow-font-ops on in Settings › Fonts and text, under Font switching by programs. Then save, and start vtium and vtium-config again.",
        ),
    };
    Some(Message {
        line: line.to_owned(),
        more: Some(more.to_owned()),
    })
}

/// The question on the message row while the console draws a look, with
/// `left` seconds to go before the console goes back.
pub fn keep_question(left: u8) -> String {
    format!("Keep this look? [Enter] Keep  [Esc] Go back  ({left} s)")
}

/// The question while the console draws a look that leaves it `cols` by
/// `rows` characters, below the `need_cols` by `need_rows` vtium-config
/// needs, with `left` seconds to go before the console goes back. It
/// takes the screen below the minimum size, in place of the size line.
pub fn keep_small_question(
    left: u8,
    cols: u16,
    rows: u16,
    need_cols: u16,
    need_rows: u16,
) -> String {
    format!(
        "Keep this look? The look makes the console {cols}×{rows}. vtium-config needs {need_cols}×{need_rows}. [Enter] Keep  [Esc] Go back  ({left} s)"
    )
}

/// What Use applies, as the message row names it: the look and its font.
pub fn look_of(look: &str, font: &str) -> String {
    let font = shown(font);
    format!("{look} ({font})")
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

/// The message row while vtium-config waits for the console's answer to
/// Use of `what`, before the countdown starts. It ends with a full stop,
/// as a message never ends in an ellipsis (every-screen.md rule 16).
pub fn asking(what: &str) -> String {
    format!("vtium-config asks the console to use {what}.")
}

/// The line when the look `look`, which Enter kept, was not saved, so the
/// console goes back to `font`, and the draft keeps the change.
pub fn not_kept(look: &str, font: &str) -> Message {
    let font = shown(font);
    Message {
        line: format!("Restored {font} on the console. The draft still has unsaved look {look}."),
        more: None,
    }
}

/// The line when Enter kept the look `look`, which the saved configuration
/// already gives this console's terminal, so nothing waits to be saved.
pub fn in_use(look: &str) -> Message {
    Message {
        line: format!("The saved configuration already gives this console {look}."),
        more: None,
    }
}

/// The change Enter makes, as Undo names it: the display group `group`
/// uses the look `look`.
pub fn use_step(look: &str, group: &str) -> String {
    format!("look = {look} in {group}")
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

/// The line when the console's answer shows it kept its font `kept` and
/// did not take `tried`.
pub fn kept_its_font(kept: &str, tried: &str) -> Message {
    let (kept, tried) = (shown(kept), shown(tried));
    Message {
        line: format!("The console rejected {tried} and kept {kept}. [F1] Details"),
        more: Some(
            "The console takes only fonts that root installed in the console's font folders and that pass the trust rule. The console's log names the test that the font failed."
                .to_owned(),
        ),
    }
}

/// The line when the console's answer shows it draws `font` but cannot
/// draw it at `points`, the size the look sets, so Use ends.
pub fn size_kept(font: &str, points: u32) -> Message {
    let font = shown(font);
    let line = match points {
        0 => format!(
            "The console kept its font. The console cannot draw {font} at the automatic size."
        ),
        points => {
            format!("The console kept its font. The console cannot draw {font} at {points} pt.")
        }
    };
    Message {
        line,
        more: Some(
            "The console draws a font only at a size that the font has characters for. The console's log names the size that vtium-config asked for."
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

/// The line when the console gave no answer to Use within a second, so
/// Use stopped.
pub fn no_answer() -> Message {
    Message {
        line: "Use stopped: the console gave no answer in time. [u] tries again.".to_owned(),
        more: Some(
            "vtium-config waits one second for the console to answer. If the console does not answer, restart vtium on this VT."
                .to_owned(),
        ),
    }
}

/// What a macro's live run logs before Use switches the console to
/// `font`: the font as the switch names it, a font file by its full path.
pub fn use_command(font: &str) -> String {
    format!("Use, which switches the console's font to {font}")
}

/// The line when `u` asks to use `what` while a macro plays on a scratch
/// copy, where Use acts on nothing.
pub fn scratch_use(what: &str) -> Message {
    Message {
        line: format!("On a scratch copy, Use does not apply {what}."),
        more: None,
    }
}

/// The line when `u` would use a look that names no font of its own, and
/// vtium.conf's top-level font-name holds a control character, which OSC
/// 50 cannot carry to the console.
pub fn font_name_control() -> Message {
    Message {
        line: "vtium.conf's font-name line holds a control character, which Use cannot send."
            .to_owned(),
        more: Some(
            "vtium ignores a line that holds a control character, such as BEL or ESC. Remove the character from the font-name line at the top of vtium.conf. Then [u] uses the look."
                .to_owned(),
        ),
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
            "Use draws the look {look} only with fonts that the saved configuration activates. [f] Fix activates the fonts in the draft. Then [Ctrl+S] Save makes the fonts active on the console."
        )),
    }
}

/// The line while vtium-config asks root to let the console try the look
/// `look`, `n` of whose font files only the draft activates.
pub fn asks_root(look: &str, n: usize) -> Message {
    let line = match n {
        1 => format!(
            "vtium-config asks root to let the console try the look {look}: 1 font is active only in the draft."
        ),
        n => format!(
            "vtium-config asks root to let the console try the look {look}: {n} fonts are active only in the draft."
        ),
    };
    Message {
        line,
        more: Some(format!(
            "The console draws only active fonts, unless root lets the console try others. vtium-config runs sudo vtium-config apply, which can ask for your password. Root then lets the console try the look {look} until Use ends. Nothing under /etc changes until [Ctrl+S] Save."
        )),
    }
}

/// The line when root did not let the console try the look `look`, for
/// the reason `why`, as when sudo refused or the person cancelled it.
pub fn not_granted(look: &str, why: &str) -> Message {
    Message {
        line: format!(
            "Look {look} was not authorized for a live trial. No changes made. [F1] Details"
        ),
        more: Some(why.to_owned()),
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

/// Why Use cannot ask root to let the console try a font here: the loop
/// has no root step.
pub const NO_GRANT: &str = "vtium-config cannot ask root to let the console try a font here.";

/// Why Use cannot ask root to let the console try a font: the session
/// does not say which VT the console runs on, as vtium says it in
/// `XDG_VTNR`.
pub const NO_VT: &str = "vtium-config cannot tell which VT the console runs on: XDG_VTNR does not name a VT. [Ctrl+S] Save activates the fonts. Then [u] uses the look.";

/// The line a macro's live run logs where vtium-config, run as root, lets
/// the console try the font `font` itself.
pub fn granting_as_root(font: &str) -> String {
    format!("vtium-config, run as root, lets the console try {font}")
}

/// Why root wrote no grant when sudo still asked for the password on the
/// terminal handed back to it, as when the person gave none.
pub const NO_PASSWORD: &str = "Root wrote no grant: sudo did not get the password.";

/// Why root wrote no grant when the root step failed and printed nothing.
pub const ROOT_SAID_NOTHING: &str = "Root wrote no grant: the root step failed and said nothing.";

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
