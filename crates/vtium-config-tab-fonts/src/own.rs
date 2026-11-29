//! A font of your own: a file in the person's own font folders, which
//! vtium does not take until it is installed as a system font. The
//! install starts from Space on a family or a style of your own, from
//! Enter in the font's detail, and from Actions › Install as a system
//! font…. The tab answers which fonts it would act on, and hands the desk
//! the files, which checks them and readies the question. The question
//! offers to activate the fonts too, and either answer is one change of
//! the document, which Save makes real.
//!
//! References:
//! - ADR-1205 D5: installing a font of the person's as a system font, and
//!   the check first; its note of 2026-11-28: the install offers to
//!   activate the font, as one change with it.
//! - ADR-1205 D2: Space at a family or a single style, never a class.
//! - ADR-1403 D10: Enter on a font from the person's own folders asks to
//!   install it as a system font.

use std::path::PathBuf;

use vtium_config_core::found::fonts::FontFile;
use vtium_config_core::ui::{Change, Command, Effect, Message, Op};

use crate::words;

/// Whether `f` is a font of your own.
pub fn is_own(f: &FontFile) -> bool {
    f.resource.own
}

/// The font that the install as a system font acts on, where `f` is one
/// of your own, or why there is none.
pub fn target(f: Option<&FontFile>) -> Result<PathBuf, String> {
    match f {
        Some(f) if is_own(f) => Ok(f.path().to_path_buf()),
        Some(_) => Err(words::SYSTEM_FONT_NOT_YOURS.to_owned()),
        None => Err(words::NO_OWN_FONT.to_owned()),
    }
}

/// The commands that start the install of the fonts at `paths` as system
/// fonts, which the question names `name`: the message line says that
/// vtium-config checks the fonts, which can take seconds, and the desk
/// checks them and readies the question, which offers to activate them
/// too.
pub fn install(name: String, paths: Vec<PathBuf>) -> Vec<Command> {
    vec![
        Command::Change(Change::Say(Message {
            line: words::CHECKING_FONT.to_owned(),
            more: None,
        })),
        Command::Effect(Effect::Desk(Op::SystemFont { name, paths })),
    ]
}
