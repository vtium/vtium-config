//! The words of Use of a look, which the TUI's message line and the
//! command line say alike: the change that gives the look to the
//! console's display group, and each outcome that vtium reports.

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
