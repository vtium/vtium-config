//! The reader: each sentence of a step, each check, each device and each
//! other line of a case, and the lines it refuses with their line number.

use vtium_use_cases::{
    Case, Check, Device, Draft, Entry, Fact, FileCheck, Kind, Section, Step, Which,
};

/// A short case of one kind whose `Given` goes on with `body`, which
/// begins on line 14 and holds the rest of the case.
fn case(body: &str) -> String {
    format!(
        "kind how-do-i\ntitle How do I do a thing?\nintro The thing.\n\nGiven\nfile etc/vtium.conf\n    version = 1\n    [display-group console]\n    vt = 5\nfont fonts/mono.bdf 8x16\nfrit mono\n    source=bdf:ROOT/fonts/mono.bdf\n\n{body}"
    )
}

fn entries(c: &Case) -> Vec<&Entry> {
    c.lines.iter().map(|l| &l.entry).collect()
}

#[test]
fn each_sentence_reads_as_its_step() {
    let s = |t: &str| Step::parse(t).unwrap_or_else(|e| panic!("{t}: {e}"));
    let own = |t: &str| t.to_owned();
    assert_eq!(s("Go to the Looks tab."), Step::Tab(own("Looks")));
    assert_eq!(s("Start on the Flow tab."), Step::Tab(own("Flow")));
    assert_eq!(s("Choose New look."), Step::Choose(own("New look")));
    assert_eq!(s("Choose \"24 pt.\"."), Step::Choose(own("24 pt.")));
    assert_eq!(
        s("Highlight the look wide."),
        Step::Highlight(own("the look wide"))
    );
    assert_eq!(
        s("Set Font set to mono."),
        Step::Set {
            field: own("Font set"),
            value: own("mono")
        }
    );
    assert_eq!(s("Erase the name."), Step::Erase);
    assert_eq!(s("Erase the text."), Step::Erase);
    assert_eq!(s("Type Left screen."), Step::Type(own("Left screen")));
    assert_eq!(
        s("Press y to save and quit."),
        Step::Press {
            key: own("y"),
            label: Some(own("save and quit"))
        }
    );
    assert_eq!(
        s("Press y for yes."),
        Step::Press {
            key: own("y"),
            label: Some(own("yes"))
        }
    );
    assert_eq!(
        s("Press Esc."),
        Step::Press {
            key: own("Esc"),
            label: None
        }
    );
    assert_eq!(s("Wait 5 seconds."), Step::Wait(5));
    assert_eq!(
        s("Run `vtium-config activate ROOT/fonts/wide.bdf --dry-run`."),
        Step::Run(own("vtium-config activate ROOT/fonts/wide.bdf --dry-run"))
    );
    assert_eq!(s("Restart vtium."), Step::Restart);
    assert_eq!(s("Log out of the console and log in again."), Step::Login);
    assert_eq!(
        s("A program asks for a grid of 100x40."),
        Step::Grid {
            cols: 100,
            rows: 40
        }
    );
    // the text comes from the indented lines below, which the case reads
    assert_eq!(
        s("Edit vtium.conf in another editor."),
        Step::Edit(String::new())
    );
}

#[test]
fn a_sentence_that_is_no_step_fails() {
    for (sentence, says) in [
        ("Go to the Looks tab", "period"),
        ("Go to Looks.", "the NAME tab"),
        ("Set Font set mono.", "Set FIELD to VALUE"),
        ("Press Left Arrow.", "is not one key"),
        ("Wait a bit.", "Wait N seconds"),
        ("Run vtium-config install.", "Run `COMMAND`"),
        ("Type \"\".", "the text is empty"),
        ("Jump to the moon.", "is not a step"),
        ("A program asks for a grid of 100.", "COLSxROWS"),
        ("A program asks for a grid of 0x40.", "each 1 or more"),
        ("A program asks for a grid of 100x40 cells.", "COLSxROWS"),
        ("Edit batch.conf in another editor.", "is not a step"),
    ] {
        let e = Step::parse(sentence).expect_err(sentence);
        assert!(e.contains(says), "{sentence}: {e}");
    }
}

