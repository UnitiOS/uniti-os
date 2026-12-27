//! **What a person is shown before they approve a proposal** (D-173, D-178,
//! D-375): who proposes, and every fact the action would record, with what
//! it takes the place of — released whole, with that person as reader, or
//! not at all.
//!
//! **A proposed fact is judged as the fact it would be** (F-11, form A, point
//! 4): of an entity that is there, by the rules as they stand now, and never
//! by what the proposal itself would change; of one the action would make, as
//! if it were made (F-65).

use std::fmt::Display;

use kernel::{Action, Fact, FactKind, Id, Kernel, Time, Value, door_12};
use model_store::ModelStore;
use model_store::door_1::SetResolver;
use model_store::door_2::{self as cards, CardWords};
use reactions_and_clock::Clock;

use crate::confirmation::Named;
use crate::reading::Request;
use crate::{Asked, Error, Releases};

/// The basic property *type*, owned by the form (FACT-7).
const TYPE: &str = "standard/type";

/// A value as the page names it.
#[derive(Clone, Debug, PartialEq)]
pub enum Put {
    /// Any but a choice and a reference.
    Value(Value),
    /// By its address, and its words where it has a card of its own: one
    /// inside its list has none, and is read by its name (standard, 03 §2.6).
    Choice(String, Option<CardWords>),
    Entity(Named),
    /// One this same action would make: what it is.
    New(Named),
}

/// What would become of a property.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// Given, or one more of many.
    Given,
    /// In the place of another.
    Replaced,
    Ended,
    Corrected,
    /// Taken back, as if it had never been said.
    Retracted,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub label: CardWords,
    pub how: How,
    pub value: Option<Put>,
    /// What stands there now, where it is touched; `None` too where it can no
    /// longer be read.
    pub was: Option<Put>,
    /// From when, where that is not when it was proposed.
    pub from: Option<Time>,
}

/// One entity the action touches, and how.
#[derive(Clone, Debug, PartialEq)]
pub struct Touches {
    pub of: Named,
    /// It is made by the action.
    pub new: bool,
    pub changes: Vec<Change>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Proposal {
    pub act: CardWords,
    pub organisation: Named,
    pub person: Named,
    /// Who proposes.
    pub agent: Named,
    pub proposed: Time,
    /// Its own words.
    pub name: Option<String>,
    pub reason: Option<String>,
    pub touches: Vec<Touches>,
}

/// `action`: the one that proposes; `proposal`: the entity it records.
/// `None`: there is no such proposal for this person, or a part of it is
/// closed to them, who then cannot approve it.
pub fn proposal<S>(
    at: (&Kernel, &ModelStore),
    from: (&S, &Clock),
    releases: &mut Releases,
    asked: &Asked<'_>,
    (action, proposal): (&Id, &Id),
) -> Result<Option<Proposal>, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let Some(found) = door_12::proposing(at.0, action)? else {
        return Ok(None);
    };
    let Some(proposed) = found.action.proposed.as_deref() else {
        return Ok(None);
    };
    let would = Action {
        kind: Some(proposed.kind.clone()),
        facts: proposed.facts.clone(),
        proposed: None,
        request_key: None,
        sent: None,
        attachments: proposed.attachments.clone(),
        ..found.action.clone()
    };
    let now = Request::new(at, from, asked)?;
    let after = Request::after(at, from, asked, Some(&would))?;
    let (Some(now), Some(after)) = (now, after) else {
        return Ok(None);
    };
    let whole = Whole {
        now: &now,
        after: &after,
        would: &would,
        made: &found.made,
    };
    let shown = whole.shown(asked.reader, &found, proposal)?;
    // Written down also where it is not shown in the end: never less.
    now.release(releases)?;
    after.release(releases)?;
    Ok(shown)
}

struct Whole<'a> {
    /// The rules as they stand, and as they would, once it is recorded.
    now: &'a Request<'a>,
    after: &'a Request<'a>,
    would: &'a Action,
    /// The entities there are none of yet.
    made: &'a [Id],
}

