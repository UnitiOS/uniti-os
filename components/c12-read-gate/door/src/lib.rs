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

    /// The record of the organisation whose kernel this is, kept beside it,
    /// made if it is not there. It is open once at a time.
    pub fn releases(kernel: &kernel::Kernel) -> std::io::Result<Releases> {
        read_gate_judge::Releases::open(kernel).map(Releases)
    }
}

/// **Door 1 — release a reading** (D-352, D-355), as far as slice 3 of stage
/// 1: one entity, a page of a list of a concept, a search in it, and what
/// refers to an entity, as one reader may see it (F-60); and the words of the
/// model, through the meta view. Called by the doors in (C6) and presentation
/// (C13); [`why`] by the module lifecycle (C10), for the examples `sees`.
///
/// [`why`]: door_1::why
pub mod door_1 {
    pub use model_store::door_2::CardWords;
    pub use read_gate_judge::{
        Asked, Cell, Claims, Entity, List, Model, Number, OnBehalf, One, Page, Reason, Scope,
        Shown, Time, Value, Why,
    };

    use std::fmt::Display;

    use kernel::{Id, Kernel};
    use model_store::ModelStore;
    use model_store::door_1::SetResolver;
    use reactions_and_clock::Clock;

    use crate::{Error, Releases};

    /// One entity. `properties`: those asked for; none named, every one it
    /// has that some rule may open.
    pub fn one<S>(
        at: (&Kernel, &ModelStore),
        from: (&S, &Clock),
        releases: &mut Releases,
        asked: &Asked<'_>,
        entity: &Id,
        properties: Option<&[&str]>,
    ) -> Result<One, Error>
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

    /// The entities of a concept with a text that holds the words, the best
    /// match first: `of` the concept, and the properties to give of each.
    pub fn search<S>(
        at: (&Kernel, &ModelStore),
        from: (&S, &Clock),
        releases: &mut Releases,
        asked: &Asked<'_>,
        of: (&str, &[&str]),
        what: (&str, usize),
    ) -> Result<List, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        read_gate_judge::search(at, from, &mut releases.0, asked, of, what)
    }

    /// What refers to an entity, by each of these properties, with the
    /// properties to give of those that do; a page of each.
    pub fn referring<S>(
        at: (&Kernel, &ModelStore),
        from: (&S, &Clock),
        releases: &mut Releases,
        asked: &Asked<'_>,
        of: (&Id, &[(&str, &[&str])]),
        page: Page<'_>,
    ) -> Result<Vec<List>, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        read_gate_judge::referring(at, from, &mut releases.0, asked, of, page)
    }

    /// The model itself, through the meta view (D-82, point 7): the words of
    /// the cards named, and the set they are of — by which presentation asks
    /// the graph for the structure of a page (D-366).
    pub fn model<S>(
        at: (&Kernel, &ModelStore),
        from: (&S, &Clock),
        asked: &Asked<'_>,
        addresses: &[&str],
    ) -> Result<Model, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        read_gate_judge::model(at, from, asked, addresses)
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

/// **Door 2 — the schema of the doors per reader** (D-110, D-183, D-186):
/// of the whole schema of the set installed now, handed by the doors in (C6)
/// from the graph's door 22, the part some rule may open to this reader. For
/// an agent with no workflow, nothing personal, nor made of what is.
pub mod door_2 {
    use std::fmt::Display;

    use kernel::Kernel;
    use model_store::ModelStore;
    use model_store::door_1::SetResolver;
    use model_store::door_33::Schema;
    use reactions_and_clock::Clock;

    use crate::Error;
    use crate::door_1::Asked;

    /// **Nothing kept names what is cut.** A property that refers to entities
    /// of a concept that is cut says that it refers, and not to what (`to` is
    /// `None`). The whole of another set than the one installed is an error.
    pub fn schema<S>(
        at: (&Kernel, &ModelStore),
        from: (&S, &Clock),
        asked: &Asked<'_>,
        whole: &Schema,
    ) -> Result<Schema, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        read_gate_judge::schema(at, from, asked, whole)
    }
}

/// **Door 4 — filter an answer to a writer** (D-98, point 4; D-201): the
/// answer names entities, and the properties at fault; of each, whether the
/// reader may be told. The gate knows no form of an answer — the write gate
/// is built on it, not it on the write gate (B-7) —, so its caller marks what
/// is closed "closed to you". A rule's address and its message stay. Called
/// by the doors in (C6). *Not yet:* records of rejections (slice 3).
pub mod door_4 {
    use std::fmt::Display;

    use kernel::{Id, Kernel};
    use model_store::ModelStore;
    use model_store::door_1::SetResolver;
    use reactions_and_clock::Clock;

    use crate::Error;
    use crate::door_1::Asked;

    /// One answer for each, in their order.
    pub fn told<S>(
        at: (&Kernel, &ModelStore),
        from: (&S, &Clock),
        asked: &Asked<'_>,
        of: &[(&Id, Option<&str>)],
    ) -> Result<Vec<bool>, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        read_gate_judge::told(at, from, asked, of)
    }
}

