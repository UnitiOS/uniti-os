//! The door crate of **C2 — Model store** — the only part of the component that
//! other components may use (D-323).
//!
//! Holds what it means: the store of frozen module versions, the one compiler, and the compiled models.
//!
//! Specification: `specification/spec/3-components/c2-model-store/README.md`, "Its doors".
//! Each door is a public module `door_<number>`, numbered as in that table,
//! and listed in `component.toml` (D-324, D-394).

//!
//! **What the graph is given as, [`ModelStore`], is closed** (B-4), and
//! shared: a question to it changes nothing.

pub use model_store_text::Finding;
pub use model_store_versions::Error;

/// An organisation's local store of versions, and the sets compiled from it.
pub struct ModelStore(model_store_versions::Versions);

/// **The program's alone**, when it starts (B-4).
pub mod start {
    use crate::{Error, ModelStore};

    /// The store kept in `folder`, made if it is not there.
    pub fn open(folder: &std::path::Path) -> Result<ModelStore, Error> {
        model_store_versions::Versions::open(folder).map(ModelStore)
    }
}

/// **Door 1 — which module set a kernel uses** at a time, or at an order
/// number (D-63, D-65). *Offered by the module lifecycle (C10)*, which
/// installs versions and so owns what "installed" means: the graph never
/// reads a kernel.
///
/// **Here is only the question's form, [`SetResolver`]; the module lifecycle
/// gives the answer** (B-7). The evaluator, the clock, and the two gates ask
/// it, and the module lifecycle calls each of them, so none of them can be
/// built on it; all of them are built on the graph. Each is handed the
/// resolver by its caller, and the program makes the one there is.
///
/// The kernel is a type `K` that the graph does not know, and cannot read.
pub mod door_1 {
    /// When the set is asked for.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum At {
        /// The set in use now: the pointer moved at the cut.
        Current,
        /// As known at *R*, in seconds since 1970 UTC.
        Known(i64),
        /// After the action of this order number.
        Position(u64),
    }

    /// The fingerprint of a module set, as every question to the graph names
    /// it and every answer of it carries it.
    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct SetFingerprint(String);

    impl SetFingerprint {
        /// `sha256:` and 64 small hex digits; `None` if it is not so written.
        pub fn parse(s: &str) -> Option<SetFingerprint> {
            let digits = s.strip_prefix("sha256:")?;
            let hex = |b: u8| matches!(b, b'0'..=b'9' | b'a'..=b'f');
            (digits.len() == 64 && digits.bytes().all(hex)).then(|| SetFingerprint(s.to_owned()))
        }

        pub fn as_str(&self) -> &str {
            &self.0
        }
    }

    /// Answers which module set the kernel `K` uses.
    pub trait SetResolver<K> {
        /// Why the kernel could not be read: never taken for "no set".
        type Error;

        /// `None` before the kernel's birth installed its first set.
        fn set(&self, kernel: &K, at: At) -> Result<Option<SetFingerprint>, Self::Error>;
    }
}

/// The modules of the **configuration layer** this build knows (D-85): what
/// the mechanisms of the system rest on. Its other modules enter here as
/// they are written.
const CONFIGURATION: [&str; 5] = [
    "uniti-base/system",
    "uniti-base/permissions",
    "uniti-base/approvals",
    "uniti/unit",
    "uniti/party",
];

/// **Door 6 — what applies to an entity of a concept**, and what is below
/// what (D-70). Called by the write gate (C4).
pub mod door_6 {
    use std::collections::{BTreeMap, BTreeSet};

    use crate::door_1::SetFingerprint;
    use crate::door_14::Address;
    use crate::{CONFIGURATION, Error, ModelStore};

    /// Every property that applies to an entity of any of these concepts,
    /// and whether it is required (CONCEPT-6, CONCEPT-11, CONCEPT-18).
    pub fn applies(
        graph: &ModelStore,
        set: &SetFingerprint,
        concepts: &[&str],
    ) -> Result<BTreeMap<Address, bool>, Error> {
        let compiled = graph.0.compiled(set.as_str())?;
        let mut out = BTreeMap::new();
        for concept in concepts {
            for (property, required) in compiled.set.applies_to(concept) {
                *out.entry(property).or_insert(false) |= required;
            }
        }
        Ok(out)
    }

