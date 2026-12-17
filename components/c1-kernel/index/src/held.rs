//! What the kernel's guard needs to know of what is held (D-44, D-48),
//! read from the indexes once per group: only the identifiers and request
//! keys the group names, and the last action.

use std::collections::{HashMap, HashSet};

use kernel_form::{Action, Held, Id, Use};
use rusqlite::{OptionalExtension, params};

use crate::{Error, Index, id};

/// The part of what is held that one group's check asks about.
#[derive(Debug, Default)]
pub struct Snapshot {
    last: Option<(u64, i64)>,
    uses: HashMap<Id, Use>,
    facts: HashMap<Id, (Id, String)>,
    keys: HashSet<(Id, String)>,
}

impl Index {
    /// Reads what the guard will ask about `actions`.
    pub fn snapshot(&self, actions: &[Action]) -> Result<Snapshot, Error> {
        let mut s = Snapshot {
            last: self.last()?,
            ..Snapshot::default()
        };
        let mut asked: HashSet<&Id> = HashSet::new();
        for a in actions {
            asked.insert(&a.id);
            asked.extend(a.named());
            for f in &a.facts {
                asked.extend([&f.id, &f.entity]);
                if let Some(t) = &f.target {
                    asked.insert(t);
                }
            }
            if let Some(key) = &a.request_key
                && self.by_request_key(&a.actor, key)?.is_some()
            {
                s.keys.insert((a.actor.clone(), key.clone()));
            }
        }
        let mut action = self
            .db
            .prepare("SELECT 1 FROM indexed_action WHERE id = ?1")?;
        let mut fact = self
            .db
            .prepare("SELECT entity, property FROM indexed_fact WHERE id = ?1")?;
        let mut entity = self
            .db
            .prepare("SELECT 1 FROM indexed_fact WHERE entity = ?1 LIMIT 1")?;
        let mut named = self
            .db
            .prepare("SELECT 1 FROM indexed_named WHERE entity = ?1")?;
        for i in asked {
            let key = i.as_str();
            if action.exists(params![key])? {
                s.uses.insert(i.clone(), Use::Action);
            } else if let Some((e, p)) = fact
                .query_row(params![key], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })
                .optional()?
            {
                s.uses.insert(i.clone(), Use::Fact);
                s.facts.insert(i.clone(), (id(&e)?, p));
            } else if entity.exists(params![key])? || named.exists(params![key])? {
                s.uses.insert(i.clone(), Use::Entity);
            }
        }
        Ok(s)
    }
}

impl Held for Snapshot {
    fn last(&self) -> Option<(u64, i64)> {
        self.last
    }

    fn fact(&self, id: &Id) -> Option<(Id, String)> {
        self.facts.get(id).cloned()
    }

    fn use_of(&self, id: &Id) -> Option<Use> {
        self.uses.get(id).copied()
    }

    fn request_key_used(&self, actor: &Id, key: &str) -> bool {
        self.keys.contains(&(actor.clone(), key.to_owned()))
    }
}
