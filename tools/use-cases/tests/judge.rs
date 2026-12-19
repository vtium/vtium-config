//! The judge of the files: each file check holds or fails over the files
//! of a moment, with what it found when it fails, and a lookup changes no
//! file.

use std::collections::BTreeMap;

use vtium_use_cases::{Check, Device, FileCheck, Files, judge, unchanged};

const INSTALLED: &str = "version = 1
font-name = vtium-builtin
allow-window-ops
[look big]
font-name = mono
font-size = 24
palette = vga
[display-group console]
vt = 5
look = big
[display-group desk]
vt = 6
";

const DRAFT: &str = "version = 1
font-name = vtium-builtin
[look wide]
font-name = mono
[display-group terminal-1]
vt = 7
[display-group terminal-2]
vt = 8
[rules]
display edid:GSM:0x5b88:LEFT0001 -> terminal-1
display edid:DEL:0xa0c1:RIGHT0001 -> terminal-2
input id:046d:c31c -> terminal-1
input id:04d9:0169 -> terminal-2
input * -> ignore
";

fn files() -> Files {
    let mut etc = BTreeMap::new();
    etc.insert("vtium.conf".to_owned(), INSTALLED.to_owned());
    etc.insert(
        "batch.conf".to_owned(),
        "/usr/local/share/fonts/mono.bdf\n".to_owned(),
    );
    Files {
        etc,
        draft: Some(DRAFT.to_owned()),
    }
}

fn devices() -> Vec<Device> {
    [
        "display HDMI-A-1 GSM:0x5b88:LEFT0001",
        "display DP-1 DEL:0xa0c1:RIGHT0001",
        "keyboard 046d:c31c Left keyboard",
        "keyboard 04d9:0169 Right keyboard",
        "keyboard 1a2c:2124 Visitor keyboard",
    ]
    .iter()
    .map(|d| Device::parse(d).expect("a device"))
    .collect()
}

fn check(text: &str) -> FileCheck {
    match Check::parse(text) {
        Ok(Check::File(c)) => c,
        other => panic!("{text}: {other:?}"),
    }
}

fn holds(text: &str) {
    if let Err(e) = judge(&check(text), &files(), &devices()) {
        panic!("{text} fails: {e}");
    }
}

fn fails(text: &str, says: &str) {
    let e = judge(&check(text), &files(), &devices()).expect_err(text);
    assert!(e.contains(says), "{text}: {e}");
}

#[test]
fn a_text_check_reads_its_file() {
    holds("installed has \"allow-window-ops\"");
    holds("installed lacks \"look wide\"");
    holds("draft has \"look wide\"");
    holds("draft lacks \"allow-window-ops\"");
    holds("batch has \"fonts/mono.bdf\"");
    holds("batch lacks \"wide.bdf\"");
    fails(
        "installed has \"look wide\"",
        "the installed vtium.conf lacks \"look wide\"",
    );
    fails(
        "batch has \"wide.bdf\"",
        "the installed batch.conf lacks \"wide.bdf\"",
    );
    fails("draft lacks \"look wide\"", "the draft has \"look wide\"");
}

#[test]
fn a_file_that_is_not_there_holds_no_text() {
    let none = Files::default();
    let e = judge(&check("draft has \"x\""), &none, &[]).expect_err("no draft");
    assert!(e.contains("there is no draft"), "{e}");
    let e = judge(&check("installed has \"x\""), &none, &[]).expect_err("no vtium.conf");
    assert!(e.contains("there is no installed vtium.conf"), "{e}");
    judge(&check("installed lacks \"x\""), &none, &[]).expect("a missing file lacks the text");
}

#[test]
fn a_head_s_value_comes_through_its_look_as_vtium_reads_it() {
    holds("installed head console look big");
    holds("installed head console font-name mono");
    holds("installed head console font-size 24");
    holds("installed head console palette vga");
    // a head with no look takes the top level's value
    holds("installed head desk font-name vtium-builtin");
    fails(
        "installed head console font-name vtium-builtin",
        "the head console has font-name = \"mono\", not vtium-builtin",
    );
    fails(
        "installed head desk look big",
        "the head desk has look = none, not big",
    );
}

#[test]
fn a_look_s_value_is_its_section_s() {
    holds("draft look wide font-name mono");
    holds("installed look big font-size 24");
    fails(
        "installed look big font-name wide",
        "the look big has font-name = \"mono\", not wide",
    );
    fails(
        "installed look small font-name mono",
        "the look small has font-name = none",
    );
}

#[test]
fn a_device_reaches_where_the_file_s_rules_place_it() {
    holds("draft display HDMI-A-1 reaches terminal-1");
    holds("draft display DP-1 reaches terminal-2");
    holds("draft input Left keyboard reaches terminal-1");
    holds("draft input Right keyboard reaches terminal-2");
    holds("draft input Visitor keyboard reaches ignored");
    fails(
        "draft input Visitor keyboard reaches terminal-1",
        "vtium puts Visitor keyboard on ignored, not terminal-1",
    );
    fails(
        "draft display HDMI-A-2 reaches terminal-1",
        "connects no device \"HDMI-A-2\"",
    );
}

