#![forbid(unsafe_code)]
#![deny(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::todo
)]
//! The screens of vtium-config. [`tab`] and [`frame`] bind the widgets
//! to the interface tree in [`contract`] and the styles in [`roles`].

pub use vtium_widgets::{backend, canvas, input, keys, list_box, menu, search};

pub mod color;
pub mod contract;
pub mod frame;
pub mod roles;
pub mod tab;
pub mod words;
