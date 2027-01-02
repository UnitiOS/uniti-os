//! The door crate of **C10 — Module lifecycle** — the only part of the component that
//! other components may use (D-323).
//!
//! The one way in for changes to the model.
//!
//! Specification: `specification/spec/3-components/c10-module-lifecycle.md`, "Its doors".
//! Each door is a public module `door_<number>`, numbered as in that table,
//! and listed in `component.toml` (D-324, D-394).

pub use module_lifecycle_birth::Error;

/// Which module set a kernel uses: the one of the program, given to every
/// component that asks (B-7).
pub struct Sets<'a>(module_lifecycle_birth::Sets<'a>);

/// Where the drafts of the organisation's own modules are kept. What is in it
/// is reached by doors 6 and 8 alone, which ask for the right first.
pub struct Drafts(module_lifecycle_drafts::Drafts);

/// **The program's alone**, when it starts (B-4).
pub mod start {
    use std::path::Path;

    use model_store::ModelStore;

    use crate::{Drafts, Sets};

    /// The draft workspace, in this folder of the organisation's (D-171).
    pub fn drafts(folder: &Path) -> Drafts {
        Drafts(module_lifecycle_drafts::Drafts::in_folder(folder))
    }

    pub fn sets(graph: &ModelStore) -> Sets<'_> {
        Sets(module_lifecycle_birth::Sets::new(graph))
    }

    /// Brings the modules shipped with the system into the store (D-350,
    /// D-366). *Not yet:* only those signed by the home of the base modules
    /// (D-371; slice 5 of stage 1).
    pub fn bring_in(graph: &ModelStore, documents: &[&str]) -> Result<(), model_store::Error> {
        module_lifecycle_birth::bring_in(graph, documents)
    }
}

/// **Door 1 — the set resolver** (D-63, D-65): a kernel and a point of
/// knowing → the fingerprint of the module set it uses. Asked as the graph's
/// door 1, so that this component may itself call those who ask (B-7).
pub mod door_1 {
    use kernel::Kernel;
    use model_store::door_1::{At, SetFingerprint, SetResolver};

    use crate::{Error, Sets};

    impl SetResolver<Kernel> for Sets<'_> {
        type Error = Error;

        fn set(&self, kernel: &Kernel, at: At) -> Result<Option<SetFingerprint>, Error> {
            self.0.set(kernel, at)
        }
    }
}

/// **Door 2 — the birth of a kernel** (D-41, D-88, D-364): a main kernel just
/// made, and who founds it → the organisation, born by its first action.
/// Called by identity (C7). *B-13:* a trial, in a test kernel on the local
/// machine, with an application that holds a view module. The kernel of an
/// example is made and discarded where its example is run (door 4; F-68).
pub mod door_2 {
    pub use module_lifecycle_birth::{Born, Founding, NotBorn};

    use kernel::Kernel;
    use model_store::ModelStore;
    use reactions_and_clock::Clock;

    use crate::Sets;

    pub fn found(
        kernel: &mut Kernel,
        graph: &ModelStore,
        sets: &Sets<'_>,
        clock: &Clock,
        founding: &Founding,
    ) -> Result<Born, NotBorn> {
        module_lifecycle_birth::found(kernel, graph, &sets.0, clock, founding)
    }

    /// `application`: `owner/module@version`, using all the birth package
    /// uses.
    pub fn trial(
        kernel: &mut Kernel,
        graph: &ModelStore,
        sets: &Sets<'_>,
        clock: &Clock,
        founding: &Founding,
        application: &str,
    ) -> Result<Born, NotBorn> {
        module_lifecycle_birth::trial(kernel, graph, &sets.0, clock, founding, application)
    }
}

/// **Door 9 — install**: a module added to an organisation that already runs,
/// or moved to another version of it (D-167, B-38). A person who may install,
/// from the system's own page of confirming: never through an agent's door.
pub mod door_9 {
    pub use module_lifecycle_birth::{Error, Installed, Installing, NotInstalled, Offered};

    use kernel::Kernel;
    use model_store::ModelStore;
    use reactions_and_clock::Clock;

    use crate::Sets;

    /// What there is to install, and what is.
    pub fn offered(
        kernel: &Kernel,
        graph: &ModelStore,
        sets: &Sets<'_>,
    ) -> Result<Vec<Offered>, Error> {
        module_lifecycle_birth::offered(kernel, graph, &sets.0)
    }

    pub fn install(
        kernel: &mut Kernel,
        graph: &ModelStore,
        sets: &Sets<'_>,
        clock: &Clock,
        installing: &Installing,
    ) -> Result<Installed, NotInstalled> {
        module_lifecycle_birth::install(kernel, graph, &sets.0, clock, installing)
    }
}

/// **Door 4 — run examples** (D-77, D-108, D-365): a module version or a
/// draft, with its own set (PROOF-6) → of each example, passed, failed with
/// what differs, or **not run, with why** (F-70), which counts as neither.
/// Each runs in a kernel of its own, prepared here (door 3; F-67, F-68) and
/// discarded after it. *As far as stage 1:* `compute`, `accept`, `reject`,
/// `call`, and `sees`.
pub mod door_4 {
    pub use module_lifecycle_examples::{Differs, Error, Outcome};

    use std::collections::BTreeMap;
    use std::path::Path;

    use model_store::ModelStore;
    use model_store::door_1::SetFingerprint;

