//! C3 — Evaluator: **the values formulas compute with**, apart from any fact:
//! exact numbers, the units they carry, and times — and why a result cannot
//! be computed ([the specification](../../../../specification/spec/3-components/c3-evaluator.md),
//! "Honest answers"; the standard, `form/03` and `form/06` §2.5 – §2.9).
//!
//! - [`Fraction`] — an exact number (VALUE-4, CALC-20): never rounded.
//! - [`Unit`] — the codes a number is measured in, with their powers.
//! - [`Number`] — the two together, with the rules of both (CALC-24).
//! - [`Time`], [`Range`] — dates, instants, and what lies between.
//! - [`Failure`] — the reason a result cannot be computed, or the machine's
//!   own limit, which is never a result.
//!
//! Held against the standard's reference calculator on cases drawn from a
//! fixed seed (`tools/corpus/values.py`, the test `judged`).

mod fraction;
mod number;
mod reason;
mod time;
mod unit;

pub use fraction::Fraction;
pub use number::Number;
pub use reason::{Failure, Reason};
pub use time::{Date, Instant, Pieces, Range, Time};
pub use unit::Unit;
