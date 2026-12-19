//! What the Looks tab and the Fonts tab share about a font set's roles:
//! the roles a font can fill, which faces fit each, the font a tab hands
//! another to put into a font set, whether a font set ships with vtium,
//! and a font set's text read into the lines of its sources, its layers
//! and the set as a whole, so that a form can show an existing set and
//! write it back. [`change`] copies, renames and edits a font set, for
//! the Looks tab and the commands alike.
//!
//! The text font comes first, followed by its styles. Each further source takes the role its comment names, or the role its face suggests when the comment is absent. The form and the command line use the same source blocks to keep the lines of each unedited source together.
//!
//! References:
//! - ADR-1205 D6: the roles and their order, and, in its note of 2026-11-29, a proportional face in the text role.
//! - ADR-1204 D9: the sets vtium ships sit in the category folders of the font sets' directory.
//! - ADR-1403 D11, its note of 2026-11-29: Edit, Copy and Rename on a font set, and the Fonts tab's Add to a font set.

pub mod change;
pub mod roles;
pub mod words;

use std::path::{Path, PathBuf};

use crate::batch::{Change, Changes};
use crate::describe::{Face, Group};
use crate::found::Fonts;
use crate::ui::Shared;

/// A role a font fills in a font set, in the order vtium tries them. Box
/// drawing is not a place in that order, so it is not one of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SetRole {
    Text,
    Scripts,
    Symbols,
    Emoji,
    Fallback,
}

impl From<vtium_font::set::layer::Role> for SetRole {
    fn from(role: vtium_font::set::layer::Role) -> Self {
        use vtium_font::set::layer::Role;
        match role {
            Role::Script => Self::Scripts,
            Role::Symbols => Self::Symbols,
            Role::Emoji => Self::Emoji,
            Role::Fallback => Self::Fallback,
        }
    }
}

impl SetRole {
    /// Every role, in the order vtium tries them.
    pub const ALL: [SetRole; 5] = [
        SetRole::Text,
        SetRole::Scripts,
        SetRole::Symbols,
        SetRole::Emoji,
        SetRole::Fallback,
    ];
}

/// A drawing source as the console's key table spells it.
pub fn drawing_value(value: &str) -> Option<&'static str> {
    use vtium_settings::keys::{GLYPH_SOURCE, Kind};
    let Kind::Choice(values) = GLYPH_SOURCE.kind else {
        return None;
    };
    values.iter().copied().find(|&v| v == value.trim())
}

/// A range's setting in vtium.conf takes precedence over the setting
/// for all six ranges. Either one overrides the font set.
pub fn drawing_override(conf: &str, key: &str) -> Option<&'static str> {
    let named = |key| {
        vtium_settings::setting(conf, key)
            .as_deref()
            .and_then(drawing_value)
    };
    named(key).or_else(|| named(vtium_settings::keys::GLYPH_SOURCE.name))
}

/// The scripts a text font usually covers itself, so a font that covers
/// only these does not count as a font for the scripts.
pub const TEXT_SCRIPTS: [&str; 3] = ["Latin", "Greek", "Cyrillic"];

/// Whether a face's style names bold, and whether it names italic.
pub fn styled(face: &Face) -> (bool, bool) {
    let style = face.style.to_ascii_lowercase();
    (
        style.contains("bold"),
        style.contains("italic") || style.contains("oblique"),
    )
}

/// The text font needs an upright face. Any face can help with other characters.
pub fn fits(face: &Face, role: SetRole) -> bool {
    role != SetRole::Text || styled(face) == (false, false)
}

/// Whether the face's style or coverage suggests it for this role. The form offers these faces first.
///
/// References:
/// - ADR-1205 D6: the text font and the roles of the other fonts in the set.
pub fn suitable(face: &Face, role: SetRole) -> bool {
    match role {
        SetRole::Text => fits(face, role),
        SetRole::Scripts => face.scripts.iter().any(|s| !TEXT_SCRIPTS.contains(s)),
        SetRole::Symbols => face
            .groups
            .iter()
            .any(|g| matches!(g, Group::NerdFonts | Group::Powerline)),
        SetRole::Emoji => face.groups.contains(&Group::ColorEmoji),
        SetRole::Fallback => true,
    }
}

/// Whether a face is proportional, so its text looks uneven in the
/// console's grid of cells.
pub fn proportional(face: &Face) -> bool {
    !face.monospaced
}