#[test]
fn each_check_reads() {
    let c = |t: &str| Check::parse(t).unwrap_or_else(|e| panic!("{t}: {e}"));
    let own = |t: &str| t.to_owned();
    assert_eq!(
        c("screen shows \"Keep this look?\""),
        Check::Screen {
            shows: true,
            text: own("Keep this look?")
        }
    );
    assert_eq!(
        c("screen lacks \"already\""),
        Check::Screen {
            shows: false,
            text: own("already")
        }
    );
    assert_eq!(
        c("said shows \"nothing was saved\""),
        Check::Said {
            shows: true,
            text: own("nothing was saved")
        }
    );
    assert_eq!(
        c("said lacks \"error\""),
        Check::Said {
            shows: false,
            text: own("error")
        }
    );
    assert_eq!(
        c("batch has \"fonts/wide.bdf\""),
        Check::File(FileCheck::Text {
            file: Which::Batch,
            has: true,
            text: own("fonts/wide.bdf")
        })
    );
    assert_eq!(
        c("installed lacks \"no-allow-font-ops\""),
        Check::File(FileCheck::Text {
            file: Which::Installed,
            has: false,
            text: own("no-allow-font-ops")
        })
    );
    assert_eq!(
        c("draft has \"Left screen\""),
        Check::File(FileCheck::Text {
            file: Which::Draft,
            has: true,
            text: own("Left screen")
        })
    );
    assert_eq!(
        c("installed head console font-size 24"),
        Check::File(FileCheck::Value {
            file: Which::Installed,
            section: Section::Head(own("console")),
            key: own("font-size"),
            value: own("24")
        })
    );
    assert_eq!(
        c("draft look Monoid-Nerd font-name mono"),
        Check::File(FileCheck::Value {
            file: Which::Draft,
            section: Section::Look(own("Monoid-Nerd")),
            key: own("font-name"),
            value: own("mono")
        })
    );
    assert_eq!(
        c("draft input Visitor keyboard reaches ignored"),
        Check::File(FileCheck::Reaches {
            file: Which::Draft,
            input: true,
            device: own("Visitor keyboard"),
            place: own("ignored")
        })
    );
    assert_eq!(
        c("draft display HDMI-A-1 reaches terminal-1"),
        Check::File(FileCheck::Reaches {
            file: Which::Draft,
            input: false,
            device: own("HDMI-A-1"),
            place: own("terminal-1")
        })
    );
    for (text, fact, value) in [
        ("console font wide", Fact::Font, "wide"),
        ("console draws mono", Fact::Draws, "mono"),
        ("console fell-back yes", Fact::FellBack, "yes"),
        ("console cell 16x32", Fact::Cell, "16x32"),
        ("console grid 100x30", Fact::Grid, "100x30"),
        ("console palette vga", Fact::Palette, "vga"),
    ] {
        assert_eq!(
            c(text),
            Check::Console {
                fact,
                value: own(value)
            },
            "{text}"
        );
    }
    assert_eq!(
        c("console received \"\\e]50;trial:24:mono\""),
        Check::Received {
            has: true,
            text: own("\x1b]50;trial:24:mono")
        }
    );
    assert_eq!(
        c("console never-received \"\\e[8;\""),
        Check::Received {
            has: false,
            text: own("\x1b[8;")
        }
    );
    assert_eq!(c("exited 0"), Check::Exited(Some(0)));
    assert_eq!(c("exited no"), Check::Exited(None));
    assert_eq!(c("nothing changed"), Check::Unchanged);
}

