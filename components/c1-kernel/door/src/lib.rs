//! The door crate of **C1 — Kernel** — the only part of the component that
//! other components may use (D-323).
//!
//! Records what happened: the organisation's testimony, facts and actions with two times, only ever added.
//!
//! Specification: `specification/spec/3-components/c1-kernel/README.md`, "Its doors".
//! Each door is a public module `door_<number>`, numbered as in that table,
//! and listed in `component.toml` (D-324, D-394).
//!
//! **What a kernel is given as, [`Kernel`], is closed**: it has no method and
//! shows nothing of what is inside, so that a kernel is touched only through
//! a door, and every use names its door (B-4):
//!
//! ```
//! fn position(kernel: &kernel::Kernel) -> u64 {
//!     kernel::door_13::state(kernel).last
//! }
//! ```
//!
//! Nothing is added by one that only holds it:
//!
//! ```compile_fail
//! fn past_the_gate(kernel: &mut kernel::Kernel, actions: &[kernel::Action]) {
//!     let _ = kernel.add(0, actions);
//! }
//! ```
//!
//! ```compile_fail
//! fn past_the_gate(kernel: &mut kernel::Kernel, actions: &[kernel::Action]) {
//!     let _ = kernel.0.add(0, actions);
//! }
//! ```

pub use kernel_form::{Action, Fact, FactKind, Fingerprint, Id, Proposed, Time, Value};
pub use kernel_store::{AsOf, Closed, Error, Holding};

/// An organisation's kernel, open: given to the doors, and nothing else.
pub struct Kernel(kernel_store::Kernel);

/// **The program's alone**, when it starts: opening what the doors then
/// serve. Not a door — the specification numbers none for it —, and no
/// component uses it (B-4).
pub mod start {
    use crate::{Error, Kernel};

    /// The kernel kept in `folder`; giving birth to one is door 9. It is
    /// open once at a time: a second opening is refused (F-21).
    pub fn open(folder: &std::path::Path) -> Result<Kernel, Error> {
        kernel_store::Kernel::open(folder).map(Kernel)
    }

    /// The same, by the program itself after a fault: where it met a break of
    /// the chain since it began, writing stays closed until the program is
    /// started again (D-240, F-59).
    pub fn open_again(folder: &std::path::Path) -> Result<Kernel, Error> {
        kernel_store::Kernel::open_again(folder).map(Kernel)
    }

    /// Whether it goes on only once it is opened again (F-32, F-59); never
    /// once a break of the chain was met, which a person mends.
    pub fn stuck(kernel: &Kernel) -> bool {
        kernel.0.stuck()
    }

    /// Whether the disk takes what opening again may write: asked before a
    /// kernel that is still read is let go.
    pub fn has_room(kernel: &Kernel) -> bool {
        kernel.0.has_room()
    }
}

/// **Door 1 — add an action**, or a group of actions in order, all or
/// nothing, under the order guard: the group follows position `follows`, or
/// is refused and checked again (D-48, D-155, D-364). Called only by the
/// write gate (C4), the one way in for facts. With it, **finding an action
/// by its actor and request key** (D-28, D-97).
pub mod door_1 {
    pub use kernel_form::KernelError;
    pub use kernel_store::{AddError, DoneFor};

    use crate::{Action, Error, Id, Kernel, Proposed};

    /// Adds the group; gives the position of its first action — 1 for the
    /// first action of a kernel.
    pub fn add(kernel: &mut Kernel, follows: u64, actions: &[Action]) -> Result<u64, AddError> {
        kernel.0.add(follows, actions)
    }

    /// The fingerprint of what the writer of an action sent (F-38); `None`
    /// where none is kept, or it was destroyed with a value.
    pub fn sent(kernel: &Kernel, action: &Id) -> Result<Option<String>, Error> {
        kernel.0.sent(action)
    }

