//! `use-cases plan [--out DIR] [--etc PATH] [--root PATH] [--guest FILE]
//! [--repo DIR] [CASE...]`: writes the plan of each case, or of each case named, into
//! DIR/FOLDER/NAME/. DIR is `target/use-cases` by default. PATH after
//! `--etc` is what `ROOT/etc` names, `/etc/vtium` by default, and PATH
//! after `--root` is what the rest of `ROOT` names,
//! `/usr/local/share/fonts/vtium-use-cases` by default: the folders of
//! tier 3's guest.
//!
//! `use-cases judge --case CASE --step N --files DIR [--start DIR]
//! [--devices FILE] [--guest FILE] [--etc PATH] [--root PATH] [--repo DIR]`: judges the
//! checks of the files after step N of the case, step 0 being the start,
//! over DIR, a folder that holds a copy of /etc/vtium as `etc/` and the
//! person's draft as `draft`. `--start` names the same kind of folder as it
//! was at the start, which `nothing changed` compares against. `--devices`
//! names a file of the machine's devices, one `device` line of a case
//! each without the word `device`, which replace the case's own. It
//! prints a line for each check: `ok` or `FAIL` for the checks it judges,
//! and `runner` for the checks only a runner can read.
//!
//! `--guest` names a file of a machine's devices in the form of `--devices`,
//! such as tier 3's guest's. Each device a case names maps onto one of
//! them of the same kind, in order, and the case names the machine's device
//! wherever it named its own: in its steps, its checks and its files
//! ([`vtium_use_cases::on_guest`]). The plan and the judge then read the
//! case so mapped.
//!
//! The cases are read from REPO/crates/vtium-config/tests/acceptance,
//! REPO being the checkout this program was built in unless `--repo`
//! names another. The program exits 1 when a check fails, 2 when it
//! cannot read the cases, write a plan or read the files, and 3 when the
//! machine `--guest` names has fewer devices of a kind than a case names,
//! so the case cannot run on that machine.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use vtium_use_cases::{
    Case, Check, Device, Files, Plan, PlanCheck, Root, Unmapped, judge, on_guest, read_all,
    unchanged,
};

const USAGE: &str = "usage: use-cases plan [--out DIR] [--etc PATH] [--root PATH] [--guest FILE] [--repo DIR] [CASE...]
       use-cases judge --case CASE --step N --files DIR [--start DIR] [--devices FILE] [--guest FILE] [--etc PATH] [--root PATH] [--repo DIR]";

/// The options of a call, by name, and the words that are no option.
struct Call {
    options: Vec<(String, String)>,
    words: Vec<String>,
}

impl Call {
    fn read(args: impl Iterator<Item = String>) -> Result<Call, String> {
        let mut call = Call {
            options: Vec::new(),
            words: Vec::new(),
        };
        let mut args = args.peekable();
        while let Some(arg) = args.next() {
            if arg.starts_with("--") {
                let value = args.next().ok_or_else(|| format!("{arg} needs a value"))?;
                call.options.push((arg, value));
            } else {
                call.words.push(arg);
            }
        }
        Ok(call)
    }

