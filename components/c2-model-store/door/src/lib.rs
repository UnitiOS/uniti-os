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

/// **Door 2 — the card** of a concept, property, choice list, rule, kind of
/// action, read rule, or view, **with its words by language** (D-61, D-70).
/// Called by the read gate (C12), which releases the model through the meta
/// view (D-82, point 7). *Not yet:* the other parts of a card.
pub mod door_2 {
    pub use model_store_versions::CardWords;

    use crate::door_1::SetFingerprint;
    use crate::{Error, ModelStore};

    /// `None` for no card of the set.
    pub fn words(
        graph: &ModelStore,
        set: &SetFingerprint,
        address: &str,
    ) -> Result<Option<CardWords>, Error> {
        Ok(graph.0.compiled(set.as_str())?.words(address))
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
    pub use model_store_link::plan::{
        Combine, Node, Operation, Plans, Read, Rule, RuleKind, Sure, Type, WhoActs,
    };

    use std::sync::Arc;

    use crate::door_1::SetFingerprint;
    use crate::{Error, ModelStore};

    pub fn plans(graph: &ModelStore, set: &SetFingerprint) -> Result<Arc<Plans>, Error> {
        Ok(graph.0.compiled(set.as_str())?.plans.clone())
    }
}

/// **Door 16 — a module's examples**, for the evaluator (C3) to run; the
/// caller names the module's own set (D-77, PROOF-6). *As far as stage 1:*
/// those that compute, accept, reject, and say who sees; and the form of
/// what a call records, for the evaluator to compare.
pub mod door_16 {
    pub use model_store_ir::ClosedWhy;
    pub use model_store_ir::{ExampleKind, FactKind, Mark};
    pub use model_store_link::plan::{
        Closed, Example, ExampleAction, ExampleFact, Expected, Question, RecordedFact, RejectedBy,
        Seen, Sees,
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
        let found = graph.0.compiled(set.as_str())?.examples(module)?;
        let found = found.into_iter().filter_map(|(a, e)| Some((a, e.ok()?)));
        // A call is run by the write gate, and never by the evaluator.
        Ok(found.filter(|(_, e)| e.call.is_none()).collect())
    }
}

/// **Door 22 — the schema per concept**, whole, per set (D-70, D-82, D-110):
/// what there is to read of an entity of each concept, and with what words,
/// for the doors generated from the modules. Called by the doors in (C6),
/// which hand it to the read gate (C12, door 2): **which part a reader sees
/// is the read gate's**, and nothing of it is told to anyone before.
///
/// *Not yet:* what a marker says, as a door marked deprecated.
pub mod door_22 {
    pub use model_store_ir::{Direction, Powers, TypeKind};
    pub use model_store_link::{Address, LinkedType};
    pub use model_store_versions::CardWords;

    use std::collections::BTreeMap;

    use crate::door_1::SetFingerprint;
    use crate::{Error, ModelStore};

