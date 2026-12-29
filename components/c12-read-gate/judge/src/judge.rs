//! **The judgement** (D-182; the read rule, rules 1 – 9): whether an entity
//! is there for the reader, and whether a property of it is open.
//!
//! Rights are judged **now**: every condition reads the facts at the time of
//! reading, with the latest knowledge, whatever the times the question asks
//! about. Only whether the entity is of a rule's concept is read at the
//! times of the question (rule 8), and given here.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};

use evaluator::{Error as Unanswered, Fault, Value, door_4};
use kernel::{Id, Kernel, Time};
use model_store::ModelStore;
use model_store::door_33::{ReadRule, Readable};

use crate::Error;

/// Why a reader is not shown something (D-181, D-186). Told only of an
/// example.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// No rule opens it, or none could tell.
    NoOpening,
    /// The address of the rule that closes it.
    ClosedBy(String),
    /// A property of an entity not there for the reader.
    NotThere,
    /// A personal value, for an agent with no workflow.
    Floor,
}

/// One reader at one time, with the read rules installed now.
pub struct Judge<'a> {
    pub kernel: &'a Kernel,
    pub graph: &'a ModelStore,
    pub readable: Readable,
    /// Whose rights are judged: the reader's own, or for an agent those of
    /// the person it reads for.
    pub reader: Id,
    /// What no rule opens to this reader: to an agent with no workflow, what
    /// is personal, now or at the time known, or does not say (D-180, point 1).
    pub never: BTreeSet<String>,
    /// The conditions of the rules, asked for this reader, at the time asked
    /// about, by the latest there is to know: for this request only (D-185).
    pub asking: door_4::Asking<'a>,
    /// The same, asked for the agent that reads for that person.
    pub for_agent: Option<door_4::Asking<'a>>,
    /// The time of reading.
    pub now: Time,
    /// The valid time asked about: a condition may read it (rule 7).
    pub t: Time,
    /// Kept within this request only (D-185): by rule and entity.
    pub kept: RefCell<HashMap<(usize, Id), Option<bool>>>,
    /// The same, of the closings judged of the agent.
    pub kept_of_agent: RefCell<HashMap<(usize, Id), bool>>,
    /// The rules whose computing failed, each told to the log once.
    pub failed: RefCell<BTreeSet<String>>,
}

type Judged = Result<Result<(), Why>, Error>;