impl Whole<'_> {
    fn words(&self, address: &str) -> Result<Option<CardWords>, Error> {
        let Some((set, _)) = &self.now.then else {
            return Ok(None);
        };
        Ok(cards::words(self.now.judge.graph, set, address)?)
    }

    /// What an entity this action would make is; nothing for any other.
    fn made(&self, id: &Id) -> Vec<String> {
        if !self.made.contains(id) {
            return Vec::new();
        }
        let of = |f: &&Fact| f.property == TYPE && f.kind == FactKind::Statement && f.entity == *id;
        let concept = |f: &Fact| match &f.value {
            Some(Value::Choice(c)) => Some(c.clone()),
            _ => None,
        };
        self.would
            .facts
            .iter()
            .filter(of)
            .filter_map(concept)
            .collect()
    }

    /// One the action would make: told apart from another by its identifier,
    /// its name being among what is proposed.
    fn makes(&self, id: &Id, concept: &str) -> Result<Option<Named>, Error> {
        let words = self.words(concept)?;
        Ok(words.map(|concept| Named {
            id: id.clone(),
            concept,
            title: None,
        }))
    }

    /// `None`: closed.
    fn put(&self, value: &Value) -> Result<Option<Put>, Error> {
        Ok(match value {
            Value::Choice(address) => Some(Put::Choice(address.clone(), self.words(address)?)),
            Value::Reference(id) => match self.made(id).first() {
                Some(concept) => self.makes(id, concept)?.map(Put::New),
                None => self.now.named(id)?.map(Put::Entity),
            },
            _ => Some(Put::Value(value.clone())),
        })
    }

    /// The entity as the page names it, and whether these properties of it
    /// are open.
    fn touched(&self, id: &Id, properties: &[&str]) -> Result<Option<(Named, bool)>, Error> {
        let made = self.made(id);
        let new = !made.is_empty();
        let (request, concepts) = match new {
            true => (self.after, made),
            false => (self.now, self.now.concepts(id)?),
        };
        if request.judge.there(id, &concepts)?.is_err() {
            return Ok(None);
        }
        for p in properties {
            if request.judge.open(id, &concepts, p)?.is_err() {
                return Ok(None);
            }
            request.tells(id, p);
        }
        let named = match new {
            false => self.now.named(id)?,
            true => self.makes(id, &concepts[0])?,
        };
        Ok(named.map(|n| (n, new)))
    }

    fn shown(
        &self,
        reader: &Id,
        found: &door_12::Proposing,
        proposal: &Id,
    ) -> Result<Option<Proposal>, Error> {
        let by = &found.action;
        let makes = |f: &Fact| f.entity == *proposal && f.property == TYPE;
        let concepts = self.now.concepts(proposal)?;
        let there = self.now.judge.there(proposal, &concepts)?.is_ok();
        if !there || !by.facts.iter().any(makes) {
            return Ok(None);
        }
        let act = self.words(self.would.kind.as_deref().unwrap_or_default())?;
        let organisation = match self.now.organisation()? {
            Some(id) => self.now.named(&id)?,
            None => None,
        };
        let (person, agent) = (self.now.named(reader)?, self.now.named(&by.actor)?);
        let proposed = Time::parse(&by.recorded);
        let (Some(act), Some(organisation), Some(person), Some(agent), Some(proposed)) =
            (act, organisation, person, agent, proposed)
        else {
            return Ok(None);
        };
        let mut order: Vec<&Id> = Vec::new();
        for f in &self.would.facts {
            if !order.contains(&&f.entity) {
                order.push(&f.entity);
            }
        }
        let mut touches = Vec::new();
        for id in order {
            // Of one there already, what it is changes by no act a page of
            // this kind says: nobody approves what they are not told.
            let kind = |f: &Fact| f.entity == *id && f.property == TYPE;
            if !self.made.contains(id) && self.would.facts.iter().any(kind) {
                return Ok(None);
            }
            let of = self.would.facts.iter().zip(&found.touched);
            let of: Vec<_> = of
                .filter(|(f, _)| f.entity == *id && f.property != TYPE)
                .collect();
            let properties: Vec<&str> = of.iter().map(|(f, _)| f.property.as_str()).collect();
            let Some((named, new)) = self.touched(id, &properties)? else {
                return Ok(None);
            };
            let mut changes = Vec::new();
            for (f, target) in of {
                let was = target.as_ref().and_then(|h| h.fact.value.as_ref());
                let Some(change) = self.change(f, was, &proposed)? else {
                    return Ok(None);
                };
                changes.push(change);
            }
            touches.push(Touches {
                of: named,
                new,
                changes,
            });
        }
        let words = by.proposed.as_deref();
        Ok(Some(Proposal {
            act,
            organisation,
            person,
            agent,
            name: words.and_then(|p| p.name.clone()),
            reason: words.and_then(|p| p.reason.clone()),
            proposed,
            touches,
        }))
    }

    fn change(
        &self,
        f: &Fact,
        was: Option<&Value>,
        proposed: &Time,
    ) -> Result<Option<Change>, Error> {
        let how = match f.kind {
            FactKind::Statement => How::Given,
            FactKind::Replacement => How::Replaced,
            FactKind::Ending => How::Ended,
            FactKind::Correction => How::Corrected,
            FactKind::Retraction => How::Retracted,
            // None is proposed (F-61, 4).
            _ => return Ok(None),
        };
        let mut both = [None, None];
        for (at, value) in both.iter_mut().zip([f.value.as_ref(), was]) {
            if let Some(value) = value {
                match self.put(value)? {
                    None => return Ok(None),
                    put => *at = put,
                }
            }
        }
        let [value, was] = both;
        // What repairs takes the date of what it repairs, not one of its own.
        let repairs = matches!(how, How::Corrected | How::Retracted);
        let from = (f.valid != *proposed && !repairs).then(|| f.valid.clone());
        let label = self.words(&f.property)?;
        Ok(label.map(|label| Change {
            label,
            how,
            value,
            was,
            from,
        }))
    }
}
