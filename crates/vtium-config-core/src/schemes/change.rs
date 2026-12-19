//! A color scheme's New, Copy, Rename and Remove, the removal taken back,
//! and the editor's colors, as the Looks tab's `n`, `c`, F2, `r` and the
//! scheme's editor make them, and as `vtium-config scheme add`, `copy`,
//! `rename`, `rm`, `keep` and `set` make them through the same code. Each
//! is one change of the document, and each says the same sentence once it
//! is made.
//!
//! New and Copy add the scheme's text and activate its file in one
//! change, since vtium draws a palette file only while the batch holds it
//! ([`super::created`]). Rename adds the scheme under its new name with
//! its activation, takes the old one away, and moves each line of
//! vtium.conf that named the old name to the new one, in one change.
//! Remove takes the scheme away, undoes its activation, and moves each
//! line that named it back to vtium.conf's scheme, so the next Save does
//! not refuse a scheme that vtium.conf still names. The editor's colors
//! replace the scheme's whole text, written by [`super::edited`], which
//! keeps the comment lines at the head of the text.
//!
//! Only a scheme of the person's own, a file in the administrator's
//! folder, is renamed, removed or changed in place. A name a look cannot
//! name, a built-in scheme's, `custom` and a name some scheme has already
//! are refused. [`Schemes`] is the one place that decides what a scheme
//! is and whether a name is free, so the Looks tab and the commands
//! refuse the same names.
//!
//! References:
//! - ADR-1205 D10, "Where palette files live": a scheme of the person's own is `/etc/vtium/palettes/NAME.palette`, and its name follows the rule for a vtlook's.
//! - ADR-1205 D4, "The rule": a resource draws only while the batch holds it.
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet's notes on color schemes: New, Copy, Edit, Rename and Remove, and the editor.
//! - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): every action has a command, and both run the same code.

use std::path::{Path, PathBuf};

use vtium_term::{Palette, Rgb, Special};

use super::words;
use crate::batch::Change as Batch;
use crate::document::{Change, ConfEdit, Document, Edit, Made, SchemeEdit};
use crate::found::palettes::Palettes;
use crate::ui::Shared;

/// Where a color scheme comes from, which decides what can be done with
/// it: a built-in or shipped scheme is copied before it is changed, and
/// only the person's own is renamed or removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Built into vtium, with no file.
    BuiltIn,
    /// A file of the package's folder, which the package installs.
    Shipped,
    /// A file of the administrator's folder, installed or added by the
    /// document.
    Own,
}

/// One color the editor and `scheme set` set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    /// One of the sixteen colors, by its number.
    Color(u8),
    Foreground,
    Background,
    /// The cursor's color, which a scheme can leave unset.
    Cursor,
    /// The selection's background, which a scheme can leave unset.
    Selection,
}

impl Slot {
    /// The label beside the color's swatch in the editor.
    pub fn label(self) -> String {
        match self {
            Slot::Color(n) => format!("{n:>2} {}", words::name(n)),
            Slot::Foreground => words::FOREGROUND.to_owned(),
            Slot::Background => words::BACKGROUND.to_owned(),
            Slot::Cursor => words::CURSOR.to_owned(),
            Slot::Selection => words::SELECTION.to_owned(),
        }
    }

    /// What the color is called in a change's name and on the message
    /// line.
    pub fn what(self) -> String {
        match self {
            Slot::Color(n) => words::name(n),
            _ => words::what(&self.label()),
        }
    }

    /// Whether the scheme can leave the color unset.
    pub fn unsettable(self) -> bool {
        matches!(self, Slot::Cursor | Slot::Selection)
    }

    /// The color's value in `p`, `None` where it is unset.
    pub fn of(self, p: &Palette) -> Option<Rgb> {
        match self {
            Slot::Color(n) => Some(p.color(n)),
            Slot::Foreground => Some(p.fg()),
            Slot::Background => Some(p.bg()),
            Slot::Cursor => p.special(Special::Cursor),
            Slot::Selection => p.special(Special::SelectionBg),
        }
    }

    /// Sets the color in `p` to `rgb`, or with `None` leaves it unset
    /// where it can be.
    fn set(self, p: &mut Palette, rgb: Option<Rgb>) {
        match (self, rgb) {
            (Slot::Color(n), Some(c)) => p.set_color(n, c),
            (Slot::Foreground, Some(c)) => p.set_fg(c),
            (Slot::Background, Some(c)) => p.set_bg(c),
            (Slot::Cursor, c) => p.set_special(Special::Cursor, c),
            (Slot::Selection, c) => p.set_special(Special::SelectionBg, c),
            _ => {}
        }
    }
}

