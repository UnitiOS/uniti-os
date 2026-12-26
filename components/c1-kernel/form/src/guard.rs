//! The kernel's own guard (D-44, D-48): before an action, or a group of
//! actions, takes its place, the kernel checks again only what keeps the
//! record whole and needs no model —
//!
//! - **the order guard**: the group follows the last action held, and its
//!   recorded times never go back;
//! - **only ever added** (FACT-3): no identifier of an action or a fact is
//!   used twice, and none is used for two things (FACT-5; F-1, 2) — the
//!   actor, the approver, the one acted for, and the task are entities;
//! - **a request key used once per actor** (D-28, D-97), so that finding an
//!   action by its actor and request key finds one;
//! - **a value exactly when the kind needs one** (FACT-2);
//! - **the target** exists, was recorded earlier — not in the same action —
//!   and has the same subject and property (FACT-9);
//! - **the general shape**: identifiers, addresses, times, and values well
//!   formed;
//! - **what an action proposes** (F-61): its shape, and that no identifier of
//!   a proposed fact is, or ever was, used. Whether its targets are there is
//!   asked when it is approved, of the action that records it.
//!
//! The write gate checks all of this first, with every rule that needs the
//! model. So a failure here is **an error — the gate has a bug** — never a
//! rejection record (D-44).

use std::collections::{HashMap, HashSet};
use std::fmt;

use shared::written;

use crate::action::{Action, Fact};
use crate::id::Id;
use crate::value::{address, label};

/// What an identifier already stands for in the kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    Action,
    Fact,
    Entity,
}

/// What the guard needs to know of what the kernel holds.
pub trait Held {
    /// The last action held: its order number and its recorded time in
    /// seconds; `None` for an empty kernel.
    fn last(&self) -> Option<(u64, i64)>;
    /// A fact held: its subject and property.
    fn fact(&self, id: &Id) -> Option<(Id, String)>;
    /// What an identifier is used for, if it is used.
    fn use_of(&self, id: &Id) -> Option<Use>;
    /// Whether an action of this actor holds this request key.
    fn request_key_used(&self, actor: &Id, key: &str) -> bool;
}

/// The kernel's refusal of an action: an error to the write gate (D-44).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KernelError {
    /// Another action took its place first: the gate checks again (D-48).
    OrderGuard { follows: u64, last: u64 },
    /// A rule that keeps the record whole, broken.
    Form {
        action: Id,
        fact: Option<Id>,
        /// The rule of the standard, or `form` for the general shape.
        rule: &'static str,
        why: String,
    },
}

impl fmt::Display for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KernelError::OrderGuard { follows, last } => {
                write!(f, "the action follows {follows}, but the last is {last}")
            }
            KernelError::Form {
                action,
                fact,
                rule,
                why,
            } => {
                write!(f, "{rule}: action {action}")?;
                if let Some(fact) = fact {
                    write!(f, ", fact {fact}")?;
                }
                write!(f, ": {why}")
            }
        }
    }
}

impl std::error::Error for KernelError {}

/// The guard over one group: what the actions before it in the group add.
pub struct Guard<'a, H: Held> {
    held: &'a H,
    uses: HashMap<Id, Use>,
    facts: HashMap<Id, (Id, String)>,
    keys: HashSet<(Id, String)>,
}

impl<'a, H: Held> Guard<'a, H> {
    /// Checks a group of actions, in order, that follows order number
    /// `follows` — 0 in an empty kernel. All or nothing (D-364): the first
    /// error refuses the whole group. Gives the order number of its first
    /// action; the rest follow one by one.
    pub fn check(held: &'a H, follows: u64, actions: &[Action]) -> Result<u64, KernelError> {
        let (last, mut recorded) = held.last().map_or((0, None), |(p, r)| (p, Some(r)));
        if follows != last {
            return Err(KernelError::OrderGuard { follows, last });
        }
        let mut guard = Guard {
            held,
            uses: HashMap::new(),
            facts: HashMap::new(),
            keys: HashSet::new(),
        };
        for action in actions {
            let seconds = guard.action(action)?;
            if recorded.is_some_and(|r| seconds < r) {
                return Err(form(
                    action,
                    None,
                    "FACT-15",
                    "recorded earlier than the action before it",
                ));
            }
            recorded = Some(seconds);
        }
        Ok(last + 1)
    }

    fn use_of(&self, id: &Id) -> Option<Use> {
        self.uses.get(id).copied().or_else(|| self.held.use_of(id))
    }

    fn held_fact(&self, id: &Id) -> Option<(Id, String)> {
        self.facts.get(id).cloned().or_else(|| self.held.fact(id))
    }

