//! The TUI's start: the binary builds the six tabs, the shared state from
//! the person's draft and this machine, and the machine the loop reads
//! and acts on, and hands them to vtium-config-tui's shell. On a terminal
//! smaller than the TUI's minimum it starts nothing, and says instead how
//! to put back an earlier vtium.conf.
//!
//! References:
//! - ADR-1206 D9: the binary depends on the shell and the six tab crates,
//!   builds the tabs and hands them to the shell as trait objects.
//! - ADR-1513 D4: vtium-config stays the binary and the command line.
//! - ADR-1201 D5: the TUI runs as the user from start to end.
//! - ADR-1403, its interface tree: the TUI runs at a terminal of at least
//!   80×25, so `tui` does not start on a smaller one.

use std::io::Write;

use vtium_config_core::document::{Documents, OnDisk};
use vtium_config_core::drafts::Session;
use vtium_config_core::found::{Found, Places};
use vtium_config_core::places::Paths;
use vtium_config_core::ui::Shared;
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{MIN_SIZE, Size};

use crate::helper::Helper;
use crate::words;

/// Where the TUI opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    /// The Flow tab, with nothing open: `vtium config tui`.
    Tabs,
    /// The Looks tab's form for a new font set: `vtium config new-frit`
    /// with nothing after it.
    NewFrit,
}

/// The six tabs in the top row's order, drawn in color where `color`
/// holds, with the Looks tab's new font set form open where `start`
/// asks for it, its default name free among the font sets `shared` has.
///
/// References:
/// - ADR-1403 D11, "Alt letters": Fonts, Effects, Looks, Flow, Settings and Help.
pub fn tabs(color: bool, start: Start, shared: &Shared) -> Vec<BoxTab> {
    let mut looks = vtium_config_tab_looks::Looks::new(color);
    if start == Start::NewFrit {
        looks.open_new_frit(shared);
    }
    vec![
        Box::new(vtium_config_tab_fonts::Fonts::new(color)),
        Box::new(vtium_config_tab_effects::Effects::new(color)),
        Box::new(looks),
        Box::new(vtium_config_tab_flow::FlowTab::new(color)),
        Box::new(vtium_config_tab_settings::Settings::new(color)),
        Box::new(vtium_config_tab_help::HelpTab::new(color)),
    ]
}

/// The tab the TUI opens on for `start`, by its place in [`tabs`]:
/// `None` where it opens as the shell opens, on the Flow tab.
pub fn first_tab(start: Start) -> Option<usize> {
    match start {
        Start::Tabs => None,
        Start::NewFrit => Some(2),
    }
}

/// The shared state at start: the current draft opened as the document,
/// the vtium.conf a save writes, the devices present, the places of the
/// resources on this machine, and the previews' facts that `helper` reads.
///
/// The Flow tab's first screen shows none of the resources, and reading
/// their folders takes the longest of anything at start on a slow machine
/// with many fonts, so for `Start::Tabs` they stay to be read, and the
/// loop reads them once that screen shows. The new font set form lists
/// the fonts, so `Start::NewFrit` reads them now.
fn shared(
    paths: &Paths,
    devices: &crate::flowcli::Devices,
    helper: &mut Helper,
    start: Start,
) -> Result<Shared, (String, u8)> {
    let fail = |f: vtium_config_core::outcome::Fail| (f.text().to_owned(), f.code());
    let store = vtium_config_core::store::Store::system().map_err(fail)?;
    let session = Session {
        store: store.clone(),
        paths,
    };
    let document = OnDisk::open(&session).map_err(fail)?;
    let conf = document.text().to_owned();
    let present = vtium_config_core::flowmodel::present(&devices.roots, &devices.control);
    let mut shared = Shared::new(
        Documents::new(
            document,
            Box::new(OnDisk::new(store, session.installed_path())),
        ),
        present,
    );
    // under --configdir, Save writes that directory's vtium.conf and says so
    shared.installs.target = session.installed_path();
    let euid = crate::batch::rule_user(&paths.targets(), &paths.sudo);
    let places = Places::system(Some(&conf), euid, &paths.targets());
    shared.found = match start {
        Start::Tabs => Found::unread(places),
        Start::NewFrit => Found::find(places),
    };
    shared.machine = helper.machine_facts(&conf);
    Ok(shared)
}

/// What the TUI starts from: the tabs, the tab it opens on, the shared
/// state, whether it draws in color, and the machine the loop reads and
/// acts on.
pub struct Ready {
    pub tabs: Vec<BoxTab>,
    pub first: Option<usize>,
    pub shared: Shared,
    pub color: bool,
    pub helper: Helper,
}