    /// For whom an action was done (F-72): the person it names, and the task;
    /// also where what was sent is destroyed, and while writing is closed.
    /// `None` where no action of this identifier is recorded; while writing is
    /// closed that is not known, and refused.
    pub fn done_for(kernel: &Kernel, action: &Id) -> Result<Option<DoneFor>, Error> {
        kernel.0.done_for(action)
    }

    /// What an action proposes, if it proposes (F-11, F-61): **no fact holds
    /// by it**. Here, where the write gate alone comes, which checks it again
    /// once it is approved; a door that reads what holds says nothing of it.
    pub fn proposed(kernel: &Kernel, action: &Id) -> Result<Option<Proposed>, Error> {
        kernel.0.proposed(action)
    }

    /// The action of `actor` that holds the request key `key`: its position,
    /// its identifier, and when it was recorded, in seconds.
    pub fn by_request_key(
        kernel: &Kernel,
        actor: &Id,
        key: &str,
    ) -> Result<Option<(u64, Id, i64)>, Error> {
        kernel.0.by_request_key(actor, key)
    }
}

/// **Door 2 — facts that hold**: for each question — entity, property, *T*,
/// *R* — the facts in force with their provenance, by the standard's steps
/// (D-45, D-48). Many questions at once.
///
/// **`plus`, here and at doors 3, 4, 5, and 10**: an action being checked,
/// not recorded, read as if it followed the last one — the evaluator's
/// "plus this action" (D-104; B-8). It is known from the position after the
/// last; nothing of it is kept.
pub mod door_2 {
    pub use kernel_form::Use;
    pub use kernel_store::Ask;

    use crate::{Action, AsOf, Error, Holding, Id, Kernel};

    /// The facts of these identifiers, in force or not; `None` for one not
    /// recorded (B-8). What an action touches is known by it.
    pub fn facts(kernel: &Kernel, named: &[Id]) -> Result<Vec<Option<Holding>>, Error> {
        kernel.0.facts(named)
    }

    /// What an identifier is used for, if for anything — an action, a fact,
    /// or an entity —, so that a new one never is (FACT-5; B-9).
    pub fn used(kernel: &Kernel, id: &Id) -> Result<Option<Use>, Error> {
        kernel.0.used(id)
    }

    /// The last fact with a value recorded of a property, of whichever
    /// entity, as known at `r`: how the module set in use is found, with no
    /// model (D-65; B-9).
    pub fn last_of(kernel: &Kernel, property: &str, r: AsOf) -> Result<Option<Holding>, Error> {
        kernel.0.last_of(property, r)
    }

    pub fn holds(
        kernel: &Kernel,
        asks: &[Ask],
        plus: Option<&Action>,
    ) -> Result<Vec<Vec<Holding>>, Error> {
        kernel.0.holds(asks, plus)
    }
}

/// **Door 3 — scan one property**: every entity with its facts in force at
/// *T*, as known at *R*, optionally only those a filter on the value lets
/// through — equal to one value or one of a set, a range, present, or a
/// text's match (D-48, D-364; F-16). Called by the evaluator (C3). Several
/// properties at once and the counted variant come with their stages.
pub mod door_3 {
    pub use kernel_store::{Filter, Match, Scan};

    use crate::{Action, AsOf, Error, Holding, Id, Kernel, Time};

    /// In order of the entities' identifiers; an entity with nothing in
    /// force, or let through, is left out.
    pub fn scan(
        kernel: &Kernel,
        scan: &Scan,
        plus: Option<&Action>,
    ) -> Result<Vec<(Id, Vec<Holding>)>, Error> {
        kernel.0.with_property(scan, plus)
    }

    /// The entities whose type in force names one of these concepts, each
    /// with every type in force of it (F-97): what is recorded of others
    /// costs nothing.
    pub fn of_concepts(
        kernel: &Kernel,
        concepts: &[String],
        (t, r): (&Time, AsOf),
        plus: Option<&Action>,
    ) -> Result<Vec<(Id, Vec<Holding>)>, Error> {
        kernel.0.of_concepts(concepts, t, r, plus)
    }
}

