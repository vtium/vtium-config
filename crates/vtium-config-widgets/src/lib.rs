#![forbid(unsafe_code)]
// The terminal's replies are untrusted input, and nothing the decoder or
// the helpers are given can panic the tool.
#![deny(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::todo
)]
//! vtium-config-widgets: the toolkit that vtium-config's TUI draws with.
//!
//! [`backend`] is the Backend through which ratatui draws, which turns
//! ratatui's cells into the bytes the TUI's loop writes. [`canvas`] holds
//! the rows of styled text a screen is written in and the helpers that fit
//! text to them, [`color`] their colors, and [`input`] the decoder of what
//! the terminal sends.
//!
//! [`keys`], [`search`], [`list_box`] and [`menu`] work with data their
//! caller supplies. The configuration screens in [`tab`] and [`frame`]
//! bind them to the interface tree in [`contract`] and the named styles
//! in [`roles`].

pub mod backend;
pub mod canvas;
pub mod color;
pub mod contract;
pub mod frame;
pub mod input;
pub mod keys;
pub mod list_box;
pub mod menu;
mod paint;
pub mod roles;
pub mod search;
pub mod tab;
pub mod words;
