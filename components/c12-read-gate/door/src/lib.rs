//! The door crate of **C12 — Read gate** — the only part of the component that
//! other components may use (D-323).
//!
//! The one way out for meaning.
//!
//! Specification: `specification/spec/3-components/c12-read-gate.md`, "Its doors".
//! Each door is a public module `door_<number>`, numbered as in that table,
//! and listed in `component.toml` (D-324, D-394).

pub use read_gate_judge::Error;

/// The record of releases of one organisation (D-179): no personal value
/// leaves without its entry.
pub struct Releases(read_gate_judge::Releases);

/// **The program's alone**, when it starts (B-4).
pub mod start {
    use crate::Releases;

    /// The record kept in the organisation's folder, made if it is not there.
    pub fn releases(folder: &std::path::Path) -> std::io::Result<Releases> {
        read_gate_judge::Releases::open(folder).map(Releases)
    }
}

/// **Door 1 — release a reading** (D-352, D-355), as far as slice 1 of stage
/// 1: one entity, or a page of a list of a concept, as one reader may see
/// it. Called by the doors in (C6) and presentation (C13); [`why`] by the
/// module lifecycle (C10), for the examples `sees`.
///
/// [`why`]: door_1::why
pub mod door_1 {
    pub use read_gate_judge::{Asked, Cell, Entity, List, Page, Scope, Shown, Why};

    use std::fmt::Display;

    use kernel::{Id, Kernel};
    use model_store::ModelStore;
    use model_store::door_1::SetResolver;
    use reactions_and_clock::Clock;

    use crate::{Error, Releases};

    /// `None` where it is not there for the reader, or not at all: never
    /// said which. `properties`: those asked for; none named, every one it
    /// may have.
    pub fn one<S>(
        at: (&Kernel, &ModelStore),
        from: (&S, &Clock),
        releases: &mut Releases,
        asked: &Asked<'_>,
        entity: &Id,
        properties: Option<&[&str]>,
    ) -> Result<Option<Entity>, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        read_gate_judge::one(at, from, &mut releases.0, asked, entity, properties)
    }

    /// The entities of a concept that are there for the reader.
    pub fn list<S>(
        at: (&Kernel, &ModelStore),
        from: (&S, &Clock),
        releases: &mut Releases,
        asked: &Asked<'_>,
        of: (&str, Option<&[&str]>),
        page: Page<'_>,
    ) -> Result<List, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        read_gate_judge::list(at, from, &mut releases.0, asked, of, page)
    }

    /// Why something is closed, on an example kernel; `None` where it is
    /// visible.
    pub fn why<S>(
        at: (&Kernel, &ModelStore),
        from: (&S, &Clock),
        asked: &Asked<'_>,
        entity: &Id,
        property: Option<&str>,
    ) -> Result<Option<Why>, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        read_gate_judge::why(at, from, asked, entity, property)
    }
}