#[test]
fn a_check_that_does_not_read_fails() {
    for (text, says) in [
        ("screen shows Keep", "a quoted text"),
        ("screen shows \"Keep", "a closing quote"),
        ("screen shows \"\"", "empty"),
        ("home has \"x\"", "not draft, installed or batch"),
        ("console cell big", "WxH"),
        ("console grid 100", "COLSxROWS"),
        ("console fell-back maybe", "yes or no"),
        ("console colour vga", "unknown check"),
        ("exited soon", "a status"),
        ("draft display HDMI-A-1 goes terminal-1", "reaches"),
        ("draft display reaches terminal-1", "a device"),
        ("everything is fine", "unknown check"),
    ] {
        let e = Check::parse(text).expect_err(text);
        assert!(e.contains(says), "{text}: {e}");
    }
}

#[test]
fn each_device_reads() {
    let d = Device::parse("display HDMI-A-1 GSM:0x5b88:LEFT0001").expect("a display");
    assert_eq!(d.name, "HDMI-A-1");
    assert_eq!(d.spec, "display HDMI-A-1 GSM:0x5b88:LEFT0001");
    assert_eq!(d.identity.connector.as_deref(), Some("HDMI-A-1"));
    let edid = d.identity.edid.expect("an EDID");
    assert_eq!(
        (edid.maker.as_str(), edid.product, edid.serial.as_str()),
        ("GSM", 0x5b88, "LEFT0001")
    );

    let d = Device::parse("display HDMI-A-1").expect("a display with no EDID");
    assert_eq!(d.identity.edid, None);
    // every case's card sits at the PCI address of tier 3's guest's card
    assert_eq!(d.identity.card.as_deref(), Some("pci-0000:00:01.0"));

    // a display on a card with no path, such as a virtual card
    let d = Device::parse("display Virtual-1 on a card with no path").expect("a card with no path");
    assert_eq!(d.name, "Virtual-1");
    assert_eq!(d.identity.connector.as_deref(), Some("Virtual-1"));
    assert_eq!((d.identity.card, d.identity.edid), (None, None));
    let d = Device::parse("display DVI-I-1 AOC:0x2270:DESK0001 on a card with no path")
        .expect("an EDID on a card with no path");
    assert_eq!(d.identity.card, None);
    assert_eq!(
        d.identity.edid.map(|e| e.serial),
        Some("DESK0001".to_owned())
    );

    let d = Device::parse("keyboard 046d:c31c USB Keyboard").expect("a keyboard");
    assert_eq!(d.name, "USB Keyboard");
    assert_eq!(d.identity.id, Some((0x046d, 0xc31c)));
    assert_eq!(d.identity.name.as_deref(), Some("USB Keyboard"));
    assert!(d.identity.counts_as_keyboard());

    let d = Device::parse("mouse 046d:c077 USB Mouse").expect("a mouse");
    assert!(!d.identity.counts_as_keyboard());

    for (spec, says) in [
        ("display", "device display CONNECTOR"),
        ("display HDMI-A-1 GSM:5b88", "MAKER:PRODUCT:SERIAL"),
        ("display HDMI-A-1 GSM:zz:1", "not hex"),
        ("display HDMI-A-1 on a card", "MAKER:PRODUCT:SERIAL"),
        (
            "keyboard 046d:c31c",
            "VENDOR:PRODUCT [path:PATH] [serial:VENDOR:PRODUCT:SERIAL] NAME",
        ),
        ("keyboard 046d USB Keyboard", "VENDOR:PRODUCT"),
        ("tablet 056a:0001 Pen", "not display, keyboard or mouse"),
    ] {
        let e = Device::parse(spec).expect_err(spec);
        assert!(e.contains(says), "{spec}: {e}");
    }
}