/// The color that the typed text `typed` names: `#` and six hex digits,
/// or the six digits alone, in either case.
pub fn typed_color(typed: &str) -> Option<Rgb> {
    let digits = typed.trim();
    let digits = digits.strip_prefix('#').unwrap_or(digits);
    if digits.len() != 6 || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |at: usize| {
        digits
            .get(at..at.saturating_add(2))
            .and_then(|h| u8::from_str_radix(h, 16).ok())
    };
    Some(Rgb::new(byte(0)?, byte(2)?, byte(4)?))
}

/// A color as the editor and `scheme set` write it: `#` and six hex
/// digits.
pub fn hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}

/// The scheme vtium draws where nothing names one, whose colors New
/// starts from.
pub fn default_scheme() -> &'static str {
    vtium_term::PALETTE_NAMES
        .first()
        .copied()
        .unwrap_or("legacy")
}

/// The color schemes a document sees: those built into vtium, the files
/// found in the two folders, and those the document adds, changes or
/// removes.
#[derive(Clone, Copy, Debug)]
pub struct Schemes<'a> {
    document: &'a Document,
    found: &'a Palettes,
}

impl<'a> Schemes<'a> {
    /// The schemes of `document`, with the scheme files `found`.
    pub fn new(document: &'a Document, found: &'a Palettes) -> Schemes<'a> {
        Schemes { document, found }
    }

    /// The schemes of the TUI's open document.
    pub fn of(shared: &'a Shared) -> Schemes<'a> {
        Schemes::new(shared.document(), &shared.found.palettes)
    }

    /// Where the scheme `name` comes from, `None` where no scheme has the
    /// name.
    pub fn kind(&self, name: &str) -> Option<Kind> {
        if vtium_settings::palette::built_in(name) {
            return Some(Kind::BuiltIn);
        }
        let installed = self.document.installed().schemes.contains_key(name);
        match self.found.file_named(name) {
            Some(_) if installed => Some(Kind::Own),
            Some(_) => Some(Kind::Shipped),
            None if installed || self.document.content().schemes.kept.contains_key(name) => {
                Some(Kind::Own)
            }
            None => None,
        }
    }

    /// The colors of the scheme `name`: the document's text for a scheme
    /// it adds or changes, else the built-in table or the file as it was
    /// found, or why they cannot be read; `None` where no scheme has the
    /// name.
    pub fn colors(&self, name: &str) -> Option<Result<Palette, String>> {
        if vtium_settings::palette::built_in(name) {
            return Palette::named(name).map(Ok);
        }
        if let Some(text) = self.document.content().schemes.kept.get(name) {
            return Some(parsed(text));
        }
        self.found.file_named(name).map(|f| f.colors.clone())
    }

    /// The text of the person's own scheme `name`: the document's, else
    /// the installed file's, where that is text.
    pub fn own_text(&self, name: &str) -> Option<String> {
        if let Some(text) = self.document.content().schemes.kept.get(name) {
            return Some(text.clone());
        }
        let bytes = self.document.installed().schemes.get(name)?;
        String::from_utf8(bytes.clone()).ok()
    }

    /// Whether the document removes the scheme `name` at the next save.
    pub fn removed(&self, name: &str) -> bool {
        self.document.content().schemes.removed.contains(name)
    }

    /// Whether some scheme has the name `name` already: a built-in one,
    /// `custom`, a file found in either folder, one the document adds, or
    /// one installed.
    pub fn taken(&self, name: &str) -> bool {
        vtium_settings::palette::built_in(name)
            || name == vtium_settings::palette::CUSTOM
            || self.found.files.iter().any(|f| f.name == name)
            || self.document.content().schemes.kept.contains_key(name)
            || self.document.installed().schemes.contains_key(name)
    }

    /// The first name of `base`, `base-2`, `base-3` and on that no scheme
    /// has, cut so that it stays a name a look can name.
    pub fn free(&self, base: &str) -> String {
        let base: String = base.chars().take(56).collect();
        std::iter::once(base.clone())
            .chain((2..).map(|n| format!("{base}-{n}")))
            .find(|n| !self.taken(n))
            .unwrap_or(base)
    }

    /// Why the typed name `name` cannot name a new scheme, `None` where it
    /// can.
    pub fn refusal(&self, name: &str) -> Option<String> {
        if let Err(why) = super::name(name) {
            return Some(why);
        }
        self.taken(name).then(|| words::scheme_taken(name))
    }

    /// The folder a new scheme of the person's own goes in, the
    /// administrator's, or why none can: a configuration directory that
    /// does not exist and whose path holds `..` names no folder that the
    /// batch line activating the scheme can name ([`super::unnamed`]).
    fn own_folder(&self) -> Result<&Path, String> {
        let folder = self.found.own_folder();
        super::unnamed(folder).map_or(Ok(folder), Err)
    }

    /// The file of the person's own scheme `name` that the batch names:
    /// the file found where the scan found one, else the one Save writes
    /// in the administrator's folder.
    pub fn file(&self, name: &str) -> PathBuf {
        self.found.file_named(name).map_or_else(
            || super::file(self.found.own_folder(), name),
            |f| f.resource.path.clone(),
        )
    }

    /// The lines of vtium.conf that name the scheme `name`: whether the
    /// top level's `palette` does, and each look whose own `palette` does.
    pub fn named_by(&self, name: &str) -> (bool, Vec<String>) {
        let text = self.document.text();
        let key = vtium_settings::keys::PALETTE.name;
        let top = vtium_settings::setting(text, key).is_some_and(|p| p == name);
        let looks = crate::look::looks(text)
            .into_iter()
            .filter(|l| l.palette.as_deref() == Some(name))
            .map(|l| l.name)
            .collect();
        (top, looks)
    }

    /// The looks that draw with the scheme `name`, `None` for vtium.conf's
    /// top level, as Remove's question names them.
    pub fn users(&self, name: &str) -> Vec<Option<String>> {
        crate::batch::drawing_palette(self.document.text(), name)
    }

    /// The new scheme `name`, with the colors of vtium's default scheme,
    /// as one change; or why not.
    pub fn add(&self, name: &str) -> Result<Made, String> {
        if let Some(why) = self.refusal(name) {
            return Err(why);
        }
        let from = default_scheme();
        let palette = Palette::named(from).ok_or_else(|| words::no_such_scheme(from))?;
        let text = super::text(&words::made_from(name, from), &palette);
        Ok(Made {
            change: Change::new(
                words::scheme_made(name),
                super::created(name, &text, self.own_folder()?),
            ),
            said: words::made(name, from),
        })
    }

    /// The copy `name` of the scheme `from`, as one change; or why not. A
    /// scheme of the person's own is copied as its text is, comments and
    /// all, and any other is written from its colors.
    pub fn copy(&self, from: &str, name: &str) -> Result<Made, String> {
        let palette = match self.colors(from) {
            Some(Ok(palette)) => palette,
            Some(Err(_)) => return Err(words::unreadable_scheme(from)),
            None => return Err(words::no_such_scheme(from)),
        };
        if let Some(why) = self.refusal(name) {
            return Err(why);
        }
        let text = match self.kind(from) {
            Some(Kind::Own) => self.own_text(from),
            _ => None,
        }
        .unwrap_or_else(|| super::text(&words::made_from(name, from), &palette));
        Ok(Made {
            change: Change::new(
                words::scheme_copied(from, name),
                super::created(name, &text, self.own_folder()?),
            ),
            said: words::copied(from, name),
        })
    }

    /// Why the scheme `name` cannot be changed, renamed or removed in
    /// place, `None` for a scheme of the person's own that the document
    /// does not remove.
    fn not_own(&self, name: &str) -> Option<String> {
        match self.kind(name) {
            None => Some(words::no_such_scheme(name)),
            Some(Kind::BuiltIn) => Some(words::built_in_not_changed(name)),
            Some(Kind::Shipped) => Some(words::shipped_not_changed(name)),
            Some(Kind::Own) if self.removed(name) => Some(words::removed_not_changed(name)),
            Some(Kind::Own) => None,
        }
    }

    /// The edits that take the person's own scheme `name` away: its
    /// removal, or for a scheme only the document adds, its addition taken
    /// back, and its activation undone where the batch or the document
    /// holds it.
    fn taken_away(&self, name: &str) -> Vec<Edit> {
        let installed = self.document.installed().schemes.contains_key(name);
        let edit = if installed {
            SchemeEdit::Remove
        } else {
            SchemeEdit::Forget
        };
        let path = self.file(name);
        let mut out = vec![Edit::Scheme {
            scheme: name.to_owned(),
            edit,
        }];
        let changes = &self.document.content().active;
        let drafted = changes.get(&path);
        let active = self
            .found
            .file_named(name)
            .is_some_and(|f| f.resource.active(changes));
        match drafted {
            Some(Batch::Activate) => out.push(Edit::Active { path, change: None }),
            None if active => out.push(Edit::Active {
                path,
                change: Some(Batch::Deactivate),
            }),
            _ => {}
        }
        out
    }

    /// The edits that move each line of vtium.conf naming the scheme `old`
    /// to `new`, or with `None` back to vtium.conf's scheme.
    fn moved(&self, old: &str, new: Option<&str>) -> Vec<ConfEdit> {
        let (top, looks) = self.named_by(old);
        let key = vtium_settings::keys::PALETTE.name;
        let mut out: Vec<ConfEdit> = looks
            .into_iter()
            .map(|name| ConfEdit::LookKey {
                name,
                key,
                value: new.map(str::to_owned),
            })
            .collect();
        if top {
            out.push(ConfEdit::Top {
                key,
                value: new.map(str::to_owned),
            });
        }
        out
    }

    /// The person's own scheme `old` under the name `new`, as one change:
    /// the scheme added under its new name and activated, the old one
    /// taken away, and each line that named it moved; `None` for the name
    /// it has; or why not.
    pub fn rename(&self, old: &str, new: &str) -> Result<Option<Made>, String> {
        if let Some(why) = self.not_own(old) {
            return Err(why);
        }
        if old == new {
            return Ok(None);
        }
        if let Some(why) = self.refusal(new) {
            return Err(why);
        }
        let text = self.own_text(old).ok_or_else(|| words::not_text(old))?;
        let mut edits = vec![super::created(new, &text, self.own_folder()?)];
        edits.extend(self.taken_away(old));
        let conf = self.moved(old, Some(new));
        if !conf.is_empty() {
            edits.push(Edit::Conf(conf));
        }
        Ok(Some(Made {
            change: Change::new(words::scheme_renamed(old, new), Edit::All(edits)),
            said: words::renamed(old, new),
        }))
    }

    /// The removal of the person's own scheme `name`, as one change: the
    /// scheme taken away, its activation undone, and each line that named
    /// it moved back to vtium.conf's scheme; or why not.
    pub fn remove(&self, name: &str) -> Result<Made, String> {
        if let Some(why) = self.not_own(name) {
            return Err(why);
        }
        let mut edits = self.taken_away(name);
        let conf = self.moved(name, None);
        if !conf.is_empty() {
            edits.push(Edit::Conf(conf));
        }
        Ok(Made {
            change: Change::new(words::scheme_removed(name), Edit::All(edits)),
            said: words::removed(name),
        })
    }

    /// The change that takes back the mark of the scheme `name`, which the
    /// document removes at the next save, and undoes the deactivation
    /// that went with it, as `r` on a marked scheme and `scheme keep` make
    /// it; `None` where the document does not remove the scheme; or why
    /// not, where no scheme has the name.
    pub fn kept(&self, name: &str) -> Result<Option<Made>, String> {
        if self.kind(name).is_none() {
            return Err(words::no_such_scheme(name));
        }
        if !self.removed(name) {
            return Ok(None);
        }
        let path = self.file(name);
        let mut edits = vec![Edit::Scheme {
            scheme: name.to_owned(),
            edit: SchemeEdit::Forget,
        }];
        if self.document.content().active.get(&path) == Some(Batch::Deactivate) {
            edits.push(Edit::Active { path, change: None });
        }
        Ok(Some(Made {
            change: Change::new(words::scheme_kept(name), Edit::All(edits)),
            said: words::removal_taken_back(name),
        }))
    }

    /// The change that sets each color of `colors` in the person's own
    /// scheme `name`, a color with `None` left unset where it can be, as
    /// the editor sets one color and `scheme set` sets each it names;
    /// `None` where every color has that value already; or why not.
    pub fn set(&self, name: &str, colors: &[(Slot, Option<Rgb>)]) -> Result<Option<Made>, String> {
        if let Some(why) = self.not_own(name) {
            return Err(why);
        }
        let mut p = match self.colors(name) {
            Some(Ok(p)) => p,
            _ => return Err(words::unreadable_scheme(name)),
        };
        let mut changed = Vec::new();
        for (slot, rgb) in colors {
            if rgb.is_none() && !slot.unsettable() {
                return Err(words::cannot_unset(&slot.what()));
            }
            if slot.of(&p) != *rgb {
                slot.set(&mut p, *rgb);
                changed.push((*slot, *rgb));
            }
        }
        let step = match changed.as_slice() {
            [] => return Ok(None),
            [(slot, Some(c))] => words::color_set(name, &slot.what(), &hex(*c)),
            [(slot, None)] => words::color_unset(name, &slot.what()),
            _ => words::colors_set(name),
        };
        let old = self.own_text(name);
        let text = super::edited(old.as_deref(), &words::edited_comment(name), &p);
        Ok(Some(Made {
            change: Change::new(
                step,
                Edit::Scheme {
                    scheme: name.to_owned(),
                    edit: SchemeEdit::Keep(text),
                },
            ),
            said: words::changed(name),
        }))
    }
}

