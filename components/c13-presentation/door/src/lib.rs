//! The door crate of **C13 — Presentation** — the only part of the component that
//! other components may use (D-323).
//!
//! Gives meaning its form for people.
//!
//! Specification: `specification/spec/3-components/c13-presentation/README.md`, "Its doors".
//! Each door is a public module `door_<number>`, numbered as in that table,
//! and listed in `component.toml` (D-324, D-394).

/// **Door 1 — compose a page** (D-352, D-354, D-366, D-368), as far as
/// slice 2 of stage 1: the generated base's list, detail, and form of the
/// set the reader's kernel uses, and the lists of view modules (B-6).
/// Called by the doors in (C6) only.
pub mod door_1 {
    pub use presentation_compose::{Asked, Error};
    /// The page description: the contract with what renders a page (F-35).
    pub use presentation_page::{
        Action, Address, Among, At, Body, Card, Cell, Choice, Code, Detail, Entity, Entry, FORM,
        Field, Form, Frame, Group, Input, Kind, Label, Link, List, Own, Page, Part, Reference,
        Related, Row, Signal, Stands, Times, Title, Value,
    };

    use std::fmt::Display;

    use kernel::Kernel;
    use model_store::ModelStore;
    use model_store::door_48::SetResolver;
    use reactions_and_clock::Clock;
    use read_gate::Releases;

    /// The page asked for, composed for its reader at one instant.
    pub fn compose<S>(
        at: (&Kernel, &ModelStore),
        from: (&S, &Clock),
        releases: &mut Releases,
        asked: &Asked<'_>,
    ) -> Result<Page, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        presentation_compose::compose(at, from, releases, asked)
    }
}