/// A family's name with only its letters and digits, in lowercase, so
/// that `Cullet Mono` and `CulletMono` are one family.
pub fn squashed(family: &str) -> String {
    family
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// The face of a source, as the font helper described the font its
/// spelling names among `fonts`: a file by its path, or a family's
/// upright face, else its first face.
pub fn face_of<'a>(fonts: &'a Fonts, spelling: &str) -> Option<&'a Face> {
    let (kind, rest) = spelling.split_once(':')?;
    match kind {
        "font" => {
            let want = squashed(rest);
            let mut faces = fonts
                .files()
                .iter()
                .flat_map(|f| f.faces())
                .filter(|face| squashed(&face.family) == want);
            let first = faces.next()?;
            if styled(first) == (false, false) {
                return Some(first);
            }
            Some(
                faces
                    .find(|face| styled(face) == (false, false))
                    .unwrap_or(first),
            )
        }
        "file" | "bdf" | "hex" | "outline" => fonts.file(Path::new(rest))?.faces().first(),
        _ => None,
    }
}

/// The file to describe before Save copies it to the path in the set.
pub(crate) fn original<'a>(changes: &'a Changes, path: &'a Path) -> &'a Path {
    changes
        .installs()
        .find_map(|(from, to)| (to == path).then_some(from))
        .unwrap_or(path)
}

/// The draft for the font helper. A pending copy still lives at its
/// original path until Save. Only change the source line, keeping each
/// style, coverage rule and layer in its original order.
pub(crate) fn preview_text(text: &str, changes: &Changes) -> std::sync::Arc<str> {
    if changes.installs().next().is_none() {
        return text.into();
    }
    let parts = parts(text);
    let mut lines: Vec<_> = text.lines().map(str::to_owned).collect();
    for (block, at) in parts.blocks.iter().zip(&parts.at) {
        if let Block::Source { spelling, .. } = block
            && let Some(("file" | "bdf" | "hex" | "outline", path)) = spelling.split_once(':')
            && let from = original(changes, Path::new(path))
            && from != Path::new(path)
            && let Some(source) = crate::discover::source_of(from)
            && let Some(line) = at.first().and_then(|&i| lines.get_mut(i))
        {
            *line = format!("source={source}");
        }
    }
    lines.join("\n").into()
}

/// The face of a source in the draft, even when a home font still awaits Save.
pub fn draft_face<'a>(fonts: &'a Fonts, changes: &Changes, spelling: &str) -> Option<&'a Face> {
    if let Some(("file" | "bdf" | "hex" | "outline", path)) = spelling.split_once(':')
        && let Some((source, _)) = changes
            .installs()
            .find(|(_, target)| *target == Path::new(path))
    {
        return fonts.file(source)?.faces().first();
    }
    face_of(fonts, spelling)
}

/// Each active font's system path, faces and source spelling. A home font enters the list only when the draft both installs and activates its system copy.
///
/// References:
/// - ADR-1205 D4 and D5: only active fonts are offered, and Save checks the destination of each copy.
pub fn active_fonts<'a>(
    fonts: &'a Fonts,
    changes: &'a Changes,
) -> Vec<(&'a Path, &'a [Face], String)> {
    fonts
        .files()
        .iter()
        .filter_map(|f| {
            let r = &f.resource;
            if r.hidden {
                return None;
            }
            let path = if r.own {
                let target = changes.install_of(f.path())?;
                if changes.get(target) != Some(Change::Activate) || fonts.file(target).is_some() {
                    return None;
                }
                target
            } else {
                if r.trust.is_err() || !r.active(changes) {
                    return None;
                }
                f.path()
            };
            let file = fonts.file(original(changes, path))?;
            Some((path, file.faces(), crate::discover::source_of(path)?))
        })
        .collect()
}

/// The role a source of an existing font set fills, from the face the
/// font helper described for it: the emoji for a color emoji face, the
/// symbols for a Nerd Fonts or Powerline face, the scripts for a face
/// that covers a script beyond Latin, Greek and Cyrillic, and the
/// fallback for any other face, or where no face is known.
pub fn role_of(face: Option<&Face>) -> SetRole {
    let Some(face) = face else {
        return SetRole::Fallback;
    };
    [SetRole::Emoji, SetRole::Symbols, SetRole::Scripts]
        .into_iter()
        .find(|r| suitable(face, *r))
        .unwrap_or(SetRole::Fallback)
}

/// The console ignores these comments, so the role never changes a font's coverage.
const TAGS: [(SetRole, &str); 4] = [
    (SetRole::Scripts, "role=scripts"),
    (SetRole::Symbols, "role=symbols"),
    (SetRole::Emoji, "role=emoji"),
    (SetRole::Fallback, "role=fallback"),
];

