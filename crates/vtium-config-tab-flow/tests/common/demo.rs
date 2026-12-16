//! The browser demo's guest as two machines, the GPU image and the CPU
//! image, each with the demo's vtium.conf. The displays come from a
//! stand-in sysfs that the listing reads as it reads the guest's, with no
//! udev daemon: in the GPU image, the virtio-gpu card `card0` on the
//! platform device `kwvirtio.0` with its connector Virtual-1, which offers
//! an EDID, and the framebuffer `fb0`, which no DRM driver backs. The CPU
//! image has the framebuffer alone. So a card's path, and the keys each
//! display offers, are the ones vtium reads on the guest. The inputs are
//! the guest's three, a keyboard, a mouse and a tablet.
//!
//! References:
//! - ADR-1401 D4: a card's path comes from sysfs where udev gives none.

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use vtium_config_core::flowmodel::{Present, present};
use vtium_config_core::ui::Shared;
use vtium_platform::listing::Roots;
use vtium_settings::{Class, Identity};

/// The configuration's name, the guest's hostname.
pub const NAME: &str = "vtium-demo";

/// The demo's vtium.conf in the GPU image: the head on Virtual-1 by its
/// connector, and every other display, the framebuffer, turned off.
pub const GPU_CONF: &str = "version = 1\n\n[look noto-large]\nfont-name = noto-scripts\nfont-size = 14\nfont-line-spacing = 0\n\n[display-group demo]\nlook = noto-large\n\n[rules]\ndisplay connector:platform-kwvirtio.0/Virtual-1 -> demo\ndisplay * -> off\ninput * -> demo\n";

/// The demo's vtium.conf in the CPU image, where the builder writes
/// `display * -> demo` in place of the GPU image's `display * -> off`.
pub fn cpu_conf() -> String {
    GPU_CONF.replace("display * -> off", "display * -> demo")
}

/// A stand-in sysfs under a directory of its own, removed when dropped.
struct Sys {
    root: PathBuf,
}

/// How many stand-in sysfs folders this test process has made. Each one's
/// name carries its number, so the tests that a process runs as threads
/// each build their own, and none removes or adds to another's.
static MADE: AtomicUsize = AtomicUsize::new(0);

impl Sys {
    fn new(name: &str) -> Sys {
        let n = MADE.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("vtium-flow-demo-{name}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("udev")).expect("udev's database");
        Sys { root }
    }

    fn roots(&self) -> Roots {
        Roots {
            sys: self.root.join("sys"),
            udev_data: self.root.join("udev"),
        }
    }

    /// Writes `bytes` at `path` under sysfs, making its directories.
    fn file(&self, path: &str, bytes: impl AsRef<[u8]>) {
        let at = self.root.join("sys").join(path);
        std::fs::create_dir_all(at.parent().expect("a folder")).expect("folders");
        std::fs::write(at, bytes).expect("a file");
    }

    /// Makes `path` under sysfs a link to `target`, relative to the link's
    /// folder, as sysfs links are.
    fn link(&self, path: &str, target: &str) {
        let at = self.root.join("sys").join(path);
        std::fs::create_dir_all(at.parent().expect("a folder")).expect("folders");
        symlink(target, at).expect("a link");
    }

    /// A device at `dir` under `devices`, on the bus `bus`.
    fn bus_device(&self, dir: &str, bus: &str) {
        let up = "../".repeat(dir.split('/').count().saturating_add(1));
        self.link(
            &format!("devices/{dir}/subsystem"),
            &format!("{up}bus/{bus}"),
        );
        self.file(&format!("devices/{dir}/uevent"), "");
    }

    /// The virtio-gpu card `card0` with Virtual-1 connected at 1024×912,
    /// offering `edid`.
    fn virtio_gpu(&self, edid: &[u8]) {
        self.file("devices/platform/uevent", "");
        self.bus_device("platform/kwvirtio.0", "platform");
        self.bus_device("platform/kwvirtio.0/virtio0", "virtio");
        let dir = "devices/platform/kwvirtio.0/virtio0/drm/card0";
        self.file(&format!("{dir}/dev"), "226:0\n");
        self.file(
            &format!("{dir}/uevent"),
            "MAJOR=226\nMINOR=0\nDEVNAME=dri/card0\nDEVTYPE=drm_minor\n",
        );
        self.link(&format!("{dir}/device"), "../..");
        let conn = format!("{dir}/card0-Virtual-1");
        self.file(&format!("{conn}/status"), "connected\n");
        self.file(&format!("{conn}/connector_id"), "33\n");
        self.file(&format!("{conn}/edid"), edid);
        self.file(&format!("{conn}/modes"), "1024x912\n");
        self.link("class/drm/card0-Virtual-1", &format!("../../{conn}"));
        self.link("class/drm/card0", &format!("../../{dir}"));
    }

    /// The framebuffer `fb0`, whose driver `kwfb` is not a DRM driver.
    fn framebuffer(&self) {
        let dir = "devices/platform/kwfb.0/graphics/fb0";
        self.file(&format!("{dir}/dev"), "29:0\n");
        self.file(&format!("{dir}/uevent"), "MAJOR=29\nMINOR=0\nDEVNAME=fb0\n");
        self.file(&format!("{dir}/name"), "kwfb\n");
        self.link("class/graphics/fb0", &format!("../../{dir}"));
    }
}

impl Drop for Sys {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// An EDID base block naming the maker `RHT` and product 0x1234, with no
/// serial number, standing in for the one the guest's virtio-gpu offers.
fn edid() -> Vec<u8> {
    let mut b = vec![0u8; 128];
    b[..8].copy_from_slice(&[0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0]);
    let letter = |c: u8| u16::from(c - b'A' + 1);
    let maker = letter(b'R') << 10 | letter(b'H') << 5 | letter(b'T');
    b[8..10].copy_from_slice(&maker.to_be_bytes());
    b[10..12].copy_from_slice(&0x1234u16.to_le_bytes());
    let sum = b.iter().fold(0u8, |s, &x| s.wrapping_add(x));
    b[127] = 0u8.wrapping_sub(sum);
    b
}

/// The guest's inputs: a keyboard, a mouse and a tablet.
fn inputs() -> Vec<Identity> {
    let input = |class: Class, name: &str| {
        let mut d = Identity::input().with_class(class);
        d.name = Some(name.to_owned());
        d
    };
    vec![
        input(Class::Keyboard, "kwinput keyboard"),
        input(Class::Mouse, "kwinput mouse"),
        input(Class::Tablet, "kwinput tablet"),
    ]
}

/// The devices the listing reads from a stand-in sysfs with the GPU
/// image's card where `gpu` holds, and the framebuffer, then the inputs.
fn devices(gpu: bool) -> Present {
    let sys = Sys::new(if gpu { "gpu" } else { "cpu" });
    if gpu {
        sys.virtio_gpu(&edid());
    }
    sys.framebuffer();
    let control = sys.root.join("udev-control-absent");
    let mut found = present(&sys.roots(), Path::new(&control));
    found.devices.extend(inputs());
    found
}

/// The GPU image, with the demo's vtium.conf open.
pub fn gpu() -> Shared {
    super::machine(NAME, GPU_CONF, devices(true))
}

/// The CPU image, with its copy of the demo's vtium.conf open: the
/// framebuffer is its one display.
pub fn cpu() -> Shared {
    super::machine(NAME, &cpu_conf(), devices(false))
}
