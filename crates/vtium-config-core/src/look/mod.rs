//! The looks of a vtium.conf as the Looks tab lists them, the copy of a
//! look, which `c` on the Looks tab and `vtium-config look copy` make
//! through the same code and say the same words of, and the change to one
//! key of a look, which a line of the look's card and `vtium-config look
//! set --unset` make through the same code.
//!
//! The looks are vtium's three built-in looks, `default`, `vt-console`
//! and `builtin`, then the `[look NAME]` sections of the configuration. A
//! section with a built-in look's name adjusts that look, and is no look
//! of its own.
//!
//! A copy is a look of the person's own with every key the look sets.
//! A copy of a built-in look draws as the built-in look does: it names
//! the built-in look's first font, `terminus` for `vt-console` and the
//! built-in font for `builtin`, and a copy of `default` leaves its font
//! set to vtium.conf, as `default` does. The copy's name is one that no
//! look has, and vtium-config offers the first free one of `NAME-copy`,
//! `NAME-copy-2` and on.
//!
//! References:
//! - ADR-1403 D4: a look is a `[look NAME]` section, which a terminal names with `look =`.
//! - ADR-1204 D16, "The names are protected": the built-in looks listed first, a section of their name adjusting them, and a copy of a built-in look as a look of the person's own.
//! - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): every action has a command, and both run the same code.

pub mod words;

use vtium_settings::looks::{BuiltinLook, TextFont};

use crate::document::{Change, ConfEdit, Edit, Made};

/// One look: a built-in look, with the keys of the section that adjusts
/// it where the configuration has one, or a look of the configuration.
/// Each key is `None` where the look leaves the key to vtium.conf's top
/// level, or for a built-in look to what vtium compiles in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Look {
    pub name: String,
    /// The built-in look of this name, `None` for a look the person wrote.
    pub builtin: Option<BuiltinLook>,
    /// Whether the configuration has a `[look NAME]` section for the look:
    /// for a built-in look, whether a section adjusts it.
    pub section: bool,
    pub font_set: Option<String>,
    pub size: Option<String>,
    pub palette: Option<String>,
    pub vtlook: Option<String>,
    /// The look's own `pointer-theme`: the SVG file or cursor theme folder
    /// whose pictures its pointer takes.
    pub pointer: Option<String>,
    /// The look's own `min-cell`: the smallest character cell its font may
    /// draw in, `any` where it is `None`.
    pub min_cell: Option<String>,
    /// Every key of the key table that the look's section sets, with its
    /// value, in the order the file first sets each, the last value of a
    /// key set twice; none for a built-in look that no section adjusts.
    pub keys: Vec<(&'static str, String)>,
}

/// The looks of vtium.conf's text `text`: the built-in looks in their
/// order, each with the keys of the section that adjusts it, then the
/// configuration's other looks in the file's order. A text whose sections
/// do not read has the built-in looks alone.
pub fn looks(text: &str) -> Vec<Look> {
    let written: Vec<Look> = vtium_settings::sections(text.as_bytes())
        .map(|reading| reading.parsed.config.looks)
        .unwrap_or_default()
        .into_iter()
        .map(|l| {
            let value = |key: &str| {
                l.settings
                    .iter()
                    .rev()
                    .find(|s| s.key.name == key)
                    .map(|s| s.value.clone())
            };
            let mut keys: Vec<(&'static str, String)> = Vec::new();
            for s in &l.settings {
                match keys.iter_mut().find(|(k, _)| *k == s.key.name) {
                    Some((_, v)) => v.clone_from(&s.value),
                    None => keys.push((s.key.name, s.value.clone())),
                }
            }
            Look {
                builtin: BuiltinLook::named(&l.name),
                section: true,
                font_set: value("font-name"),
                size: value("font-size"),
                palette: value("palette"),
                vtlook: l.vtlook.clone(),
                pointer: value("pointer-theme"),
                min_cell: value(vtium_settings::keys::MIN_CELL.name),
                keys,
                name: l.name,
            }
        })
        .collect();
    let built_in = BuiltinLook::ALL.into_iter().map(|b| {
        written
            .iter()
            .find(|l| l.builtin == Some(b))
            .cloned()
            .unwrap_or_else(|| Look {
                name: b.name().to_owned(),
                builtin: Some(b),
                ..Look::default()
            })
    });
    let own: Vec<Look> = written
        .iter()
        .filter(|l| l.builtin.is_none())
        .cloned()
        .collect();
    built_in.chain(own).collect()
}

/// The built-in look named `name`, `None` for a look the person wrote.
pub fn builtin(name: &str) -> Option<BuiltinLook> {
    BuiltinLook::named(name)
}

/// The look named `name` in `text`.
pub fn look(text: &str, name: &str) -> Option<Look> {
    looks(text).into_iter().find(|l| l.name == name)
}

/// The name a look names the text font `font` by as its font set: the
/// catalog font set of the same name, or the built-in font's own name.
pub fn font_name(font: TextFont) -> String {
    match font {
        TextFont::Builtin => vtium_font_helper::frit::RESERVED
            .first()
            .map_or_else(|| font.name().to_owned(), |n| (*n).to_owned()),
        font => font.name().to_owned(),
    }
}

/// The chain compiled for the console that ships with vtium-config.
/// The install targets pass the console's font order to the tool because
/// the tool itself has none of the console's drawing features.
///
/// References:
/// - ADR-1204 D16: a minspec console tries Terminus first.
pub fn chain(look: BuiltinLook) -> &'static [vtium_settings::looks::Link] {
    look.chain(option_env!("VTIUM_DEFAULT_FONT") == Some("terminus"))
}

