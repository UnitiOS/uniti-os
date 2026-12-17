//! The shared folder (D-323): types of data and helpers only.
//!
//! No doors, no reach outside the process — no files, no tables, no network —
//! and it uses no component. Checked by `tools/manifest-check`.

pub mod canonical;
pub mod failure;
pub mod json;
pub mod unit;
pub mod written;
