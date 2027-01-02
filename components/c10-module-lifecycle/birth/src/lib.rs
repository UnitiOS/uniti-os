//! **C10 — Module lifecycle: which modules a kernel uses, and the birth of
//! an organisation** — as far as slice 1 of stage 1.
//!
//! Specification (v1.0.6):
//! `specification/spec/3-components/c10-module-lifecycle.md`, "Its doors", 1
//! and 2; `c2-model-store/11-base-modules.md`, "The birth package as a
//! whole" (D-88); the approved findings F-6, F-7, and F-10.
//!
//! **Not yet:** the signature of the birth package (slice 5 of stage 1);
//! the birth of an example kernel and of a test kernel. **Installing after a
//! birth is thin** (B-38): what it leaves out is said in `install`.

mod birth;
mod install;
mod own;
mod sets;

pub use birth::{Born, Founding, NotBorn, found, trial};
pub use install::{Installed, Installing, NotInstalled, Offered, install, offered};
pub use own::{
    Concept, Frozen, NotMade, all, begin, discard, draft, freeze, make, others, waiting,
};
pub use sets::{Error, Sets};

use model_store::{ModelStore, door_49};

/// Brings module versions into the store, in whatever order they are given:
/// a module is stored after those it uses.
pub fn bring_in(graph: &ModelStore, documents: &[&str]) -> Result<(), model_store::Error> {
    let mut waiting: Vec<&str> = documents.to_vec();
    while !waiting.is_empty() {
        let before = waiting.len();
        let mut missing = None;
        let mut left = Vec::new();
        for document in waiting {
            match door_49::store(graph, document) {
                Ok(()) => {}
                Err(e @ model_store::Error::Missing(_)) => {
                    left.push(document);
                    missing = Some(e);
                }
                Err(e) => return Err(e),
            }
        }
        waiting = left;
        match missing {
            Some(e) if waiting.len() == before => return Err(e),
            _ => {}
        }
    }
    Ok(())
}
