//! Routes: the paths of the Flow tab, each from the input devices to a
//! display group to the displays, read from vtium.conf ([`paths`]) and
//! written back as its edits ([`plan`]), with the devices as a route sees
//! them ([`devices`]) and what a route says ([`words`]).
//!
//! The Flow tab and vtium-config's commands make each change to a route
//! through this module, so the TUI and the command run the same code,
//! write the same draft and say the same words.
//!
//! References:
//! - ADR-1403 D7: the Flow view's paths, their parts and their labels.
//! - ADR-1403 D8, "What the Flow view writes": the edits each change makes.
//! - The UI spec's rules on every screen, rule 9
//!   (docs/design-notes/vtium-config/ui-spec/every-screen.md): every
//!   action has a command, and both run the same code in vtium-config-core.

pub mod devices;
pub mod paths;
pub mod plan;
pub mod words;
