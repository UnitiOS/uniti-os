//! The door crate of **C2 — Model store** — the only part of the component that
//! other components may use (D-323).
//!
//! Holds what it means: the store of frozen module versions, the one compiler, and the compiled models.
//!
//! Specification: `specification/spec/3-components/c2-model-store/README.md`, "Its doors".
//! Each door is a public module `door_<number>`, numbered as in that table,
//! and listed in `component.toml` (D-324, D-394).