impl Judge<'_> {
    /// The operator's log says which rule's computing failed (F-39), by its
    /// address: never of whom, nor what stood there (D-230).
    pub fn fails(&self, rule: &str) {
        if self.failed.borrow_mut().insert(rule.to_owned()) {
            eprintln!("uniti: read gate: the computing of {rule} failed");
        }
    }

    /// The condition of a rule: yes, no, or it cannot tell. One whose
    /// computing ends in a fault cannot tell either: an error in its place
    /// would say that something is there.
    fn holds(&self, n: usize, entity: &Id) -> Result<Option<bool>, Error> {
        let key = (n, entity.clone());
        if let Some(known) = self.kept.borrow().get(&key) {
            return Ok(*known);
        }
        let found = self.computed(&self.asking, n, entity)?.flatten();
        self.kept.borrow_mut().insert(key, found);
        Ok(found)
    }

    /// What the condition of a rule gives: `None` where its computing
    /// failed, and within, where it cannot tell.
    fn computed(
        &self,
        asking: &door_4::Asking<'_>,
        n: usize,
        entity: &Id,
    ) -> Result<Option<Option<bool>>, Error> {
        let rule = &self.readable.rules[n].address;
        Ok(match door_4::ask(asking, rule, entity, &self.now) {
            Ok(door_4::Answer::Value(Value::YesNo(x))) => Some(Some(x)),
            Ok(_) => Some(None),
            // What is recorded could not be read: nothing can be answered.
            Err(e @ Unanswered::Computing(Fault::Kernel(_))) => return Err(e.into()),
            Err(Unanswered::Computing(_)) => {
                self.fails(rule);
                None
            }
            Err(e) => return Err(e.into()),
        })
    }

    /// Whether a closing holds of the agent itself, beside its person: one
    /// that cannot tell closes, as of any reader (F-66, 1).
    fn closes_to_agent(&self, n: usize, entity: &Id) -> Result<bool, Error> {
        let Some(asking) = &self.for_agent else {
            return Ok(false);
        };
        let key = (n, entity.clone());
        if let Some(known) = self.kept_of_agent.borrow().get(&key) {
            return Ok(*known);
        }
        let closes = self.computed(asking, n, entity)?.flatten() != Some(false);
        self.kept_of_agent.borrow_mut().insert(key, closes);
        Ok(closes)
    }

    /// The rules written for one of these concepts, or for one above it.
    fn rules(&self, concepts: &[String]) -> impl Iterator<Item = (usize, &ReadRule)> {
        let rules = self.readable.rules.iter().enumerate();
        rules.filter(move |(_, r)| concepts.iter().any(|c| r.concepts.contains(c)))
    }

    /// Whether an opening may reach a property of an entity that this reader
    /// may see as these concepts: one that its module knows, or that it
    /// names — of a concept it is written for, never of another the entity
    /// is of too (F-45).
    fn reaches(&self, r: &ReadRule, concepts: &[String], property: &str) -> bool {
        let of = |c: &String| {
            let of = self.readable.of.get(c);
            r.concepts.contains(c) && of.is_some_and(|of| of.contains(property))
        };
        r.properties.contains(property) && concepts.iter().any(of)
    }

    /// Whether a rule may hold of some entity for this reader: one that asks
    /// only of the reader is worked out, once for the request; one that asks
    /// of each entity may, and says so (F-91, 1).
    fn may_hold(&self, n: usize, r: &ReadRule) -> Result<bool, Error> {
        Ok(r.asks_of_each || self.holds(n, &self.reader)? == Some(true))
    }

    /// Whether one of these closings closes whatever entity it is asked of:
    /// one that asks only of the reader, and holds, or cannot tell, of them
    /// or of the agent that reads for them (F-66, 1).
    fn closes_all<'r>(
        &self,
        rules: impl Iterator<Item = (usize, &'r ReadRule)>,
    ) -> Result<bool, Error> {
        for (n, _) in rules.filter(|(_, r)| r.closes && !r.asks_of_each) {
            let open = self.holds(n, &self.reader)? == Some(false);
            if !open || self.closes_to_agent(n, &self.reader)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether an entity of this concept may be there for this reader.
    pub fn may_be_there(&self, concept: &String) -> Result<bool, Error> {
        let whole = || {
            let rules = self.rules(std::slice::from_ref(concept));
            rules.filter(|(_, r)| r.whole)
        };
        for (n, r) in whole().filter(|(_, r)| !r.closes) {
            if self.may_hold(n, r)? {
                return Ok(!self.closes_all(whole())?);
            }
        }
        Ok(false)
    }

    /// Whether a property may be open to this reader, of an entity of this
    /// concept that may be there for them.
    pub fn may_open_to_them(&self, concept: &String, property: &str) -> Result<bool, Error> {
        if self.never.contains(property) {
            return Ok(false);
        }
        let of = std::slice::from_ref(concept);
        for (n, r) in self.rules(of).filter(|(_, r)| !r.closes) {
            if self.reaches(r, of, property) && self.may_hold(n, r)? {
                let named = |r: &ReadRule| !r.whole && r.properties.contains(property);
                return Ok(!self.closes_all(self.rules(of).filter(|(_, r)| named(r)))?);
            }
        }
        Ok(false)
    }

    /// Whether some rule may open the property to some reader: if none may,
    /// nothing says that there is one (F-45, 3). Wider than the schema, which
    /// is of one reader: here a member is told that it is closed to them.
    pub fn may_open(&self, concepts: &[String], property: &str) -> bool {
        if self.never.contains(property) {
            return false;
        }
        let mut rules = self.rules(concepts).filter(|(_, r)| !r.closes);
        rules.any(|(_, r)| self.reaches(r, concepts, property))
    }

    /// Whether some rule of these opens it: one that cannot tell does not.
    fn opened<'r>(
        &self,
        rules: impl Iterator<Item = (usize, &'r ReadRule)>,
        entity: &Id,
    ) -> Result<bool, Error> {
        for (n, _) in rules.filter(|(_, r)| !r.closes) {
            if self.holds(n, entity)? == Some(true) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The rule of these that closes it, if one does: one that cannot tell
    /// closes.
    fn closed<'r>(
        &self,
        rules: impl Iterator<Item = (usize, &'r ReadRule)>,
        entity: &Id,
    ) -> Result<Option<Why>, Error> {
        for (n, r) in rules.filter(|(_, r)| r.closes) {
            if self.holds(n, entity)? != Some(false) || self.closes_to_agent(n, entity)? {
                return Ok(Some(Why::ClosedBy(r.address.clone())));
            }
        }
        Ok(None)
    }

    /// Whether an entity, of these concepts at the times asked about, is
    /// there for the reader (rules 1 and 5).
    pub fn there(&self, entity: &Id, concepts: &[String]) -> Judged {
        let whole = || self.rules(concepts).filter(|(_, r)| r.whole);
        if !self.opened(whole(), entity)? {
            return Ok(Err(Why::NoOpening));
        }
        Ok(match self.closed(whole(), entity)? {
            Some(why) => Err(why),
            None => Ok(()),
        })
    }

    /// Whether a property of it is open (rules 2 – 5).
    pub fn open(&self, entity: &Id, concepts: &[String], property: &str) -> Judged {
        let whole = || self.rules(concepts).filter(|(_, r)| r.whole);
        if let Some(why) = self.closed(whole(), entity)? {
            return Ok(Err(why));
        }
        if !self.opened(whole(), entity)? {
            return Ok(Err(Why::NotThere));
        }
        let of = || self.rules(concepts);
        // Rule 4: where no rule opens a concept to them, one that names a
        // property of it opens nothing.
        let seen = self.shown_as(entity, concepts)?;
        let reach = of().filter(|(_, r)| self.reaches(r, &seen, property));
        if !self.opened(reach, entity)? {
            return Ok(Err(Why::NoOpening));
        }
        let named = of().filter(|(_, r)| !r.whole && r.properties.contains(property));
        Ok(match self.closed(named, entity)? {
            Some(why) => Err(why),
            None if self.never.contains(property) => Err(Why::Floor),
            None => Ok(()),
        })
    }

    /// The concepts for which an entity is there: one it also is, opened to
    /// this reader by no rule, is not named.
    pub fn shown_as(&self, entity: &Id, concepts: &[String]) -> Result<Vec<String>, Error> {
        let mut out = Vec::new();
        for c in concepts {
            let rules = self.rules(std::slice::from_ref(c));
            if self.opened(rules.filter(|(_, r)| r.whole), entity)? {
                out.push(c.clone());
            }
        }
        Ok(out)
    }
}
