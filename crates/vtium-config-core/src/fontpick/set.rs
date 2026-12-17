//! The font set a pick gives a look: a set that already holds the font,
//! or one that vtium-config makes, named for the font.
//!
//! References:
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, decision 3: a pick reuses a set whose text font is the picked font and whose fonts are all installed, a catalog set included, and makes one only when none fits.
//! - ADR-1204 D6: the layers a set made from one font takes, each where its fonts are installed.
//! - ADR-1204 D7: a Nerd Fonts build's `check=` line, which tells it from the plain font.
//! - ADR-1204 D10: a set says where every glyph comes from.

use std::path::Path;

use crate::fontset::change::Sets;
use crate::fontset::{Block, parts};
use crate::outline::family_key;

use super::names::Family;
use super::words;

/// The icon a Nerd Fonts build's `check=` line names: the Powerline
/// arrow, which every Nerd Fonts build holds.
pub const NERD_CHECK: &str = "U+E0B0";

/// The layers a set made from one font takes, in a set's order: the
/// symbols, unless the font holds Nerd Fonts' icons itself, then the
/// emoji and the fallback.
pub fn layers_for(family: &Family) -> Vec<&'static str> {
    let mut out = Vec::new();
    if !family.nerd {
        out.push("nerd-symbols");
    }
    out.extend(["noto-emoji", "unifont"]);
    out
}

/// The `source=` spelling of each source of the font set or layer
/// `text`, in its order.
pub fn sources(text: &str) -> Vec<String> {
    parts(text)
        .blocks
        .into_iter()
        .filter_map(|b| match b {
            Block::Source { spelling, .. } => Some(spelling),
            Block::Layer(_) => None,
        })
        .collect()
}

/// Whether the source spelled `spelling` names the font `family`: a
/// `font:` source by the family's full name, a file of the family by its
/// path, or a kbd console font by its name.
pub fn names_family(spelling: &str, family: &Family) -> bool {
    let Some((kind, rest)) = spelling.split_once(':') else {
        return false;
    };
    match kind {
        "font" => !family.kbd && family_key(rest) == family_key(&family.font),
        "file" | "bdf" | "hex" | "outline" => family.files.iter().any(|p| p.as_os_str() == rest),
        "kbd" => family.kbd && rest == family.font,
        _ => false,
    }
}

/// The font set of `sets` that a pick of `family` reuses: one whose text
/// font, its first source, is the font, and each of whose own sources
/// `found` finds installed. A set of the person's own comes before one
/// that ships with vtium, each by name. A set the document removes is
/// none.
pub fn fitting(sets: &Sets<'_>, family: &Family, found: &dyn Fn(&str) -> bool) -> Option<String> {
    let mut names = sets.names();
    names.sort_by_key(|n| sets.ships(n));
    names.into_iter().find(|name| {
        if sets.removed(name) {
            return false;
        }
        let Some(text) = sets.text(name).and_then(|b| std::str::from_utf8(b).ok()) else {
            return false;
        };
        let spellings = sources(text);
        spellings
            .first()
            .is_some_and(|first| names_family(first, family))
            && spellings.iter().all(|s| found(s))
    })
}

/// The name of a set made for the font `name`: its letters and digits in
/// lowercase, with a `-` for each run of anything else, as in
/// `cascadia-code-nf`.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-');
    if out.is_empty() {
        "font".to_owned()
    } else {
        out.to_owned()
    }
}

/// The text of the font set `name` that a pick makes for `family`, whose
/// text font `spelling` names, with the layers `layers`: a comment that
/// says where the set came from, the font, a `check=` line for a Nerd
/// Fonts build, then each layer.
pub fn made_text(name: &str, family: &Family, spelling: &str, layers: &[&str]) -> String {
    let mut text = format!("{}\nname={name}\n", words::made_for(name, &family.name));
    text.push_str(&format!("source={spelling}\n"));
    if family.nerd {
        text.push_str(&format!("check={NERD_CHECK}\n"));
    }
    for layer in layers {
        text.push_str(&format!("layer={layer}\n"));
    }
    text
}

/// Whether the font set `text`, named `name`, is one that a pick made:
/// its first line is the comment [`made_text`] writes.
pub fn made_by_pick(name: &str, text: &str) -> bool {
    let start = words::made_for(name, "");
    text.lines().next().is_some_and(|l| l.starts_with(&start))
}

/// The `source=` spelling of the text font of a set made for `family`,
/// whose first file `regular` is: a kbd console font by its name, an
/// outline font by its family's full name, as a `font:` source finds it,
/// and a bitmap font by its file, since a `font:` source finds no bitmap
/// font.
pub fn spelling(family: &Family, regular: &Path) -> Option<String> {
    if family.kbd {
        return Some(format!("kbd:{}", family.font));
    }
    let by_file = crate::discover::source_of(regular)?;
    Some(if by_file.starts_with("outline:") {
        format!("font:{}", family.font)
    } else {
        by_file
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn cascadia(nerd: bool) -> Family {
        Family {
            name: "Cascadia Code NF".to_owned(),
            font: "Cascadia Code NF".to_owned(),
            files: vec![PathBuf::from("/f/CascadiaCodeNF.ttf")],
            keys: vec![family_key("Cascadia Code NF")],
            nerd,
            kbd: false,
            variants: Vec::new(),
        }
    }

    #[test]
    fn a_made_set_is_named_for_the_font() {
        assert_eq!(slug("Cascadia Code NF"), "cascadia-code-nf");
        assert_eq!(slug("  Fira_Code  "), "fira-code");
        assert_eq!(slug("…"), "font");
    }

    // A Nerd Fonts build takes no symbols layer and gets a check= line;
    // another font takes the symbols layer and no check= line.
    #[test]
    fn a_nerd_fonts_build_takes_a_check_line_and_no_symbols_layer() {
        let nerd = cascadia(true);
        let text = made_text("c", &nerd, "font:Cascadia Code NF", &layers_for(&nerd));
        assert!(text.contains("check=U+E0B0\n"), "{text}");
        assert!(!text.contains("nerd-symbols"), "{text}");
        assert!(made_by_pick("c", &text));
        let plain = cascadia(false);
        let text = made_text("c", &plain, "font:Cascadia Code NF", &layers_for(&plain));
        assert!(!text.contains("check="), "{text}");
        assert!(
            text.contains("layer=nerd-symbols\nlayer=noto-emoji\nlayer=unifont\n"),
            "{text}"
        );
    }

    #[test]
    fn a_source_names_the_family_by_its_name_or_its_file() {
        let family = cascadia(false);
        assert!(names_family("font:cascadia code nf", &family));
        assert!(names_family("outline:/f/CascadiaCodeNF.ttf", &family));
        assert!(!names_family("font:Cascadia Mono NF", &family));
        assert!(!names_family("kbd:Cascadia Code NF", &family));
    }

    #[test]
    fn an_outline_font_is_named_by_its_family_and_a_bitmap_font_by_its_file() {
        let family = cascadia(false);
        assert_eq!(
            spelling(&family, &PathBuf::from("/f/CascadiaCodeNF.ttf")).as_deref(),
            Some("font:Cascadia Code NF")
        );
        assert_eq!(
            spelling(&family, &PathBuf::from("/f/x.bdf")).as_deref(),
            Some("bdf:/f/x.bdf")
        );
    }
}