/// The first font vtium compiles in for the built-in look `look`, as a
/// look names it.
pub fn first_font(look: BuiltinLook) -> Option<String> {
    chain(look).first().map(|l| font_name(l.font))
}

/// The name vtium-config offers for a copy of the look `from`: the first
/// of `from-copy`, `from-copy-2` and on that no look of `text` has.
pub fn copy_name(text: &str, from: &str) -> String {
    free(text, &crate::names::copy_of(from))
}

/// The first of `base`, `base-2` and on that no look of `text` has.
pub fn free(text: &str, base: &str) -> String {
    let taken: Vec<String> = looks(text).into_iter().map(|l| l.name).collect();
    std::iter::once(base.to_owned())
        .chain((2..).map(|n| format!("{base}-{n}")))
        .find(|n| !taken.contains(n))
        .unwrap_or_default()
}

/// Why a new look of `text` cannot take the name `name`, `None` where it
/// can: a built-in look has the name, since a section of that name would
/// adjust the built-in look, or a look of `text` has it.
pub fn taken(text: &str, name: &str) -> Option<String> {
    if builtin(name).is_some() {
        return Some(words::name_is_built_in(name));
    }
    looks(text)
        .iter()
        .any(|l| l.name == name)
        .then(|| words::look_taken(name))
}

/// The font set a copy of the built-in look `look` names: its first
/// font's, which a look a person writes names as a font set, or none for
/// `default`, which takes vtium.conf's.
fn copied_font(look: BuiltinLook) -> Option<String> {
    match look {
        BuiltinLook::Default => None,
        b => first_font(b),
    }
}

/// The copy of the look `from` of `text` as the look `name`, with every
/// key `from` sets, as one change; or why not: `text` has no look
/// `from`, the name is one a look cannot take, or the copy does not go
/// into `text`.
pub fn copy(text: &str, from: &str, name: &str) -> Result<Made, String> {
    let look = look(text, from).ok_or_else(|| words::no_such_look(from))?;
    if let Some(why) = taken(text, name) {
        return Err(why);
    }
    let mut keys = look.keys.clone();
    let font = vtium_settings::keys::FONT_NAME.name;
    if let (false, Some(first)) = (
        keys.iter().any(|(k, _)| *k == font),
        look.builtin.and_then(copied_font),
    ) {
        keys.push((font, first));
    }
    let edits = vec![ConfEdit::LookAdd {
        name: name.to_owned(),
        keys,
        vtlook: look.vtlook.clone(),
    }];
    crate::document::conf::apply_all(text, &edits).map_err(|f| f.text().to_owned())?;
    Ok(Made {
        change: Change::new(words::look_copied(from, name), Edit::Conf(edits)),
        said: words::copied(from, name),
    })
}