    /// The same for the same set, always.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Schema {
        pub set: SetFingerprint,
        pub concepts: BTreeMap<Address, Concept>,
        /// Every property one of the concepts, or what refers to it, names.
        pub properties: BTreeMap<Address, Property>,
        /// Of the concepts, the properties, the lists of choices, and the
        /// choices. One that has no card, as a choice written in its list
        /// alone, is not in it.
        pub words: BTreeMap<Address, CardWords>,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Concept {
        /// Itself and those above it, nearest first (CONCEPT-12).
        pub above: Vec<Address>,
        /// The property that names an entity of it: its own card's, or its
        /// nearest parent's (D-289).
        pub title: Option<Address>,
        /// What an entity of it is read with, its parents' included, and
        /// whether it is required (CONCEPT-11): recorded, and computed with
        /// no parameter — one with a parameter is no part of a reading.
        pub properties: BTreeMap<Address, bool>,
        /// The recorded properties that may refer to an entity of it: to the
        /// concept itself, or to one above it (VALUE-16).
        pub referring: Vec<Address>,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Property {
        /// Its kind, what it refers to or chooses from, its quantity, and
        /// whether it holds many. `None` for one whose type is not known.
        pub of: Option<LinkedType>,
        pub computed: bool,
        /// Whether its text is searched (D-198).
        pub searchable: bool,
        /// Whether its value is personal, where its card says (CONCEPT-20).
        pub personal: Option<bool>,
        /// The effective choices of its list, in order, for a choice.
        pub choices: Vec<Address>,
    }

    pub fn schema(graph: &ModelStore, set: &SetFingerprint) -> Result<Schema, Error> {
        let compiled = graph.0.compiled(set.as_str())?;
        let s = &compiled.set;
        let read = |p: &Address| s.properties.get(p).is_some_and(|p| p.parameters == 0);
        // By what each may point to.
        let mut to: BTreeMap<&Address, Vec<&Address>> = BTreeMap::new();
        for (address, p) in s.properties.iter().filter(|(_, p)| !p.computed) {
            let of = p.value_type.as_ref();
            let of = of.filter(|t| t.kind == TypeKind::Reference);
            if let Some(concept) = of.and_then(|t| t.to.as_ref()) {
                to.entry(concept).or_default().push(address);
            }
        }
        let mut concepts = BTreeMap::new();
        for address in s.concepts.keys() {
            let above = s.ancestors(address);
            let mut properties = s.applies_to(address);
            let computed = s.computed_of(address).into_iter();
            properties.extend(computed.map(|p| (p, false)));
            properties.retain(|p, _| read(p));
            let mut referring: Vec<Address> = above
                .iter()
                .flat_map(|c| to.get(c).into_iter().flatten())
                .map(|p| (*p).clone())
                .collect();
            referring.sort();
            let concept = Concept {
                title: s.title_of(address),
                above,
                properties,
                referring,
            };
            concepts.insert(address.clone(), concept);
        }
        let named = concepts
            .values()
            .flat_map(|c| c.properties.keys().chain(&c.referring).chain(&c.title));
        let properties: BTreeMap<Address, Property> = named
            .filter_map(|address| Some((address.clone(), s.properties.get(address)?)))
            .map(|(address, p)| {
                let of = Property {
                    of: p.value_type.clone(),
                    computed: p.computed,
                    searchable: p.searchable,
                    personal: p.personal,
                    choices: crate::choices(s, p.value_type.as_ref()),
                };
                (address, of)
            })
            .collect();
        // What a reference points to is a concept, and there already.
        let lists = properties
            .values()
            .filter_map(|p| p.of.as_ref()?.to.as_ref());
        let choices = properties.values().flat_map(|p| &p.choices);
        let words = concepts.keys().chain(properties.keys());
        let words = words.chain(lists).chain(choices);
        let words = words.filter_map(|a| Some((a.clone(), compiled.words(a)?)));
        Ok(Schema {
            set: set.clone(),
            words: words.collect(),
            concepts,
            properties,
        })
    }
}

/// **Door 23 — one tool and endpoint per kind of action** (D-71, D-195):
/// every kind of a set as the doors in (C6) describe it, but one whose facts
/// are given as written, which is never called. **The whole, per set**: which
/// of them a reader is told of follows from what the read gate opens to them
/// of the concepts and properties named here. *Not yet:* the tools of a
/// workflow.
pub mod door_23 {
    pub use model_store_ir::{EntityIs, Which};
    pub use model_store_link::Address;
    pub use model_store_versions::CardWords;

    use std::collections::BTreeMap;

    use model_store_ir::Mode;

    use crate::door_1::SetFingerprint;
    use crate::{Error, ModelStore};

    /// The same for the same set, always.
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Kinds {
        pub kinds: BTreeMap<Address, Kind>,
        /// Of the kinds alone: of what they name, door 22 has them.
        pub words: BTreeMap<Address, CardWords>,
    }

    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Kind {
        /// By the name a call gives each.
        pub entities: BTreeMap<String, Entity>,
        pub given: BTreeMap<String, Given>,
        pub reason_required: bool,
    }

    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Entity {
        /// `None`: one of any concept.
        pub concept: Option<Address>,
        pub is: Option<EntityIs>,
        /// One created may be of a concept below it, which the call names.
        pub narrower: bool,
        /// It may be given any number of times.
        pub repeats: bool,
        /// The entity each one says it belongs to: only of one that repeats.
        pub within: Option<String>,
    }

    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Given {
        pub entity: Option<String>,
        /// `None` where the call names the property.
        pub property: Option<Address>,
        /// Which the call may name.
        pub which: Option<Which>,
        pub required: bool,
        pub many: bool,
        /// Given only where its entity is created.
        pub when_new: bool,
        /// It corrects or takes back a value, which asks for a reason.
        pub repairs: bool,
    }

