//! The use-case reader. vtium-config's use cases are how-tos in the
//! person's words, each an acceptance test case: one `.case` file under
//! `crates/vtium-config/tests/acceptance/`, in a folder for each type of
//! task, in three parts, `Given`, `When` and `Then`. This crate reads them,
//! turns each one into a plan, and judges the checks that read files.
//!
//! - [`read_all`] reads every case of the cases' folder, and
//!   [`Case::parse`] reads one. A case that does not read fails with its
//!   file and line. [`Case::read_macros`] reads the macros a case plays by
//!   name from a checkout, which [`read_all`] does for each case.
//! - [`Plan::of`] turns a case into its plan: the machine's files written
//!   out in full, the steps as macro lines, shell commands and restarts of
//!   vtium, the checks at the step each follows, and the points a person
//!   must look at. Two runners play the same plan, the stand-in runner of
//!   the scenario tests and tier 3's runner in a VM, so a case means the
//!   same steps in each. [`Plan::write`] writes a plan as files, for tier
//!   3's guest, which runs no Rust.
//! - [`on_guest`] maps the devices a case names onto those of a machine
//!   that has others, such as tier 3's guest, and names the machine's
//!   devices wherever the case named its own.
//! - [`judge`] judges a check of the installed files or the draft, and
//!   [`unchanged`] judges that the files are as they were at the start.
//!   Both runners judge the files with this code, so a key's value on a
//!   head, and the head a device reaches, mean the same in each.
//! - [`baselines`] keeps the state baseline of a case's screen after a
//!   step, masks what changes from run to run, and judges the screen
//!   against it, for the stand-in runner alone.
//! - [`judge_screen`] judges a check of a field, from the fields file the
//!   player writes beside a step's screen, and of the top row's count of
//!   the changes not saved, for the stand-in runner. Tier 3's runner reads
//!   them the same way in Python.
//!
//! The README beside this crate describes the case format, the plan and
//! the program.
//!
//! References:
//! - ADR-1516 D1 and D2: one set of cases, two runners, and the plan.
//! - ADR-1516 D3: what each sentence of a case becomes in the plan.
//! - ADR-1516 D4: the checks, and the judge of the files.
//! - ADR-1516 D8: the `look-for` line.
//! - ADR-1516, its second probe: the cases' devices map onto the guest's.
//! - ADR-1518 D2: the acceptance test case's three parts, and its folder.
//! - ADR-1518 D3: the runner checks a `Press` step's label, and a step
//!   plays a macro by its name.
//! - ADR-1518 D2, D4: the checks of a field, of the changes not saved and
//!   of a command's exit status.
//! - ADR-1518 D2, "The whole screen": the screen against its state
//!   baseline, judged by the stand-in runner alone.

pub mod baselines;
mod case;
mod check;
mod guest;
mod judge;
mod plan;
mod reads;
mod step;

pub use case::{CARD, Case, Device, Draft, Entry, Kind, Line, MACRO_FOLDERS, NO_PATH, read_all};
pub use check::{Check, Fact, FileCheck, Section, Which};
pub use guest::{Unmapped, on_guest};
pub use judge::{Files, judge, unchanged};
pub use plan::{Action, Plan, PlanCheck, PlanStep, Root, Start};
pub use reads::judge_screen;
pub use step::Step;
