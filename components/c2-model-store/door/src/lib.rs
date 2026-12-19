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
/// those that compute, accept, and reject.
pub mod door_16 {
    pub use model_store_ir::{ExampleKind, FactKind};
    pub use model_store_link::plan::{Example, ExampleAction, ExampleFact, Expected, Question};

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