#[test]
fn a_case_reads_its_machine_and_its_lines_in_order() {
    let text = format!(
        "{}\ndevice display HDMI-A-1 GSM:0x5b88:LEFT0001\ndraft\n    version = 1\n    font-name = ROOT/fonts\n\nThen\nat the start\ncheck console draws vtium-builtin\n\nWhen\n1. Go to the Looks tab.\nnote The Looks tab lists the looks.\n# a comment the help leaves out\n2. Choose New look.\nThen\nlook-for the new look's card\nat the card\ncheck screen shows \"New look\"\n",
        case("")
    );
    let c = Case::parse("looks/a-thing", &text).expect("the case");
    assert_eq!(c.name, "looks/a-thing");
    assert_eq!(c.kind, Kind::HowDoI);
    assert_eq!(c.title, "How do I do a thing?");
    assert_eq!(c.intro, ["The thing."]);
    assert_eq!(c.terminal, (100, 30));
    assert_eq!(c.head, "console");
    assert_eq!(
        c.files,
        [
            (
                "etc/vtium.conf".to_owned(),
                "version = 1\n[display-group console]\nvt = 5\n".to_owned()
            ),
            (
                "etc/fonts/mono.vtfrit".to_owned(),
                "source=bdf:ROOT/fonts/mono.bdf\n".to_owned()
            ),
        ]
    );
    assert_eq!(c.fonts, [("fonts/mono.bdf".to_owned(), (8, 16))]);
    assert_eq!(c.devices.len(), 1);
    assert_eq!(
        c.draft,
        Draft::Text("version = 1\nfont-name = ROOT/fonts\n".to_owned())
    );
    let numbers: Vec<usize> = c.lines.iter().map(|l| l.number).collect();
    assert_eq!(numbers, [21, 22, 25, 26, 28, 30, 31, 32]);
    let e = entries(&c);
    assert_eq!(*e[0], Entry::At("the start".to_owned()));
    assert!(matches!(e[1], Entry::Check { text, .. } if text == "console draws vtium-builtin"));
    assert!(
        matches!(e[2], Entry::Step { number: 1, sentence, step: Step::Tab(_) } if sentence == "Go to the Looks tab.")
    );
    assert_eq!(
        *e[3],
        Entry::Note("The Looks tab lists the looks.".to_owned())
    );
    assert!(matches!(e[4], Entry::Step { number: 2, .. }));
    assert_eq!(*e[5], Entry::LookFor("the new look's card".to_owned()));
    assert_eq!(*e[6], Entry::At("the card".to_owned()));
    assert!(matches!(
        e[7],
        Entry::Check {
            check: Check::Screen { shows: true, .. },
            ..
        }
    ));
}

#[test]
fn the_optional_lines_read() {
    let text = "kind how-do-i\ntitle How do I do a thing?\nwaits-for the fix of the grid\nsee looks/other\nsee docs/config.md\n\nGiven\nterminal 80x25\nhead desk\ndraft from-installed\n\nWhen\n1. Press q.\n";
    let c = Case::parse("looks/a-thing", text).expect("the case");
    assert_eq!(c.terminal, (80, 25));
    assert_eq!(c.head, "desk");
    assert_eq!(c.waits_for.as_deref(), Some("the fix of the grid"));
    assert_eq!(c.see, ["looks/other", "docs/config.md"]);
    assert_eq!(c.draft, Draft::FromInstalled);
}

#[test]
fn each_kind_needs_its_title() {
    for (kind, title, k) in [
        ("how-do-i", "How do I go?", Kind::HowDoI),
        ("i-want-to", "I want to go.", Kind::IWantTo),
        ("check-if", "Check if it went.", Kind::CheckIf),
    ] {
        let text = format!("kind {kind}\ntitle {title}\nGiven\nWhen\n1. Press q.\n");
        let c = Case::parse("a/b", &text).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(c.kind, k);
        let wrong = format!("kind {kind}\ntitle Go somewhere.\nGiven\nWhen\n1. Press q.\n");
        let e = Case::parse("a/b", &wrong).expect_err(kind);
        assert!(e.contains("begins"), "{e}");
    }
}

