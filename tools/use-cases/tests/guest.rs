//! A case played on a guest whose devices are not the case's: each device
//! the case names maps onto one of the guest's, in order, and the case's
//! names of it become the guest's, in its steps, its checks and its files.

use vtium_use_cases::{Case, Device, Plan, Root, Unmapped, on_guest};

const CASE: &str = "kind how-do-i
title How do I show a terminal on a display?
Given
file etc/vtium.conf
    version = 1
    [display-group console]
    vt = 5
    [rules]
    display edid:GSM:0x5b88:LEFT0001 -> console
    input id:046d:c31c -> console
device display HDMI-A-1 GSM:0x5b88:LEFT0001
device display DP-1 DEL:0xa0c1:RIGHT0001
device keyboard 046d:c31c USB Keyboard
When
1. Go to the Flow tab.
2. Highlight HDMI-A-1.
3. Highlight DP-1.
4. Highlight USB Keyboard.
Then
check draft display HDMI-A-1 reaches console
check draft input USB Keyboard reaches console
check screen shows \"HDMI-A-1\"
";

fn guest() -> Vec<Device> {
    [
        "display Virtual-1 RHT:0x1234:",
        "display Virtual-2 RHT:0x1234:0x00000002",
        "keyboard 0001:0001 AT Translated Set 2 keyboard",
        "mouse 0002:0013 VirtualPS/2 VMware VMMouse",
    ]
    .iter()
    .map(|s| Device::parse(s).expect("a guest's device"))
    .collect()
}

fn mapped() -> Case {
    let text = on_guest(CASE, &guest()).unwrap_or_else(|e| panic!("{e}"));
    Case::parse("heads/guest", &text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

#[test]
fn each_device_maps_onto_the_guest_s_of_its_kind_in_order() {
    let case = mapped();
    let specs: Vec<&str> = case.devices.iter().map(|d| d.spec.as_str()).collect();
    assert_eq!(
        specs,
        [
            "display Virtual-1 RHT:0x1234:",
            "display Virtual-2 RHT:0x1234:0x00000002",
            "keyboard 0001:0001 AT Translated Set 2 keyboard",
        ]
    );
}

#[test]
fn the_steps_checks_and_files_name_the_guest_s_devices() {
    let case = mapped();
    let root = Root {
        etc: "/etc/vtium".to_owned(),
        rest: "/srv".to_owned(),
    };
    let plan = Plan::of(&case, &root).expect("the plan");
    let macros: Vec<String> = plan
        .steps
        .iter()
        .flat_map(|s| s.actions.iter().map(|a| format!("{a:?}")))
        .collect();
    assert_eq!(
        macros,
        [
            "Macro(\"Click \\\"Flow\\\"\")",
            "Macro(\"Click \\\"Virtual-1\\\"\")",
            "Macro(\"Click \\\"Virtual-2\\\"\")",
            "Macro(\"Click \\\"AT Translated Set 2 keyboard\\\"\")",
        ]
    );
    let checks: Vec<&str> = plan.steps[3]
        .checks
        .iter()
        .map(|c| c.text.as_str())
        .collect();
    assert_eq!(
        checks,
        [
            "draft display Virtual-1 reaches console",
            "draft input AT Translated Set 2 keyboard reaches console",
            "screen shows \"Virtual-1\"",
        ]
    );
    let conf = &plan.files[0].1;
    assert!(
        conf.contains("display edid:RHT:0x1234: -> console\ninput id:0001:0001 -> console\n"),
        "{conf}"
    );
}

#[test]
fn a_name_inside_a_longer_word_stays() {
    let text = CASE.replace("1. Go to the Flow tab.", "1. Highlight \"eDP-1 DP-10\".");
    let case =
        Case::parse("heads/guest", &on_guest(&text, &guest()).expect("mapped")).expect("the case");
    let plan = Plan::of(
        &case,
        &Root {
            etc: "/etc/vtium".to_owned(),
            rest: "/srv".to_owned(),
        },
    )
    .expect("the plan");
    assert_eq!(plan.steps[0].sentence, "Highlight \"eDP-1 DP-10\".");
}

#[test]
fn a_case_without_devices_reads_as_it_was() {
    let text = "kind how-do-i\ntitle How do I quit?\nGiven\nWhen\n1. Press q.\n";
    assert_eq!(on_guest(text, &guest()).expect("mapped"), text);
}

#[test]
fn a_guest_with_too_few_devices_of_a_kind_fails_naming_the_device() {
    let text = CASE.replace(
        "device keyboard 046d:c31c USB Keyboard",
        "device keyboard 046d:c31c USB Keyboard\ndevice keyboard 04d9:0169 Right keyboard",
    );
    let Unmapped::Lacks(e) = on_guest(&text, &guest()).expect_err("one keyboard short") else {
        panic!("one keyboard short is a device the guest lacks");
    };
    assert!(e.contains("keyboard 04d9:0169 Right keyboard"), "{e}");
    assert!(e.contains("1 keyboard"), "{e}");
}

#[test]
fn a_display_on_a_card_with_no_path_maps_onto_one_of_the_guest_s() {
    let text = CASE.replace(
        "device display DP-1 DEL:0xa0c1:RIGHT0001",
        "device display DP-1 on a card with no path",
    );
    // a guest whose displays all sit on a card with a path has none for it
    let Unmapped::Lacks(e) =
        on_guest(&text, &guest()).expect_err("no display on a card with no path")
    else {
        panic!("a display on a card with no path is a device the guest lacks");
    };
    assert!(e.contains("display DP-1 on a card with no path"), "{e}");
    assert!(e.contains("0 displays on a card with no path"), "{e}");
    let mut theirs = guest();
    theirs.push(Device::parse("display Virtual-9 on a card with no path").expect("a device"));
    let mapped = on_guest(&text, &theirs).expect("mapped");
    assert!(
        mapped.contains("device display Virtual-9 on a card with no path\n"),
        "{mapped}"
    );
    assert!(mapped.contains("3. Highlight Virtual-9.\n"), "{mapped}");
    // the case's other display still maps onto the guest's first
    assert!(
        mapped.contains("device display Virtual-1 RHT:0x1234:\n"),
        "{mapped}"
    );
}
