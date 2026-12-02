//! The first screen shows before the loop reads what it does not need.
//! The App starts with the resources on this machine still to be read,
//! as `vtium-config tui` starts it; the loop draws the first frame, then
//! reads the font folders and the walk of the fonts in use, once each, and
//! draws again. The first frame says that the fonts are being read, and
//! the frame after it no longer does.
//!
//! References:
//! - ADR-1206 D10, "Responsive on a small board": the font folders are read
//!   once, and never on a key.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use vtium_config_core::discover::{self, Folder, Place};
use vtium_config_core::flowmodel::Present;
use vtium_config_core::found::{self, Found, Places, effects, pointers};
use vtium_config_core::ui::shared::FontReads;
use vtium_config_tui::app::Size;
use vtium_config_tui::app::words::READING;
use vtium_config_tui::live::machine::{Machine, Ready};
use vtium_config_tui::port::{Port, Wake, drive_on};

/// What the machine and the folders had seen when the loop wrote a batch
/// of bytes.
struct Write {
    bytes: Vec<u8>,
    /// How many times this thread had read the font folders.
    scans: usize,
    /// How many times the loop had asked the machine for the walk of the
    /// fonts in use.
    reads: usize,
}

/// A terminal that keeps, with each write, how far the reads had gone,
/// and quits at once when the loop first waits for it.
struct Counting {
    reads: Rc<Cell<usize>>,
    writes: Vec<Write>,
}

impl Port for Counting {
    fn size(&mut self) -> Size {
        Size::grid(100, 30)
    }

    fn write(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.writes.push(Write {
            bytes: bytes.to_vec(),
            scans: found::scans().fonts,
            reads: self.reads.get(),
        });
        Ok(())
    }

    fn arm(&mut self, _after: Duration) {}

    fn wait(&mut self) -> std::io::Result<Vec<Wake>> {
        Ok(vec![Wake::Signal(15)])
    }

    fn step_aside(
        &mut self,
        aside: &mut dyn FnMut() -> std::io::Result<()>,
    ) -> std::io::Result<()> {
        aside()
    }
}

/// A machine that counts each walk of the fonts in use it reads, and
/// reads, as a machine before its batch is read, a batch that activates
/// nothing.
struct Reading {
    reads: Rc<Cell<usize>>,
}

impl Machine for Reading {
    fn devices(&mut self) -> Option<Present> {
        None
    }

    fn ready_font(&mut self, _source: &Path) -> Result<Ready, String> {
        Err(String::new())
    }

    fn font_reads(&mut self) -> Option<FontReads> {
        self.reads.set(self.reads.get() + 1);
        Some(FontReads::unread(0))
    }
}

/// A machine's folders under `root`, with one font file in its fonts'
/// folder and nothing else.
fn machine(root: &Path) -> Places {
    let fonts = root.join("share/fonts");
    std::fs::create_dir_all(&fonts).expect("the fonts' folder");
    std::fs::write(fonts.join("Mono.ttf"), "mono").expect("a font file");
    let none = |name: &str| root.join(name);
    Places {
        fonts: discover::Folders {
            folders: vec![Folder {
                path: fonts.clone(),
                place: Place::System,
            }],
            packages: fonts,
            local: none("local"),
        },
        effects: effects::Folders {
            presets: none("presets"),
            looks: none("looks"),
            shaders: Vec::new(),
            own_looks: None,
            own_shaders: None,
        },
        palettes: Vec::new(),
        pointers: pointers::Folders {
            svg: none("pointers.svg"),
            icons: Vec::new(),
        },
        batch: vtium_settings::batch::Places {
            file: none("batch.conf"),
            vconsole_conf: none("vconsole.conf"),
            cmdline: none("cmdline"),
            fonts: none("vtium-fonts"),
            palettes: none("palettes"),
            shaders: none("shaders"),
            pointers: none("pointers.svg"),
            console_font_folders: Vec::new(),
        },
        frits: None,
        euid: rustix::process::geteuid().as_raw(),
    }
}

/// The text in `bytes` with every control sequence and every space taken
/// out. The loop writes only the cells that change, and moves the cursor
/// over a blank cell rather than write it, so the words of a line are
/// apart in the bytes; this puts them back together, without the spaces.
fn squeezed(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.next() == Some('[') {
                for c in chars.by_ref() {
                    if ('@'..='~').contains(&c) {
                        break;
                    }
                }
            }
        } else if c != ' ' {
            out.push(c);
        }
    }
    out
}

/// A fresh folder for this test's machine.
fn scratch() -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("first-screen-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("the machine's folder");
    root.canonicalize().expect("a path")
}

#[test]
fn the_first_frame_shows_before_the_fonts_are_read_and_says_it_reads_them() {
    let mut shared = common::Machine::Map.shared();
    shared.found = Found::unread(machine(&scratch()));
    let (app, ..) = common::app_on(shared, (100, 30), false);
    let reads = Rc::new(Cell::new(0));
    let mut port = Counting {
        reads: Rc::clone(&reads),
        writes: Vec::new(),
    };
    let before = found::scans().fonts;
    drive_on(
        &mut port,
        &mut Reading {
            reads: Rc::clone(&reads),
        },
        app,
    )
    .expect("the loop runs");
    let reading = READING.replace(' ', "");
    let says = |w: &Write| squeezed(&w.bytes).contains(&reading);
    let first = port
        .writes
        .iter()
        .position(says)
        .expect("the first frame says the fonts are being read");
    let frame = port.writes.get(first).expect("the first frame");
    assert_eq!(
        (frame.scans - before, frame.reads),
        (0, 0),
        "the first frame is drawn before the font folders and the fonts in use are read"
    );
    let rest = port.writes.get(first + 1..).expect("the frames after it");
    let next = rest.first().expect("a frame once the fonts are read");
    assert_eq!(
        (next.scans - before, next.reads),
        (1, 1),
        "the frame after the first is drawn once both are read, once each"
    );
    assert!(
        !rest.iter().any(says),
        "no frame after the first says the fonts are being read"
    );
    assert_eq!(
        (found::scans().fonts - before, reads.get()),
        (1, 1),
        "the run reads each once"
    );
}
