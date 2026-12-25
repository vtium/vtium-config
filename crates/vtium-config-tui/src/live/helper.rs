//! The font helper's answers, and their way back to the loop.
//!
//! The loop asks the machine for each of the font helper's steps
//! ([`super::machine::Machine::cell`] and the others) and hands the step a
//! [`Back`]. A step that takes long, such as a picture, runs on a thread of
//! its own and sends its [`Helped`] through the `Back` once it is done, so
//! the loop goes on reading keys meanwhile. The `Back` keeps the answer in
//! the loop's inbox and wakes the port's wait, and the loop hands each
//! answer in the inbox to the App, in the order the answers came.
//!
//! The loop asks each step through a `Back` of the step's own
//! ([`Back::ask`]), which stays open while the step or a thread of the
//! step holds a copy of it. A step may answer once, a few times, or not
//! at all, and its question is answered once the last copy is gone. So
//! the loop knows whether every question it put to the font helper has
//! its answer ([`Back::settled`]), and the macro player waits for that
//! before each step.
//!
//! References:
//! - ADR-1206 D2: the loop alone asks the font helper, and turns each answer into a message for the update.
//! - ADR-1201 D4: the picture of the console drawn by the font helper while the TUI goes on reading keys.
//! - ADR-1208 D3: the player waits until the TUI rests before each step, every effect with its answer.

use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use vtium_config_core::discover::Described;
use vtium_config_core::preview::Cell;
use vtium_config_core::specimen::pointers::Card;
use vtium_config_core::specimen::{Outcome, Picture, Sources, Summary};

/// What the font helper answered to one step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Helped {
    /// No preview can start with this helper.
    Unavailable(String),
    /// The character cell of `font` at `height` pixels, with the height
    /// its faces draw at, or why it has none.
    Celled {
        font: String,
        height: u32,
        cell: Result<(Cell, u32), String>,
    },
    /// The picture of the console, or why there is none.
    Pictured(Result<Picture, String>),
    /// The picture drawn through the effect the shot names, and what
    /// became of the effect.
    Filtered { picture: Picture, outcome: Outcome },
    /// The detailed specimen of `font` at `height`, with its summary, or
    /// why there is none; and the picture of each script card it was
    /// asked with, in their order, or why that card has none.
    Detailed {
        font: String,
        height: u32,
        result: Result<(Picture, Summary), String>,
        cards: Vec<Result<Picture, String>>,
    },
    /// The summary of `font` at `height` for a terminal that shows no
    /// pictures, or why the size cannot be used.
    Summarized {
        font: String,
        height: u32,
        summary: Result<Summary, String>,
    },
    /// The pointer sample for `theme` and the console size it illustrates,
    /// or why the sample could not be drawn.
    Pointers {
        theme: PathBuf,
        size: u32,
        result: Result<Card, String>,
    },
    /// The sources each font set lacks or refuses, by its name.
    Sourced(Vec<(String, Sources)>),
    /// What the font helper said of some of the font files asked for, as
    /// the answers came.
    Described(Vec<(PathBuf, Described)>),
    /// This machine has no font helper, so no picture comes for the step.
    Nothing,
}

/// What wakes the port's wait once an answer is in the inbox.
pub type Waker = Arc<dyn Fn() + Send + Sync>;

/// The way back to the loop: the inbox the loop reads after each turn, and
/// what wakes the port's wait, where the port can be woken. A step sends
/// its answer through it from any thread. A way back made by
/// [`Back::ask`] also holds its step's question open until the last copy
/// of it is gone.
#[derive(Clone)]
pub struct Back {
    inbox: Arc<Inbox>,
    wake: Option<Waker>,
    /// The question this way back answers, held only so that dropping
    /// the last copy closes it.
    _asked: Option<Arc<Asked>>,
}

/// The answers that came and are not taken yet, and how many questions
/// are still open, with what tells a waiting loop that either changed.
#[derive(Default)]
struct Inbox {
    state: Mutex<Open>,
    changed: Condvar,
}

#[derive(Default)]
struct Open {
    answers: Vec<Helped>,
    questions: usize,
    /// How many loops wait in [`Back::wait`] now, for a test that answers
    /// only once the loop waits.
    #[cfg(any(test, feature = "test-hooks"))]
    waiting: usize,
}

impl Inbox {
    fn lock(&self) -> MutexGuard<'_, Open> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// One question to the font helper, open until it is dropped, which
/// happens once the last copy of its [`Back`] is gone.
struct Asked {
    inbox: Arc<Inbox>,
    wake: Option<Waker>,
}

impl Drop for Asked {
    fn drop(&mut self) {
        {
            let mut open = self.inbox.lock();
            open.questions = open.questions.saturating_sub(1);
        }
        self.inbox.changed.notify_all();
        if let Some(wake) = &self.wake {
            wake();
        }
    }
}

impl Back {
    /// A way back into a new inbox, waking the port with `wake` where it
    /// gives one.
    pub fn new(wake: Option<Waker>) -> Back {
        Back {
            inbox: Arc::default(),
            wake,
            _asked: None,
        }
    }

    /// A way back for one new question into the same inbox. The question
    /// is open until every copy of the way back is dropped, and its
    /// closing wakes the port, as an answer does.
    pub fn ask(&self) -> Back {
        let mut open = self.inbox.lock();
        open.questions = open.questions.saturating_add(1);
        drop(open);
        Back {
            inbox: Arc::clone(&self.inbox),
            wake: self.wake.clone(),
            _asked: Some(Arc::new(Asked {
                inbox: Arc::clone(&self.inbox),
                wake: self.wake.clone(),
            })),
        }
    }

    /// Sends `answer` to the loop.
    pub fn send(&self, answer: Helped) {
        self.inbox.lock().answers.push(answer);
        self.inbox.changed.notify_all();
        if let Some(wake) = &self.wake {
            wake();
        }
    }