    fn get(&self, name: &str) -> Option<&str> {
        self.options
            .iter()
            .rev()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    /// Fails on an option that `known` does not list.
    fn only(&self, known: &[&str]) -> Result<(), String> {
        match self
            .options
            .iter()
            .find(|(n, _)| !known.contains(&n.as_str()))
        {
            Some((n, _)) => Err(format!("{n} is not an option here")),
            None => Ok(()),
        }
    }

    fn root(&self) -> Root {
        Root {
            etc: self.get("--etc").unwrap_or("/etc/vtium").to_owned(),
            rest: self
                .get("--root")
                .unwrap_or("/usr/local/share/fonts/vtium-use-cases")
                .to_owned(),
        }
    }

    fn repo(&self) -> PathBuf {
        self.get("--repo").map_or_else(
            || Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
            PathBuf::from,
        )
    }

    fn cases_dir(&self) -> PathBuf {
        self.repo().join("crates/vtium-config/tests/acceptance")
    }

    fn cases(&self) -> Result<Vec<Case>, String> {
        read_all(&self.cases_dir(), &self.repo())
    }

    /// `case`, its devices mapped onto those of the file that `--guest`
    /// names, when it names one.
    fn on_guest(&self, case: Case) -> Result<Case, Stop> {
        let Some(file) = self.get("--guest") else {
            return Ok(case);
        };
        if case.devices.is_empty() {
            return Ok(case);
        }
        let guest = devices(Path::new(file)).map_err(Usage)?;
        let path = self.cases_dir().join(format!("{}.case", case.name));
        let text = std::fs::read_to_string(&path)
            .map_err(|e| Usage(format!("{}: {e}", path.display())))?;
        let mapped = on_guest(&text, &guest).map_err(|e| {
            let why = format!("{} on {file}: {e}", case.name);
            match e {
                Unmapped::Lacks(_) => Lacks(why),
                Unmapped::Unreadable(_) => Usage(why),
            }
        })?;
        let mut mapped = Case::parse(&case.name, &mapped).map_err(Usage)?;
        mapped.macros = case.macros;
        Ok(mapped)
    }
}

/// Why a call stops short of its work.
enum Stop {
    /// A failure of the call itself, which exits 2.
    Usage(String),
    /// The machine `--guest` names lacks a device a case names, so the
    /// case cannot run there, which exits 3.
    Lacks(String),
}

use Stop::{Lacks, Usage};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let command = args.next();
    let outcome = Call::read(args)
        .map_err(Usage)
        .and_then(|call| match command.as_deref() {
            Some("plan") => plan(&call),
            Some("judge") => judge_step(&call),
            _ => Err(Usage(String::new())),
        });
    match outcome {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(Usage(why)) => {
            if !why.is_empty() {
                eprintln!("use-cases: {why}");
            }
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
        Err(Lacks(why)) => {
            eprintln!("use-cases: {why}");
            ExitCode::from(3)
        }
    }
}

/// `use-cases plan`: writes the plans.
fn plan(call: &Call) -> Result<bool, Stop> {
    call.only(&["--out", "--etc", "--root", "--guest", "--repo"])
        .map_err(Usage)?;
    let out = PathBuf::from(call.get("--out").unwrap_or("target/use-cases"));
    let root = call.root();
    let cases = call.cases().map_err(Usage)?;
    if let Some(missing) = call
        .words
        .iter()
        .find(|w| !cases.iter().any(|c| c.name == **w))
    {
        return Err(Usage(format!("there is no case {missing}")));
    }
    let mut written = 0usize;
    for case in &cases {
        if !call.words.is_empty() && !call.words.contains(&case.name) {
            continue;
        }
        let case = call.on_guest(case.clone())?;
        let plan = Plan::of(&case, &root).map_err(Usage)?;
        plan.write(&out.join(&case.name)).map_err(Usage)?;
        written += 1;
    }
    println!("wrote {written} plans to {}", out.display());
    Ok(true)
}

/// `use-cases judge`: judges the file checks after a step, and says
/// whether all of them hold.
fn judge_step(call: &Call) -> Result<bool, Stop> {
    call.only(&[
        "--case",
        "--step",
        "--files",
        "--start",
        "--devices",
        "--guest",
        "--etc",
        "--root",
        "--repo",
    ])
    .map_err(Usage)?;
    let need = |name: &str| {
        call.get(name)
            .ok_or_else(|| Usage(format!("{name} is needed")))
    };
    let name = need("--case")?;
    let step: usize = need("--step")?
        .parse()
        .map_err(|_| Usage("--step takes a step's number, 0 for the start".to_owned()))?;
    let files_dir = need("--files")?;
    let cases = call.cases().map_err(Usage)?;
    let case = cases
        .into_iter()
        .find(|c| c.name == name)
        .ok_or_else(|| Usage(format!("there is no case {name}")))?;
    let case = call.on_guest(case)?;
    let plan = Plan::of(&case, &call.root()).map_err(Usage)?;
    let checks: &[PlanCheck] = if step == 0 {
        &plan.start
    } else {
        &plan
            .steps
            .iter()
            .find(|s| s.number == step)
            .ok_or_else(|| Usage(format!("{name} has no step {step}")))?
            .checks
    };
    let files = Files::read(Path::new(files_dir)).map_err(Usage)?;
    let devices = match call.get("--devices") {
        Some(path) => devices(Path::new(path)).map_err(Usage)?,
        None => plan.devices.clone(),
    };
    let start = match call.get("--start") {
        Some(dir) => Some(Files::read(Path::new(dir)).map_err(Usage)?),
        None => None,
    };
    let mut all = true;
    for c in checks {
        let place = if c.line == 0 {
            name.to_owned()
        } else {
            format!("{name}:{}", c.line)
        };
        let named = format!("{place} at {}: {}", c.at, c.text);
        let outcome = match &c.check {
            Check::File(check) => judge(check, &files, &devices),
            Check::Unchanged => {
                let start = start.as_ref().ok_or_else(|| {
                    Usage(format!("{named} needs --start, the files at the start"))
                })?;
                unchanged(start, &files)
            }
            _ => {
                println!("runner {named}");
                continue;
            }
        };
        match outcome {
            Ok(()) => println!("ok {named}"),
            Err(why) => {
                all = false;
                println!("FAIL {named}");
                for line in why.lines() {
                    println!("    {line}");
                }
            }
        }
    }
    Ok(all)
}

/// The devices of a file of `device` lines without the word `device`;
/// a blank line or one that starts with `#` says nothing.
fn devices(path: &Path) -> Result<Vec<Device>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .map(|(n, l)| {
            Device::parse(l.trim()).map_err(|e| format!("{}:{}: {e}", path.display(), n + 1))
        })
        .collect()
}
