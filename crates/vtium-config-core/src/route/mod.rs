//! Routes: the paths of the Flow tab, each from the input devices to a
//! display group to the displays, read from vtium.conf ([`paths`]) and
//! written back as its edits ([`plan`]), with the devices as a route sees
//! them ([`devices`]), whether its live trial waits for Save
//! ([`guard`]) and what a route says ([`words`]).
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
pub mod guard;
pub mod paths;
pub mod plan;
pub mod words;

use crate::document::ConfEdit;
use crate::flow::{Flow, Kind};

use self::paths::{Doc, Path, Piece};
use self::plan::{Adding, Revising};

/// What adding a route does: the name of its display group, the edits
/// that add it, and what the message line and the command say once it is
/// added.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Addition {
    /// The name of the route's display group, empty for the roaming
    /// inputs and for the route to Nowhere.
    pub name: String,
    /// The edits that add the route, none where the configuration holds
    /// it already.
    pub edits: Vec<ConfEdit>,
    /// What the message line and the command say.
    pub said: String,
    /// What the route is once added, `None` where the configuration holds
    /// it already and the edits change nothing.
    pub added: Option<Added>,
}

/// What an added route is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Added {
    /// The route of the display group of this name.
    Group(String),
    /// The roaming inputs, which type into the active terminal.
    Active,
    /// The route to Nowhere.
    Nothing,
}

/// What adding `new` to the configuration `doc` does, `revising` being
/// the route that `new` was taken out of to change it, if any. A route
/// with no name takes the display group's default name. `doc` leaves out
/// the route being revised, as CONFIGURATION does while NEW ROUTE holds
/// it. `Err` says why the route cannot be added, in one sentence.
///
/// `a` on the Flow tab and `vtium-config route add` and `route set` run
/// this.
///
/// References:
/// - ADR-1403 D7, "Composing and adding a path": what `a` checks and
///   refuses.
/// - ADR-1403 D7, "Editing an added path, and Revise": a revised route
///   under a new name renames its display group.
pub fn add(
    flow: &Flow,
    doc: &Doc,
    new: &Path,
    revising: Option<&Revising>,
) -> Result<Addition, String> {
    let mut new = new.clone();
    if new.name.is_none() && !new.active && !new.none {
        new.name = Some(paths::new_name(flow, doc));
    }
    let name = new.name.clone().unwrap_or_default();
    let (edits, said, added) = match plan::check_add(flow, doc, &new)? {
        Adding::Same(there) => (plan::plan(flow, doc), words::same_path(&there), None),
        Adding::SameActive => (plan::plan(flow, doc), words::SAME_ACTIVE.to_owned(), None),
        Adding::SameNone => (plan::plan(flow, doc), words::SAME_NONE.to_owned(), None),
        Adding::New => {
            let (added, said) = if new.active {
                (Added::Active, words::ACTIVE_BACK.to_owned())
            } else if new.none {
                (Added::Nothing, words::NONE_BACK.to_owned())
            } else {
                (Added::Group(name.clone()), words::path_added(&name))
            };
            let doc = plan::with(doc, new);
            let edits = match revising {
                Some(Revising::Path(old)) => plan::plan_with_rename(flow, &doc, old, &name),
                _ => plan::plan(flow, &doc),
            };
            (edits, said, Some(added))
        }
    };
    Ok(Addition {
        name,
        edits,
        said,
        added,
    })
}

/// What adding the route `new` writes into the draft once `k` kept its
/// live trial, which tried `tried`, the addition of `new` to the draft as
/// it was before the trial, `before`. The draft is `now` and `flow` after
/// the trial, and holds any change the person made meanwhile, such as a
/// label or another route, so the addition is made again on it and keeps
/// that change. `Err` says, in one sentence, that the route's own
/// sections changed meanwhile: its display group, or the route that
/// holds one of its parts. Then nothing is to be written.
///
/// `vtium-config route use` runs this once the trial ends with `k`.
pub fn add_after_trial(
    before: &Doc,
    flow: &Flow,
    now: &Doc,
    new: &Path,
    tried: &Addition,
) -> Result<Addition, String> {
    let changed = || words::changed_in_trial(&tried.name);
    let group = match &tried.added {
        Some(Added::Group(name)) => Some(name),
        Some(Added::Active | Added::Nothing) => None,
        None => return Err(changed()),
    };
    if group.is_some_and(|name| before.path(name) != now.path(name)) {
        return Err(changed());
    }
    let parts = new.displays.iter().chain(&new.inputs);
    if parts
        .into_iter()
        .any(|sel| goes(before, sel) != goes(now, sel))
    {
        return Err(changed());
    }
    let mut new = new.clone();
    if let Some(name) = group {
        // the trial tried the route under this name, so a default name
        // stays the one the trial showed
        new.name = Some(name.clone());
    }
    let again = add(flow, now, &new, None)?;
    if again.added != tried.added {
        return Err(changed());
    }
    Ok(again)
}

