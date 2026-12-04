//! Save's screen while `apply` tries the install on a running vtium, and
//! the loop's watch on what `apply` prints meanwhile.
//!
//! `apply` sends the candidate to the vtium on one VT and waits, with no
//! limit, until that VT is shown, then counts 10 s for `k` there. The
//! loop goes on drawing the TUI while it waits: [`Watching`] reads each
//! line `apply` prints as it comes, hands Save each step of the trial,
//! and counts the seconds left from `trial shown N` by the loop's clock.
//! The screen says which VT to switch to, then the seconds left to press
//! `k` there, and Esc, or Ctrl+C, ends the trial from the TUI while it
//! runs, as Ctrl-C does at `vtium config install` ([`Watching::stops`]).
//! Once `apply` ends, Save's last screen says how the trial ended.
//!
//! References:
//! - ADR-1401 D12, its note of 2026-12-03: `apply` says "Switch to VT N"
//!   and waits until vtium shows the trial, then counts down 10 s; Ctrl-C
//!   closes its connection, which reverts the trial.
//! - ADR-1403 D8, its note of 2026-11-28 on Save's last screen: the
//!   outcome in vtium-config's own words.

use std::time::Instant;

use vtium_config_core::vts::{TRIAL_COUNT, Trial};
use vtium_config_widgets::keys::{Code, Key};
use vtium_config_widgets::roles::Role;

use super::{Came, words};

/// The screen while the trial runs: where it stands, and the seconds left
/// to press `k` once its VT shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trying {
    trial: Trial,
    left: Option<u64>,
}

impl Trying {
    /// The screen of `trial`, as `apply` last said it stands.
    pub fn new(trial: Trial) -> Trying {
        let mut trying = Trying {
            trial: Trial::Nothing,
            left: None,
        };
        trying.step(trial);
        trying
    }

    /// Where the trial stands.
    pub fn trial(&self) -> &Trial {
        &self.trial
    }

    /// The trial went on to `trial`. The count of a trial its VT shows
    /// starts from the whole count.
    pub fn step(&mut self, trial: Trial) {
        if let Trial::Shown(_) = trial
            && !matches!(self.trial, Trial::Shown(_))
        {
            self.left = Some(TRIAL_COUNT.as_secs());
        }
        self.trial = trial;
    }

    /// `left` seconds are left to press `k`.
    pub fn count(&mut self, left: u64) {
        if matches!(self.trial, Trial::Shown(_)) {
            self.left = Some(left);
        }
    }

    /// The screen's lines.
    pub fn lines(&self) -> Vec<(String, Role)> {
        let Some(vt) = self.trial.vt() else {
            return self.ended();
        };
        let mut out = vec![(format!(" {}", words::trying_title(vt)), Role::Heading)];
        match &self.trial {
            Trial::Waiting(_) => {
                out.push((
                    format!(" {}", words::trial_switch(vt, TRIAL_COUNT.as_secs())),
                    Role::Row,
                ));
                out.push((format!(" {}", words::TRIAL_ESC), Role::Dim));
            }
            Trial::Shown(_) => {
                out.push((
                    format!(
                        " {}",
                        vtium_config_core::apply::words::trial_shown(vt, TRIAL_COUNT.as_secs())
                    ),
                    Role::Row,
                ));
                let left = self.left.unwrap_or(TRIAL_COUNT.as_secs());
                out.push((
                    format!(" {}", vtium_config_core::apply::words::trial_left(left)),
                    Role::Warning,
                ));
                out.push((format!(" {}", words::TRIAL_ESC), Role::Dim));
            }
            _ => return [out, self.ended()].concat(),
        }
        out
    }

    /// The lines of a trial that ended, while `apply` finishes.
    fn ended(&self) -> Vec<(String, Role)> {
        self.trial
            .sentence()
            .map(|s| vec![(format!(" {s}"), Role::Row)])
            .unwrap_or_default()
    }
}

/// The loop's watch on what `apply` prints while it runs: the step of the
/// trial each `trial` line names, the seconds left to press `k`, counted
/// from `trial shown N` by the loop's clock, and whether a key or a
/// signal ends the trial now.
#[derive(Clone, Debug, Default)]
pub struct Watching {
    /// When the trial's VT showed it, while its count runs.
    shown: Option<Instant>,
    /// The seconds left that Save was last told.
    left: Option<u64>,
    /// Whether the trial runs: `apply` waits for its VT to be shown, or
    /// for `k` there.
    runs: bool,
}

impl Watching {
    /// Whether `key`, read while `apply` runs, ends the trial from the
    /// TUI: Esc, or Ctrl+C, which the TUI's raw terminal reads as a key,
    /// while the trial runs. Before the trial, and once `k` kept it, no
    /// key stops `apply`, which then writes the files and takes the step
    /// on the VTs, and a stop half way through would leave them half
    /// done.
    pub fn stops(&self, key: &Key) -> bool {
        self.runs && (key.code == Code::Escape || *key == Key::ctrl('c'))
    }

    /// Whether the signal `n` that came to the TUI while `apply` runs ends
    /// the trial: SIGHUP, SIGINT or SIGTERM, while the trial runs, as a
    /// key that [`Watching::stops`] it. Otherwise the signal waits for
    /// `apply` to end.
    pub fn ends_on(&self, n: i32) -> bool {
        self.runs && matches!(n, 1 | 2 | 15)
    }

