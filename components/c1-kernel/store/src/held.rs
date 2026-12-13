//! What the guard needs of what the kernel holds, kept in memory: every
//! identifier and what it stands for, every fact's subject and property,
//! and the last action.
//!
//! *For now* it is built by reading the whole journal on opening. The
//! per-entity index, derived storage in SQLite, takes its place with the
//! doors that read (the guide's C1, path 1; D-142).

use std::collections::HashMap;

use kernel_form::{Action, Held, Id, Use};
use shared::written;

#[derive(Debug, Default)]
pub struct Index {
    last: Option<(u64, i64)>,
    uses: HashMap<Id, Use>,
    facts: HashMap<Id, (Id, String)>,
}

impl Index {
    /// An action taken its place at `position`.
    pub fn add(&mut self, position: u64, action: &Action) {
        let recorded = written::instant_seconds(&action.recorded).unwrap_or(i64::MIN);
        self.last = Some((position, recorded));
        self.uses.insert(action.id.clone(), Use::Action);
        for f in &action.facts {
            self.uses.insert(f.id.clone(), Use::Fact);
            self.uses.entry(f.entity.clone()).or_insert(Use::Entity);
            self.facts
                .insert(f.id.clone(), (f.entity.clone(), f.property.clone()));
        }
    }
}

impl Held for Index {
    fn last(&self) -> Option<(u64, i64)> {
        self.last
    }

    fn fact(&self, id: &Id) -> Option<(Id, String)> {
        self.facts.get(id).cloned()
    }

    fn use_of(&self, id: &Id) -> Option<Use> {
        self.uses.get(id).copied()
    }
}
