//! C2 — Model store: **the module text** — the first stage of the one
//! compiler, the form reader's base.
//!
//! Implements [the module text format](../../../../specification/spec/3-components/c2-model-store/12-module-text-format.md)
//! of the specification v1.0.3: reading a document strictly (principles 2
//! and 8), its one writing and its fingerprint ("One writing, and the
//! fingerprint", D-61, D-369) — both the system's own, in `shared` — and the
//! checks of the whole document (`module.1` – `module.4`). Well formed is
//! not complete (principle 7): completeness is the compiler's.

pub mod document;
pub mod json;

pub use document::{Document, Finding, read_document};
pub use json::{Json, ReadError};
pub use shared::canonical::{canonical, fingerprint};