    /// What Save hears of `line`, the next line `apply` printed, or of a
    /// moment with no line where `line` is `None`, at `now`.
    pub fn heard(&mut self, line: Option<&str>, now: Instant) -> Vec<Came> {
        let mut out = Vec::new();
        if let Some(trial) = line.and_then(Trial::parse) {
            self.runs = trial.running();
            match trial {
                Trial::Shown(_) => {
                    self.shown = Some(now);
                    self.left = Some(TRIAL_COUNT.as_secs());
                }
                _ => self.shown = None,
            }
            out.push(Came::Trial(trial));
        }
        if let Some(at) = self.shown {
            let gone = now.saturating_duration_since(at);
            let rest = TRIAL_COUNT.saturating_sub(gone);
            let left = rest
                .as_secs()
                .saturating_add(u64::from(rest.subsec_nanos() > 0));
            if self.left != Some(left) {
                self.left = Some(left);
                out.push(Came::Left(left));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    // Esc, Ctrl+C and the signals that end the TUI end the trial, and k
    // and other keys do not; and only while it runs: before it, and once k kept it, apply goes on to its
    // end, since it may be writing the files.
    //
    // References:
    // - ADR-1401 D12, its note of 2026-12-03: Ctrl-C ends the trial, and after `kept`, apply writes `/etc/vtium` and sends `installed`.
    #[test]
    fn a_key_or_a_signal_ends_the_trial_only_while_it_runs() {
        let now = crate::port::wake::now();
        let esc = Key::ESCAPE;
        let ends = |w: &Watching| {
            [
                w.stops(&esc),
                w.stops(&Key::ctrl('c')),
                w.ends_on(1),
                w.ends_on(2),
                w.ends_on(15),
            ]
        };
        let mut w = Watching::default();
        assert_eq!(ends(&w), [false; 5]);
        w.heard(Some("checking vtium.conf"), now);
        assert_eq!(ends(&w), [false; 5]);
        w.heard(Some("trial wait 3"), now);
        assert_eq!(ends(&w), [true; 5]);
        for key in [Key::char('k'), Key::char('q'), Key::ctrl('d')] {
            assert!(!w.stops(&key), "{key:?}");
        }
        assert!(!w.ends_on(28));
        w.heard(Some("trial shown 3"), now);
        assert_eq!(ends(&w), [true; 5]);
        w.heard(Some("trial kept 3"), now);
        assert_eq!(ends(&w), [false; 5]);
        w.heard(Some("wrote\t/etc/vtium/vtium.conf"), now);
        assert_eq!(ends(&w), [false; 5]);
    }

    // The key table's node of the trial screen says what the loop does
    // with each key: the keys of its row that ends the trial end it while
    // it runs and do nothing once k kept it, and k and any other key do
    // nothing in vtium-config, since k counts on the trial's VT alone.
    //
    // References:
    // - ADR-1401 D12, its note of 2026-12-03: Ctrl-C ends the trial, and k on the trial's VT keeps it.
    #[test]
    #[expect(clippy::expect_used, reason = "a test fails by panicking")]
    fn the_trial_screen_s_node_names_the_keys_the_loop_reads() {
        use vtium_config_widgets::contract;
        let node = contract::node(super::super::TRIAL_NODE).expect("the trial screen's node");
        let rows: Vec<&str> = node.rows().map(|r| r.id).collect();
        assert_eq!(
            rows,
            [
                "esc.layer.save-trial",
                "k.layer.save-trial",
                "other.layer.save-trial"
            ]
        );
        let keys = |id: &str| -> Vec<Key> {
            let row = contract::row(id).expect("the row");
            assert_eq!(row.state, "layer:save-trial", "{id}");
            row.key.split(", ").filter_map(Key::named).collect()
        };
        let ends = keys("esc.layer.save-trial");
        assert_eq!(ends, [Key::ESCAPE, Key::ctrl('c')]);
        let k = keys("k.layer.save-trial");
        assert_eq!(k, [Key::char('k')]);
        let now = crate::port::wake::now();
        let mut w = Watching::default();
        for line in ["trial wait 3", "trial shown 3"] {
            w.heard(Some(line), now);
            for key in &ends {
                assert!(w.stops(key), "{line}: {key:?}");
            }
            for key in k.iter().chain(&[Key::char('q'), Key::plain(Code::Enter)]) {
                assert!(!w.stops(key), "{line}: {key:?}");
            }
        }
        w.heard(Some("trial kept 3"), now);
        for key in &ends {
            assert!(!w.stops(key), "after k: {key:?}");
        }
    }

    // Each trial line reaches Save as the step it names, and the count
    // from `trial shown N` goes down a second at a time by the clock, and
    // stops once the trial ends.
    #[test]
    fn the_watch_hands_save_each_step_and_counts_the_seconds_down() {
        let start = crate::port::wake::now();
        let at = |ms: u64| {
            start
                .checked_add(Duration::from_millis(ms))
                .unwrap_or(start)
        };
        let mut w = Watching::default();
        assert!(w.heard(Some("checking vtium.conf"), at(0)).is_empty());
        assert_eq!(
            w.heard(Some("trial wait 3"), at(0)),
            [Came::Trial(Trial::Waiting(3))]
        );
        assert!(w.heard(None, at(5000)).is_empty());
        assert_eq!(
            w.heard(Some("trial shown 3"), at(6000)),
            [Came::Trial(Trial::Shown(3))]
        );
        assert!(w.heard(None, at(6500)).is_empty());
        assert_eq!(w.heard(None, at(7200)), [Came::Left(9)]);
        assert_eq!(
            w.heard(Some("8 s left to press k."), at(8100)),
            [Came::Left(8)]
        );
        assert_eq!(
            w.heard(Some("trial reverted 3"), at(9000)),
            [Came::Trial(Trial::Reverted(3))]
        );
        assert!(w.heard(None, at(10_500)).is_empty());
    }
}
