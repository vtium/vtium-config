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
//! References:
//! - ADR-1206 D2: the loop alone asks the font helper, and turns each answer into a message for the update.
//! - ADR-1201 D4: the picture of the console drawn by the font helper while the TUI goes on reading keys.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use vtium_config_core::discover::Described;
use vtium_config_core::preview::Cell;
use vtium_config_core::specimen::pointers::Card;
use vtium_config_core::specimen::{Outcome, Picture, Sources, Summary};

/// What the font helper answered to one step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Helped {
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
    /// The card of the pointer theme at `theme`, its pointers drawn at
    /// `size` pixels, or why there is none.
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
/// its answer through it from any thread.
#[derive(Clone)]
pub struct Back {
    inbox: Arc<Mutex<Vec<Helped>>>,
    wake: Option<Waker>,
}

impl Back {
    /// A way back into a new inbox, waking the port with `wake` where it
    /// gives one.
    pub fn new(wake: Option<Waker>) -> Back {
        Back {
            inbox: Arc::default(),
            wake,
        }
    }

    /// Sends `answer` to the loop.
    pub fn send(&self, answer: Helped) {
        if let Ok(mut inbox) = self.inbox.lock() {
            inbox.push(answer);
        }
        if let Some(wake) = &self.wake {
            wake();
        }
    }

    /// The answers that came since the last take, in the order they came.
    pub fn take(&self) -> Vec<Helped> {
        self.inbox
            .lock()
            .map(|mut inbox| std::mem::take(&mut *inbox))
            .unwrap_or_default()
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
}