/// Readies the TUI to open as `start` says: the person's draft as the
/// document, this machine's devices and resources, and the font helper.
/// Says on `err` why it cannot start, and returns the exit status then.
pub fn ready(
    paths: &Paths,
    devices: &crate::flowcli::Devices,
    start: Start,
    err: &mut dyn Write,
) -> Result<Ready, u8> {
    // the TUI runs as the user from start to end (ADR-1201 D5); main
    // refuses root before this, and so does this
    if rustix::process::geteuid().is_root() {
        let _ = writeln!(err, "{}", words::says(words::START_NOT_AS_ROOT));
        return Err(2);
    }
    let conf = vtium_config_core::places::read_conf(&paths.configdir.join("vtium.conf"))
        .ok()
        .flatten();
    let mut helper = Helper::new(
        paths.clone(),
        devices.roots.clone(),
        devices.control.clone(),
        conf.as_deref(),
    );
    let shared = match shared(paths, devices, &mut helper, start) {
        Ok(shared) => shared,
        Err((why, code)) => {
            let _ = writeln!(err, "{}", words::says(&why));
            return Err(code);
        }
    };
    // sudo and the editor start through this binary, which releases the
    // signals the loop holds before it runs them
    if let Some(binary) = vtium_config_core::places::this_program() {
        vtium_config_tui::port::signals::launch_through(binary);
    }
    let color = vtium_config_widgets::color::enabled(&|name| std::env::var(name).ok());
    Ok(Ready {
        tabs: tabs(color, start, &shared),
        first: first_tab(start),
        shared,
        color,
        helper,
    })
}

/// Runs the TUI at the terminal on standard input and output, opening as
/// `start` says, until the person quits, and returns the exit status.
/// Says on `err` why it cannot start.
pub fn run(
    paths: &Paths,
    devices: crate::flowcli::Devices,
    start: Start,
    err: &mut dyn Write,
) -> u8 {
    // below the minimum the TUI cannot show its screens, so it changes
    // nothing and says the way back instead; a terminal that reports no
    // size starts as before, at the size the port then takes
    if let Some(size) = vtium_config_tui::port::tty::reported(std::io::stdout())
        && size.too_small()
    {
        too_small(size, err);
        return 1;
    }
    let mut ready = match ready(paths, &devices, start, err) {
        Ok(ready) => ready,
        Err(code) => return code,
    };
    match vtium_config_tui::run_on(
        ready.tabs,
        ready.first,
        ready.shared,
        ready.color,
        &mut ready.helper,
    ) {
        Ok(status) => status,
        Err(e) => {
            let msg = words::says(&words::cannot_use_terminal(&e));
            let _ = writeln!(err, "{msg}");
            1
        }
    }
}

/// Says on `err` that the terminal, of `size`, is smaller than the TUI's
/// minimum, and the way back: the restore that installs the vtium.conf
/// the last install replaced, named by when the installed history took
/// it, and the history that lists the others; or that no install has
/// replaced a vtium.conf yet. Last, either way, `restore --default`,
/// which installs vtium's default configuration when no earlier file
/// gives a usable console.
///
/// References:
/// - ADR-1403 D8: `history`, `restore N --apply` and `restore --default`.
fn too_small(size: Size, err: &mut dyn Write) {
    let (cols, rows) = MIN_SIZE;
    let line = words::start_too_small(size.cols, size.rows, cols, rows);
    let _ = writeln!(err, "{}", words::says(&line));
    // the advice's commands name no configuration directory, so they
    // restore the system's vtium.conf from its own history
    let system = vtium_config_core::places::default_configdir().join("vtium.conf");
    let history =
        vtium_config_core::store::Store::system().and_then(|store| store.history_of(&system));
    match history.as_deref().map(<[_]>::first) {
        Ok(None) => {
            let _ = writeln!(err, "{}", vtium_config_core::words::NO_HISTORY);
            let _ = writeln!(err, "{}", words::START_DEFAULT_ONLY);
            let _ = writeln!(err, "  {}", words::START_DEFAULT_COMMAND);
        }
        last => {
            let when = last
                .ok()
                .flatten()
                .map(|file| vtium_config_core::report::utc_minute(file.when));
            let _ = writeln!(err, "{}", words::start_restore_last(when.as_deref()));
            let _ = writeln!(err, "  {}", words::START_RESTORE_COMMAND);
            let _ = writeln!(err, "{}", words::START_RESTORE_OTHERS);
            let _ = writeln!(err, "{}", words::START_RESTORE_DEFAULT);
            let _ = writeln!(err, "  {}", words::START_DEFAULT_COMMAND);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tabs come in the top row's order, `tui` opens where the shell
    /// opens, on Flow, and `new-frit` opens on the Looks tab with its form
    /// open.
    #[test]
    fn the_tabs_come_in_the_bar_s_order_and_new_frit_opens_its_form() {
        let shared = vtium_config_core::fixture::padnoir::shared();
        let names: Vec<&str> = tabs(false, Start::Tabs, &shared)
            .iter()
            .map(|t| t.node())
            .collect();
        assert_eq!(
            names,
            ["fonts", "effects", "looks", "flow", "settings", "help"]
        );
        assert_eq!(first_tab(Start::Tabs), None);
        let new = tabs(false, Start::NewFrit, &shared);
        let looks = first_tab(Start::NewFrit)
            .and_then(|i| new.get(i))
            .map(|t| t.node());
        assert_eq!(looks, Some("looks.new-frit"));
    }
}