/// Where the part that matches by `sel` goes in `doc`: the display groups
/// whose routes hold it, and whether it roams, stays off or is set aside.
fn goes<'a>(doc: &'a Doc, sel: &str) -> (Vec<Option<&'a str>>, bool, bool, bool) {
    let held = |list: &[String]| list.iter().any(|s| s == sel);
    let groups = doc
        .paths
        .iter()
        .filter(|p| held(&p.displays) || held(&p.inputs))
        .map(|p| p.name.as_deref())
        .collect();
    (
        groups,
        held(&doc.roaming),
        held(&doc.off),
        held(&doc.ignored),
    )
}

/// What removing the route of the display group `name` does: the edits
/// that take the display group and its rules out of the configuration,
/// and the sentence that names the parts that then have no terminal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Removal {
    /// The edits that remove the route.
    pub edits: Vec<ConfEdit>,
    /// The sentence of [`words::lose_terminal`] for the route's displays
    /// and input devices.
    pub lost: String,
}

/// What removing the route of the display group `name` from `doc` does,
/// or `None` where `doc` has no route of that name.
///
/// Delete on the Flow tab and `vtium-config route rm` run this.
///
/// References:
/// - The UI spec's Displays and keyboards, "How do I remove a route?"
///   (docs/design-notes/vtium-config/ui-spec/heads-and-rules.md): one
///   question that names the parts that lose their terminal, and one
///   change.
pub fn remove(flow: &Flow, doc: &Doc, name: &str) -> Option<Removal> {
    let (rest, path) = plan::revise(doc, &Revising::Path(name.to_owned()))?;
    let parts: Vec<String> = path
        .displays
        .iter()
        .map(|s| part_name(flow, doc, Kind::Display, s))
        .chain(
            path.inputs
                .iter()
                .map(|s| part_name(flow, doc, Kind::Input, s)),
        )
        .collect();
    Some(Removal {
        edits: plan::plan(flow, &rest),
        lost: words::lose_terminal(&parts),
    })
}

/// The edits that give the part of `kind` that matches by `sel` the
/// label `label` in `doc`, or take its label away where `label` is blank,
/// and what the message line and the command say then. `Err` says why
/// the label is refused: it starts with `#`, which vtium.conf reads as a
/// comment, or it holds a control character, such as a new line, which
/// would write a line of its own into vtium.conf.
///
/// Enter on a part's Label on the Flow tab and `vtium-config label` run
/// this.
///
/// References:
/// - ADR-1403 D7, "Labels": what a label holds, and that it belongs to
///   its part.
pub fn label(
    flow: &Flow,
    doc: &Doc,
    kind: Kind,
    sel: &str,
    label: &str,
) -> Result<(Vec<ConfEdit>, String), String> {
    let label = label.trim();
    if label.starts_with('#') {
        return Err(words::LABEL_HASH.to_owned());
    }
    if label.chars().any(char::is_control) {
        return Err(words::LABEL_CONTROL.to_owned());
    }
    let mut doc = doc.clone();
    plan::set_label(&mut doc, kind, sel, label);
    let said = if label.is_empty() {
        words::LABEL_REMOVED.to_owned()
    } else {
        words::label_set(label)
    };
    Ok((plan::plan(flow, &doc), said))
}

/// The match of the connected part of `kind` that a person names `name`:
/// its connector or its device name, or its label in `doc`. A match as a
/// rule writes it, such as `edid:…`, `class:keyboard` or `*`, names
/// itself. `None` where no part has that name.
///
/// A device name picks that device. A label keeps its saved match, even
/// when several connected devices share the same EDID or USB serial.
///
/// References:
/// - ADR-1403 D7: a label belongs to the part that its match names.
pub fn find(flow: &Flow, doc: &Doc, kind: Kind, name: &str) -> Option<String> {
    let named = flow.devices(kind).iter().filter(|d| d.found).find_map(|d| {
        if d.name == name {
            let own = paths::own_key(flow, kind, d);
            return (!own.is_empty()).then_some(own);
        }
        d.keys
            .iter()
            .find(|key| doc.label(kind, key) == Some(name))
            .cloned()
    });
    named.or_else(|| (name == "*" || name.contains(':')).then(|| name.to_owned()))
}