#[test]
fn a_line_that_does_not_read_fails_with_its_number() {
    for (body, line, says) in [
        (
            "When\n1. Press q.\n3. Press q.\n",
            16,
            "step 3 should be step 2",
        ),
        ("When\n1. Fly away.\n", 15, "is not a step"),
        (
            "When\n1. Press q.\nThen\ncheck the moon\n",
            17,
            "unknown check",
        ),
        (
            "When\n1. Press q.\nwhatever this is\n",
            16,
            "unknown line whatever",
        ),
        ("    stray\n", 14, "indented line"),
        (
            "Then\nlook-for the card\nWhen\n1. Press q.\n",
            15,
            "follows a step",
        ),
        ("When\nnote The card.\n1. Press q.\n", 15, "follows a step"),
        ("font fonts/x.bdf big\nWhen\n1. Press q.\n", 14, "WxH"),
        (
            "font fonts/x.bdf 99x16\nWhen\n1. Press q.\n",
            14,
            "1 to 64 pixels wide",
        ),
        ("file ../outside\nWhen\n1. Press q.\n", 14, "under the root"),
        (
            "file /etc/passwd\nWhen\n1. Press q.\n",
            14,
            "under the root",
        ),
        ("terminal big\nWhen\n1. Press q.\n", 14, "COLSxROWS"),
        (
            "draft from-somewhere\nWhen\n1. Press q.\n",
            14,
            "draft from-installed",
        ),
        (
            "device tablet 1:2 Pen\nWhen\n1. Press q.\n",
            14,
            "not display, keyboard or mouse",
        ),
    ] {
        let e = Case::parse("a/b", &case(body)).expect_err(body);
        assert!(e.starts_with(&format!("a/b:{line}: ")), "{body:?}: {e}");
        assert!(e.contains(says), "{body:?}: {e}");
    }
    for (text, says) in [
        (
            "title How do I go?\nGiven\nWhen\n1. Press q.\n",
            "needs a kind line",
        ),
        (
            "kind how-do-i\ntitle How do I go?\nGiven\n",
            "needs numbered steps",
        ),
        (
            "kind how-do-i\nkind how-do-i\ntitle How do I go?\nGiven\nWhen\n1. Press q.\n",
            "one kind line",
        ),
        (
            "kind maybe\ntitle How do I go?\nGiven\nWhen\n1. Press q.\n",
            "how-do-i, i-want-to or check-if",
        ),
    ] {
        let e = Case::parse("a/b", text).expect_err(text);
        assert!(e.contains(says), "{text:?}: {e}");
    }
}

/// A case reads in three parts, each under its heading: the machine under
/// Given, once and first; the steps and their notes under When; and the
/// checks, their points and what to look for under Then, after Given or
/// after a When. A line in the wrong part fails with its line.
#[test]
fn each_line_belongs_to_its_part() {
    for (body, line, says) in [
        (
            "When\n1. Press q.\nfile etc/late.conf\n",
            16,
            "file lines belong under Given",
        ),
        (
            "When\n1. Press q.\nintro Late.\n",
            16,
            "intro lines come before Given",
        ),
        (
            "When\n1. Press q.\ncheck exited 0\n",
            16,
            "check lines belong under Then",
        ),
        (
            "When\n1. Press q.\nat the end\n",
            16,
            "at lines belong under Then",
        ),
        (
            "When\n1. Press q.\nThen\nnote Late.\n",
            17,
            "note lines belong under When",
        ),
        (
            "When\n1. Press q.\nThen\n2. Press q.\n",
            17,
            "a numbered step belongs under When",
        ),
        ("1. Press q.\n", 14, "a numbered step belongs under When"),
        (
            "When\nWhen\n1. Press q.\n",
            15,
            "a When follows Given or a Then",
        ),
        (
            "When\nThen\ncheck exited 0\n",
            15,
            "a When holds a numbered step before its Then",
        ),
        (
            "When\n1. Press q.\nThen\ncheck exited 0\nThen\n",
            18,
            "Then follows Given or a When",
        ),
        ("When\n1. Press q.\nGiven\n", 16, "Given comes once"),
        (
            "When\n1. Press q.\nThen\nWhen\n",
            17,
            "a When holds a numbered step",
        ),
    ] {
        let e = Case::parse("a/b", &case(body)).expect_err(body);
        assert!(e.starts_with(&format!("a/b:{line}: ")), "{body:?}: {e}");
        assert!(e.contains(says), "{body:?}: {e}");
    }
    // the head comes first, and Given before the first When
    for (text, line, says) in [
        (
            "kind how-do-i\ntitle How do I go?\nWhen\n1. Press q.\n",
            3,
            "When follows Given",
        ),
        (
            "kind how-do-i\ntitle How do I go?\nThen\n",
            3,
            "Then follows Given or a When",
        ),
        (
            "kind how-do-i\ntitle How do I go?\nfile etc/vtium.conf\n",
            3,
            "file lines belong under Given",
        ),
    ] {
        let e = Case::parse("a/b", text).expect_err(text);
        assert!(e.starts_with(&format!("a/b:{line}: ")), "{text:?}: {e}");
        assert!(e.contains(says), "{text:?}: {e}");
    }
    // a Then may follow Given, for the checks at the start, and a case
    // may end after a When or after a Then
    for body in [
        "Then\ncheck console draws mono\nWhen\n1. Press q.\n",
        "When\n1. Press q.\n",
        "When\n1. Press q.\nThen\ncheck exited 0\n",
    ] {
        Case::parse("a/b", &case(body)).unwrap_or_else(|e| panic!("{body:?}: {e}"));
    }
}

