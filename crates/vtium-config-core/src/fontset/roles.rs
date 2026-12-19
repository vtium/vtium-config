//! The roles a font set's sources and layers fill, as the Looks tab's
//! font set form reads them and as `vtium-config edit-frit` reads them,
//! and the change `edit-frit` makes to the fonts of the roles it names.
//!
//! The first regular source is the text font. Each styled source after it supplies a text style. Further sources take their roles from comments or, where the comment is absent, from the faces the font helper describes. A layer takes the role its own file names. Scripts can have several fonts. A second font in another role stays in the set even when the form has no place to show it.
//!
//! `edit-frit` changes only the roles it names. Each line of the set it
//! does not change stays as it is, comments and the lines that describe
//! another source among them. A role whose font is the one named keeps
//! its lines, so naming the font a role has already changes nothing. A
//! role the set lacks goes in before the first role after it in vtium's
//! order. A font is named by an active font file, as the form offers
//! only active fonts: by its path, as a `source=` line names it or bare,
//! or by its family. The text role takes a font built into vtium too.
//!
//! References:
//! - ADR-1205 D6: the roles and their order, and, in its note of 2026-11-29, a role read from each source's face.
//! - ADR-1205 D4: only active fonts are offered.
//! - ADR-1403 D11, its note of 2026-11-29: Edit on a font set, which `edit-frit` makes from the command line.
//! - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): every action has a command, and both run the same code.

use std::path::Path;

use super::{Block, Parts, SetRole, squashed, styled, suitable, tagged_source, words};
use crate::describe::Face;

/// A style of the text font's faces besides its upright one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Bold,
    Italic,
    BoldItalic,
}

impl Style {
    /// The same three styles the family picker activates. A weight
    /// such as SemiBold never stands in for Bold.
    pub fn of_face(face: &Face) -> Option<Style> {
        match crate::fontpick::names::slot(&face.style)? {
            1 => Some(Style::Bold),
            2 => Some(Style::Italic),
            3 => Some(Style::BoldItalic),
            _ => None,
        }
    }

    /// The style as a `style=` line names it.
    pub const fn name(self) -> &'static str {
        match self {
            Style::Bold => "bold",
            Style::Italic => "italic",
            Style::BoldItalic => "bold-italic",
        }
    }

    /// The style a styled source's `style=` line gives it.
    pub fn of(lines: &[String]) -> Style {
        match lines.iter().find_map(|l| l.strip_prefix("style=")) {
            Some("bold") => Style::Bold,
            Some("italic") => Style::Italic,
            _ => Style::BoldItalic,
        }
    }

    /// Whether a face of this style is bold, and whether it is italic, as
    /// [`styled`] says it of a face.
    pub const fn flags(self) -> (bool, bool) {
        match self {
            Style::Bold => (true, false),
            Style::Italic => (false, true),
            Style::BoldItalic => (true, true),
        }
    }
}

/// Where a source or a layer of a font set stands among the roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The font of a role.
    Role(SetRole),
    /// A face of the text font in a style other than upright.
    Styled(Style),
    /// A font of a role that holds one already, or a styled source before
    /// any text font: the set keeps it, and no role shows it.
    Extra,
}

impl Place {
    /// The place's rank in vtium's order of the roles, with the text
    /// font's styled faces after it; `None` for a font no role shows.
    fn rank(self) -> Option<u8> {
        Some(match self {
            Place::Role(SetRole::Text) => 0,
            Place::Styled(Style::Bold) => 1,
            Place::Styled(Style::Italic) => 2,
            Place::Styled(Style::BoldItalic) => 3,
            Place::Role(SetRole::Scripts) => 4,
            Place::Role(SetRole::Symbols) => 5,
            Place::Role(SetRole::Emoji) => 6,
            Place::Role(SetRole::Fallback) => 7,
            Place::Extra => return None,
        })
    }
}

