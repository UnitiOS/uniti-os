//! The door crate of **C1 — Kernel** — the only part of the component that
//! other components may use (D-323).
//!
//! Records what happened: the organisation's testimony, facts and actions with two times, only ever added.
//!
//! Specification: `specification/spec/3-components/c1-kernel/README.md`, "Its doors".
//! Each door is a public module `door_<number>`, numbered as in that table,
//! and listed in `component.toml` (D-324, D-394).
//!
//! **Opening an organisation's kernel** — [`Kernel::open`] on its folder —
//! is the program's, when it starts; giving birth to one is door 9, built
//! with founding.

pub use kernel_form::{Action, Fact, FactKind, Fingerprint, Id, Time, Value};
pub use kernel_store::{Closed, Error, Kernel};

/// **Door 1 — add an action**, or a group of actions in order, all or
/// nothing, under the order guard: the group follows position `follows`, or
/// is refused and checked again (D-48, D-155, D-364). Called only by the
/// write gate (C4), the one way in for facts.
pub mod door_1 {
    pub use kernel_form::KernelError;
    pub use kernel_store::AddError;

    use crate::{Action, Kernel};

    /// Adds the group; gives the position of its first action — 1 for the
    /// first action of a kernel.
    pub fn add(kernel: &mut Kernel, follows: u64, actions: &[Action]) -> Result<u64, AddError> {
        kernel.add(follows, actions)
    }
}
