//! **C1 — Kernel: the journal** — the truth (D-117): one record per action,
//! ordered by position, only appended, each chained to the one before by its
//! fingerprint, kept in segments on disk; every record with the version of
//! its format. The values are not here: the journal holds only references to
//! the value store (physical form, rows 2 and 3).
//!
//! Specification (v1.0.6): `specification/spec/3-components/c1-kernel/05-physical-form.md`,
//! "Physical form" (D-117, D-121, D-153, D-238, D-243), with the approved
//! finding F-2 (`docs/findings.md`) — the exact writing of the journal; F-58,
//! the journal of rejections, which is one like it with a content of its own.
//!
//! The program has **no operation that changes or removes a record**: a
//! record is appended, and read. What a crash leaves past the last confirmed
//! group was never confirmed, and is cut when the journal is opened.

mod disk;
mod record;
mod rejected;
pub mod value;

pub use disk::{Broken, Failed, Fault, Journal, SEGMENT_LIMIT};
pub use record::{
    Content, FORMAT, Record, proposed_word_key, read_frame, value_key, word_key, write_frame,
};

#[cfg(test)]
mod tests;