// Tier 3's guest has a USB keyboard and a virtio keyboard that share the
// id 0627:0001, so vtium-config names the USB one by its serial and the
// virtio one by its path. The judge places each by the keys its device line
// carries, as vtium reads them from udev.
#[test]
fn a_device_line_s_keys_place_the_device_as_vtium_reads_them() {
    let draft = "version = 1
policy = closed
[display-group terminal-1]
[display-group terminal-2]
[rules]
input serial:0627:0001:68284-0000:00:11.0:00.0-3.2 -> terminal-2
input path:platform-i8042-serio-0 -> terminal-1
";
    let files = Files {
        etc: BTreeMap::new(),
        draft: Some(draft.to_owned()),
    };
    let devices: Vec<Device> = [
        "keyboard 0001:0001 path:platform-i8042-serio-0 AT Translated Set 2 keyboard",
        "keyboard 0627:0001 path:pci-0000:00:11.0-usb-0:3.2:1.0 \
         serial:0627:0001:68284-0000:00:11.0:00.0-3.2 QEMU QEMU USB Keyboard",
        "keyboard 0627:0001 path:pci-0000:00:12.0-platform-virtio-mmio QEMU Virtio Keyboard",
    ]
    .iter()
    .map(|d| Device::parse(d).expect("a device"))
    .collect();
    assert_eq!(devices[1].name, "QEMU QEMU USB Keyboard");
    let place = |name: &str| {
        let text = format!("draft input {name} reaches ignored");
        match judge(&check(&text), &files, &devices) {
            Ok(()) => "ignored".to_owned(),
            Err(e) => e,
        }
    };
    assert!(place("QEMU QEMU USB Keyboard").contains("on terminal-2, not ignored"));
    assert!(place("AT Translated Set 2 keyboard").contains("on terminal-1, not ignored"));
    assert_eq!(place("QEMU Virtio Keyboard"), "ignored");
    for bad in [
        "keyboard 0627:0001 serial:0627:USB QEMU QEMU USB Keyboard",
        "keyboard 0627:0001 path: QEMU QEMU USB Keyboard",
        "keyboard 0627:0001 serial:0627:0001:42",
    ] {
        assert!(Device::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn nothing_changed_compares_every_file_and_the_draft() {
    unchanged(&files(), &files()).expect("the same files");
    let mut moved = files();
    moved
        .etc
        .insert("vtium.conf".to_owned(), "version = 1\n".to_owned());
    let e = unchanged(&files(), &moved).expect_err("vtium.conf moved");
    assert!(e.contains("vtium.conf is now"), "{e}");
    let mut added = files();
    added
        .etc
        .insert("looks/amber.vtlook".to_owned(), String::new());
    let e = unchanged(&files(), &added).expect_err("a file came");
    assert!(e.contains("looks/amber.vtlook is new"), "{e}");
    let mut gone = files();
    gone.etc.remove("batch.conf");
    let e = unchanged(&files(), &gone).expect_err("a file went");
    assert!(e.contains("batch.conf is gone"), "{e}");
    let mut draft = files();
    draft.draft = None;
    let e = unchanged(&files(), &draft).expect_err("the draft went");
    assert!(e.contains("the draft is gone"), "{e}");
}

#[test]
fn the_files_read_from_a_folder() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("judge-files");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("etc/fonts")).expect("the folder");
    std::fs::write(dir.join("etc/vtium.conf"), INSTALLED).expect("vtium.conf");
    std::fs::write(dir.join("etc/fonts/mono.vtfrit"), "source=x\n").expect("a frit");
    let read = Files::read(&dir).expect("the files");
    assert_eq!(
        read.etc.keys().collect::<Vec<_>>(),
        ["fonts/mono.vtfrit", "vtium.conf"]
    );
    assert_eq!(read.draft, None);
    std::fs::write(dir.join("draft"), DRAFT).expect("the draft");
    assert_eq!(
        Files::read(&dir).expect("the files").draft.as_deref(),
        Some(DRAFT)
    );
    let e = Files::read(&dir.join("nothing")).expect_err("no folder");
    assert!(e.contains("nothing"), "{e}");
}

#[test]
fn the_files_leave_out_what_is_no_file() {
    // a running console's control socket in the folder, as the stand-in
    // machine keeps its run directory beside its configuration
    // A long Cargo target path can exceed the Unix socket address limit.
    let dir = std::env::temp_dir().join(format!("vtium-judge-{}", std::process::id()));
    std::fs::create_dir(&dir).expect("a fresh test directory");
    std::fs::create_dir_all(dir.join("etc/run/tty5")).expect("the folders");
    std::fs::write(dir.join("etc/vtium.conf"), "version = 1\n").expect("vtium.conf");
    let socket =
        std::os::unix::net::UnixListener::bind(dir.join("etc/run/tty5/control")).expect("a socket");
    let read = Files::read(&dir).expect("the files");
    drop(socket);
    std::fs::remove_dir_all(&dir).expect("remove the test directory");
    assert_eq!(read.etc.keys().collect::<Vec<_>>(), ["vtium.conf"]);
}
