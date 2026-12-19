//! Plays a vtium-config macro on a fixture's machine, with no terminal, at
//! a chosen size, and writes each `Screenshot NAME` step's screen as
//! NAME.txt into OUT, beside every step's screen as NNNN.txt:
//!
//! ```text
//! tui-macro --macro FILE --out DIR [--machine book|screenmap|large|fresh]
//!     [--size 100x30] [--console other|vtium] [--chapter N]
//!     [--conf FILE] [--installed FILE] [--name NAME]
//!     [--draft NAME=FILE]... [--version NAME:NUMBER:WHEN:FILE]...
//!     [--frit NAME=FILE]... [--problems FILE] [--on-disk FILE]
//!     [--devices laptop|screenmap] [--save-at SECONDS]
//! ```
//!
//! `book`, the default, is the book's machine, the laptop padnoir of the
//! design notes book (`tools/tui-review/src/book.rs` says what it holds).
//! It starts as chapter 1 starts, or as the chapter `--chapter` names
//! starts, and the other options change that start. Its open
//! configuration NAME, padnoir by default, holds `--conf`, made from
//! `--installed`; both default to the chapter's configuration. The
//! font set cullet-mono is always installed, beside each `--frit`.
//! `--draft` adds another configuration of the person's, `--version` a
//! version to History, newest first, and `--problems` lines the check
//! reports beside what it finds in the fonts. `--on-disk` makes Save's
//! read find that text, as when root edited the file by hand. The other
//! machines are the screen baselines' fixtures.
//!
//! `--console vtium` plays in a terminal that answers as a vtium console,
//! so Use applies a look to it; the default plays in another terminal,
//! where Use says that this terminal is not a vtium console. A macro with `Set Live` plays live on the
//! machine in memory; any other rehearses on a scratch copy. The exit
//! status is the player's.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use vtium_config_core::document::Version;
use vtium_config_tui::app::Size;
use vtium_tui_review::book::{self, Devices, Fixture, Setup};
use vtium_tui_review::{Console, Play};

/// The options as the command line gives them, each name with its values
/// in order.
struct Args(BTreeMap<String, Vec<String>>);

impl Args {
    fn parse(args: &[String]) -> Result<Args, String> {
        let mut opt: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut it = args.iter();
        while let Some(arg) = it.next() {
            let Some(name) = arg.strip_prefix("--") else {
                return Err(format!("{arg}: each option starts with --"));
            };
            let value = it.next().ok_or_else(|| format!("--{name} needs a value"))?;
            opt.entry(name.to_owned()).or_default().push(value.clone());
        }
        Ok(Args(opt))
    }

    fn one(&self, name: &str) -> Option<&str> {
        self.0.get(name).and_then(|v| v.last()).map(String::as_str)
    }

    fn many(&self, name: &str) -> &[String] {
        self.0.get(name).map_or(&[], Vec::as_slice)
    }
}

fn read(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

/// `NAME=FILE`, with the file's text.
fn named(kv: &str, option: &str) -> Result<(String, String), String> {
    let (n, f) = kv
        .split_once('=')
        .ok_or_else(|| format!("--{option} NAME=FILE, not {kv}"))?;
    Ok((n.to_owned(), read(f)?))
}

fn size(text: &str) -> Result<Size, String> {
    let parsed = text
        .split_once('x')
        .and_then(|(w, h)| Some((w.parse::<u16>().ok()?, h.parse::<u16>().ok()?)));
    let (w, h) = parsed.ok_or_else(|| format!("--size COLUMNSxROWS, not {text}"))?;
    Ok(Size::grid(w, h))
}

fn version(text: &str) -> Result<Version, String> {
    let parts: Vec<&str> = text.splitn(4, ':').collect();
    let [draft, number, when, file] = parts.as_slice() else {
        return Err(format!("--version NAME:NUMBER:WHEN:FILE, not {text}"));
    };
    Ok(Version {
        draft: (*draft).to_owned(),
        number: number
            .parse()
            .map_err(|_| format!("--version: {number} is not a version number"))?,
        when: when
            .parse()
            .map_err(|_| format!("--version: {when} is not seconds since 1970"))?,
        text: read(file)?,
    })
}

/// The book's setup as the options change it from chapter 1's, or from
/// the chapter `--chapter` names.
fn setup(args: &Args) -> Result<Setup, String> {
    let mut setup = match args.one("chapter") {
        None => Setup::chapter_one(),
        Some(n) => n
            .parse()
            .ok()
            .and_then(Setup::chapter)
            .ok_or_else(|| format!("--chapter: no macro draws chapter {n}"))?,
    };
    if let Some(name) = args.one("name") {
        setup.name = name.to_owned();
    }
    if let Some(conf) = args.one("conf") {
        setup.conf = read(conf)?;
        setup.installed = setup.conf.clone();
    }
    if let Some(installed) = args.one("installed") {
        setup.installed = read(installed)?;
    }
    for kv in args.many("frit") {
        setup.frits.push(named(kv, "frit")?);
    }
    for kv in args.many("draft") {
        setup.drafts.push(named(kv, "draft")?);
    }
    for v in args.many("version") {
        setup.versions.push(version(v)?);
    }
    if let Some(problems) = args.one("problems") {
        setup.problems = read(problems)?
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(str::to_owned)
            .collect();
    }
    if let Some(on_disk) = args.one("on-disk") {
        setup.on_disk = Some(read(on_disk)?);
    }
    setup.devices = match args.one("devices") {
        None => setup.devices,
        Some("laptop") => Devices::Laptop,
        Some("screenmap") => Devices::ScreenMap,
        Some(other) => return Err(format!("--devices laptop or screenmap, not {other}")),
    };
    if let Some(at) = args.one("save-at") {
        setup.save_at = at
            .parse()
            .map_err(|_| format!("--save-at: {at} is not seconds since 1970"))?;
    }
    Ok(setup)
}

fn run(args: &Args) -> Result<u8, String> {
    let macro_file = args.one("macro").ok_or("--macro FILE is missing")?;
    let out = args.one("out").ok_or("--out DIR is missing")?;
    let text = read(macro_file)?;
    let on_disk = args.one("on-disk").map(read).transpose()?;
    let (shared, mut machine) = match args.one("machine").unwrap_or("book") {
        "book" => book::book(setup(args)?),
        "screenmap" => book::on_fixture(Fixture::ScreenMap, on_disk),
        "large" => book::on_fixture(Fixture::Large, on_disk),
        "fresh" => book::on_fixture(Fixture::Fresh, on_disk),
        other => {
            return Err(format!(
                "--machine book, screenmap, large or fresh, not {other}"
            ));
        }
    };
    let console = match args.one("console") {
        None | Some("other") => Console::Other,
        Some("vtium") => Console::Vtium,
        Some(other) => return Err(format!("--console other or vtium, not {other}")),
    };
    let name = Path::new(macro_file)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let scratch: PathBuf = std::env::temp_dir();
    let played = vtium_tui_review::play(
        &Play {
            text: &text,
            name: &name,
            size: size(args.one("size").unwrap_or("100x30"))?,
            console,
            out: Path::new(out),
            scratch: &scratch,
        },
        shared,
        &mut machine,
    )?;
    if let Some(line) = played.line {
        println!("{line}");
    }
    Ok(played.status)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = Args::parse(&args).and_then(|a| run(&a));
    match result {
        Ok(status) => ExitCode::from(status),
        Err(why) => {
            eprintln!("tui-macro: {why}");
            ExitCode::from(2)
        }
    }
}