    pub fn kinds(graph: &ModelStore, set: &SetFingerprint) -> Result<Kinds, Error> {
        let compiled = graph.0.compiled(set.as_str())?;
        let all = compiled.set.action_kinds.iter();
        let mut out = Kinds::default();
        for (address, k) in all.filter(|(_, k)| !k.as_written) {
            let repeats = |name: &String| k.entities.get(name).is_some_and(|e| e.repeats);
            let entities = k.entities.iter().map(|(name, e)| {
                let of = Entity {
                    concept: e.concept.clone(),
                    is: e.is,
                    narrower: e.narrower,
                    repeats: e.repeats,
                    within: e.within.clone().filter(repeats),
                };
                (name.clone(), of)
            });
            let given = k.given.iter().map(|(name, g)| {
                let of = Given {
                    entity: g.entity.clone(),
                    property: g.property.clone(),
                    which: g.which_property,
                    required: g.required,
                    many: g.many,
                    when_new: g.when_new,
                    repairs: matches!(g.mode, Some(Mode::Correct | Mode::Retract)),
                };
                (name.clone(), of)
            });
            let kind = Kind {
                entities: entities.collect(),
                given: given.collect(),
                reason_required: k.reason_required,
            };
            out.kinds.insert(address.clone(), kind);
            let words = compiled.words(address);
            out.words.extend(words.map(|w| (address.clone(), w)));
        }
        Ok(out)
    }
}

/// The effective choices of the list a type chooses from, in order.
fn choices(set: &model_store_link::Set, of: Option<&model_store_link::LinkedType>) -> Vec<String> {
    let list = of.filter(|t| t.kind == model_store_ir::TypeKind::Choice);
    let list = list.and_then(|t| set.choice_lists.get(t.to.as_ref()?));
    list.map(|l| l.choices.clone()).unwrap_or_default()
}

/// **Door 33 — the effective read rules** of a set, and what there is to read
/// of an entity of each concept (D-82, D-110, D-181). Called by the read
/// gate (C12). *Not yet:* those of the model itself, through the meta view.
pub mod door_33 {
    /// The whole schema, as the doors in hand it on to be cut for a reader:
    /// its form only, for the read gate never asks for it.
    pub use crate::door_22::{Concept, Property, Schema};
    pub use model_store_link::{ReadRule, Readable};

    use std::collections::BTreeSet;

    use model_store_link::Address;

    use crate::door_1::SetFingerprint;
    use crate::{Error, ModelStore};

    pub fn readable(graph: &ModelStore, set: &SetFingerprint) -> Result<Readable, Error> {
        Ok(graph.0.compiled(set.as_str())?.readable())
    }

    /// The rules of a set whose value may be made of one of these properties,
    /// by its formula, by what is contributed to it, or through others: no
    /// value of any other rule is.
    pub fn using(
        graph: &ModelStore,
        set: &SetFingerprint,
        properties: &BTreeSet<Address>,
    ) -> Result<BTreeSet<Address>, Error> {
        let plans = &graph.0.compiled(set.as_str())?.plans;
        let of = |address: &str| {
            plans
                .made_of(address)
                .into_iter()
                .any(|p| properties.contains(p))
        };
        let of = plans.rules.iter().filter(|(address, _)| of(address));
        Ok(of.map(|(address, _)| address.clone()).collect())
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

/// **Door 37 — for a plan of installing**: what is in a set, and what would be
/// lost by another in its place (B-38; CHANGE-6, CHANGE-7). Called by the
/// module lifecycle (C10). *Not yet:* the chain of other authors' modules
/// that must move with one.
pub mod door_37 {
    use std::collections::{BTreeMap, BTreeSet};

    use crate::door_1::SetFingerprint;
    use crate::door_14::Address;
    use crate::{Error, ModelStore};

    /// The version of every module of the set, by its address.
    pub fn modules(
        graph: &ModelStore,
        set: &SetFingerprint,
    ) -> Result<BTreeMap<Address, String>, Error> {
        let compiled = graph.0.compiled(set.as_str())?;
        let all = compiled.set.modules.iter();
        Ok(all.map(|(a, m)| (a.clone(), m.version.clone())).collect())
    }

    /// The last version of a module in the store, used or not.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Stored {
        pub module: Address,
        pub version: String,
        /// The labels of its kinds of action, each by language.
        pub acts: Vec<BTreeMap<String, String>>,
    }

    pub fn stored(graph: &ModelStore) -> Vec<Stored> {
        let one = |(module, (version, acts))| Stored {
            module,
            version,
            acts,
        };
        graph.0.last().into_iter().map(one).collect()
    }

    /// A concept one is recorded of by some kind of action of the set.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Recorded {
        pub concept: Address,
        /// By language.
        pub label: BTreeMap<String, String>,
    }

