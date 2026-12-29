//! An example's own kernel, its starting facts entered through the write gate
//! (F-67); shared by the tests of the gate.

use std::collections::BTreeMap;
use std::path::Path;

use kernel::{Fact, Id, Kernel, Time};
use model_store::ModelStore;
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::door_16::Example;
use write_gate::door_1::{NotStarted, Starting, start};

use crate::example::{Run, prepare};

/// The set of an example, named beside its kernel.
pub struct Of(pub SetFingerprint);

impl SetResolver<Kernel> for Of {
    type Error = std::convert::Infallible;

    fn set(&self, _: &Kernel, _: At) -> Result<Option<SetFingerprint>, Self::Error> {
        Ok(Some(self.0.clone()))
    }
}

pub struct Started<'a> {
    pub kernel: Kernel,
    pub run: Run<'a>,
    /// What the gate named each fact, by what the example's reader did.
    pub ids: BTreeMap<Id, Id>,
}

impl<'a> Started<'a> {
    /// With nothing recorded in it yet.
    pub fn bare(graph: &ModelStore, set: &SetFingerprint, e: &'a Example, at: &Path) -> Self {
        let empty = Example {
            facts: Vec::new(),
            ..e.clone()
        };
        let (kernel, _) = prepare(graph, set, &empty, at);
        Started {
            kernel,
            run: Run::new(e),
            ids: BTreeMap::new(),
        }
    }

    pub fn new(
        graph: &ModelStore,
        set: &SetFingerprint,
        e: &'a Example,
        at: &Path,
    ) -> Result<Self, NotStarted> {
        let mut of = Started::bare(graph, set, e, at);
        let (all, read) = of.read(e);
        let given = start(&mut of.kernel, graph, &Of(set.clone()), &all)?;
        of.ids = read.into_iter().zip(given).collect();
        Ok(of)
    }

    /// The starting facts as they are sent, and what each was read as.
    pub fn read(&mut self, e: &'a Example) -> (Vec<Starting>, Vec<Id>) {
        // A label may be used before the fact it names is written.
        let mut facts: Vec<_> = e.facts.iter().collect();
        facts.sort_by_key(|f| crate::example::seconds(e, &f.recorded));
        let (mut out, mut read) = (Vec::new(), Vec::new());
        for f in facts {
            let fact = self.run.fact(f);
            let place = |t: &Id| read.iter().position(|id| id == t).expect("before it");
            out.push(Starting {
                recorded: Time::parse(&f.recorded).expect("a recorded time"),
                target: fact.target.as_ref().map(place),
                entity: fact.entity,
                property: fact.property,
                value: fact.value,
                valid: fact.valid,
                kind: fact.kind,
            });
            read.push(fact.id);
        }
        (out, read)
    }

    /// A fact of the action, touching what the gate recorded.
    pub fn touching(&self, fact: Fact) -> Fact {
        let named = |t: &Id| self.ids.get(t).unwrap_or(t).clone();
        Fact {
            target: fact.target.as_ref().map(named),
            ..fact
        }
    }
}