/// The change that sets the key `key` of the look `look` to `value`, or
/// unsets it with `None`, as a line of the look's card makes it: the
/// line's first choice unsets the key, so the look takes vtium.conf's
/// value, and `look set --unset` makes the same change. A change to a
/// built-in look goes into a copy of the person's own
/// ([`ConfEdit::BuiltInLookKey`]), as `look set` and a font pick do, and
/// where `console`, the console's display group, draws the built-in look,
/// that display group gets the copy in the same change ([`copy_for`]). A
/// key unset on a built-in look with no section gives no change, since
/// nothing sets it.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, decision 10: the first change to a built-in look copies it under a name of the person's own.
pub fn key_change(
    look: &Look,
    key: &'static str,
    value: Option<String>,
    console: Option<&str>,
) -> Option<Change> {
    let name = look.name.clone();
    if look.builtin.is_some() {
        if !look.section {
            value.as_ref()?;
        }
        return Some(Change::new(
            words::change_name(key, value.as_deref(), &name),
            Edit::Conf(vec![ConfEdit::BuiltInLookKey {
                name,
                key,
                value,
                console: console.map(str::to_owned),
            }]),
        ));
    }
    let mut edits = Vec::new();
    if !look.section {
        value.as_ref()?;
        edits.push(ConfEdit::LookAdd {
            name: name.clone(),
            keys: Vec::new(),
            vtlook: None,
        });
    }
    edits.push(ConfEdit::LookKey {
        name: name.clone(),
        key,
        value: value.clone(),
    });
    Some(Change::new(
        words::change_name(key, value.as_deref(), &name),
        Edit::Conf(edits),
    ))
}

/// The look of the person's own that a change to the built-in look `name`
/// goes into, in the draft `text` made from the installed file `base`:
/// the copy a change to the look made in this draft, the first look of
/// `name-2`, `name-3` and on that `text` has and `base` does not, with no
/// edit; or else the first of those names that no look has, with the
/// edits that copy the look to it. `None` for a look the person wrote.
/// With no base, nothing is installed, so a look of the draft by one of
/// those names is the draft's copy.
///
/// Where `console`, the console's display group, draws the built-in look,
/// the edits give that display group the copy too, so the change reaches
/// the console: [`Copy::console`] then names the display group.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, decision 10: the first change to a built-in look copies it under a name of the person's own, such as `default-2`.
/// - The steering session's call on the hands-on walk of 2026-12-17, finding W1: when the look a change copies was the console's look, the console's display group uses the copy in the same change.
pub fn copy_for(
    text: &str,
    base: Option<&str>,
    name: &str,
    console: Option<&str>,
) -> Result<Option<Copy>, String> {
    let Some((copy, mut edits)) = copy_made(text, base, name)? else {
        return Ok(None);
    };
    let console = console.filter(|head| {
        crate::ops::heads_run(text)
            .iter()
            .any(|h| h.name == *head && h.look == name)
    });
    if let Some(head) = console {
        edits.push(ConfEdit::HeadKey {
            name: head.to_owned(),
            key: "look", // not on screen: vtium.conf's key for a display group's look
            value: Some(copy.clone()),
        });
    }
    Ok(Some(Copy {
        name: copy,
        edits,
        console: console.map(str::to_owned),
    }))
}

/// The copy of a built-in look that a change goes into
/// ([`copy_for`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Copy {
    /// The copy's name.
    pub name: String,
    /// The edits that make the copy, where the draft has none yet, and
    /// give it to the console's display group, where that display group
    /// drew the built-in look.
    pub edits: Vec<ConfEdit>,
    /// The console's display group, where the edits give it the copy.
    pub console: Option<String>,
}

/// The copy [`copy_for`] finds or makes, without the console's display
/// group.
fn copy_made(
    text: &str,
    base: Option<&str>,
    name: &str,
) -> Result<Option<(String, Vec<ConfEdit>)>, String> {
    if builtin(name).is_none() {
        return Ok(None);
    }
    let installed: Vec<String> = base
        .map(|b| looks(b).into_iter().map(|l| l.name).collect())
        .unwrap_or_default();
    let copy_name = |n: &str| {
        n.strip_prefix(name)
            .and_then(|r| r.strip_prefix('-'))
            .and_then(|r| r.parse::<u32>().ok())
            .is_some_and(|n| n >= 2)
    };
    if let Some(made) = looks(text)
        .into_iter()
        .find(|l| copy_name(&l.name) && !installed.contains(&l.name))
    {
        return Ok(Some((made.name, Vec::new())));
    }
    let new = free(text, name);
    match copy(text, name, &new)?.change.edit {
        Edit::Conf(edits) => Ok(Some((new, edits))),
        _ => Ok(Some((new, Vec::new()))),
    }
}

