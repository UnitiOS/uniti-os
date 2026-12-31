//! The door crate of **C4 — Write gate** — the only part of the component that
//! other components may use (D-323).
//!
//! The one way in for facts.
//!
//! Specification: `specification/spec/3-components/c4-write-gate.md`, "Its doors".
//! Each door is a public module `door_<number>`, numbered as in that table,
//! and listed in `component.toml` (D-324, D-394).

pub use write_gate_check::{
    Again, Answer, Cause, Code, Fault, Made, NotComputable, Place, Reason, Recorded, Rejection,
    Source, Warning,
};

/// **Door 1 — submit**: one or several actions, each with its request key →
/// per action one of the six answers (D-93, D-96, D-97, D-98, D-367).
/// Whoever calls it has the actor from identity, or is a mechanism with its
/// own ([`By`](door_1::By)). *As far as slice 4 of stage 1:* persons,
/// identity's acts, the birth of a kernel, and an agent that proposes under
/// its task; **an approval recorded, what it approves is recorded after it**
/// ([`Recorded::carried_out`]).
///
/// **The starting facts of an example** ([`start`](door_1::start); F-67) are
/// recorded unchecked, in a kernel of the kind *example* that is empty, and in
/// no other, whoever asks: for the module lifecycle (C10), which prepares it.
/// There alone, facts written out may name the kind of action they are of,
/// and on whose behalf ([`By::Example`](door_1::By::Example); F-69).
pub mod door_1 {
    /// The kinds no door to the outside is made for: identity's own acts
    /// (F-26), and the founding, at a birth alone.
    pub use write_gate_check::{APPROVE, CONFIRMED, FOUND};
    pub use write_gate_check::{After, By, Call, Content, Given, One, Part, Proposes, Sent};
    pub use write_gate_check::{NotStarted, Starting};

    use kernel::{Id, Kernel};
    use model_store::ModelStore;
    use model_store::door_1::SetResolver;
    use reactions_and_clock::Clock;

    use crate::{Answer, Fault};

    /// An identifier for an entity the caller creates, where it must be
    /// known before the action is sent.
    pub fn identifier() -> Result<Id, Fault> {
        write_gate_check::identifier()
    }

    /// One answer per action, in the same order. An answer is **not yet
    /// filtered** for who reads it (D-98, point 4): the doors pass it through
    /// the read gate.
    pub fn submit<R: SetResolver<Kernel>>(
        kernel: &mut Kernel,
        graph: &ModelStore,
        sets: &R,
        clock: &Clock,
        by: &By,
        sent: &[Sent],
        after: After,
    ) -> Vec<Answer> {
        write_gate_check::submit(kernel, graph, sets, clock, by, sent, after)
    }

    /// The starting facts of an example, all or none, each at the recorded
    /// time it states. Gives the identifier of each, in the order given.
    pub fn start<R: SetResolver<Kernel>>(
        kernel: &mut Kernel,
        graph: &ModelStore,
        sets: &R,
        facts: &[Starting],
    ) -> Result<Vec<Id>, NotStarted> {
        write_gate_check::start(kernel, graph, sets, facts)
    }
}

/// **Door 2 — the result by request key** (D-28, D-97), recorded or rejected;
/// `None` for a key never used. **It answers for one person** (F-72): a key
/// that this agent used for another is [`Answer::KeyReused`], as at door 1,
/// with nothing of the other's.
pub mod door_2 {
    use kernel::{Id, Kernel};

    use crate::{Answer, Fault};

    /// `person`: for whom an agent works, by the task of its login; `None`
    /// for whoever acts for themselves. While writing is closed, that a key
    /// was never used is not known, and refused.
    pub fn by_key(
        kernel: &Kernel,
        actor: &Id,
        person: Option<&Id>,
        key: &str,
    ) -> Result<Option<Answer>, Fault> {
        write_gate_check::by_key(kernel, actor, person, key)
    }
}

/// **Door 3 — check only** (D-98, D-375): "would this be accepted now?", by
/// every stage, with nothing recorded and nothing promised. **Only through a
/// door a person uses directly**, never an agent's. As far as slice 4 of
/// stage 1: a proposal, asked by identity (C7) for the one who approves it.
/// *Not yet:* an action a form would send; the next set, for the module
/// lifecycle (C10).
pub mod door_3 {
    pub use write_gate_check::Waiting;

    use kernel::{Id, Kernel};
    use model_store::ModelStore;
    use model_store::door_1::SetResolver;
    use reactions_and_clock::Clock;

    use crate::Fault;

    /// `of`: the proposal, and the person who would approve it. `None` where
    /// nothing of it waits for them. *Not yet filtered* for who reads it.
    pub fn proposal<R: SetResolver<Kernel>>(
        kernel: &Kernel,
        graph: &ModelStore,
        sets: &R,
        clock: &Clock,
        of: (&Id, &Id),
    ) -> Result<Option<Waiting>, Fault> {
        write_gate_check::check_only(kernel, graph, sets, clock, of)
    }
}

/// **Door 4 — what this person may not do**, whatever they send (F-96, 4): before anything
/// is sent, the kinds of action that would be refused **whatever** they send,
/// each with why, as a rejection says it. **Every other kind they may do, as
/// far as is known**: one is not named where a rule looks at what is sent, or
/// at what it is about, nor where a rule cannot tell.
///
/// It is for a list to be clear, and never the guard (C6, MCP tools, point
/// 2): a call is judged by door 1 whatever is said here. It follows what is
/// recorded, so it is asked for each request, and nothing of it is kept. *It
/// does not say* by which way a kind is done: the acts of identity
/// ([`CONFIRMED`](crate::door_1::CONFIRMED)) are judged as it would submit
/// them, and the founding and proposing are not named.
pub mod door_4 {
    use std::collections::BTreeMap;

    use kernel::{Id, Kernel};
    use model_store::ModelStore;
    use model_store::door_1::SetResolver;
    use reactions_and_clock::Clock;

    use crate::{Fault, Reason};

    /// By the address of the kind. `actor`: who would send it — a person; or
    /// an agent, with the task of its login, which is judged as when it
    /// proposes: by the rights of its person. An agent whose task has ended,
    /// or is not its own, may do nothing, and is told nothing here.
    ///
    /// # Errors
    /// What is recorded, or the set, cannot be read: then nothing is known,
    /// and a list leaves nothing out.
    pub fn may_not<R: SetResolver<Kernel>>(
        kernel: &Kernel,
        graph: &ModelStore,
        sets: &R,
        clock: &Clock,
        (actor, task): (&Id, Option<&Id>),
    ) -> Result<BTreeMap<String, Vec<Reason>>, Fault> {
        write_gate_check::may_not(kernel, graph, sets, clock, (actor, task))
    }
}