/// **Door 4 — history**: what holds for a property of an entity across a
/// range of valid time, as known at *R* — one period at every change.
pub mod door_4 {
    pub use kernel_store::Period;

    use crate::{Action, AsOf, Error, Id, Kernel, Time};

    /// From `from` up to, not including, `until`.
    pub fn history(
        kernel: &Kernel,
        entity: &Id,
        property: &str,
        from: &Time,
        until: &Time,
        r: AsOf,
        plus: Option<&Action>,
    ) -> Result<Vec<Period>, Error> {
        kernel.0.history(entity, property, from, until, r, plus)
    }

    /// The times alone, of every entity and property: each valid time of a
    /// fact later than `after`, in order (B-8) — where a rule is read again
    /// after a backdated change (`form/06` §2.12, step 2).
    pub fn later(kernel: &Kernel, after: &Time, plus: Option<&Action>) -> Result<Vec<Time>, Error> {
        kernel.0.later(after, plus)
    }
}

/// **Door 5 — the whole entity**: every property in force at *T*, as known
/// at *R*.
pub mod door_5 {
    use crate::{Action, AsOf, Error, Holding, Id, Kernel, Time};

    pub fn entity(
        kernel: &Kernel,
        entity: &Id,
        t: &Time,
        r: AsOf,
        plus: Option<&Action>,
    ) -> Result<Vec<(String, Vec<Holding>)>, Error> {
        kernel.0.entity(entity, t, r, plus)
    }
}

/// **Door 6 — the stream of changes**: the actions from position *N*, in
/// order, each whole (D-109). Its one follower for meaning is the
/// evaluator (C3).
pub mod door_6 {
    use crate::{Action, Error, Kernel};

    /// Up to `most` actions from position `from`.
    pub fn changes(kernel: &Kernel, from: u64, most: usize) -> Result<Vec<(u64, Action)>, Error> {
        kernel.0.changes(from, most)
    }
}

/// **Door 7 — attachments**: a file uploaded before its action stored with
/// its uploader, waiting 24 hours; whether it is held for an actor; a file
/// fetched; its holders; orphans removed (D-34, D-196, D-306, D-364). The
/// caller gives the time, from the clock. Stored by the doors in (C6),
/// asked by the write gate (C4), fetched by the read gate (C12).
pub mod door_7 {
    pub use kernel_files::WAITING;

    use crate::{Action, Error, Fingerprint, Id, Kernel};

    /// Its fingerprint, the same whether the store held it or not.
    pub fn store(
        kernel: &mut Kernel,
        content: impl std::io::Read,
        uploader: &Id,
        at: i64,
    ) -> Result<Fingerprint, Error> {
        kernel.0.store_file(content, uploader, at)
    }

    /// Whether `actor` uploaded it within the waiting time before `at`.
    pub fn held_for(
        kernel: &Kernel,
        file: &Fingerprint,
        actor: &Id,
        at: i64,
    ) -> Result<bool, Error> {
        kernel.0.held_for(file, actor, at)
    }

    pub fn fetch(kernel: &Kernel, file: &Fingerprint) -> Result<Option<std::fs::File>, Error> {
        kernel.0.fetch_file(file)
    }

    /// Every action that names it, whole.
    pub fn holders(kernel: &Kernel, file: &Fingerprint) -> Result<Vec<(u64, Action)>, Error> {
        kernel.0.file_holders(file)
    }

    /// The files no action names, past their waiting time at `now`.
    pub fn remove_orphans(kernel: &mut Kernel, now: i64) -> Result<Vec<Fingerprint>, Error> {
        kernel.0.remove_orphans(now)
    }
}

/// **Door 8 — rejections** (D-98, D-153; F-58): an action rejected, kept
/// with every reason, apart from the facts and never read with them
/// (CALC-42, CALC-43); found again by its actor and request key (D-97).
/// Called by the write gate (C4). *Not yet:* reading them for a person, by
/// the read gate (C12; stage 3).
pub mod door_8 {
    pub use crate::door_1::AddError;
    pub use kernel_form::{Ground, Rejected, Why};