/// The place of each of `blocks`, a font set's sources and layers in
/// order. `role_of` gives the role a source fits by its spelling, from
/// the face the font helper described for it, and `layer_role` the role
/// a layer's `role=` line names.
pub fn places(
    blocks: &[Block],
    role_of: impl Fn(&str) -> SetRole,
    layer_role: impl Fn(&str) -> SetRole,
) -> Vec<Place> {
    // The first regular source supplies text. Reserve the roles named on later sources so a missing font description cannot redirect an edit.
    let reserved: Vec<_> = blocks
        .iter()
        .filter_map(|block| match block {
            Block::Source {
                role,
                styled: false,
                ..
            } => Some(*role),
            _ => None,
        })
        .skip(1)
        .flatten()
        .collect();
    let mut held: Vec<SetRole> = Vec::new();
    let mut out = Vec::with_capacity(blocks.len());
    for block in blocks {
        let role = match block {
            // A group of explicitly tagged sources can include several
            // faces and coverage ranges, such as the default look's icons.
            Block::Source {
                role: Some(role), ..
            } if held.contains(&SetRole::Text) => {
                out.push(Place::Role(*role));
                continue;
            }
            Block::Source {
                styled: true,
                lines,
                ..
            } => {
                out.push(if held.contains(&SetRole::Text) {
                    Place::Styled(Style::of(lines))
                } else {
                    Place::Extra
                });
                continue;
            }
            Block::Source { .. } if !held.contains(&SetRole::Text) => SetRole::Text,
            Block::Source { spelling, .. } => role_of(spelling),
            Block::Layer(name) => layer_role(name),
        };
        if role != SetRole::Scripts && (held.contains(&role) || reserved.contains(&role)) {
            out.push(Place::Extra);
        } else {
            held.push(role);
            out.push(Place::Role(role));
        }
    }
    out
}

/// What `edit-frit` changes in a font set: the fonts of the roles it
/// names, each by its `source=` spelling, and the lines of the whole set
/// it names, such as `size=`. A role it does not name stays as it is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoleFonts {
    /// Each role named, with its fonts: one for a role but the scripts,
    /// which take any number, and none to leave the role empty.
    pub roles: Vec<(Place, Vec<String>)>,
    /// Each line of the whole set named, by its key, with its value.
    pub lines: Vec<(&'static str, String)>,
}

/// The font set's text `text`, read into `parts` whose blocks stand at
/// `places`, with the fonts and lines of `fonts` in place of the set's
/// own for the roles and keys it names. Every other line stays as it is.
pub(super) fn edited(text: &str, parts: &Parts, places: &[Place], fonts: &RoleFonts) -> String {
    let mut blocks = Vec::new();
    for (place, spellings) in &fonts.roles {
        let source = |s: &str| match place {
            Place::Role(role) => vec![tagged_source(s, *role)],
            Place::Styled(style) => {
                vec![format!("source={s}"), format!("style={}", style.name())]
            }
            Place::Extra => Vec::new(),
        };
        // The command names only fonts. A matching spelling keeps the source's other settings.
        let before: Vec<_> = parts
            .blocks
            .iter()
            .zip(places)
            .filter(|(_, p)| *p == place)
            .map(|(block, _)| match block {
                Block::Source { spelling, .. } => source(spelling),
                Block::Layer(layer) => vec![format!("layer={layer}")],
            })
            .collect();
        let now: Vec<_> = spellings.iter().map(|s| source(s)).collect();
        blocks.extend(block_edits(*place, &before, &now));
    }
    edited_blocks(text, parts, places, blocks, &fonts.lines)
}

fn holding(places: &[Place], place: Place) -> Vec<usize> {
    places
        .iter()
        .enumerate()
        .filter_map(|(i, p)| (*p == place).then_some(i))
        .collect()
}

/// The blocks to replace among those of one role, and the lines to put in their place.
pub struct BlockEdit {
    place: Place,
    old: std::ops::Range<usize>,
    lines: Vec<String>,
}

/// Each script has its own choice. A script that stays must keep its place among the other roles, since source order decides which font supplies a glyph. Other fields have one choice that can span several blocks.
pub fn block_edits(place: Place, before: &[Vec<String>], now: &[Vec<String>]) -> Vec<BlockEdit> {
    if before.iter().flatten().eq(now.iter().flatten()) {
        return Vec::new();
    }
    if place == Place::Role(SetRole::Scripts) {
        return crate::versions::diff::regions(before, now)
            .into_iter()
            .map(|change| BlockEdit {
                place,
                old: change.old,
                lines: now.get(change.new).unwrap_or_default().concat(),
            })
            .collect();
    }
    vec![BlockEdit {
        place,
        old: 0..before.len(),
        lines: now.concat(),
    }]
}