/// The route `new` with the parts named `displays` and `inputs` picked as
/// the Flow tab picks them from PARTS, each found by [`find`]. `Err` says
/// which name no part has.
pub fn pick(
    flow: &Flow,
    doc: &Doc,
    mut new: Path,
    displays: &[String],
    inputs: &[String],
) -> Result<Path, String> {
    for name in displays {
        let sel = find(flow, doc, Kind::Display, name).ok_or_else(|| words::no_display(name))?;
        if !new.has(&Piece::Display(sel.clone())) {
            new.pick_part(flow, Piece::Display(sel));
        }
    }
    for name in inputs {
        let sel = find(flow, doc, Kind::Input, name).ok_or_else(|| words::no_input(name))?;
        if !new.has(&Piece::Input(sel.clone())) {
            new.pick_part(flow, Piece::Input(sel));
        }
    }
    Ok(new)
}

/// A part as a sentence names it: its label, else the name of the one
/// connected device it matches, else its title.
fn part_name(flow: &Flow, doc: &Doc, kind: Kind, sel: &str) -> String {
    if let Some(label) = doc.label(kind, sel) {
        return label.to_owned();
    }
    let wide = sel == "*" || sel.starts_with("class:");
    flow.devices(kind)
        .iter()
        .find(|d| !wide && d.found && d.keys.iter().any(|k| k == sel))
        .map_or_else(|| paths::title(flow, kind, sel).0, |d| d.name.clone())
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use vtium_settings::{Class, Edid, Identity};

    use super::*;
    use crate::document::conf::apply_all;
    use crate::flowmodel::{Present, build};

    /// HDMI-A-1 and DP-1 with an EDID each, and two keyboards.
    fn present() -> Present {
        let display = |connector: &str, serial: &str| {
            let mut id = Identity::display();
            id.card = Some("pci-0000:00:01.0".to_owned());
            id.connector = Some(connector.to_owned());
            id.edid = Some(Edid {
                maker: "GSM".to_owned(),
                product: 0x5b88,
                serial: serial.to_owned(),
            });
            id
        };
        let keyboard = |name: &str, product: u16| {
            let mut id = Identity::input().with_class(Class::Keyboard);
            id.name = Some(name.to_owned());
            id.id = Some((0x046d, product));
            id
        };
        Present {
            devices: vec![
                display("HDMI-A-1", "LEFT0001"),
                display("DP-1", "RIGHT0001"),
                keyboard("Left keyboard", 0xc31c),
                keyboard("Right keyboard", 0xc31d),
            ],
            udev: false,
        }
    }

    const TWO: &str = "version = 1\n[display-group console]\nvt = 5\n[display-group desk]\n[rules]\ndisplay edid:GSM:0x5b88:LEFT0001 -> desk\ndisplay * -> console\ninput id:046d:c31c -> desk\n[labels]\ninput id:046d:c31d = Spare\n";

    fn read(text: &str) -> (Flow, Doc) {
        let flow = build(text, &present(), None);
        let doc = paths::read(&flow);
        (flow, doc)
    }

    // a part is found by its connector or device name, by its label, or
    // by a match as a rule writes it, and by nothing else
    #[test]
    fn a_part_is_found_by_its_name_its_label_or_its_match() {
        let (flow, doc) = read(TWO);
        assert_eq!(
            find(&flow, &doc, Kind::Display, "DP-1").as_deref(),
            Some("edid:GSM:0x5b88:RIGHT0001")
        );
        assert_eq!(
            find(&flow, &doc, Kind::Input, "Spare").as_deref(),
            Some("id:046d:c31d")
        );
        assert_eq!(
            find(&flow, &doc, Kind::Input, "class:keyboard").as_deref(),
            Some("class:keyboard")
        );
        assert_eq!(find(&flow, &doc, Kind::Input, "DP-1"), None);
        assert_eq!(find(&flow, &doc, Kind::Display, "Spare"), None);
    }

    #[test]
    fn a_shared_display_label_picks_the_saved_edid() {
        let mut pair = present();
        for id in &mut pair.devices {
            if let Some(edid) = &mut id.edid {
                edid.serial = "0".to_owned();
            }
        }
        let text = "version = 1\n[display-group console]\n[rules]\n\
                    display edid:GSM:0x5b88:0 -> console\n\
                    [labels]\ndisplay edid:GSM:0x5b88:0 = Pair\n";
        let flow = build(text, &pair, None);
        let doc = paths::read(&flow);
        assert_eq!(
            find(&flow, &doc, Kind::Display, "DP-1").as_deref(),
            Some("connector:pci-0000:00:01.0/DP-1")
        );
        let gone = build(text, &Present::default(), None);
        assert_eq!(
            find(&gone, &paths::read(&gone), Kind::Display, "Pair"),
            None
        );
        assert_eq!(
            find(&flow, &doc, Kind::Display, "Pair").as_deref(),
            Some("edid:GSM:0x5b88:0")
        );
    }

    #[test]
    fn a_shared_keyboard_label_picks_the_saved_usb_serial() {
        let mut pair = present();
        pair.udev = true;
        for (port, id) in pair
            .devices
            .iter_mut()
            .filter(|id| id.id.is_some())
            .enumerate()
        {
            id.id = Some((0x046d, 0xc31c));
            id.serial = Some(vtium_settings::UsbSerial {
                vendor: 0x046d,
                product: 0xc31c,
                serial: "0".to_owned(),
            });
            id.path = Some(format!("pci-0000:00:14.0-usb-0:{port}:1.0"));
        }
        let text = "version = 1\n[display-group console]\n[rules]\n\
                    [labels]\ninput serial:046d:c31c:0 = Pair\n";
        let flow = build(text, &pair, None);
        let doc = paths::read(&flow);
        assert_eq!(
            find(&flow, &doc, Kind::Input, "Right keyboard").as_deref(),
            Some("path:pci-0000:00:14.0-usb-0:1:1.0")
        );
        assert_eq!(find(&flow, &doc, Kind::Display, "Pair"), None);
        assert_eq!(
            find(&flow, &doc, Kind::Input, "Pair").as_deref(),
            Some("serial:046d:c31c:0")
        );
    }

    // a removal takes the display group and every rule that sends to it,
    // names each part that loses its terminal, and leaves the other
    // routes as they were
    #[test]
    fn a_removed_route_takes_its_display_group_and_rules_and_names_its_parts() {
        let (flow, doc) = read(TWO);
        let removal = remove(&flow, &doc, "desk").unwrap();
        assert_eq!(
            removal.lost,
            "HDMI-A-1 and Left keyboard lose their terminal."
        );
        let text = apply_all(TWO, &removal.edits).unwrap();
        assert!(!text.contains("desk"), "{text}");
        assert!(text.contains("display * -> console"), "{text}");
        assert!(text.contains("[display-group console]"), "{text}");
        assert_eq!(remove(&flow, &doc, "nowhere"), None);
    }

    // a label is written to [labels] for the part's match, a blank label
    // takes it away, and a label that vtium.conf would read as a comment
    // is refused
    #[test]
    fn a_label_is_given_taken_away_or_refused() {
        let (flow, doc) = read(TWO);
        let (edits, said) = label(
            &flow,
            &doc,
            Kind::Display,
            "edid:GSM:0x5b88:RIGHT0001",
            "Big",
        )
        .unwrap();
        assert_eq!(said, words::label_set("Big"));
        let text = apply_all(TWO, &edits).unwrap();
        assert!(
            text.contains("display edid:GSM:0x5b88:RIGHT0001 = Big"),
            "{text}"
        );
        let (edits, said) = label(&flow, &doc, Kind::Input, "id:046d:c31d", " ").unwrap();
        assert_eq!(said, words::LABEL_REMOVED);
        assert!(!apply_all(TWO, &edits).unwrap().contains("Spare"));
        assert_eq!(
            label(&flow, &doc, Kind::Input, "id:046d:c31d", "#x"),
            Err(words::LABEL_HASH.to_owned())
        );
    }

    // a label that holds a control character is refused, so a new line
    // never writes a line or a section of its own into vtium.conf
    #[test]
    fn a_label_with_a_control_character_is_refused() {
        let (flow, doc) = read(TWO);
        for typed in [
            "Left\n[display-group x]\nvt = 2",
            "Left\rRight",
            "Left\tRight",
            "Left\u{1}",
            "Left\u{1b}[31m",
            "Left\u{7f}",
        ] {
            assert_eq!(
                label(
                    &flow,
                    &doc,
                    Kind::Display,
                    "edid:GSM:0x5b88:RIGHT0001",
                    typed
                ),
                Err(words::LABEL_CONTROL.to_owned()),
                "{typed:?}"
            );
        }
    }

    // once k kept a live trial, the route is added to the draft as it is
    // after the trial, so a change made meanwhile stays; a change to the
    // route's own display group or to where its parts go refuses it
    #[test]
    fn a_kept_trial_adds_the_route_to_the_draft_as_it_is_after_the_trial() {
        // the route puts DP-1's label before Spare's, so the edits made
        // before the trial would write the labels as they were then
        let before = format!("{TWO}display edid:GSM:0x5b88:RIGHT0001 = Right\n");
        let (flow, doc) = read(&before);
        let new = pick(
            &flow,
            &doc,
            Path::default(),
            &["DP-1".to_owned()],
            &["Spare".to_owned()],
        )
        .unwrap();
        let tried = add(&flow, &doc, &new, None).unwrap();
        // a label and a key of another display group changed meanwhile
        let meanwhile = before
            .replace("[display-group desk]\n", "[display-group desk]\nvt = 3\n")
            .replace("= Spare", "= Spare keyboard");
        let (now_flow, now) = read(&meanwhile);
        let again = add_after_trial(&doc, &now_flow, &now, &new, &tried).unwrap();
        assert_eq!(again.added, tried.added);
        let text = apply_all(&meanwhile, &again.edits).unwrap();
        for line in [
            "[display-group display-group-1]\n",
            "display edid:GSM:0x5b88:RIGHT0001 -> display-group-1\n",
            "input id:046d:c31d -> display-group-1\n",
            "[display-group desk]\nvt = 3\n",
            "display edid:GSM:0x5b88:RIGHT0001 = Right\ninput id:046d:c31d = Spare keyboard\n",
        ] {
            assert!(text.contains(line), "{line:?} in {text}");
        }
        // a part of the route went to another display group meanwhile
        let moved = before.replace(
            "input id:046d:c31c -> desk\n",
            "input id:046d:c31c -> desk\ninput id:046d:c31d -> desk\n",
        );
        let (moved_flow, moved_doc) = read(&moved);
        assert_eq!(
            add_after_trial(&doc, &moved_flow, &moved_doc, &new, &tried),
            Err(words::changed_in_trial("display-group-1"))
        );
        // the route's display group came into the draft meanwhile
        let made = before.replace(
            "[display-group desk]\n",
            "[display-group desk]\n[display-group display-group-1]\nvt = 7\n",
        );
        let (made_flow, made_doc) = read(&made);
        assert_eq!(
            add_after_trial(&doc, &made_flow, &made_doc, &new, &tried),
            Err(words::changed_in_trial("display-group-1"))
        );
    }

    // the parts a command names are picked as PARTS picks them, and a
    // name no part has is refused in words that name it
    #[test]
    fn a_command_s_parts_are_picked_by_name() {
        let (flow, doc) = read(TWO);
        let picked = pick(
            &flow,
            &doc,
            Path::default(),
            &["DP-1".to_owned()],
            &["Spare".to_owned()],
        )
        .unwrap();
        assert_eq!(picked.displays, ["edid:GSM:0x5b88:RIGHT0001"]);
        assert_eq!(picked.inputs, ["id:046d:c31d"]);
        let refused = pick(&flow, &doc, Path::default(), &["VGA-9".to_owned()], &[]);
        assert_eq!(refused, Err(words::no_display("VGA-9")));
        let added = add(&flow, &doc, &picked, None).unwrap();
        assert_eq!(
            added.added,
            Some(Added::Group("display-group-1".to_owned()))
        );
        let text = apply_all(TWO, &added.edits).unwrap();
        assert!(
            text.contains("display edid:GSM:0x5b88:RIGHT0001 -> display-group-1"),
            "{text}"
        );
        assert!(
            text.contains("input id:046d:c31d -> display-group-1"),
            "{text}"
        );
    }
}