    use crate::{Error, Id, Kernel};

    /// Keeps one; its position in their own sequence. The first result of a
    /// request key stands: one used already is refused.
    pub fn keep(kernel: &mut Kernel, rejected: &Rejected) -> Result<u64, AddError> {
        kernel.0.reject(rejected)
    }

    /// What `actor` sent under the request key `key`, if it was rejected.
    pub fn by_request_key(
        kernel: &Kernel,
        actor: &Id,
        key: &str,
    ) -> Result<Option<(u64, Rejected)>, Error> {
        kernel.0.rejected_by_key(actor, key)
    }
}

/// **Door 9 — managing kernels**, as far as stage 1 needs: the birth of a
/// kernel of a kind with its time zone, the register of properties — one
/// value or many, searchable or not —, the time zone at its correction, and
/// discarding an example's kernel (D-40, D-41, D-46, D-54, D-88, D-198,
/// D-364; F-6).
pub mod door_9 {
    pub use kernel_store::{Kind, Property, Refused};

    use crate::{Error, Kernel};

    /// An empty kernel in a folder that holds none; its zone an offset,
    /// such as `+07:00`.
    pub fn birth(folder: &std::path::Path, kind: Kind, zone: &str) -> Result<Kernel, Error> {
        kernel_store::Kernel::birth(folder, kind, zone).map(Kernel)
    }

    /// For every property address a module version brings: one value or
    /// many, never changed; whether it is searchable, as the version says.
    pub fn register(kernel: &mut Kernel, properties: &[Property]) -> Result<(), Error> {
        kernel.0.register(properties)
    }

    /// Why a kernel was not discarded.
    pub struct NotDiscarded {
        /// As it was, still open, where it was refused; none where the disk
        /// failed on the way.
        pub kernel: Option<Box<Kernel>>,
        pub why: Error,
    }

    impl std::fmt::Debug for NotDiscarded {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("NotDiscarded")
                .field("why", &self.why)
                .finish_non_exhaustive()
        }
    }

    /// An example's kernel, once its example is run: nothing of it is left.
    /// One of any other kind, or whose folder is no longer its own, is
    /// refused: nothing is touched, and it is handed back.
    pub fn discard(kernel: Kernel) -> Result<(), NotDiscarded> {
        kernel.0.discard().map_err(|e| NotDiscarded {
            kernel: e.kernel.map(|k| Box::new(Kernel(*k))),
            why: e.why,
        })
    }

    /// Only while no fact has a date as its valid time.
    pub fn correct_zone(kernel: &mut Kernel, zone: &str) -> Result<(), Error> {
        kernel.0.correct_zone(zone)
    }
}

/// **Door 10 — who refers to these entities**: every fact in force whose
/// value refers to each, optionally of some properties only (D-56).
pub mod door_10 {
    use crate::{Action, AsOf, Error, Holding, Id, Kernel, Time};

    pub fn referring(
        kernel: &Kernel,
        referred: &[Id],
        t: &Time,
        r: AsOf,
        properties: Option<&[String]>,
        plus: Option<&Action>,
    ) -> Result<Vec<Vec<Holding>>, Error> {
        kernel.0.referring(referred, t, r, properties, plus)
    }
}

/// **Door 11 — search by written values**: the entities whose searchable
/// text matches — exactly, by the start of a word, or by a part of a word —
/// and holds at *T*, at the latest *R* only (D-122, D-198, D-364; F-6).
/// Called by the read gate (C12), which judges whether the asker may read what
/// matched: it depends on the entity, so it asks property by property and
/// counts only what it lets through (F-60).
pub mod door_11 {
    pub use kernel_store::{Found, Match, Search};

    use crate::{Error, Kernel};

    pub fn search(kernel: &Kernel, search: &Search) -> Result<Vec<Found>, Error> {
        kernel.0.search(search)
    }
}

