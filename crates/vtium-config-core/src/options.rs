//! The command line's options that need a value, in the one table that the
//! parser, `--help` and vtium-config(1) read.

/// An option that needs a value: its name, the value as the usage writes
/// it, whether that value names a path or a program, and what the option
/// does, as `--help` and vtium-config(1) show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValueOption {
    pub name: &'static str,
    pub value: &'static str,
    pub path: bool,
    pub does: &'static str,
}

/// Every option that needs a value: the one table the parser reads its
/// options from, the usage and vtium-config(1) list them from, and root's
/// refusal reads the path and program options from (vtium-config's `cli::root_refusal`), so
/// an option the parser takes cannot be missed by the refusal or the help. Run as root, vtium-config takes none of the flagged
/// ones, so `sudo vtium-config` reads and writes only the system's
/// directories and runs only the console it was built with.
pub const VALUE_OPTIONS: [ValueOption; 14] = [
    ValueOption {
        name: "--configdir",
        value: "DIR",
        path: true,
        does: crate::words::CONFIGDIR_DOES,
    },
    ValueOption {
        name: "--frits",
        value: "DIR",
        path: true,
        does: crate::words::FRITS_DOES,
    },
    ValueOption {
        name: "--sudo",
        value: "PROGRAM",
        path: true,
        does: crate::words::SUDO_DOES,
    },
    ValueOption {
        name: "--vtium",
        value: "PROGRAM",
        path: true,
        does: crate::words::VTIUM_DOES,
    },
    ValueOption {
        name: "--kbd-dir",
        value: "DIR",
        path: true,
        does: crate::words::KBD_DIR_DOES,
    },
    ValueOption {
        name: "--font-dir",
        value: "DIR",
        path: true,
        does: crate::words::FONT_DIR_DOES,
    },
    ValueOption {
        name: "--vconsole-conf",
        value: "FILE",
        path: true,
        does: crate::words::VCONSOLE_CONF_DOES,
    },
    ValueOption {
        name: "--kernel-cmdline",
        value: "FILE",
        path: true,
        does: crate::words::KERNEL_CMDLINE_DOES,
    },
    ValueOption {
        name: "--sys",
        value: "DIR",
        path: true,
        does: crate::words::SYS_DOES,
    },
    ValueOption {
        name: "--udev-data",
        value: "DIR",
        path: true,
        does: crate::words::UDEV_DATA_DOES,
    },
    ValueOption {
        name: "--helper",
        value: "PROGRAM",
        path: true,
        does: crate::words::HELPER_DOES,
    },
    ValueOption {
        name: "--root",
        value: "DIR",
        path: true,
        does: crate::words::ROOT_DOES,
    },
    ValueOption {
        name: "--locale",
        value: "LOCALE",
        path: false,
        does: crate::words::LOCALE_DOES,
    },
    ValueOption {
        name: "--sandbox",
        value: "on|off",
        path: false,
        does: crate::words::SANDBOX_DOES,
    },
];
