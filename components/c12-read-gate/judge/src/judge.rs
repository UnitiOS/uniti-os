//! **The judgement** (D-182; the read rule, rules 1 – 9): whether an entity
//! is there for the reader, and whether a property of it is open.
//!
//! Rights are judged **now**: every condition reads the facts at the time of
//! reading, with the latest knowledge, whatever the times the question asks
//! about. Only whether the entity is of a rule's concept is read at the
//! times of the question (rule 8), and given here.

use std::cell::RefCell;
use std::collections::HashMap;

use evaluator::{Value, door_4};
use kernel::{AsOf, Id, Kernel, Time};
use model_store::ModelStore;
use model_store::door_1::SetFingerprint;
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
}

/// One reader at one time, with the read rules installed now.
pub struct Judge<'a> {
    pub kernel: &'a Kernel,
    pub graph: &'a ModelStore,
    pub set: SetFingerprint,
    pub readable: Readable,
    pub reader: &'a Id,
    /// The time of reading.
    pub now: Time,
    /// The valid time asked about: a condition may read it (rule 7).
    pub t: Time,
    /// The latest there is to know.
    pub latest: AsOf,
    /// Kept within this request only (D-185): by rule and entity.
    pub kept: RefCell<HashMap<(usize, Id), Option<bool>>>,
}

type Judged = Result<Result<(), Why>, Error>;

impl Judge<'_> {
    /// The condition of a rule: yes, no, or it cannot tell.
    fn holds(&self, n: usize, entity: &Id) -> Result<Option<bool>, Error> {
        let key = (n, entity.clone());
        if let Some(known) = self.kept.borrow().get(&key) {
            return Ok(*known);
        }
        let ask = door_4::Ask {
            rule: &self.readable.rules[n].address,
            entity,
            t: &self.now,
            r: self.latest,
            reader: Some(self.reader),
            question_time: Some(&self.t),
        };
        let found = door_4::compute(self.kernel, self.graph, &self.set, &[ask])?;
        let found = match found.as_slice() {
            [door_4::Answer::Value(Value::YesNo(x))] => Some(*x),
            [door_4::Answer::Value(Value::Empty) | door_4::Answer::NotComputable { .. }] => None,
            other => {
                let rule = &self.readable.rules[n].address;
                return Err(Error::Wrong(format!("{rule}: no yes or no: {other:?}")));
            }
        };
        self.kept.borrow_mut().insert(key, found);
        Ok(found)
    }

    /// The rules written for one of these concepts, or for one above it.
    fn rules(&self, concepts: &[String]) -> impl Iterator<Item = (usize, &ReadRule)> {
        let rules = self.readable.rules.iter().enumerate();
        rules.filter(move |(_, r)| concepts.iter().any(|c| r.concepts.contains(c)))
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
            if self.holds(n, entity)? != Some(false) {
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
        let of = || {
            let rules = self.rules(concepts);
            rules.filter(|(_, r)| r.properties.contains(property))
        };
        if !self.opened(of(), entity)? {
            return Ok(Err(Why::NoOpening));
        }
        let named = of().filter(|(_, r)| !r.whole);
        Ok(match self.closed(named, entity)? {
            Some(why) => Err(why),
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