/// **Door 12 — actions by actor or kind**, as far as slice 4 of stage 1: one
/// action that proposes, by its identifier (F-65), for the read gate (C12),
/// which shows it to the one who approves it. *Not yet:* the lists of actions
/// by their actor and kind.
pub mod door_12 {
    use kernel_store::Ask;

    use crate::{Action, AsOf, Error, Fact, Holding, Id, Kernel, Time};

    /// A fact that a proposed one ends, replaces, or repairs, or leaves.
    pub struct Touched {
        pub fact: Holding,
        /// Whether it is in force at the time asked about.
        pub in_force: bool,
    }

    /// What would hold of one property, at one time.
    pub struct Leaves {
        /// The property may have many values at once.
        pub many: bool,
        pub holds: Vec<Touched>,
    }

    /// An action that proposes, whole, with what it proposes, of which **no
    /// fact holds**.
    pub struct Proposing {
        pub action: Action,
        /// Of each fact proposed, in their order.
        pub touched: Vec<Option<Touched>>,
        /// Of each, what would hold of its property at the time asked about,
        /// were the action recorded now; and whether it holds already.
        pub leaves: Vec<Leaves>,
        /// The entities it speaks of that nothing recorded is a fact of: it
        /// would make them.
        pub made: Vec<Id>,
    }

    /// `t`: the time at which a fact is in force, or not, by the latest there
    /// is to know. `None` where there is no such action, or it proposes
    /// nothing.
    pub fn proposing(kernel: &Kernel, action: &Id, t: &Time) -> Result<Option<Proposing>, Error> {
        let Some(action) = kernel.0.action(action)? else {
            return Ok(None);
        };
        let Some(proposed) = &action.proposed else {
            return Ok(None);
        };
        let last = kernel.0.last();
        let would = Action {
            facts: proposed.facts.clone(),
            proposed: None,
            request_key: None,
            sent: None,
            ..action.clone()
        };
        let ask = |f: &Fact, r| Ask {
            entity: f.entity.clone(),
            property: f.property.clone(),
            t: t.clone(),
            r: AsOf::Position(r),
        };
        let before: Vec<Ask> = proposed.facts.iter().map(|f| ask(f, last)).collect();
        let after: Vec<Ask> = proposed.facts.iter().map(|f| ask(f, last + 1)).collect();
        let before = kernel.0.holds(&before, None)?;
        let after = kernel.0.holds(&after, Some(&would))?;
        let there = |fact: Holding, now: &[Holding]| {
            let in_force = now.iter().any(|h| h.fact.id == fact.fact.id);
            Touched { fact, in_force }
        };
        let mut leaves = Vec::new();
        for ((f, all), now) in proposed.facts.iter().zip(after).zip(&before) {
            leaves.push(Leaves {
                many: kernel.0.many(&f.property)?,
                holds: all.into_iter().map(|h| there(h, now)).collect(),
            });
        }
        let (mut touched, mut made) = (Vec::new(), Vec::new());
        for f in &proposed.facts {
            if !kernel.0.is_entity(&f.entity)? && !made.contains(&f.entity) {
                made.push(f.entity.clone());
            }
        }
        for (f, now) in proposed.facts.iter().zip(&before) {
            let found = match &f.target {
                Some(id) => kernel.0.facts(std::slice::from_ref(id))?.pop().flatten(),
                None => None,
            };
            touched.push(found.map(|fact| there(fact, now)));
        }
        Ok(Some(Proposing {
            action,
            touched,
            leaves,
            made,
        }))
    }
}

/// **Door 13 — the kernel's state**, from memory: its kind, whether
/// writing is open, its default time zone, its last position (D-364).
pub mod door_13 {
    pub use kernel_store::{Kind, State};

    use crate::{Error, Kernel};

    pub fn state(kernel: &Kernel) -> State {
        kernel.0.state()
    }

    /// When the last action was recorded, in seconds since 1970 UTC; `None`
    /// for an empty kernel: the next is never earlier (FACT-15; B-9).
    pub fn last_recorded(kernel: &Kernel) -> Result<Option<i64>, Error> {
        kernel.0.last_recorded()
    }
}
