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

/// Why `u` cannot use a look in this terminal, as the message line says
/// it, where it cannot.
pub fn off(live: vtium_config_core::ui::Live) -> Option<Message> {
    use vtium_config_core::ui::Live;
    let (line, more) = match live {
        Live::On => return None,
        Live::Asking => (
            "Use waits for this terminal's answers. Try again in a moment.",
            "vtium-config asks this terminal what it is when it starts, and waits at most one second for the answers.",
        ),
        Live::NotVtium => (
            "Use is off: this terminal is not a vtium console. [F1] says more.",
            "Only a vtium console switches its font when vtium-config asks. You can still change looks and save them. The console takes a saved look and a font you activate as soon as you save them. Run vtium-config on the vtium console to use a look there at once.",
        ),
        Live::OpsOff => (
            "Use is off: allow-font-ops is off. Settings › Fonts and text turns it on.",
            "A vtium console switches its font for vtium-config only while allow-font-ops is on. Turn it on in Settings › Fonts and text, under Font switching by programs, save, then start vtium and vtium-config again.",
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
        "Keep this look? It leaves the console {cols}×{rows}, below the {need_cols}×{need_rows} vtium-config needs. [Enter] Keep  [Esc] Go back  ({left} s)"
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
pub const NOTHING_TO_PUT_BACK: &str =
    "Nothing to put back: vtium-config has not changed the console's font.";

/// The line once the console shows `font` again after Use went back.
pub fn put_back(font: &str) -> Message {
    let font = shown(font);
    Message {
        line: format!("The console shows {font} again."),
        more: None,
    }
}

/// The message row while vtium-config waits for the console's answer to
/// Use of `what`, before the countdown starts.
pub fn asking(what: &str) -> String {
    format!("Asking the console to use {what}…")
}

/// The line when the look `look`, which Enter kept, was not saved, so the
/// console goes back to `font`, and the draft keeps the change.
pub fn not_kept(look: &str, font: &str) -> Message {
    let font = shown(font);
    Message {
        line: format!(
            "{look} is not saved, so the console shows {font} again. The draft keeps it."
        ),
        more: None,
    }
}

/// The line when Enter kept the look `look`, which the saved configuration
/// already gives this console's terminal, so nothing waits to be saved.
pub fn in_use(look: &str) -> Message {
    Message {
        line: format!("The console uses {look}, which the saved configuration already gives it."),
        more: None,
    }
}

/// The change Enter makes, as Undo names it: the terminal `head` uses the
/// look `look`.
pub fn use_step(look: &str, head: &str) -> String {
    format!("look = {look} in {head}")
}

/// The line when the open configuration runs several terminals and none
/// is known to be this console's, so Use has no terminal to give the look.
pub fn no_head() -> Message {
    Message {
        line: "Use cannot tell which terminal this console is. [F1] says more.".to_owned(),
        more: Some(
            "The configuration runs several terminals, and vtium did not say which one this console belongs to. Give the look to a terminal on the Flow tab's card, then save."
                .to_owned(),
        ),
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

/// The line when the console's answer shows it draws `font` but cannot
/// draw it at `points`, the size the look sets, so Use ends.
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

/// The line when the console on this VT runs a vtium older than the forms
/// Use sends: it left the trial's query unanswered.
pub fn older_console() -> Message {
    Message {
        line: "The console on this VT runs an older vtium. [F1] says how to restart it.".to_owned(),
        more: Some(
            "The console still runs the vtium from before an update, which does not know how vtium-config uses looks. Restart it to use looks: log out and in again, or [Ctrl+S] Save and answer [y] to restart vtium on this VT."
                .to_owned(),
        ),
    }
}

/// The line when the console gave no answer to Use within a second, so
/// Use stopped.
pub fn no_answer() -> Message {
    Message {
        line: "The console gave no answer in time, so Use stopped. [u] tries again.".to_owned(),
        more: Some(
            "vtium-config waits one second for the console to answer. If it never answers, restart vtium on this VT."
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
        line: format!("Use would apply {what}, but a scratch copy changes nothing."),
        more: None,
    }
}

/// The line when `u` would use a look that names no font of its own, and
/// vtium.conf's top-level font-name holds a control character, which OSC
/// 50 cannot carry to the console.
pub fn font_name_control() -> Message {
    Message {
        line: "The font-name line of vtium.conf holds a control character, so Use cannot send it."
            .to_owned(),
        more: Some(
            "vtium ignores a line that holds a control character, such as BEL or ESC. Remove the character from the font-name line at the top of vtium.conf, and then [u] uses the look."
                .to_owned(),
        ),
    }
}

/// The line when `u` uses a look whose font set `name` only the document
/// holds, so the console cannot read it until Save installs it.
pub fn use_after_save(name: &str) -> Message {
    Message {
        line: format!(
            "The font set {name} is installed by [Ctrl+S] Save, and then [u] uses the look."
        ),
        more: None,
    }
}

/// The line when the check of the configuration finds the problem `text`
/// in the look `u` would use, with the rest of what the check says,
/// `more`.
pub fn check_problem(text: &str, more: Option<&str>) -> Message {
    let fix = "[Alt+P] Problems shows the problem with its [f] Fix.";
    Message {
        line: format!("Use waits for a problem to be fixed: {text}"),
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
            "Use draws the look {look} only with fonts that the saved configuration activates. [f] Fix activates them in the draft, and [Ctrl+S] Save makes them active on the console."
        )),
    }
}

/// The line while vtium-config asks root to let the console try the look
/// `look`, `n` of whose font files only the draft activates.
pub fn asks_root(look: &str, n: usize) -> Message {
    let line = match n {
        1 => format!(
            "1 font of the look {look} is active only in the draft, so vtium-config asks root to let the console try it."
        ),
        n => format!(
            "{n} fonts of the look {look} are active only in the draft, so vtium-config asks root to let the console try them."
        ),
    };
    Message {
        line,
        more: Some(format!(
            "The console draws only active fonts, unless root lets it try others. vtium-config runs sudo vtium-config apply, which may ask for your password, and root lets the console try the look {look} until Use ends. Nothing under /etc changes until [Ctrl+S] Save."
        )),
    }
}

/// The line when root did not let the console try the look `look`, for
/// the reason `why`, as when sudo refused or the person cancelled it.
pub fn not_granted(look: &str, why: &str) -> Message {
    Message {
        line: format!(
            "Root did not let the console try the look {look}, so nothing changed. [F1] says why."
        ),
        more: Some(why.to_owned()),
    }
}

/// The line when the font `font`, which the look `look` draws with, fails
/// the trust rule for the reason `check`; `own` for a font in the person's
/// own folders.
pub fn font_untrusted(look: &str, font: &str, check: &str, own: bool) -> Message {
    let line = if own {
        format!("{font} is in your own folder, so Use cannot draw the look {look}. [F1] says more.")
    } else {
        format!("{font} fails the trust rule, so Use cannot draw the look {look}. [F1] says why.")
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

/// Why Use cannot ask root to let the console try a font here: the loop
/// has no root step.
pub const NO_GRANT: &str = "vtium-config cannot ask root to let the console try a font here.";

/// Why Use cannot ask root to let the console try a font: the session
/// does not say which VT the console runs on, as vtium says it in
/// `XDG_VTNR`.
pub const NO_VT: &str = "vtium-config cannot tell which VT the console runs on, because XDG_VTNR does not name one. [Ctrl+S] Save activates the fonts, and then [u] uses the look.";

/// The line a macro's live run logs where vtium-config, run as root, lets
/// the console try the font `font` itself.
pub fn granting_as_root(font: &str) -> String {
    format!("vtium-config, run as root, lets the console try {font}")
}

/// Why root wrote no grant when sudo still asked for the password on the
/// terminal handed back to it, as when the person gave none.
pub const NO_PASSWORD: &str = "sudo did not get the password, so root wrote no grant.";

/// Why root wrote no grant when the root step failed and printed nothing.
pub const ROOT_SAID_NOTHING: &str =
    "the root step failed and said nothing, so root wrote no grant.";

/// Why Flow's `p` cannot preview a path here: the loop has no root step.
pub const NO_PREVIEW: &str = "vtium-config cannot ask root to preview a path here.";

/// The line a macro's live run logs where vtium-config, run as root,
/// previews a path itself.
pub const PREVIEWING_AS_ROOT: &str = "vtium-config, run as root, previews the path on the console";

/// Why nothing was previewed when the root step printed nothing.
pub const PREVIEW_SAID_NOTHING: &str = "the root step said nothing, so nothing was previewed.";

/// Why nothing was previewed when sudo still asked for the password on
/// the terminal handed back to it, as when the person gave none.
pub const PREVIEW_NO_PASSWORD: &str = "sudo did not get the password, so nothing was previewed.";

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
            format!("Font set {set} names {font}, which is not installed. Use {look} anyway?")
        }
    }
}