    /// The version of the module a concept is of, `owner/module@v1`; `None`
    /// for no concept of the set.
    pub fn version(
        graph: &ModelStore,
        set: &SetFingerprint,
        concept: &str,
    ) -> Result<Option<String>, Error> {
        let compiled = graph.0.compiled(set.as_str())?;
        let Some(c) = compiled.set.concepts.get(concept) else {
            return Ok(None);
        };
        let of = compiled.set.modules.get(&c.module);
        Ok(of.map(|m| format!("{}@{}", c.module, m.version)))
    }

    /// Whether `a` is the concept `b`, or one below it.
    pub fn is_a(graph: &ModelStore, set: &SetFingerprint, a: &str, b: &str) -> Result<bool, Error> {
        Ok(graph.0.compiled(set.as_str())?.set.is_a(a, b))
    }

    /// The concepts of the configuration layer an entity of `concept` is of:
    /// itself, and those above it (D-85; F-18, F-27).
    pub fn of_the_configuration(
        graph: &ModelStore,
        set: &SetFingerprint,
        concept: &str,
    ) -> Result<BTreeSet<Address>, Error> {
        let above = graph.0.compiled(set.as_str())?.set.ancestors(concept);
        let of = |c: &String| {
            let module = c.rsplit_once('/').map(|x| x.0);
            module.is_some_and(|m| CONFIGURATION.contains(&m))
        };
        Ok(above.into_iter().filter(of).collect())
    }
}

/// **Door 7 — does a value fit its property**: its type, its choice in the
/// effective list, its unit, its direction (D-44, D-68). Called by the write
/// gate (C4).
pub mod door_7 {
    pub use model_store_ir::{TypeKind, Value};
    pub use model_store_link::LinkedType;

    use crate::door_1::SetFingerprint;
    use crate::{Error, ModelStore};

    /// Why it does not.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Misfit {
        /// The rule of the standard it breaks.
        pub rule: &'static str,
        pub why: String,
    }

    /// What a reference points to is not asked here (VALUE-16).
    pub fn fits(
        graph: &ModelStore,
        set: &SetFingerprint,
        property: &str,
        value: &Value,
    ) -> Result<Result<(), Misfit>, Error> {
        let compiled = graph.0.compiled(set.as_str())?;
        let found = compiled.set.fits(property, value);
        Ok(found.map_err(|(rule, why)| Misfit { rule, why }))
    }

    /// The type of the values a property is recorded with; `None` for one
    /// computed, or not of the set.
    pub fn recorded(
        graph: &ModelStore,
        set: &SetFingerprint,
        property: &str,
    ) -> Result<Option<(LinkedType, String)>, Error> {
        let compiled = graph.0.compiled(set.as_str())?;
        let Some(p) = compiled.set.properties.get(property) else {
            return Ok(None);
        };
        let Some(of) = p.value_type.clone().filter(|_| !p.computed) else {
            return Ok(None);
        };
        let module = &p.module;
        let version = compiled.set.modules.get(module).map(|m| &m.version);
        Ok(version.map(|v| (of, format!("{module}@{v}"))))
    }
}

/// **Door 8 — the declaration of a kind of action** (D-71, D-81, D-85), its
/// names resolved. Called by the write gate (C4), which holds a call against
/// it and turns the call into facts.
pub mod door_8 {
    pub use model_store_ir::{EntityIs, FixedValue, Mode, Which};
    pub use model_store_link::{
        LinkedActionKind as ActionKind, LinkedEntity, LinkedFixed, LinkedGiven,
    };

    use crate::door_1::SetFingerprint;
    use crate::{Error, ModelStore};