#[test]
fn a_tab_in_a_case_fails() {
    // the plan is tab-separated, so no field of a case may hold a tab
    let e = Case::parse("a/b", &case("When\n1. Type a\tb.\n")).expect_err("a tab");
    assert!(e.contains("tab"), "{e}");
}

/// An edit as text takes the indented lines below its step as the text
/// the person leaves in the editor, and one with none fails at its line.
#[test]
fn an_edit_as_text_holds_the_indented_text_below_it() {
    let text = case(
        "When\n1. Go to the Looks tab.\n2. Press e to edit as text.\n    version = 1\nnote The editor saves the file.\n",
    );
    let c = Case::parse("looks/a-thing", &text).expect("the case");
    let e = entries(&c);
    assert!(
        matches!(e[1], Entry::Step { number: 2, step: Step::EditAsText { key, text }, .. } if key == "e" && text == "version = 1\n"),
        "{e:?}"
    );
    let bare = case("When\n1. Go to the Looks tab.\n2. Press e to edit as text.\n");
    let why = Case::parse("looks/a-thing", &bare).expect_err("an edit as text with no text");
    assert!(
        why.starts_with("looks/a-thing:16: an edit as text holds the text"),
        "{why}"
    );
}

/// An edit in another editor takes the indented lines below its step as
/// vtium.conf's new text, as a `file` line takes its own; a line after
/// them ends the text, and an edit with none fails at its step's line.
#[test]
fn an_edit_in_another_editor_holds_the_indented_text_below_it() {
    let text = case(
        "When\n1. Go to the Looks tab.\n2. Edit vtium.conf in another editor.\n    version = 1\n    font-size = 30\nnote The other editor saves the file.\n3. Press Ctrl-S to save.\n",
    );
    let c = Case::parse("looks/a-thing", &text).expect("the case");
    let e = entries(&c);
    assert!(
        matches!(e[1], Entry::Step { number: 2, step: Step::Edit(t), .. } if t == "version = 1\nfont-size = 30\n"),
        "{e:?}"
    );
    assert_eq!(
        *e[2],
        Entry::Note("The other editor saves the file.".to_owned())
    );
    let bare = case(
        "When\n1. Go to the Looks tab.\n2. Edit vtium.conf in another editor.\n3. Press Ctrl-S to save.\n",
    );
    let why = Case::parse("looks/a-thing", &bare).expect_err("an edit with no text");
    assert!(
        why.starts_with("looks/a-thing:16: an edit in another editor holds vtium.conf's new text"),
        "{why}"
    );
    // an indented line under any other step belongs to nothing
    let stray = case("When\n1. Go to the Looks tab.\n    font-size = 30\n");
    let why = Case::parse("looks/a-thing", &stray).expect_err("a stray indented line");
    assert!(
        why.starts_with("looks/a-thing:16: an indented line belongs under"),
        "{why}"
    );
}