/// The first regular source gives the text font. Each further source names its role so that a new description of its face cannot change the choice.
pub fn tagged_source(spelling: &str, role: SetRole) -> String {
    if let Some((_, tag)) = TAGS.iter().find(|(r, _)| *r == role) {
        return format!("source={spelling} # {tag}");
    }
    format!("source={spelling}")
}

/// A font that one tab hands another to put into a font set: the font
/// set, `None` for a new one; the role; and the font file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToFontSet {
    pub set: Option<String>,
    pub role: SetRole,
    pub path: PathBuf,
}

/// A standalone copy of a compiled look's first font and its stack.
/// Turn the helper's layer boundaries into role comments on the sources
/// they enclose. A catalog file of the same name can have different fonts.
///
/// References:
/// - ADR-1204 D16: the built-in looks read their own sources.
/// - ADR-1403 D11: editing the roles of a built-in look makes a copy.
pub fn compiled(look: vtium_settings::looks::BuiltinLook) -> Option<String> {
    use vtium_font::set::layer;
    use vtium_settings::looks::TextFont;

    let font = crate::look::chain(look).first()?.font;
    if font == TextFont::Builtin {
        return Some(format!(
            "source=builtin:{}\n",
            vtium_font::set::own::SET_NAME
        ));
    }
    let set = look.expanded(font)?;
    let mut out = String::new();
    for (line, origin) in set.text.lines().zip(layer::lines(&set.text)) {
        if line.trim_start().starts_with("layer=") {
            continue;
        }
        if let layer::Line::Layer { name, .. } = origin
            && let Some(value) = line.trim_start().strip_prefix("source=")
        {
            let placed = set.placed.iter().find(|p| p.name == name)?;
            out.push_str(&tagged_source(value, placed.role.into()));
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    Some(out)
}

/// The font sets' directory, as the loop last read the machine, and
/// before its first read, as the command line named it at start, so the
/// first frames say of each set what the later ones say. `None` where
/// there is no such directory, as on a fixture with none.
pub fn frits_dir(shared: &Shared) -> Option<&Path> {
    match shared.fonts.reads() {
        Some(reads) => reads.frits.as_deref(),
        None => shared.found.places.as_ref()?.frits.as_deref(),
    }
}

/// Whether the font set `name` ships with vtium: a set in a category
/// folder of the font sets' directory, which vtium-config never edits,
/// renames or removes, and of whose name it installs no set of its own.
/// The question looks at a few files of one folder, so a tab asks it when
/// the person acts on a font set or opens a list of font sets, and keeps
/// the answer for as long as that is open, never asking it on each frame.
///
/// References:
/// - ADR-1204 D9: the category folders, and a name unique across them.
pub fn ships(shared: &Shared, name: &str) -> bool {
    change::Sets::of(shared).ships(name)
}

/// The role each layer of the font sets' directory fills, by its name,
/// from its `role=` line. It reads the layers' folder, a few small files,
/// so a tab asks it only when the person acts on one font set.
pub fn layer_roles(shared: &Shared) -> Vec<(String, SetRole)> {
    frits_dir(shared).map(layer_roles_in).unwrap_or_default()
}

/// The role each layer of the font sets' directory `frits` fills, by its
/// name, from its `role=` line.
pub fn layer_roles_in(frits: &Path) -> Vec<(String, SetRole)> {
    crate::fontlist::layers(frits)
        .into_iter()
        .map(|(name, role)| (name, role.into()))
        .collect()
}

/// One block of a font set's text: a source with the lines that describe
/// it, or a layer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    /// A `source=` line and the lines after it that describe the source.
    Source {
        /// What the `source=` line names, as in `font:Nimbus Roman`.
        spelling: String,
        /// The role the source line names, if any.
        role: Option<SetRole>,
        /// Whether a `style=` line gives the source a style other than
        /// regular, so it is a bold or italic face of the text font.
        styled: bool,
        /// The `source=` line and the lines that describe it, in order.
        lines: Vec<String>,
    },
    /// A `layer=` line, by the layer's name.
    Layer(String),
}

/// A font set's text read into its parts: the lines of the set as a
/// whole, its sources and layers in order, and where box drawing comes
/// from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    /// Each line that applies to the whole set, such as `size=` or
    /// `license=`, apart from `name=` and `glyph-source-box=`.
    pub set_lines: Vec<String>,
    pub blocks: Vec<Block>,
    /// The lines of each of [`Parts::blocks`], by their places among the
    /// text's lines counted from 0, so a change to one block can keep
    /// every other line of the text as it is.
    pub at: Vec<Vec<usize>>,
    /// The value of the `glyph-source-box=` line, where the set has one.
    pub boxes: Option<String>,
}