/// The colors of the palette file `text`, as vtium reads them, or the
/// first error that makes vtium treat the file as missing, with its line.
pub fn parsed(text: &str) -> Result<Palette, String> {
    match vtium_settings::palette::parse(text.as_bytes()) {
        Ok((palette, ..)) => Ok(palette),
        Err((faults, _)) => Err(faults.first().map_or_else(String::new, |f| match f.line {
            Some(line) => words::on_line(line, &f.reason.to_string()),
            None => f.reason.to_string(),
        })),
    }
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::*;
    use crate::document::{Content, Installed};

    const TEXT: &str = "version = 1\n[look big]\npalette = mine\n";

    /// A document of `TEXT` that adds the person's own scheme `mine`.
    fn document() -> Document {
        let mut content = Content {
            text: TEXT.to_owned(),
            ..Content::default()
        };
        content.schemes.kept.insert(
            "mine".to_owned(),
            "# mine\npalette = 1=#aa0000\n".to_owned(),
        );
        Document::new("d", content, Installed::default())
    }

    #[test]
    fn a_copy_takes_a_free_name_and_says_what_it_copied() {
        let document = document();
        let found = Palettes::default();
        let schemes = Schemes::new(&document, &found);
        let made = schemes.copy("nord", "cold").unwrap();
        assert_eq!(made.said, words::copied("nord", "cold"));
        assert_eq!(
            schemes.copy("nord", "mine").unwrap_err(),
            words::scheme_taken("mine")
        );
        assert_eq!(
            schemes.copy("nord", "legacy").unwrap_err(),
            words::built_in("legacy")
        );
        assert_eq!(
            schemes.copy("none", "x").unwrap_err(),
            words::no_such_scheme("none")
        );
        assert_eq!(schemes.free("mine"), "mine-2");
    }

    #[test]
    fn set_changes_only_a_scheme_of_the_person_s_own() {
        let document = document();
        let found = Palettes::default();
        let schemes = Schemes::new(&document, &found);
        let red = Rgb::new(0xff, 0x55, 0x55);
        let made = schemes
            .set("mine", &[(Slot::Color(1), Some(red))])
            .unwrap()
            .unwrap();
        let Edit::Scheme {
            edit: SchemeEdit::Keep(text),
            ..
        } = &made.change.edit
        else {
            panic!("{:?}", made.change.edit);
        };
        assert_eq!(parsed(text).unwrap().color(1), red);
        assert!(text.starts_with("# mine\n"), "{text}");
        assert_eq!(made.said, words::changed("mine"));
        let again = Rgb::new(0xaa, 0, 0);
        assert!(
            schemes
                .set("mine", &[(Slot::Color(1), Some(again))])
                .unwrap()
                .is_none()
        );
        assert_eq!(
            schemes
                .set("nord", &[(Slot::Color(1), Some(red))])
                .unwrap_err(),
            words::built_in_not_changed("nord")
        );
        assert_eq!(
            schemes
                .set("mine", &[(Slot::Foreground, None)])
                .unwrap_err(),
            words::cannot_unset("foreground")
        );
    }

    #[test]
    fn rename_and_remove_move_the_looks_that_name_the_scheme() {
        let document = document();
        let found = Palettes::default();
        let schemes = Schemes::new(&document, &found);
        let renamed = schemes.rename("mine", "ours").unwrap().unwrap();
        assert!(matches!(&renamed.change.edit, Edit::All(edits)
            if edits.iter().any(|e| matches!(e, Edit::Conf(c)
                if c.iter().any(|c| matches!(c, ConfEdit::LookKey { value: Some(v), .. } if v == "ours"))))));
        assert!(schemes.rename("mine", "mine").unwrap().is_none());
        let removed = schemes.remove("mine").unwrap();
        assert!(matches!(&removed.change.edit, Edit::All(edits)
            if edits.iter().any(|e| matches!(e, Edit::Conf(c)
                if c.iter().any(|c| matches!(c, ConfEdit::LookKey { value: None, .. }))))));
        assert_eq!(
            schemes.remove("legacy").unwrap_err(),
            words::built_in_not_changed("legacy")
        );
    }

    #[test]
    fn a_typed_color_takes_six_hex_digits_with_or_without_the_hash() {
        assert_eq!(typed_color("#1E90ff"), Some(Rgb::new(0x1e, 0x90, 0xff)));
        assert_eq!(typed_color("1e90ff"), Some(Rgb::new(0x1e, 0x90, 0xff)));
        assert_eq!(typed_color("#1e90f"), None);
        assert_eq!(typed_color("red"), None);
    }
}
