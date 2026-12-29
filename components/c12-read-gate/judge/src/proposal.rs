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

use kernel::door_12::Touched;
use kernel::{Action, Fact, FactKind, Id, Kernel, Time, Value, door_12};
use model_store::ModelStore;
use model_store::door_1::SetResolver;
use model_store::door_2::{self as cards, CardWords};
use reactions_and_clock::Clock;

use crate::confirmation::Named;
use crate::reading::{Request, of_a_person};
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
    /// From when, where that is not when it was proposed; of a repair, always:
    /// the date of what it repairs.
    pub from: Option<Time>,
    /// What holds of it now once this is recorded, where that is not what is
    /// proposed.
    pub leaves: Option<Leaves>,
}

/// What a change leaves in force now, beside what it says itself.
#[derive(Clone, Debug, PartialEq)]
pub enum Leaves {
    /// Another value; `None` where it can no longer be read.
    Another(Option<Put>),
    Nothing,
    /// Of a property with many values: not the one it gives.
    NotThis,
    /// Of the same: the one it ends or takes back, all the same.
    Still,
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
    of_a_person(asked)?;
    let Some(now) = Request::new(at, from, asked)? else {
        return Ok(None);
    };
    let Some(found) = door_12::proposing(at.0, action, &now.judge.now)? else {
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
    let Some(after) = Request::after(at, from, asked, Some(&would))? else {
        return Ok(None);
    };
    let Some(proposed) = Time::parse(&found.action.recorded) else {
        return Ok(None);
    };
    // A rule may read the time asked about (`question_time`): of a value of
    // another time than now, that is its own, as in a history (the read rule,
    // rule 7).
    let times: Vec<Vec<Time>> = (would.facts.iter().zip(&found.touched).zip(&found.leaves))
        .map(|((f, touched), leaves)| own_times(f, (touched.as_ref(), &leaves.holds), &proposed))
        .collect();
    let mut others: Vec<(Time, bool, Request<'_>)> = Vec::new();
    for (f, times) in would.facts.iter().zip(&times) {
        let new = found.made.contains(&f.entity);
        for t in times {
            if others.iter().any(|(at, of, _)| at == t && *of == new) {
                continue;
            }
            let asked = Asked {
                t: Some(t),
                ..*asked
            };
            let plus = new.then_some(&would);
            let Some(then) = Request::after(at, from, &asked, plus)? else {
                return Ok(None);
            };
            others.push((t.clone(), new, then));
        }
    }
    let whole = Whole {
        now: &now,
        after: &after,
        others: &others,
        times: &times,
        would: &would,
        made: &found.made,
    };
    let shown = whole.shown(asked.reader, &found, (proposal, &proposed))?;
    // Written down also where it is not shown in the end: never less.
    now.release(releases)?;
    after.release(releases)?;
    for (_, _, then) in &others {
        then.release(releases)?;
    }
    Ok(shown)
}

fn repairs(f: &Fact) -> bool {
    matches!(f.kind, FactKind::Correction | FactKind::Retraction)
}

/// The times beside now at which a proposed fact, and the one it touches,
/// are asked about: its own date where it is not of the present, and that of
/// one no longer, or not yet, in force; so of what it leaves, where that is
/// not in force before it.
fn own_times(
    f: &Fact,
    (touched, leaves): (Option<&Touched>, &[Touched]),
    proposed: &Time,
) -> Vec<Time> {
    let mut out = Vec::new();
    if !repairs(f) && f.valid != *proposed {
        out.push(f.valid.clone());
    }
    let others = leaves.iter().filter(|t| t.fact.fact.id != f.id);
    for t in touched.into_iter().chain(others).filter(|t| !t.in_force) {
        out.push(t.fact.fact.valid.clone());
    }
    out
}

struct Whole<'a> {
    /// The rules as they stand, and as they would, once it is recorded.
    now: &'a Request<'a>,
    after: &'a Request<'a>,
    /// The same, asked about another time; whether as it would be.
    others: &'a [(Time, bool, Request<'a>)],
    /// Of each fact, the times beside now it is asked about.
    times: &'a [Vec<Time>],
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
            claims: None,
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

    /// Whether these properties of an entity are open, in one request.
    fn open(
        request: &Request<'_>,
        id: &Id,
        concepts: &[String],
        properties: &[&str],
    ) -> Result<bool, Error> {
        if request.judge.there(id, concepts)?.is_err() {
            return Ok(false);
        }
        for p in properties {
            if request.judge.open(id, concepts, p)?.is_err() {
                return Ok(false);
            }
            request.tells(id, p);
        }
        Ok(true)
    }

    /// The entity as the page names it, and whether it is made; `None` where
    /// a property of these is closed, now or at a time of its own.
    fn touched(
        &self,
        id: &Id,
        properties: &[(&str, &[Time])],
    ) -> Result<Option<(Named, bool)>, Error> {
        let made = self.made(id);
        let new = !made.is_empty();
        let concepts = |request: &Request<'_>| match new {
            true => Ok(made.clone()),
            false => request.concepts(id),
        };
        let all: Vec<&str> = properties.iter().map(|(p, _)| *p).collect();
        let request = if new { self.after } else { self.now };
        if !Self::open(request, id, &concepts(request)?, &all)? {
            return Ok(None);
        }
        for (p, times) in properties {
            for t in *times {
                let of = |(at, of, _): &&(Time, bool, Request<'_>)| at == t && *of == new;
                let Some((_, _, then)) = self.others.iter().find(of) else {
                    return Ok(None);
                };
                if !Self::open(then, id, &concepts(then)?, &[p])? {
                    return Ok(None);
                }
            }
        }
        let named = match made.first() {
            None => self.now.named(id)?,
            Some(concept) => self.makes(id, concept)?,
        };
        Ok(named.map(|n| (n, new)))
    }

    fn shown(
        &self,
        reader: &Id,
        found: &door_12::Proposing,
        (proposal, proposed): (&Id, &Time),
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
        let (Some(act), Some(organisation), Some(person), Some(agent)) =
            (act, organisation, person, agent)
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
            let of = of.zip(self.times).zip(&found.leaves);
            let of: Vec<_> = of
                .filter(|(((f, _), _), _)| f.entity == *id && f.property != TYPE)
                .collect();
            let properties: Vec<_> = of
                .iter()
                .map(|(((f, _), times), _)| (f.property.as_str(), times.as_slice()))
                .collect();
            let Some((named, new)) = self.touched(id, &properties)? else {
                return Ok(None);
            };
            let mut changes = Vec::new();
            for (((f, target), _), leaves) in of {
                let about = (target.as_ref(), leaves);
                let Some(change) = self.change(f, about, proposed)? else {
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
            proposed: proposed.clone(),
            touches,
        }))
    }

    /// `None`: closed. `was`: the value it touches.
    fn leaves(
        &self,
        f: &Fact,
        was: Option<&Value>,
        of: &door_12::Leaves,
    ) -> Result<Option<Option<Leaves>>, Error> {
        if of.many {
            // Its other values are not of this change; but one that would
            // stand again by it is, and the page has no words for that yet:
            // one written directly in place of another, then taken back.
            let own = |id: &Id| self.would.facts.iter().any(|g| g.id == *id);
            if of
                .holds
                .iter()
                .any(|t| !t.in_force && !own(&t.fact.fact.id))
            {
                return Ok(None);
            }
            // By its value, for another fact may say the same.
            let holds = |v: Option<&Value>| {
                v.is_some() && of.holds.iter().any(|t| t.fact.fact.value.as_ref() == v)
            };
            let ends = matches!(f.kind, FactKind::Ending | FactKind::Retraction);
            return Ok(Some(match ends {
                true => holds(was).then_some(Leaves::Still),
                false => (!holds(f.value.as_ref())).then_some(Leaves::NotThis),
            }));
        }
        if of.holds.iter().any(|t| t.fact.fact.id == f.id) {
            return Ok(Some(None));
        }
        Ok(Some(match of.holds.first() {
            None if f.kind == FactKind::Ending => None,
            None => Some(Leaves::Nothing),
            Some(t) => match &t.fact.fact.value {
                None => Some(Leaves::Another(None)),
                Some(value) => match self.put(value)? {
                    None => return Ok(None),
                    put => Some(Leaves::Another(put)),
                },
            },
        }))
    }

    fn change(
        &self,
        f: &Fact,
        (touched, leaves): (Option<&Touched>, &door_12::Leaves),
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
        let was_value = touched.and_then(|t| t.fact.fact.value.as_ref());
        let mut both = [None, None];
        for (at, value) in both.iter_mut().zip([f.value.as_ref(), was_value]) {
            if let Some(value) = value {
                match self.put(value)? {
                    None => return Ok(None),
                    put => *at = put,
                }
            }
        }
        let [value, was] = both;
        // What repairs takes the date of what it repairs, and which that is
        // is said: a value of the past, or the one there now.
        let from = (repairs(f) || f.valid != *proposed).then(|| f.valid.clone());
        let Some(leaves) = self.leaves(f, was_value, leaves)? else {
            return Ok(None);
        };
        let label = self.words(&f.property)?;
        Ok(label.map(|label| Change {
            label,
            how,
            value,
            was,
            from,
            leaves,
        }))
    }
}