    pub fn kind(
        graph: &ModelStore,
        set: &SetFingerprint,
        address: &str,
    ) -> Result<Option<ActionKind>, Error> {
        let compiled = graph.0.compiled(set.as_str())?;
        Ok(compiled.set.action_kinds.get(address).cloned())
    }
}

/// **Door 10 — settings** (D-79). Called by the write gate (C4). *Not yet:*
/// those of a workflow.
pub mod door_10 {
    use crate::door_1::SetFingerprint;
    use crate::{Error, ModelStore};

    /// Whether a property is marked a setting.
    pub fn is_setting(
        graph: &ModelStore,
        set: &SetFingerprint,
        property: &str,
    ) -> Result<bool, Error> {
        let compiled = graph.0.compiled(set.as_str())?;
        let found = compiled.set.properties.get(property);
        Ok(found.is_some_and(|p| p.setting))
    }
}

/// **Door 13 — the kind of an actor** (D-85, D-94): what its types say.
/// Called by the write gate (C4).
pub mod door_13 {
    use crate::door_1::SetFingerprint;
    use crate::{Error, ModelStore};

    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub enum Actor {
        /// Alone responsible: needs no approver (FACT-20).
        Person,
        Agent,
        OutsideSystem,
        System,
    }

    const KINDS: [(&str, Actor); 4] = [
        ("uniti-base/system/Agent", Actor::Agent),
        ("uniti-base/system/OutsideSystem", Actor::OutsideSystem),
        ("uniti-base/system/System", Actor::System),
        ("uniti/party/Person", Actor::Person),
    ];

    /// `concepts`: those it is of. `None` for one that is none of the four.
    /// **One that is said to be a person and also another is the other**: it
    /// is never taken as responsible alone.
    pub fn actor(
        graph: &ModelStore,
        set: &SetFingerprint,
        concepts: &[&str],
    ) -> Result<Option<Actor>, Error> {
        let compiled = graph.0.compiled(set.as_str())?;
        let is = |of: &str| concepts.iter().any(|c| compiled.set.is_a(c, of));
        Ok(KINDS.iter().find(|(of, _)| is(of)).map(|x| x.1))
    }
}

/// **Door 14 — computing plans** of a set: the formula of every rule with
/// its names resolved, the contributions of every open property (D-73).
/// Called by the evaluator (C3).
pub mod door_14 {
    pub use model_store_ir::{BinaryOp, Direction, Powers, TypeKind, Value};
    pub use model_store_link::Address;
    pub use model_store_link::plan::{Combine, Node, Operation, Plans, Read, Rule, RuleKind, Type};

    use std::sync::Arc;

    use crate::door_1::SetFingerprint;
    use crate::{Error, ModelStore};

    pub fn plans(graph: &ModelStore, set: &SetFingerprint) -> Result<Arc<Plans>, Error> {
        Ok(graph.0.compiled(set.as_str())?.plans.clone())
    }
}

/// **Door 16 — a module's examples**, for the evaluator (C3) to run; the
/// caller names the module's own set (D-77, PROOF-6). *As far as stage 1:*
/// those that compute, accept, reject, and say who sees.
pub mod door_16 {
    pub use model_store_ir::ClosedWhy;
    pub use model_store_ir::{ExampleKind, FactKind};
    pub use model_store_link::plan::{
        Closed, Example, ExampleAction, ExampleFact, Expected, Question, Seen, Sees,
    };

    use std::collections::BTreeMap;

    use crate::door_1::SetFingerprint;
    use crate::door_14::Address;
    use crate::{Error, ModelStore};

    pub fn examples(
        graph: &ModelStore,
        set: &SetFingerprint,
        module: &str,
    ) -> Result<BTreeMap<Address, Example>, Error> {
        Ok(graph.0.compiled(set.as_str())?.examples(module))
    }
}

/// **Door 33 — the effective read rules** of a set, and what there is to read
/// of an entity of each concept (D-82, D-110, D-181). Called by the read
/// gate (C12). *Not yet:* those of the model itself, through the meta view.
pub mod door_33 {
    pub use model_store_link::{ReadRule, Readable};

    use crate::door_1::SetFingerprint;
    use crate::{Error, ModelStore};

