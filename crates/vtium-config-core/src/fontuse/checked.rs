//! The lines of `vtium check-config` that the fonts in use answer, which
//! the Problems list and Save's review leave out.
//!
//! The console's check judges a font against the batch the system holds,
//! and not the open document's own changes to the active resources. So
//! after Activate needed fonts, until Save installs the change, the check still
//! says that each font it activated is not active. The walk judges with
//! the document's changes, and where it finds the font active, the line
//! is no problem of the configuration's: Save makes it true.
//!
//! A font that only layers name and that is not installed belongs to a
//! package the person has not installed, and the set draws without it
//! ([`super::Font::optional_absent`]), so the check's warning on it is no
//! problem either. A font that a set's own sources name stays a problem,
//! because the set's text then draws from another font.
//!
//! References:
//! - ADR-1205 D4, "Fonts a configuration uses but has not activated": the batch the walk judges by holds the document's changes.
//! - ADR-1204 D8, "A set finds its optional sources": a set works without an optional font.

use vtium_settings::fonts_report::{Named, missing};

use super::{Font, State, Used};

/// Whether the walk `used` answers the check's line `text`: the line says
/// a font file is not active that the document activates, or that a font
/// only layers name is not installed. Both of the check's sentences on a
/// file that is not active, the one on a font set's line and the one on a
/// font named by its family, name the file as `PATH is not active`.
pub fn answered(used: &Used, text: &str) -> bool {
    used.fonts.iter().any(|font| match font.state {
        State::Active => font
            .path
            .as_deref()
            .is_some_and(|p| text.contains(&format!(" {} is not active", p.display()))), // not on screen: the check's words, matched in its line
        State::Missing => font.optional_absent() && says_missing(font, text),
        _ => false,
    })
}

/// Whether `text` is the check's warning that a font set using `font`
/// needs it and the machine lacks it: the sentence of
/// [`vtium_settings::fonts_report::missing`], with or without the version
/// the set asks for. The check names a font by its family or kbd name, or
/// by its file's path, as the set's source spells it after the colon.
fn says_missing(font: &Font, text: &str) -> bool {
    let Some((kind, name)) = font.named.split_once(':') else {
        return false;
    };
    let named = match kind {
        "font" | "kbd" => Named::ByName,
        _ => Named::ByPath,
    };
    font.users.iter().any(|u| {
        let whole = missing(&u.font_set, name, named);
        let Some((head, tail)) = whole.split_once(", and ") else {
            return false;
        };
        text.strip_prefix(head)
            .is_some_and(|rest| rest.starts_with(',') && rest.contains(tail))
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use vtium_settings::fonts_report::{Named, missing, missing_version};

    use super::answered;
    use crate::fontuse::{Font, State, Used, User};

    fn user(layer: Option<&str>) -> User {
        User {
            look: None,
            font_set: "cullet-mono".to_owned(),
            layer: layer.map(str::to_owned),
            role: crate::fontset::roles::Place::Role(crate::fontset::SetRole::Text),
        }
    }

    fn used(fonts: Vec<Font>) -> Used {
        Used { fonts }
    }

    const NOT_ACTIVE: &str = "Font set cullet-mono needs the font Noto Color Emoji, and the font file /usr/share/fonts/noto/NotoColorEmoji.ttf is not active. vtium treats the font as missing and draws its characters from the next font in the font set.";

    #[test]
    fn a_line_on_a_file_the_document_activates_is_answered() {
        let font = |state| Font {
            path: Some(PathBuf::from("/usr/share/fonts/noto/NotoColorEmoji.ttf")),
            named: "font:Noto Color Emoji".to_owned(),
            state,
            users: vec![user(Some("noto-emoji"))],
            copy: None,
        };
        assert!(answered(&used(vec![font(State::Active)]), NOT_ACTIVE));
        assert!(!answered(&used(vec![font(State::NotActive)]), NOT_ACTIVE));
        // another file whose path holds this one's
        for other in [
            "The font /usr/share/fonts/noto/NotoColorEmoji.ttf.bak is not active.",
            "The font /opt/usr/share/fonts/noto/NotoColorEmoji.ttf is not active.",
        ] {
            assert!(
                !answered(&used(vec![font(State::Active)]), other),
                "{other}"
            );
        }
    }

    #[test]
    fn a_missing_font_only_layers_name_is_answered_and_a_set_s_own_is_not() {
        let font = |layer: Option<&str>, named: &str| Font {
            path: None,
            named: named.to_owned(),
            state: State::Missing,
            users: vec![user(layer)],
            copy: None,
        };
        let family = "Symbols Nerd Font Mono";
        let named = format!("font:{family}");
        let plain = missing("cullet-mono", family, Named::ByName);
        let versioned = format!(
            "{} You can get the font from https://example.org.",
            missing_version("cullet-mono", family, "3.4.0", Named::ByName)
        );
        let layer = used(vec![font(Some("nerd-symbols"), &named)]);
        assert!(answered(&layer, &plain));
        assert!(answered(&layer, &versioned));
        let own = used(vec![font(None, &named)]);
        assert!(!answered(&own, &plain));
        assert!(!answered(&own, &versioned));
        // another set's line, and another font's, are not this font's
        let elsewhere = missing("jetbrains-mono", family, Named::ByName);
        assert!(!answered(&layer, &elsewhere));
        let longer = missing("cullet-mono", "Symbols Nerd Font Mono Extra", Named::ByName);
        assert!(!answered(&layer, &longer));
        // a layer's font named by its path
        let path = "/usr/share/fonts/misc/icons.bdf";
        let by_path = used(vec![font(Some("icons"), &format!("bdf:{path}"))]);
        assert!(answered(
            &by_path,
            &missing("cullet-mono", path, Named::ByPath)
        ));
    }
}