    /// The answers that came since the last take, in the order they came.
    pub fn take(&self) -> Vec<Helped> {
        std::mem::take(&mut self.inbox.lock().answers)
    }

    /// Whether every question asked through [`Back::ask`] is closed and
    /// the loop has taken every answer.
    pub fn settled(&self) -> bool {
        let open = self.inbox.lock();
        open.questions == 0 && open.answers.is_empty()
    }

    /// Whether an answer, or a question that closes, wakes the port.
    pub fn wakes(&self) -> bool {
        self.wake.is_some()
    }

    /// Waits until an answer is in the inbox or no question is open, for
    /// a loop whose port cannot be woken.
    pub fn wait(&self) {
        self.wait_for(None);
    }

    /// [`Back::wait`], which a test bounds by `limit` so that it fails
    /// instead of hanging: `false` where `limit` passed first.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn wait_within(&self, limit: Duration) -> bool {
        self.wait_for(Some(limit))
    }

    /// Whether a loop waits in [`Back::wait`] within `limit`, for a test
    /// whose step answers only once the loop waits for it. `false` where
    /// `limit` passed first, which fails the test instead of hanging it.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn waited_on_within(&self, limit: Duration) -> bool {
        let open = self.inbox.lock();
        let (open, _) = self
            .inbox
            .changed
            .wait_timeout_while(open, limit, |open| open.waiting == 0)
            .unwrap_or_else(PoisonError::into_inner);
        open.waiting > 0
    }

    /// Waits until an answer is in the inbox or no question is open, or
    /// for at most `limit`, where a test gives one. `false` where the
    /// limit passed first.
    fn wait_for(&self, limit: Option<Duration>) -> bool {
        let mut open = self.inbox.lock();
        #[cfg(any(test, feature = "test-hooks"))]
        {
            open.waiting = open.waiting.saturating_add(1);
            self.inbox.changed.notify_all();
        }
        let asked = |open: &mut Open| open.questions > 0 && open.answers.is_empty();
        let changed = &self.inbox.changed;
        let answered = match limit {
            None => {
                open = changed
                    .wait_while(open, asked)
                    .unwrap_or_else(PoisonError::into_inner);
                true
            }
            Some(limit) => {
                let (after, waited) = changed
                    .wait_timeout_while(open, limit, asked)
                    .unwrap_or_else(PoisonError::into_inner);
                open = after;
                !waited.timed_out()
            }
        };
        #[cfg(any(test, feature = "test-hooks"))]
        {
            open.waiting = open.waiting.saturating_sub(1);
        }
        drop(open);
        answered
    }
}

impl std::fmt::Debug for Back {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Back")
            .field("wakes", &self.wake.is_some())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An answer sent from another thread waits in the inbox and wakes the
    /// port, and a take empties the inbox in the order the answers came.
    #[test]
    fn answers_from_another_thread_wait_in_order_and_wake_the_port() {
        let woken = Arc::new(Mutex::new(0usize));
        let count = Arc::clone(&woken);
        let back = Back::new(Some(Arc::new(move || {
            if let Ok(mut n) = count.lock() {
                *n += 1;
            }
        })));
        let sender = back.clone();
        let sent = std::thread::spawn(move || {
            sender.send(Helped::Sourced(Vec::new()));
            sender.send(Helped::Nothing);
        })
        .join();
        assert!(sent.is_ok());
        assert_eq!(back.take(), [Helped::Sourced(Vec::new()), Helped::Nothing]);
        assert_eq!(back.take(), []);
        assert_eq!(woken.lock().map(|n| *n).unwrap_or(0), 2);
    }

    /// How long a test waits for another thread before it fails instead
    /// of hanging.
    const LIMIT: Duration = Duration::from_secs(10);

    /// A question stays open while its step holds a copy of its way back,
    /// whether the step answers or not, and the loop is settled once it
    /// closed and the loop took its answer. A loop whose port cannot be
    /// woken waits for the step's thread to answer.
    #[test]
    fn a_question_is_open_until_its_step_lets_go_of_its_way_back() {
        let back = Back::new(None);
        assert!(back.settled());
        // a step that answers nothing closes its question at once
        drop(back.ask());
        assert!(back.settled());
        let asked = back.ask();
        let held = asked.clone();
        drop(asked);
        assert!(!back.settled(), "a copy still holds the question open");
        let thread = std::thread::spawn(move || held.send(Helped::Nothing));
        assert!(back.wait_within(LIMIT), "the step's thread did not answer");
        assert!(thread.join().is_ok());
        assert!(!back.settled(), "the answer waits to be taken");
        assert_eq!(back.take(), [Helped::Nothing]);
        assert!(back.settled());
    }

    /// A question whose way back is dropped unanswered, as after a helper
    /// error, wakes the port, so that a port that can be woken does not
    /// sleep until some other event.
    #[test]
    fn a_question_that_closes_unanswered_wakes_the_port() {
        let woken = Arc::new(Mutex::new(0usize));
        let count = Arc::clone(&woken);
        let back = Back::new(Some(Arc::new(move || {
            if let Ok(mut n) = count.lock() {
                *n += 1;
            }
        })));
        let asked = back.ask();
        let held = asked.clone();
        drop(asked);
        assert_eq!(woken.lock().map(|n| *n).unwrap_or(0), 0);
        let thread = std::thread::spawn(move || drop(held));
        assert!(thread.join().is_ok());
        assert_eq!(woken.lock().map(|n| *n).unwrap_or(0), 1, "the close woke");
        assert!(back.wait_within(LIMIT), "no question is open to wait on");
        assert_eq!(back.take(), []);
        assert!(back.settled());
    }
}