/// **Door 6 — the confirmation page** (D-173, D-178, D-355), as far as slice
/// 3 of stage 1: one act whose parts are entities, the person confirming as
/// reader → what the page shows, released whole; `None` where a part is
/// closed to them, and identity refuses the confirmation. Called by identity
/// (C7).
pub mod door_6 {
    pub use crate::door_1::{Asked, OnBehalf};
    pub use model_store::door_2::CardWords;
    pub use read_gate_judge::{
        Change, Claims, Confirmation, How, Leaves, Named, Proposal, Put, Touches,
    };

    use std::fmt::Display;

    use kernel::{Id, Kernel};
    use model_store::ModelStore;
    use model_store::door_1::SetResolver;
    use reactions_and_clock::Clock;

    use crate::{Error, Releases};

    /// One proposal, for the person who approves it (F-65): `of` the action
    /// that proposes, and the proposal. `None` where a part of it is closed to
    /// them.
    pub fn proposal<S>(
        at: (&Kernel, &ModelStore),
        from: (&S, &Clock),
        releases: &mut Releases,
        asked: &Asked<'_>,
        of: (&Id, &Id),
    ) -> Result<Option<Proposal>, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        read_gate_judge::proposal(at, from, &mut releases.0, asked, of)
    }

    /// For the page "allow this client" (F-86): the client with exactly this
    /// identifier and its one agent, the person who allows as reader. `None`
    /// where there is none, and where it is closed to them.
    pub fn client<S>(
        at: (&Kernel, &ModelStore),
        from: (&S, &Clock),
        releases: &mut Releases,
        asked: &Asked<'_>,
        identifier: &str,
    ) -> Result<Option<(Id, Id)>, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        read_gate_judge::client(at, from, &mut releases.0, asked, identifier)
    }

    /// `parts`: the properties the act gives, each with the entity there.
    /// `also`: properties the page would tell of an entity, where each is open.
    pub fn confirmation<S>(
        at: (&Kernel, &ModelStore),
        from: (&S, &Clock),
        releases: &mut Releases,
        asked: &Asked<'_>,
        act: &str,
        parts: &[(&str, &Id)],
        also: &[(&Id, &str)],
    ) -> Result<Option<Confirmation>, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        read_gate_judge::confirmation(at, from, &mut releases.0, asked, act, parts, also)
    }
}

/// **Door 8 — a passkey's name** (D-343, D-354): the name a person's device
/// shows for a passkey, read with that person as reader — their own name, as
/// System holds it. `None` where there is none, or it is closed to them.
/// Called by identity (C7), which never keeps it.
pub mod door_8 {
    pub use crate::door_1::{Asked, OnBehalf};

    use std::fmt::Display;

    use kernel::Kernel;
    use model_store::ModelStore;
    use model_store::door_1::SetResolver;
    use reactions_and_clock::Clock;

    use crate::door_1::{Cell, Shown, Value, one};
    use crate::{Error, Releases};

    const NAME: &str = "uniti-base/system/person_name";

    pub fn name<S>(
        at: (&Kernel, &ModelStore),
        from: (&S, &Clock),
        releases: &mut Releases,
        asked: &Asked<'_>,
    ) -> Result<Option<String>, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        let read = one(at, from, releases, asked, asked.reader, Some(&[NAME]))?;
        let cell = read.of.and_then(|mut e| e.properties.remove(NAME));
        Ok(match cell {
            Some(Cell::Shown(Shown::Value(Value::Text { text, .. }))) => Some(text.to_string()),
            _ => None,
        })
    }
}

/// **Door 9 — is this entity there for this agent, and this property of it
/// open to it** (D-186, D-201, D-207; F-71),
/// as far as slice 4 of stage 1: an agent in a chat, with no workflow, to
/// whom an entity is there exactly where it is there for the person it works
/// for (D-180, point 1) — the reader asked here. One that does not exist is
/// not there. Called by the write gate (C4), for what an agent proposes.
pub mod door_9 {
    use std::fmt::Display;

    use kernel::{Id, Kernel, Time};
    use model_store::ModelStore;
    use model_store::door_1::SetResolver;
    use reactions_and_clock::Clock;

    use crate::Error;

    /// An agent, and the person it works for, as the write gate found.
    pub type ForPerson<'a> = (&'a Id, &'a Id);

    /// One answer for each, in their order; `now`, the time it is asked at.
    pub fn there<S>(
        at: (&Kernel, &ModelStore),
        from: (&S, &Clock),
        agent: ForPerson<'_>,
        now: i64,
        entities: &[&Id],
    ) -> Result<Vec<bool>, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        read_gate_judge::there_for_agent(at, from, agent, now, entities)
    }

    /// The same of properties, each with whom it is of: whether the agent may
    /// name a value of it, which would be compared with the one recorded.
    /// `when`: the time it is asked at, and the one the change is of, where
    /// it names one.
    pub fn open<S>(
        at: (&Kernel, &ModelStore),
        from: (&S, &Clock),
        agent: ForPerson<'_>,
        when: (i64, Option<&Time>),
        of: &[(&Id, &str)],
    ) -> Result<Vec<bool>, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        read_gate_judge::open_for_agent(at, from, agent, when, of)
    }
}