/// The keys of a source's lines that describe the source before them.
const SOURCE_KEYS: [&str; 11] = [
    "unimap",
    "cover",
    "cp-size",
    "script-source",
    "strike",
    "version",
    "check",
    "sha256",
    "url",
    "style",
    "fit",
];

/// A font set's text read into its parts. Only comments that name a role stay.
/// A line that describes a source stays with the source above
/// it, `render=` among them; a key of the whole set goes to
/// [`Parts::set_lines`] wherever it stands, since the set's keys apply to
/// every source. A line before the first source that describes a source
/// is kept with the set's lines, so nothing the text holds is lost.
pub fn parts(text: &str) -> Parts {
    let mut out = Parts::default();
    for (at, raw) in text.lines().enumerate() {
        let (body, comment) = raw.split_once('#').unwrap_or((raw, ""));
        let Some((key, value)) = body.split_once('=') else {
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        let line = format!("{key}={value}");
        let block = match key {
            "name" => None,
            "glyph-source-box" => {
                out.boxes = Some(value.to_owned());
                None
            }
            "layer" => Some(Block::Layer(value.to_owned())),
            "source" => {
                let role = TAGS
                    .iter()
                    .find(|(_, tag)| *tag == comment.trim())
                    .map(|(role, _)| *role);
                let line = if role.is_some() {
                    format!("{line} # {}", comment.trim())
                } else {
                    line
                };
                Some(Block::Source {
                    spelling: value.to_owned(),
                    role,
                    styled: false,
                    lines: vec![line],
                })
            }
            _ if SOURCE_KEYS.contains(&key) || key == "render" => {
                match (out.blocks.last_mut(), out.at.last_mut()) {
                    (Some(Block::Source { styled, lines, .. }), Some(lines_at)) => {
                        if key == "style" && value != "regular" {
                            *styled = true;
                        }
                        lines.push(line);
                        lines_at.push(at);
                    }
                    _ => out.set_lines.push(line),
                }
                None
            }
            _ => {
                out.set_lines.push(line);
                None
            }
        };
        if let Some(block) = block {
            out.blocks.push(block);
            out.at.push(vec![at]);
        }
    }
    out
}

/// `text`, a font set's text, with its `name=` line naming `name`: the
/// first such line changed, or a line added at the top where it has none.
/// Every other line stays as it is, comments and all.
pub fn renamed(text: &str, name: &str) -> String {
    let mut done = false;
    let mut out = String::new();
    for line in text.lines() {
        let key = line.split('#').next().unwrap_or_default();
        let is_name = key.split_once('=').is_some_and(|(k, _)| k.trim() == "name");
        if is_name && !done {
            out.push_str(&format!("name={name}\n"));
            done = true;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    if done {
        out
    } else {
        format!("name={name}\n{out}")
    }
}

#[cfg(test)]
#[expect(clippy::indexing_slicing, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    #[test]
    fn a_source_keeps_the_lines_that_describe_it_and_the_set_keeps_its_own() {
        let p = parts(
            "# a comment\nname=x\nsize=12\nsource=font:A\nurl=https://a\nsource=font:A Bold\nstyle=bold\nlicense=OFL-1.1\nlayer=unifont\nglyph-source-box=font\n",
        );
        assert_eq!(p.set_lines, ["size=12", "license=OFL-1.1"]);
        assert_eq!(p.boxes.as_deref(), Some("font"));
        assert_eq!(p.blocks.len(), 3);
        assert_eq!(
            p.blocks[0],
            Block::Source {
                spelling: "font:A".to_owned(),
                role: None,
                styled: false,
                lines: vec!["source=font:A".to_owned(), "url=https://a".to_owned()],
            }
        );
        assert!(matches!(&p.blocks[1], Block::Source { styled: true, .. }));
        assert_eq!(p.blocks[2], Block::Layer("unifont".to_owned()));
        assert_eq!(p.at, [vec![3, 4], vec![5, 6], vec![8]]);
    }

    #[test]
    fn a_rename_changes_only_the_name_line() {
        assert_eq!(
            renamed("# head\nname=old\nsource=font:A\n", "new"),
            "# head\nname=new\nsource=font:A\n"
        );
        assert_eq!(
            renamed("source=font:A\n", "new"),
            "name=new\nsource=font:A\n"
        );
    }
}