    /// What another module's value may point to: each concept that a kind of
    /// action of the set records a new one of, by its address.
    pub fn recorded(graph: &ModelStore, set: &SetFingerprint) -> Result<Vec<Recorded>, Error> {
        let compiled = graph.0.compiled(set.as_str())?;
        let kinds = compiled.set.action_kinds.values();
        let new = kinds.flat_map(|k| k.entities.values());
        let new = new.filter(|e| e.is == Some(model_store_ir::EntityIs::New));
        let all: BTreeSet<&Address> = new.filter_map(|e| e.concept.as_ref()).collect();
        let one = |concept: &Address| Recorded {
            concept: concept.clone(),
            label: compiled.words(concept).map(|w| w.label).unwrap_or_default(),
        };
        Ok(all.into_iter().map(one).collect())
    }

    /// The concepts, properties, lists, choices, and kinds of action of `now`
    /// that `next` has no longer, or a property or a list that is not what it
    /// was: what is recorded with them would no longer be understood.
    pub fn lost(
        graph: &ModelStore,
        now: &SetFingerprint,
        next: &SetFingerprint,
    ) -> Result<Vec<Address>, Error> {
        let (now, next) = (
            graph.0.compiled(now.as_str())?,
            graph.0.compiled(next.as_str())?,
        );
        Ok(now.set.lost_in(&next.set))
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

/// **Door 42 — for the freeze gate: every example of a module, to be run or
/// told why not** (D-77, F-70). Called by the module lifecycle (C10), whose
/// runner takes each to the component that owns its form; the caller names
/// the module's own set (PROOF-6). *Not yet:* the map of coverage.
pub mod door_42 {
    pub use model_store_ir::{ClosedWhy, ExampleKind, FactKind, Mark, Value};
    pub use model_store_link::plan::{
        Called, Closed, Example, ExampleAction, ExampleCall, ExampleFact, Expected, Given, NotRun,
        Outcome, Question, RecordedFact, RejectedBy, Seen, Sees,
    };

    use std::collections::BTreeMap;

    use crate::door_1::SetFingerprint;
    use crate::door_14::Address;
    use crate::{Error, ModelStore};

    /// Each example by its address. **None is left out**: an example that
    /// cannot be run now says why, so that it is never taken for one that
    /// passed.
    pub fn examples(
        graph: &ModelStore,
        set: &SetFingerprint,
        module: &str,
    ) -> Result<BTreeMap<Address, Result<Example, NotRun>>, Error> {
        graph.0.compiled(set.as_str())?.examples(module)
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

/// **Door 48 — the views of a set, and the structure of the generated
/// base**, for presentation (C13; D-354, D-366). Labels, help, and which
/// parts a reader may see are not answered here: presentation asks them of
/// the read gate. *As far as slice 2 of stage 1:* views of the pattern list
/// (B-6); named readings and work lists come with them in stage 2.
pub mod door_48 {
    /// The set a page is of, and the question presentation hands on to
    /// the read gate, never asks (B-7).
    pub use crate::door_1::{SetFingerprint, SetResolver};
    pub use model_store_ir::{EntityIs, TypeKind, Which};
    pub use model_store_link::{Column, LinkedType, LinkedView as View, ViewBody, Words};

    use std::collections::{BTreeMap, BTreeSet};

    use crate::door_14::Address;
    use crate::{Error, ModelStore};

    /// The structure of the generated base of a set.
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Base {
        pub concepts: BTreeMap<Address, Concept>,
        pub kinds: BTreeMap<Address, Kind>,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Concept {
        pub module: String,
        pub parent: Option<Address>,
        /// The property that names an entity of it: its own card's, or its
        /// nearest parent's (D-289).
        pub title: Option<Address>,
        /// What applies to it, its parents' included, and its computed
        /// properties: by module, then by address.
        pub properties: Vec<Property>,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Property {
        pub address: Address,
        /// The module that gives it.
        pub module: String,
        /// `None` for one whose type is not known.
        pub of: Option<LinkedType>,
        pub computed: bool,
        /// Changed by the one kind of action that names a setting (D-85).
        pub setting: bool,
        /// Whether its text is searched (D-198).
        pub searchable: bool,
        /// Whether its value is personal, where its card says.
        pub personal: Option<bool>,
        pub required: bool,
        /// The effective choices of its list, in order, for a choice.
        pub choices: Vec<Address>,
    }

    /// A kind of action, as a form asks for it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Kind {
        pub module: String,
        /// Its entities by name: the concept, and whether it is created.
        pub entities: BTreeMap<String, (Option<Address>, Option<EntityIs>)>,
        /// Its parts `given`, by name.
        pub given: BTreeMap<String, Given>,
        /// Those of its entities that may be several in one action.
        pub repeats: BTreeSet<String>,
        pub reason_required: bool,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Given {
        pub entity: Option<String>,
        /// `None` where the caller names the property.
        pub property: Option<Address>,
        /// Which the caller may name.
        pub which: Option<Which>,
        pub required: bool,
        pub many: bool,
        /// Given only where its entity is created.
        pub when_new: bool,
    }

    pub fn base(graph: &ModelStore, set: &SetFingerprint) -> Result<Base, Error> {
        let compiled = graph.0.compiled(set.as_str())?;
        let s = &compiled.set;
        let property = |address: &Address, required: bool| {
            let p = s.properties.get(address);
            let of = p.and_then(|p| p.value_type.clone());
            Property {
                address: address.clone(),
                module: p.map(|p| p.module.clone()).unwrap_or_default(),
                computed: p.is_some_and(|p| p.computed),
                setting: p.is_some_and(|p| p.setting),
                searchable: p.is_some_and(|p| p.searchable),
                personal: p.and_then(|p| p.personal),
                required,
                choices: crate::choices(s, of.as_ref()),
                of,
            }
        };
        let mut out = Base::default();
        for (address, c) in &s.concepts {
            let mut properties: Vec<Property> = s
                .applies_to(address)
                .iter()
                .map(|(p, required)| property(p, *required))
                .collect();
            let computed = s.computed_of(address);
            properties.extend(computed.iter().map(|p| property(p, false)));
            properties.sort_by(|a, b| (&a.module, &a.address).cmp(&(&b.module, &b.address)));
            let concept = Concept {
                module: c.module.clone(),
                parent: c.parent.clone(),
                title: s.title_of(address),
                properties,
            };
            out.concepts.insert(address.clone(), concept);
        }
        for (address, k) in &s.action_kinds {
            let entity = |e: &model_store_link::LinkedEntity| (e.concept.clone(), e.is);
            let given = |g: &model_store_link::LinkedGiven| Given {
                entity: g.entity.clone(),
                property: g.property.clone(),
                which: g.which_property,
                required: g.required,
                many: g.many,
                when_new: g.when_new,
            };
            let kind = Kind {
                module: k.module.clone(),
                entities: k
                    .entities
                    .iter()
                    .map(|(n, e)| (n.clone(), entity(e)))
                    .collect(),
                given: k.given.iter().map(|(n, g)| (n.clone(), given(g))).collect(),
                repeats: k
                    .entities
                    .iter()
                    .filter(|(_, e)| e.repeats)
                    .map(|(n, _)| n.clone())
                    .collect(),
                reason_required: k.reason_required,
            };
            out.kinds.insert(address.clone(), kind);
        }
        Ok(out)
    }

    /// The views of the set's view modules, by address.
    pub fn views(
        graph: &ModelStore,
        set: &SetFingerprint,
    ) -> Result<BTreeMap<Address, View>, Error> {
        Ok(graph.0.compiled(set.as_str())?.set.views.clone())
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