/// Replace only the changed blocks and keys in the original text. An empty drawing choice restores the default for its range.
pub fn edited_blocks(
    text: &str,
    parts: &Parts,
    places: &[Place],
    mut blocks: Vec<BlockEdit>,
    choices: &[(&'static str, String)],
) -> String {
    let lines: Vec<&str> = text.lines().collect();
    // what each line of the text becomes, what goes before it, and what
    // goes after the last line
    let mut kept: Vec<Vec<String>> = lines.iter().map(|l| vec![(*l).to_owned()]).collect();
    let mut before: Vec<Vec<String>> = vec![Vec::new(); lines.len()];
    let mut tail: Vec<String> = Vec::new();
    let mut put_before = |at: usize, new: Vec<String>| match before.get_mut(at) {
        Some(b) => b.extend(new),
        None => tail.extend(new),
    };
    // Whole-set settings precede any sources inserted at the same line.
    for (key, value) in choices {
        let in_block = |at: usize| parts.at.iter().any(|b| b.contains(&at));
        let found: Vec<(usize, &str)> = lines
            .iter()
            .enumerate()
            .filter(|(at, line)| !in_block(*at) && key_of(line) == Some(*key))
            .map(|(at, line)| (at, *line))
            .collect();
        if key.starts_with("glyph-source-") && value.is_empty() {
            for (at, _) in found {
                if let Some(k) = kept.get_mut(at) {
                    k.clear();
                }
            }
            continue;
        }
        let line = format!("{key}={value}");
        match found.split_last() {
            Some(((_, last), _)) if value_of(last) == Some(value.as_str()) => {}
            Some(((last, _), earlier)) => {
                for (at, _) in earlier {
                    if let Some(k) = kept.get_mut(*at) {
                        k.clear();
                    }
                }
                if let Some(k) = kept.get_mut(*last) {
                    *k = vec![line];
                }
            }
            None => {
                let name = lines.iter().position(|l| key_of(l) == Some("name"));
                put_before(name.map_or(0, |n| n + 1), vec![line]);
            }
        }
    }
    // roles that go in at one line go in vtium's order
    blocks.sort_by_key(|edit| edit.place.rank());
    for edit in blocks {
        let held = holding(places, edit.place);
        let at = held
            .get(edit.old.start)
            .and_then(|b| parts.at.get(*b)?.first().copied())
            .or_else(|| {
                held.last()
                    .and_then(|b| parts.at.get(*b)?.last())
                    .map(|last| last + 1)
            })
            .unwrap_or_else(|| insert_at(parts, places, edit.place, lines.len()));
        let removed = held.get(edit.old).unwrap_or_default();
        for line in removed.iter().filter_map(|b| parts.at.get(*b)).flatten() {
            if let Some(k) = kept.get_mut(*line) {
                k.clear();
            }
        }
        put_before(at, edit.lines);
    }
    let mut out = String::new();
    for (b, k) in before.iter().zip(&kept) {
        for line in b.iter().chain(k) {
            out.push_str(line);
            out.push('\n');
        }
    }
    for line in tail {
        out.push_str(&line);
        out.push('\n');
    }
    out
}

/// The line before which a role at `place`, which the set lacks, goes:
/// the line after the last block whose role comes before it in vtium's
/// order, else the first line of the first block a role shows, else
/// `end`, after the text's last line.
fn insert_at(parts: &Parts, places: &[Place], place: Place, end: usize) -> usize {
    let rank = place.rank();
    let last_before = places
        .iter()
        .rposition(|p| p.rank().is_some_and(|r| Some(r) < rank))
        .and_then(|b| parts.at.get(b)?.iter().max());
    if let Some(last) = last_before {
        return last + 1;
    }
    places
        .iter()
        .position(|p| p.rank().is_some())
        .and_then(|b| parts.at.get(b)?.first())
        .copied()
        .unwrap_or(end)
}

/// The key of a set's line, `None` for a comment or a blank line.
fn key_of(line: &str) -> Option<&str> {
    let body = line.split('#').next().unwrap_or_default();
    body.split_once('=').map(|(k, _)| k.trim())
}

/// The value of a set's line.
fn value_of(line: &str) -> Option<&str> {
    let body = line.split('#').next().unwrap_or_default();
    body.split_once('=').map(|(_, v)| v.trim())
}

/// The `source=` spelling of the active font that `typed` names for
/// `place`, as the font set form offers the fonts of `active`: a font
/// file by its path, bare or as a `source=` line names it, or a family,
/// whose file with a face that fits the place is taken first. For the
/// text font, a font of `built_in`, the fonts built into vtium, too. Or
/// why not: no active font has that name, or a built-in font is named for
/// another role.
pub fn spelling(
    typed: &str,
    place: Place,
    active: &[(&Path, &[Face], String)],
    built_in: &[&str],
) -> Result<String, String> {
    let (kind, rest) = match typed.split_once(':') {
        Some((kind, rest)) if KINDS.contains(&kind) => (Some(kind), rest),
        _ => (None, typed),
    };
    let built = match kind {
        Some("builtin") => Some(rest),
        None if built_in.contains(&typed) => Some(typed),
        _ => None,
    };
    if let Some(name) = built {
        return match (place, built_in.contains(&name)) {
            (Place::Role(SetRole::Text), true) => Ok(format!("builtin:{name}")),
            (_, true) => Err(words::BUILT_IN_TEXT_ONLY.to_owned()),
            (_, false) => Err(words::not_active(typed)),
        };
    }
    let path = match kind {
        Some("file" | "bdf" | "hex" | "outline") => Some(rest),
        None if typed.starts_with('/') => Some(typed),
        _ => None,
    };
    if let Some(path) = path {
        return active
            .iter()
            .find(|(p, _, _)| *p == Path::new(path))
            .map(|(_, _, s)| s.clone())
            .ok_or_else(|| words::not_active(typed));
    }
    if kind.is_some_and(|k| k != "font") {
        return Err(words::not_active(typed));
    }
    let family = squashed(rest);
    let of_family = |face: &Face| squashed(&face.family) == family;
    let fit = |face: &Face| match place {
        Place::Role(SetRole::Text) => styled(face) == (false, false),
        Place::Role(role) => suitable(face, role),
        Place::Styled(style) => styled(face) == style.flags(),
        Place::Extra => true,
    };
    let mut files = active
        .iter()
        .filter(|(_, faces, _)| faces.iter().any(of_family));
    let first = files.clone().next();
    files
        .find(|(_, faces, _)| faces.iter().any(|f| of_family(f) && fit(f)))
        .or(first)
        .map(|(_, _, s)| s.clone())
        .ok_or_else(|| words::not_active(typed))
}

/// The kinds a `source=` line's spelling starts with.
const KINDS: [&str; 8] = [
    "font", "kbd", "file", "bdf", "hex", "outline", "console", "builtin",
];

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;
    use crate::fontset::{fits, parts};

    /// The places of `text`'s blocks, where the source `font:Emoji` fits
    /// the emoji and every other source the fallback, and each layer is a
    /// fallback.
    fn placed(text: &str) -> (Parts, Vec<Place>) {
        let p = parts(text);
        let role_of = |s: &str| {
            if s == "font:Emoji" {
                SetRole::Emoji
            } else {
                SetRole::Fallback
            }
        };
        let places = places(&p.blocks, role_of, |_| SetRole::Fallback);
        (p, places)
    }

    fn edit(text: &str, roles: &[(Place, &[&str])], lines: &[(&'static str, &str)]) -> String {
        let (p, places) = placed(text);
        let fonts = RoleFonts {
            roles: roles
                .iter()
                .map(|(place, s)| (*place, s.iter().map(|s| (*s).to_owned()).collect()))
                .collect(),
            lines: lines.iter().map(|(k, v)| (*k, (*v).to_owned())).collect(),
        };
        edited(text, &p, &places, &fonts)
    }

    const SET: &str = "# mine\nname=mine\nsize=12\nsource=font:A\nurl=https://a\nsource=font:A Bold\nstyle=bold\n# the fallback\nsource=font:F\ncover=U+0000-U+FFFF\nlayer=unifont\n";

    #[test]
    fn the_roles_follow_the_order_and_the_faces() {
        let (_, places) = placed(SET);
        assert_eq!(
            places,
            [
                Place::Role(SetRole::Text),
                Place::Styled(Style::Bold),
                Place::Role(SetRole::Fallback),
                Place::Extra,
            ]
        );
        let (_, places) = placed("source=font:A\nstyle=italic\nsource=font:B\n");
        assert_eq!(places, [Place::Extra, Place::Role(SetRole::Text)]);
    }

    // a role named takes the font named, and every other line stays,
    // the other roles' `url=`, `style=` and `cover=` lines among them
    #[test]
    fn an_edit_changes_only_the_roles_it_names() {
        let text = Place::Role(SetRole::Text);
        assert_eq!(
            edit(SET, &[(text, &["bdf:/t.bdf"])], &[]),
            "# mine\nname=mine\nsize=12\nsource=bdf:/t.bdf\nsource=font:A Bold\nstyle=bold\n# the fallback\nsource=font:F\ncover=U+0000-U+FFFF\nlayer=unifont\n"
        );
        let fallback = Place::Role(SetRole::Fallback);
        assert_eq!(
            edit(SET, &[(fallback, &["font:G"])], &[]),
            "# mine\nname=mine\nsize=12\nsource=font:A\nurl=https://a\nsource=font:A Bold\nstyle=bold\n# the fallback\nsource=font:G # role=fallback\nlayer=unifont\n"
        );
        assert_eq!(
            edit(SET, &[(Place::Styled(Style::Bold), &[])], &[]),
            "# mine\nname=mine\nsize=12\nsource=font:A\nurl=https://a\n# the fallback\nsource=font:F\ncover=U+0000-U+FFFF\nlayer=unifont\n"
        );
    }

    // a role the set lacks goes in before the first role after it, and a
    // line of the whole set it lacks goes in after the name
    #[test]
    fn an_edit_adds_a_role_and_a_line_in_their_places() {
        assert_eq!(
            edit(
                SET,
                &[
                    (Place::Role(SetRole::Emoji), &["font:Emoji"]),
                    (Place::Styled(Style::Italic), &["font:A Italic"]),
                ],
                &[("cell", "8x16")]
            ),
            "# mine\nname=mine\ncell=8x16\nsize=12\nsource=font:A\nurl=https://a\nsource=font:A Bold\nstyle=bold\nsource=font:A Italic\nstyle=italic\nsource=font:Emoji # role=emoji\n# the fallback\nsource=font:F\ncover=U+0000-U+FFFF\nlayer=unifont\n"
        );
        assert_eq!(
            edit(
                "name=x\n",
                &[(Place::Role(SetRole::Text), &["font:A"])],
                &[]
            ),
            "name=x\nsource=font:A\n"
        );
    }

    // the font a role has, or the value a line has, changes nothing
    #[test]
    fn an_edit_to_what_the_set_has_already_changes_nothing() {
        let text = Place::Role(SetRole::Text);
        assert_eq!(edit(SET, &[(text, &["font:A"])], &[("size", "12")]), SET);
        assert_eq!(
            edit(SET, &[], &[("size", "14")]),
            SET.replace("size=12", "size=14")
        );
    }

    fn face(family: &str, style: &str) -> Face {
        Face {
            family: family.to_owned(),
            style: style.to_owned(),
            version: None,
            outline: false,
            monospaced: true,
            scripts: vec!["Latin"],
            groups: Vec::new(),
            strikes: Vec::new(),
            codepoints: 95,
            coverage: vec![(0x20, 0x7e)],
            coverage_cut: false,
        }
    }

    #[test]
    fn every_active_face_can_fill_a_secondary_role() {
        let plain = face("Plain", "Regular");
        for role in SetRole::ALL {
            assert!(fits(&plain, role), "{role:?}");
        }
        assert_eq!(super::super::role_of(Some(&plain)), SetRole::Fallback);
        assert!(!fits(&face("Plain", "Bold"), SetRole::Text));
    }

    #[test]
    fn changing_the_roles_of_plain_faces_survives_reopening() {
        let text = "name=desk\nsource=bdf:/a.bdf\n";
        let choices = [
            (Place::Role(SetRole::Scripts), &["outline:/b.ttf"][..]),
            (Place::Role(SetRole::Symbols), &["bdf:/c.bdf"]),
            (Place::Role(SetRole::Emoji), &["outline:/d.ttf"]),
            (Place::Role(SetRole::Fallback), &["font:Emoji"]),
        ];
        let new = edit(text, &choices, &[]);
        let (parts, places) = placed(&new);
        assert_eq!(places, SetRole::ALL.map(Place::Role));
        assert_eq!(
            new,
            "name=desk\nsource=bdf:/a.bdf\nsource=outline:/b.ttf # role=scripts\nsource=bdf:/c.bdf # role=symbols\nsource=outline:/d.ttf # role=emoji\nsource=font:Emoji # role=fallback\n"
        );
        assert_eq!(edit(&new, &choices, &[]), new);
        assert!(parts.blocks.iter().all(|b| matches!(b, Block::Source { spelling, lines, .. } if !spelling.contains('#') && lines.first().is_some_and(|l| new.contains(l)))));
        crate::frit::Frit::parse(new.as_bytes(), Path::new("desk.vtfrit"), "desk").unwrap();
    }

    #[test]
    fn a_secondary_role_survives_a_change_in_the_available_descriptions() {
        let mut emoji = face("Emoji", "Regular");
        emoji.groups.push(crate::describe::Group::ColorEmoji);
        let text = "name=desk\nsource=font:Text\n";
        for (role, spelling) in [
            (SetRole::Fallback, "outline:/emoji.ttf"),
            (SetRole::Emoji, "font:Emoji"),
        ] {
            let saved = edit(text, &[(Place::Role(role), &[spelling])], &[]);
            for description in [None, Some(&emoji)] {
                let reopened = places(
                    &parts(&saved).blocks,
                    |_| super::super::role_of(description),
                    |_| SetRole::Fallback,
                );
                assert_eq!(reopened, [Place::Role(SetRole::Text), Place::Role(role)]);
            }
        }
    }

    #[test]
    fn editing_a_tagged_fallback_keeps_the_earlier_emoji_font() {
        let mut emoji = face("Emoji", "Regular");
        emoji.groups.push(crate::describe::Group::ColorEmoji);
        let text = "source=font:Text\nsource=font:Emoji\nsource=font:B # role=fallback\n";
        let parts = parts(text);
        let fallback = Place::Role(SetRole::Fallback);
        let change = RoleFonts {
            roles: vec![(fallback, vec!["font:C".to_owned()])],
            lines: Vec::new(),
        };
        for (description, middle) in [
            (Some(&emoji), Place::Role(SetRole::Emoji)),
            (None, Place::Extra),
        ] {
            let reopened = places(
                &parts.blocks,
                |_| super::super::role_of(description),
                |_| SetRole::Fallback,
            );
            assert_eq!(
                edited(text, &parts, &reopened, &change),
                text.replace("font:B", "font:C")
            );
            assert_eq!(reopened, [Place::Role(SetRole::Text), middle, fallback]);
        }
    }

    #[test]
    fn editing_scripts_keeps_existing_sources_around_the_symbols() {
        let text = "name=desk\nsource=font:Text\nsource=font:A # role=scripts\nsource=font:S # role=symbols\nsource=font:B # role=scripts\ncover=U+0600-U+06FF # Arabic\n";
        let scripts = Place::Role(SetRole::Scripts);
        let added = edit(text, &[(scripts, &["font:A", "font:B", "font:C"])], &[]);
        assert_eq!(added, format!("{text}source=font:C # role=scripts\n"));
        let removed = edit(text, &[(scripts, &["font:B"])], &[]);
        assert_eq!(removed, text.replace("source=font:A # role=scripts\n", ""));
    }

    #[test]
    fn clearing_a_role_removes_its_layer() {
        let text = "name=desk\nsource=font:Text\nlayer=unifont\n";
        assert_eq!(
            edit(text, &[(Place::Role(SetRole::Fallback), &[])], &[]),
            "name=desk\nsource=font:Text\n"
        );
    }

    #[test]
    fn an_empty_glyph_choice_removes_only_that_override() {
        let text =
            "name=mine\nglyph-source-block=auto\n# keep\nsource=font:A\nglyph-source-box = font\n";
        let without = edit(text, &[], &[("glyph-source-box", "")]);
        assert_eq!(
            without,
            "name=mine\nglyph-source-block=auto\n# keep\nsource=font:A\n"
        );
        assert_eq!(edit(&without, &[], &[("glyph-source-box", "")]), without);
    }

    #[test]
    fn a_staged_home_font_uses_its_destination_and_its_own_faces() {
        use crate::batch::{Change, Changes};
        use crate::describe::{Description, Format};
        use crate::discover::{self, Described};
        use crate::fontset::active_fonts;
        use crate::found::fonts::FontFile;
        use crate::found::{Fonts, Kind, Origin, Resource};
        let source = Path::new("/home/user/.fonts/a.bdf");
        let target = Path::new("/usr/local/share/fonts/a.bdf");
        let faces = vec![face("Home", "Regular")];
        let fonts = Fonts::new(vec![FontFile {
            resource: Resource {
                path: source.to_owned(),
                kind: Kind::Font,
                trust: Err("own".to_owned()),
                own: true,
                hidden: false,
                origin: Origin::Nothing,
            },
            place: discover::Place::User,
            duplicate: None,
            described: Some(Described::Font(Description {
                format: Format::Bdf,
                faces: faces.clone(),
            })),
            asked: true,
        }]);
        let mut changes = Changes::default();
        changes.set_install(source.to_owned(), Some(target.to_owned()));
        assert!(active_fonts(&fonts, &changes).is_empty());
        changes.set(target.to_owned(), Some(Change::Activate));
        let spelling = "bdf:/usr/local/share/fonts/a.bdf";
        assert_eq!(
            active_fonts(&fonts, &changes),
            [(target, faces.as_slice(), spelling.to_owned())]
        );
        assert_eq!(
            crate::fontset::draft_face(&fonts, &changes, spelling),
            faces.first()
        );
        changes.set(target.to_owned(), Some(Change::Deactivate));
        assert!(active_fonts(&fonts, &changes).is_empty());
    }

    // a font is named by its path or its family among the active fonts,
    // and a font that is not active, or a built-in font named for a role
    // other than the text, is refused
    #[test]
    fn a_font_is_taken_only_from_the_active_fonts() {
        let regular = [face("Tall", "Regular")];
        let bold = [face("Tall", "Bold")];
        let active = [
            (
                Path::new("/f/tall.bdf"),
                &regular[..],
                "bdf:/f/tall.bdf".to_owned(),
            ),
            (
                Path::new("/f/tall-b.bdf"),
                &bold[..],
                "bdf:/f/tall-b.bdf".to_owned(),
            ),
        ];
        let text = Place::Role(SetRole::Text);
        assert_eq!(
            spelling("tall", text, &active, &[]).unwrap(),
            "bdf:/f/tall.bdf"
        );
        assert_eq!(
            spelling("font:Tall", Place::Styled(Style::Bold), &active, &[]).unwrap(),
            "bdf:/f/tall-b.bdf"
        );
        assert_eq!(
            spelling("/f/tall-b.bdf", text, &active, &[]).unwrap(),
            "bdf:/f/tall-b.bdf"
        );
        assert_eq!(
            spelling("bdf:/f/off.bdf", text, &active, &[]).unwrap_err(),
            words::not_active("bdf:/f/off.bdf")
        );
        assert_eq!(
            spelling("off", text, &active, &[]).unwrap_err(),
            words::not_active("off")
        );
        assert_eq!(
            spelling("kbd:ter-v16n", text, &active, &[]).unwrap_err(),
            words::not_active("kbd:ter-v16n")
        );
        assert_eq!(
            spelling("unifont", text, &active, &["unifont"]).unwrap(),
            "builtin:unifont"
        );
        assert_eq!(
            spelling(
                "builtin:unifont",
                Place::Role(SetRole::Fallback),
                &active,
                &["unifont"]
            )
            .unwrap_err(),
            words::BUILT_IN_TEXT_ONLY
        );
    }
}