/// The text `text` with each key of `keys` of the look `name` unset, each
/// through [`key_change`], the change of the first choice of the key's
/// line on the look's card; or why not: `text` has no look `name`, or a
/// change does not go into `text`. A key the look does not set leaves the
/// text as it is.
pub fn unset(text: &str, name: &str, keys: &[&'static str]) -> Result<String, String> {
    let mut out = text.to_owned();
    for key in keys {
        let look = look(&out, name).ok_or_else(|| words::no_such_look(name))?;
        if let Some(change) = key_change(&look, key, None, None)
            && let Edit::Conf(edits) = &change.edit
        {
            out = crate::document::conf::apply_all(&out, edits).map_err(|f| f.text().to_owned())?;
        }
    }
    Ok(out)
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::*;

    const TEXT: &str = "version = 1\nfont-name = vtium-builtin\n[look big]\nfont-name = mono\nfont-size = 24\npalette = nord\n";

    #[test]
    fn a_copy_takes_every_key_the_look_sets() {
        let made = copy(TEXT, "big", "large").unwrap();
        let Edit::Conf(edits) = &made.change.edit else {
            panic!("{:?}", made.change.edit);
        };
        let text = crate::document::conf::apply_all(TEXT, edits).unwrap();
        let large = look(&text, "large").unwrap();
        assert_eq!(large.font_set.as_deref(), Some("mono"));
        assert_eq!(large.size.as_deref(), Some("24"));
        assert_eq!(large.palette.as_deref(), Some("nord"));
        assert_eq!(made.said, words::copied("big", "large"));
    }

    #[test]
    fn a_copy_takes_the_keys_beyond_the_font_size_and_colors_too() {
        let text = "version = 1\n[look big]\nfont-name = mono\ncell = 8x16\nfont-engine = psf\nsmooth-scroll = on\nlogin-image = /a.png\nvtlook = soft\n";
        let made = copy(text, "big", "large").unwrap();
        let Edit::Conf(edits) = &made.change.edit else {
            panic!("{:?}", made.change.edit);
        };
        let after = crate::document::conf::apply_all(text, edits).unwrap();
        let large = look(&after, "large").unwrap();
        let mut keys = large.keys.clone();
        let mut want = look(text, "big").unwrap().keys;
        keys.sort_unstable();
        want.sort_unstable();
        assert_eq!(keys, want);
        assert_eq!(large.vtlook.as_deref(), Some("soft"));
        for key in ["cell", "font-engine", "smooth-scroll", "login-image"] {
            assert!(large.keys.iter().any(|(k, _)| *k == key), "{key}: {after}");
        }
    }

    #[test]
    fn a_copy_of_a_built_in_look_names_its_first_font() {
        let made = copy(TEXT, "vt-console", "mine").unwrap();
        assert!(matches!(&made.change.edit, Edit::Conf(e)
            if matches!(e.first(), Some(ConfEdit::LookAdd { keys, .. }) if keys == &[("font-name", "terminus".to_owned())])));
        let made = copy(TEXT, "default", "plain").unwrap();
        assert!(matches!(&made.change.edit, Edit::Conf(e)
            if matches!(e.first(), Some(ConfEdit::LookAdd { keys, .. }) if keys.is_empty())));
    }

    #[test]
    fn a_copy_refuses_a_name_another_look_has_or_a_built_in_look_s_name() {
        assert_eq!(
            copy(TEXT, "default", "big").unwrap_err(),
            words::look_taken("big")
        );
        assert_eq!(
            copy(TEXT, "big", "builtin").unwrap_err(),
            words::name_is_built_in("builtin")
        );
        assert_eq!(
            copy(TEXT, "huge", "x").unwrap_err(),
            words::no_such_look("huge")
        );
    }

    #[test]
    fn unset_takes_the_key_s_line_out_of_the_look_and_leaves_the_rest() {
        let text = "version = 1\n[look plain]\npalette = legacy\nvtlook = amber\n[look warm]\nvtlook = green\n";
        let after = unset(text, "warm", &["vtlook"]).unwrap();
        assert_eq!(look(&after, "warm").unwrap().vtlook, None);
        assert_eq!(
            look(&after, "plain").unwrap().vtlook.as_deref(),
            Some("amber")
        );
        assert!(after.contains("[look warm]"), "{after}");
        assert_eq!(unset(text, "warm", &["palette"]).unwrap(), text);
        assert_eq!(
            unset(text, "huge", &["vtlook"]).unwrap_err(),
            words::no_such_look("huge")
        );
    }

    #[test]
    fn a_key_unset_on_a_built_in_look_with_no_section_is_no_change() {
        let default = look(TEXT, "default").unwrap();
        assert!(key_change(&default, "vtlook", None, None).is_none());
    }

    // A change to a built-in look from its card goes into a copy of the
    // person's own, as `look set` does; a later change to the same built-in
    // look in the draft edits that copy, and once the copy is saved, the
    // next change makes another.
    #[test]
    fn a_change_to_a_built_in_look_goes_into_one_copy_per_draft() {
        use crate::document::{Base, Content, Installed};
        let change = |text: &str, key: &'static str, value: &str| {
            let default = look(text, "default").unwrap();
            key_change(&default, key, Some(value.to_owned()), None).unwrap()
        };
        let draft = |text: &str, base: &str| Content {
            text: text.to_owned(),
            base: Base::of(Some(base)),
            ..Content::default()
        };
        let edited = |content: &Content, change: Change| {
            content
                .edited(&change.edit, &Installed::default())
                .unwrap()
                .text
        };
        let once = edited(&draft(TEXT, TEXT), change(TEXT, "font-size", "14"));
        assert!(!once.contains("[look default]"), "{once}");
        assert_eq!(
            look(&once, "default-2").unwrap().size.as_deref(),
            Some("14")
        );
        let twice = edited(&draft(&once, TEXT), change(&once, "palette", "nord"));
        assert!(!twice.contains("default-3"), "{twice}");
        let copy = look(&twice, "default-2").unwrap();
        assert_eq!(copy.size.as_deref(), Some("14"));
        assert_eq!(copy.palette.as_deref(), Some("nord"));
        let saved = edited(&draft(&once, &once), change(&once, "palette", "nord"));
        assert_eq!(
            look(&saved, "default-3").unwrap().palette.as_deref(),
            Some("nord"),
            "{saved}"
        );
    }

    // A change to the built-in look that the console's display group
    // draws gives that display group the copy in the same change, so the
    // change reaches the console; a display group that draws another look
    // keeps it, and so does every display group where none is known to be
    // the console's.
    #[test]
    fn a_copy_of_the_console_s_built_in_look_goes_to_the_console() {
        let text = "version = 1\nfont-name = mono\n[look big]\nfont-size = 24\n[display-group console]\nvt = 5\n[display-group side]\nvt = 6\nlook = big\n";
        let applied = |console: Option<&str>, name: &str| {
            let copy = copy_for(text, Some(text), name, console).unwrap().unwrap();
            let after = crate::document::conf::apply_all(text, &copy.edits).unwrap();
            (copy, after)
        };
        let (copy, after) = applied(Some("console"), "default");
        assert_eq!(copy.name, "default-2");
        assert_eq!(copy.console.as_deref(), Some("console"));
        let look_of = |t: &str, head: &str| {
            crate::ops::heads_run(t)
                .into_iter()
                .find(|h| h.name == head)
                .map(|h| h.look)
        };
        assert_eq!(look_of(&after, "console").as_deref(), Some("default-2"));
        assert_eq!(look_of(&after, "side").as_deref(), Some("big"));
        let (copy, after) = applied(Some("side"), "default");
        assert_eq!(copy.console, None);
        assert_eq!(look_of(&after, "console").as_deref(), Some("default"));
        let (copy, _) = applied(None, "default");
        assert_eq!(copy.console, None);
        // a card's line on the built-in look makes the same change
        let default = look(text, "default").unwrap();
        let change = key_change(
            &default,
            "font-size",
            Some("14".to_owned()),
            Some("console"),
        );
        let Edit::Conf(edits) = change.unwrap().edit else {
            panic!("not a change to vtium.conf");
        };
        let after = crate::document::conf::apply_all_on(text, &edits, Some(text)).unwrap();
        assert_eq!(look_of(&after, "console").as_deref(), Some("default-2"));
        assert_eq!(
            look(&after, "default-2").unwrap().size.as_deref(),
            Some("14")
        );
    }

    #[test]
    fn the_name_offered_is_one_no_look_has() {
        let text = format!("{TEXT}[look big-copy]\n");
        assert_eq!(copy_name(&text, "big"), "big-copy-2");
        assert_eq!(copy_name(TEXT, "big"), "big-copy");
    }
}