    /// Every example of `module`, by its address. `folder` is where their
    /// kernels stand while they run; nothing of them is left in it.
    pub fn run(
        graph: &ModelStore,
        set: &SetFingerprint,
        module: &str,
        folder: &Path,
    ) -> Result<BTreeMap<String, Outcome>, Error> {
        module_lifecycle_examples::run(graph, set, module, folder)
    }
}

/// **Door 6 — draft operations** (D-164, D-169; B-38, the second round): a
/// draft of a module of the organisation's own, and one step from a closed
/// list → the draft changed, or why not, in a sentence. Called by the doors
/// in (C6). Who asks is held here against "may draft". *Thin:* F-101.
pub mod door_6 {
    pub use module_lifecycle_birth::{Concept, NotMade};
    pub use module_lifecycle_drafts::{Draft, Is, Step, Thing, Value};

    use kernel::{Id, Kernel};
    use model_store::ModelStore;
    use reactions_and_clock::Clock;

    use crate::{Drafts, Sets};

    /// What the organisation has, and its drafts.
    #[derive(Clone, Copy)]
    pub struct At<'a> {
        pub kernel: &'a Kernel,
        pub graph: &'a ModelStore,
        pub sets: &'a Sets<'a>,
        pub clock: &'a Clock,
        pub drafts: &'a Drafts,
    }

    pub fn all(at: At<'_>, who: &Id) -> Result<Vec<Draft>, NotMade> {
        let has = (at.kernel, at.graph, &at.sets.0);
        module_lifecycle_birth::all(has, at.clock, &at.drafts.0, who)
    }

    pub fn draft(at: At<'_>, who: &Id, module: &str) -> Result<Draft, NotMade> {
        let has = (at.kernel, at.graph, &at.sets.0);
        module_lifecycle_birth::draft(has, at.clock, &at.drafts.0, who, module)
    }

    /// What a value may point to outside its draft.
    pub fn others(at: At<'_>) -> Result<Vec<Concept>, NotMade> {
        module_lifecycle_birth::others((at.kernel, at.graph, &at.sets.0))
    }

    pub fn begin(at: At<'_>, who: &Id, label: &str) -> Result<Draft, NotMade> {
        let has = (at.kernel, at.graph, &at.sets.0);
        module_lifecycle_birth::begin(has, at.clock, &at.drafts.0, who, label)
    }

    pub fn step(at: At<'_>, who: &Id, module: &str, step: Step) -> Result<Draft, NotMade> {
        let has = (at.kernel, at.graph, &at.sets.0);
        module_lifecycle_birth::make(has, at.clock, &at.drafts.0, who, (module, step))
    }

    pub fn discard(at: At<'_>, who: &Id, module: &str) -> Result<(), NotMade> {
        let has = (at.kernel, at.graph, &at.sets.0);
        module_lifecycle_birth::discard(has, at.clock, &at.drafts.0, who, module)
    }
}

/// **Door 8 — freeze** (D-165), and install it with the same confirmation
/// (D-167): for a person, from the system's own page of confirming, and for
/// nobody else. Called by identity (C7). The one judge (door 7) is asked
/// before anything is frozen.
pub mod door_8 {
    pub use module_lifecycle_birth::{Error, Installed, NotInstalled};
    pub use module_lifecycle_drafts::{Draft, Is, Thing, Value, fingerprint};

    use kernel::{Id, Kernel};
    use model_store::ModelStore;
    use reactions_and_clock::Clock;

    use crate::{Drafts, Sets};

    /// What a person may be asked to confirm: the drafts that were changed
    /// since they were installed, or never were; none, to one who may not.
    pub fn waiting(
        kernel: &Kernel,
        (graph, sets, clock): (&ModelStore, &Sets<'_>, &Clock),
        drafts: &Drafts,
        who: &Id,
    ) -> Result<Vec<Draft>, Error> {
        module_lifecycle_birth::waiting((kernel, graph, &sets.0), clock, &drafts.0, who)
    }

    fn of_drafts(e: module_lifecycle_drafts::Error) -> Error {
        Error::Installed(e.to_string())
    }

    /// `draft`: as it was shown to the person; another than the one kept is
    /// not installed (`NotThere`).
    pub fn freeze_and_install(
        kernel: &mut Kernel,
        (graph, sets, clock): (&ModelStore, &Sets<'_>, &Clock),
        drafts: &Drafts,
        person: &Id,
        (draft, request_key): (&Draft, Option<String>),
    ) -> Result<Installed, NotInstalled> {
        let kept = drafts.0.of(&draft.module).map_err(of_drafts)?;
        if kept.as_ref() != Some(draft) {
            return Err(NotInstalled::NotThere("the draft as it was shown".into()));
        }
        let has = (&*kernel, graph, &sets.0);
        let frozen = module_lifecycle_birth::freeze(has, clock, person, draft)?;
        let asks = module_lifecycle_birth::Installing {
            person: person.clone(),
            module: frozen.module,
            version: frozen.version.clone(),
            request_key,
        };
        let done = module_lifecycle_birth::install(kernel, graph, &sets.0, clock, &asks)?;
        // It is installed, whatever becomes of this: a draft not told so is
        // held against what is in use when it is next frozen.
        let mut draft = draft.clone();
        draft.is_installed(&frozen.version);
        let _ = drafts.0.keep(&draft);
        Ok(done)
    }
}
