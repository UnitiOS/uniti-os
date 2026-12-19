//! The door crate of **C5 — Reactions and clock** — the only part of the component that
//! other components may use (D-323).
//!
//! Decides what happens, and when.
//!
//! Specification: `specification/spec/3-components/c5-reactions-and-clock.md`, "Its doors".
//! Each door is a public module `door_<number>`, numbered as in that table,
//! and listed in `component.toml` (D-324, D-394).

/// The clock of one kernel (D-187, D-188): the server's, or, for an example
/// kernel, the time it was set to.
#[derive(Debug)]
pub struct Clock(Option<i64>);

/// **The program's alone**, when it starts (B-4).
pub mod start {
    use crate::Clock;

    /// The clock of a main or a test kernel: the server's, never set.
    pub fn clock() -> Clock {
        Clock(None)
    }
}

/// **Door 1 — the instant**, in seconds since 1970 UTC. A request, or a page,
/// reads it once and passes it on (D-188, D-354, D-368).
///
/// It may go back, as a server's clock does: the write gate, which gives the
/// recorded times, never lets one be earlier than the last (FACT-15).
pub mod door_1 {
    use std::time::{SystemTime, UNIX_EPOCH};

    use crate::Clock;

    pub fn instant(clock: &Clock) -> i64 {
        if let Some(set) = clock.0 {
            return set;
        }
        let now = SystemTime::now();
        let whole = |d: std::time::Duration| i64::try_from(d.as_secs()).unwrap_or(i64::MAX);
        match now.duration_since(UNIX_EPOCH) {
            Ok(since) => whole(since),
            Err(before) => -whole(before.duration()),
        }
    }

    /// The clock of an example kernel, standing at `at` until it is set
    /// again (D-354, D-365). Asked by the module lifecycle (C10).
    pub fn set(at: i64) -> Clock {
        Clock(Some(at))
    }
}

#[cfg(test)]
mod tests {
    use crate::{door_1, start};

    #[test]
    fn a_clock_goes_or_stands_where_it_is_set() {
        assert!(door_1::instant(&start::clock()) > 1_700_000_000);
        assert_eq!(door_1::instant(&door_1::set(5)), 5);
    }
}