    pub fn readable(graph: &ModelStore, set: &SetFingerprint) -> Result<Readable, Error> {
        Ok(graph.0.compiled(set.as_str())?.readable())
    }
}

/// **Door 36 — what a kernel is told of every recorded property**: one value
/// or many, searchable or not (D-46, D-70, D-198). Called by the module
/// lifecycle (C10), for the kernel's register.
pub mod door_36 {
    use crate::door_1::SetFingerprint;
    use crate::door_14::Address;
    use crate::{Error, ModelStore};

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Property {
        pub address: Address,
        pub many: bool,
        pub searchable: bool,
    }

    /// The basic property *type* is not among them: it is the standard's own
    /// (FACT-7).
    pub fn properties(graph: &ModelStore, set: &SetFingerprint) -> Result<Vec<Property>, Error> {
        let recorded = graph.0.compiled(set.as_str())?.recorded();
        let one = |(address, p): (Address, model_store_link::Recorded)| Property {
            address,
            many: p.many,
            searchable: p.searchable,
        };
        Ok(recorded.into_iter().map(one).collect())
    }
}

/// **Door 40 — the defaults of settings to record at a birth** (D-79, D-88).
/// Called by the module lifecycle (C10).
pub mod door_40 {
    pub use model_store_ir::Value;

    use std::collections::BTreeMap;

    use crate::door_1::SetFingerprint;
    use crate::door_14::Address;
    use crate::{Error, ModelStore};

    /// Those that apply to an entity of `concept`: the organisation itself.
    pub fn defaults(
        graph: &ModelStore,
        set: &SetFingerprint,
        concept: &str,
    ) -> Result<BTreeMap<Address, Value>, Error> {
        let compiled = graph.0.compiled(set.as_str())?;
        let applies = compiled.set.applies_to(concept);
        let applies = |a: &str| applies.iter().any(|(p, _)| p == a);
        let defaults = compiled.recorded().into_iter();
        let defaults = defaults.filter_map(|(a, p)| Some((a, p.default?)));
        Ok(defaults.filter(|(a, _)| applies(a)).collect())
    }
}

/// **Door 44 — compiling on demand**: a set of stored versions, drafts among
/// them or not → its fingerprint, by which every other door knows it, and
/// every finding (D-65). Called by the module lifecycle (C10). *Not yet:*
/// what a free question may read.
pub mod door_44 {
    use crate::door_1::SetFingerprint;
    use crate::{Error, Finding, ModelStore};

    #[derive(Clone, Debug)]
    pub struct Compiled {
        pub set: SetFingerprint,
        /// What the standard refuses: empty for a set that may be used.
        pub findings: Vec<Finding>,
        /// What a draft lacks before it can be frozen.
        pub holes: Vec<Finding>,
        /// What an author is told, and nothing is refused for.
        pub warnings: Vec<Finding>,
    }

    /// `roots`: addresses and versions; what they use comes with them.
    /// `drafts`: documents not stored, taken before one that is.
    pub fn compile(
        graph: &ModelStore,
        roots: &[(&str, &str)],
        drafts: &[&str],
    ) -> Result<Compiled, Error> {
        let (compiled, holes) = graph.0.compile(roots, drafts)?;
        let name = &compiled.set.fingerprint;
        Ok(Compiled {
            set: SetFingerprint::parse(name).ok_or_else(|| Error::UnknownSet(name.clone()))?,
            findings: compiled.set.findings.clone(),
            holes,
            warnings: compiled.set.warnings.clone(),
        })
    }
}

/// **Door 49 — store a version**, the one door that writes; called only by
/// the module lifecycle (C10; D-353, D-366). An error, never a rejection
/// (D-60). *Not yet:* the freeze record and its signature (slice 5 of stage
/// 1), and the standby (D-171).
pub mod door_49 {
    use crate::{Error, ModelStore};

    /// The document of the version, as text.
    pub fn store(graph: &ModelStore, document: &str) -> Result<(), Error> {
        graph.0.store(document)
    }
}
