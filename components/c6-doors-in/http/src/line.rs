//! **One request at a time goes behind the doors**, on a thread of its own:
//! the kernel has one writer, and its disk is waited for. **What a fault
//! leaves there is opened again by itself** (F-32, F-59), as if the program
//! were started again:
//!
//! - *Broken off:* nothing that was in memory there is trusted any more. It
//!   is let go, and opened from the disk.
//! - *Stuck:* the kernel goes on only once it is opened again. It is still
//!   read, until the disk takes writing.
//!
//! Tried again for as long as it fails, each time after a longer pause, so
//! that a fault that comes back does not keep the machine opening. What is
//! asked in a pause with nothing open is a fault, told at once; what is asked
//! while it is being opened waits for that. **A broken chain is not mended
//! so**: once a break was met, writing stays closed until the program is
//! started again (D-240).
//!
//! *Stated openly:* what ends the whole program — no memory, no stack, a
//! second break while the first is cleared away — is for whoever keeps it
//! running.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use kernel::Kernel;

use crate::{Behind, Opened};

/// How the program opens again what it serves.
pub trait Again: Sync {
    /// Whether this kernel goes on only once it is opened again.
    fn stuck(&self, kernel: &Kernel) -> bool;
    /// Whether the disk takes what opening it again may write.
    fn has_room(&self, kernel: &Kernel) -> bool;
    /// Opens everything anew, and lends it to `serve` until that returns.
    /// On a failure: which part, never its words, which may hold a value
    /// (D-230).
    fn open(&self, serve: &mut dyn FnMut(Opened<'_>)) -> Result<(), &'static str>;
}

/// One request. Let go undone, it is told as broken off.
pub type Job = Box<dyn FnOnce(&mut Behind<'_>) + Send>;

const FIRST: Duration = Duration::from_secs(1);
const LONGEST: Duration = Duration::from_secs(60);

/// How long to wait before opening again: twice as long each time, from the
/// first again once what was opened has held for the longest.
struct Pause {
    next: Duration,
    opened: Option<Instant>,
}

impl Pause {
    fn new(now: Instant) -> Pause {
        Pause {
            next: FIRST,
            opened: Some(now),
        }
    }

    fn opened(&mut self, now: Instant) {
        self.opened = Some(now);
    }

    fn until(&mut self, now: Instant) -> Instant {
        let held = self.opened.take().map(|at| now.duration_since(at));
        if held.is_some_and(|h| h >= LONGEST) {
            self.next = FIRST;
        }
        let pause = self.next;
        self.next = (pause * 2).min(LONGEST);
        now + pause
    }
}

/// Why nothing is served any more.
enum Left {
    /// The doors are closed for good.
    Ended,
    /// To be opened again: at once, or after a pause.
    Ready,
    Fault,
}

fn tell(what: &str) {
    eprintln!("uniti: behind the doors: {what}");
}

/// Serves until the doors are closed.
pub fn run(first: Opened<'_>, of: (&dyn Again, &'static str), jobs: &Receiver<Job>) {
    let again = of.0;
    let mut pause = Pause::new(Instant::now());
    let served = catch_unwind(AssertUnwindSafe(|| stand(first, of, jobs, &mut pause)));
    let mut left = served.unwrap_or(Left::Fault);
    loop {
        match left {
            Left::Ended => return,
            Left::Ready => {}
            Left::Fault => {
                tell("a fault; it is opened again");
                if !none_open(jobs, pause.until(Instant::now())) {
                    return;
                }
            }
        }
        left = Left::Fault;
        let opened = catch_unwind(AssertUnwindSafe(|| {
            again.open(&mut |opened| {
                tell("opened again");
                pause.opened(Instant::now());
                left = stand(opened, of, jobs, &mut pause);
            })
        }));
        if let Ok(Err(part)) = opened {
            tell(&format!("not opened: {part}"));
        }
    }
}

/// Whether the doors are still open once `until` has come.
fn none_open(jobs: &Receiver<Job>, until: Instant) -> bool {
    loop {
        match jobs.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(job) => drop(job),
            Err(RecvTimeoutError::Timeout) => return true,
            Err(RecvTimeoutError::Disconnected) => return false,
        }
        if Instant::now() >= until {
            return true;
        }
    }
}

/// `source`: where the facts recorded here are said to come from.
fn stand(
    opened: Opened<'_>,
    (again, source): (&dyn Again, &'static str),
    jobs: &Receiver<Job>,
    pause: &mut Pause,
) -> Left {
    let mut behind = Behind {
        opened,
        again,
        stuck: false,
        source,
    };
    // While it is stuck: when it is tried next.
    let mut due: Option<Instant> = None;
    loop {
        let now = Instant::now();
        match due {
            None if behind.stuck => {
                tell("the kernel waits to be opened again");
                due = Some(pause.until(now));
            }
            // An action recorded meanwhile brought it in step.
            Some(_) if !behind.stuck => {
                pause.opened(now);
                due = None;
            }
            Some(at) if now >= at => {
                if again.has_room(&behind.opened.kernel) {
                    return Left::Ready;
                }
                tell("not opened again yet: the disk takes no writing");
                due = Some(pause.until(now));
            }
            _ => {}
        }
        let job = match due {
            None => jobs.recv().map_err(|_| RecvTimeoutError::Disconnected),
            Some(at) => jobs.recv_timeout(at.saturating_duration_since(now)),
        };
        match job {
            Ok(job) => job(&mut behind),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Left::Ended,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_pause_is_longer_until_what_was_opened_holds() {
        let mut now = Instant::now();
        let mut pause = Pause::new(now);
        let mut waits = |of: &mut Pause, held: Option<u64>| {
            if let Some(held) = held {
                of.opened(now);
                now += Duration::from_secs(held);
            }
            let until = of.until(now);
            let wait = until.duration_since(now).as_secs();
            now = until;
            wait
        };
        // Not opened, again and again.
        let all: Vec<u64> = (0..8).map(|_| waits(&mut pause, None)).collect();
        assert_eq!(all, [1, 2, 4, 8, 16, 32, 60, 60]);
        // Opened, and a fault again soon after: no shorter.
        assert_eq!(waits(&mut pause, Some(59)), 60);
        // It held.
        assert_eq!(waits(&mut pause, Some(60)), 1);
        assert_eq!(waits(&mut pause, Some(0)), 2);
    }
}