    /// One action; gives its recorded time in seconds.
    fn action(&mut self, a: &Action) -> Result<i64, KernelError> {
        let recorded = written::instant_seconds(&a.recorded)
            .ok_or_else(|| form(a, None, "form", "the recorded time is an instant"))?;
        if self.use_of(&a.id).is_some() {
            return Err(form(a, None, "FACT-3", "the action's identifier is used"));
        }
        let shape = [
            (label(&a.source), "the source is a label"),
            (
                a.kind.as_deref().is_none_or(address),
                "the kind of action is an address",
            ),
            (
                a.request_key.as_deref().is_none_or(label),
                "the request key is a label",
            ),
            (
                a.approval.as_deref().is_none_or(label),
                "the proof of approval is a label",
            ),
        ];
        if let Some((_, why)) = shape.iter().find(|(ok, _)| !ok) {
            return Err(form(a, None, "form", why));
        }
        if let Some(key) = &a.request_key {
            let pair = (a.actor.clone(), key.clone());
            if self.keys.contains(&pair) || self.held.request_key_used(&a.actor, key) {
                return Err(form(a, None, "form", "the actor used this request key"));
            }
        }
        // The identifiers the action itself uses so far.
        let mut own: HashMap<&Id, Use> = HashMap::new();
        for named in a.named() {
            if *named == a.id || matches!(self.use_of(named), Some(Use::Action | Use::Fact)) {
                return Err(form(
                    a,
                    None,
                    "FACT-5",
                    "an action names an entity by the identifier of another thing",
                ));
            }
            own.insert(named, Use::Entity);
        }
        for f in &a.facts {
            self.fact(a, f, &own)?;
            own.insert(&f.id, Use::Fact);
            own.insert(&f.entity, Use::Entity);
        }
        if let Some(p) = &a.proposed {
            if !address(&p.kind) {
                return Err(form(a, None, "form", "a kind proposed is an address"));
            }
            for f in &p.facts {
                self.new_fact(a, f, &own)?;
                own.insert(&f.id, Use::Fact);
            }
            // An entity it speaks of is not used by that (FACT-5), and is
            // none of the identifiers of the facts beside it.
            if p.facts
                .iter()
                .any(|f| own.get(&f.entity) == Some(&Use::Fact))
            {
                return Err(form(a, None, "FACT-5", OTHER_THING));
            }
        }
        // Only now are its facts held: none of them is a target in the
        // same action (FACT-9).
        self.uses.insert(a.id.clone(), Use::Action);
        for named in a.named() {
            self.uses.insert(named.clone(), Use::Entity);
        }
        if let Some(key) = &a.request_key {
            self.keys.insert((a.actor.clone(), key.clone()));
        }
        for f in &a.facts {
            self.uses.insert(f.id.clone(), Use::Fact);
            self.uses.insert(f.entity.clone(), Use::Entity);
            self.facts
                .insert(f.id.clone(), (f.entity.clone(), f.property.clone()));
        }
        // As a fact's, though none is held under it: it is no target.
        for f in a.proposed_facts() {
            self.uses.insert(f.id.clone(), Use::Fact);
        }
        Ok(recorded)
    }

    /// The shape of a fact, recorded or proposed, and its new identifier.
    fn new_fact(&self, a: &Action, f: &Fact, own: &HashMap<&Id, Use>) -> Result<(), KernelError> {
        let err = |rule, why: &str| form(a, Some(f), rule, why);
        if own.contains_key(&f.id) || f.id == a.id || self.use_of(&f.id).is_some() {
            return Err(err("FACT-3", "the fact's identifier is used"));
        }
        let entity_use = own
            .get(&f.entity)
            .copied()
            .or_else(|| self.use_of(&f.entity));
        if f.entity == a.id || matches!(entity_use, Some(Use::Action | Use::Fact)) {
            return Err(err("FACT-5", OTHER_THING));
        }
        if !address(&f.property) {
            return Err(err("form", "the property is an address"));
        }
        if !label(&f.version) {
            return Err(err("form", "the version used is a label"));
        }
        if f.valid.seconds(0).is_none() {
            return Err(err("form", "the valid time is a date or an instant"));
        }
        match (&f.value, f.kind.has_value()) {
            (Some(v), true) => v.check().map_err(|why| err("form", why))?,
            (None, false) => {}
            (Some(_), false) => return Err(err("FACT-2", "this kind states no value")),
            (None, true) => return Err(err("FACT-2", "this kind states one value")),
        }
        match (&f.target, f.kind) {
            (Some(_), crate::FactKind::Statement) => {
                Err(err("FACT-9", "a statement touches no fact"))
            }
            (None, crate::FactKind::Statement) | (Some(_), _) => Ok(()),
            (None, _) => Err(err("FACT-9", "this kind names one target")),
        }
    }

    /// A fact recorded: what it touches is held too.
    fn fact(&self, a: &Action, f: &Fact, own: &HashMap<&Id, Use>) -> Result<(), KernelError> {
        let err = |rule, why: &str| form(a, Some(f), rule, why);
        self.new_fact(a, f, own)?;
        match &f.target {
            None => Ok(()),
            Some(t) => match self.held_fact(t) {
                Some((entity, property)) if entity == f.entity && property == f.property => Ok(()),
                Some(_) => Err(err("FACT-9", "the target has another subject or property")),
                None if own.contains_key(t) => {
                    Err(err("FACT-9", "the target is in the same action"))
                }
                None => Err(err("FACT-9", "the target is not recorded")),
            },
        }
    }
}

const OTHER_THING: &str = "the entity's identifier is used for another thing";

fn form(a: &Action, f: Option<&Fact>, rule: &'static str, why: &str) -> KernelError {
    KernelError::Form {
        action: a.id.clone(),
        fact: f.map(|f| f.id.clone()),
        rule,
        why: why.to_owned(),
    }
}
