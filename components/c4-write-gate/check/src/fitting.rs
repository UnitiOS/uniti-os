//! **Facts written out, held against the kind of action an example names**
//! (F-69): there must be one call of the kind that records every one of
//! them, as it is written, else an example could pass that the gate would
//! never record.
//!
//! **The call is looked for, and made**: each entity is taken as one of those
//! the kind declares, each fact as what a part of it gives, and
//! [`expand`](crate::call::expand) turns that call into facts, as it does any
//! other. What it records is held against what is written. So nothing a call
//! is asked is written here a second time: what this file has wrong of a kind
//! leads to a call that does not record the facts, and they do not fit.
//!
//! *Not asked:* whether that call would record more, as what its kind
//! requires and is not written. Examples of the kind `call` prove that.

use std::collections::BTreeMap;

use kernel::{Action, Fact, FactKind, Id, Time, Value, door_2};
use model_store::door_8::{
    ActionKind, EntityIs, FixedValue, LinkedEntity, LinkedGiven, Mode, Which,
};
use model_store::door_10;

use crate::answer::{Checked, Reason, Stop};
use crate::call::{Who, expand_some, misfit};
use crate::form::one_value;
use crate::ids::Ids;
use crate::sent::{Call, One, Part};
use crate::state::{Frame, TYPE, concept, held};

/// How far a call is looked for: each entity placed is a step, and each one
/// of a call that is made. Only a kind with many entities alike, which
/// nothing written of them tells apart, takes more; whether its facts fit is
/// then not known ([`Stop::TooManyWays`]).
const STEPS: usize = 20_000;
/// And so many for each fact: a call found at once takes no more, however
/// many facts it records.
const STEPS_EACH: usize = 5;

const WHY: &str = "not a fact that this kind could record";

pub fn check(
    frame: &Frame<'_>,
    ids: &mut Ids,
    action: &Action,
    kind: &ActionKind,
    who: &Who<'_>,
) -> Checked<()> {
    let repairs = |f: &Fact| matches!(f.kind, FactKind::Correction | FactKind::Retraction);
    if !who.reason && action.facts.iter().any(repairs) {
        let why = "to correct or retract, a reason is given (FACT-21)";
        return Err(Stop::Rejected(vec![misfit("reason", why)]));
    }
    let mut search = Search {
        frame,
        ids,
        action,
        kind,
        who,
        touched: BTreeMap::new(),
        steps: STEPS + STEPS_EACH * action.facts.len(),
        nearest: None,
    };
    let targets: Vec<Id> = action
        .facts
        .iter()
        .filter_map(|f| f.target.clone())
        .collect();
    for found in door_2::facts(frame.kernel, &targets)?.into_iter().flatten() {
        search.touched.insert(found.fact.id.clone(), found.fact);
    }
    let mut entities: Vec<(&Id, Vec<&Fact>)> = Vec::new();
    for f in &action.facts {
        match entities.iter_mut().find(|(e, _)| *e == &f.entity) {
            Some((_, facts)) => facts.push(f),
            None => entities.push((&f.entity, vec![f])),
        }
    }
    let t = search.time();
    let mut all = Vec::new();
    for (id, facts) in entities {
        let roles = search.roles(id, &facts, &t)?;
        all.push((id, facts, roles));
    }
    if search.place(&all, &t)? {
        return Ok(());
    }
    let first = || action.facts.iter().take(1).map(misplaced).collect();
    Err(Stop::Rejected(search.nearest.unwrap_or_else(first)))
}

fn misplaced(f: &Fact) -> Reason {
    misfit(&f.property, WHY).at(&f.entity, &f.valid)
}

/// One entity of the action, taken as one of the kind.
#[derive(Clone)]
struct Placed<'a> {
    role: &'a str,
    declared: &'a LinkedEntity,
    id: Id,
    facts: Vec<&'a Fact>,
    new: bool,
    within: Option<Id>,
}

/// An entity written of, its facts, and what it could be, each with whether
/// it is new.
type Written<'a> = (&'a Id, Vec<&'a Fact>, Vec<(&'a str, bool)>);

struct Search<'a, 'i> {
    frame: &'a Frame<'a>,
    ids: &'i mut Ids,
    action: &'a Action,
    kind: &'a ActionKind,
    who: &'a Who<'a>,
    /// The facts replaced, ended, corrected, or retracted.
    touched: BTreeMap<Id, Fact>,
    /// Those left.
    steps: usize,
    /// What the call that came nearest leaves unmet.
    nearest: Option<Vec<Reason>>,
}

impl<'a> Search<'a, '_> {
    /// The valid time of the call: the one stated; where every fact takes
    /// that of its target, the first at which all of those may hold.
    fn time(&self) -> Time {
        let own = |f: &&Fact| !matches!(f.kind, FactKind::Correction | FactKind::Retraction);
        let stated = self.action.facts.iter().find(own).map(|f| &f.valid);
        let begins = self.touched.values().map(|f| &f.valid);
        let latest = || begins.max_by_key(|t| self.frame.seconds(t));
        stated
            .or_else(latest)
            .unwrap_or(&self.frame.recorded)
            .clone()
    }

    /// So many more.
    fn steps(&mut self, more: usize) -> Checked<()> {
        let left = self.steps.checked_sub(more);
        self.steps = left.ok_or(Stop::TooManyWays)?;
        Ok(())
    }

    /// What an entity could be of the kind: those that could have recorded
    /// each of its facts, taken alone. Where there is none, those with a
    /// place for the most of them, to tell what does not fit.
    fn roles(&self, id: &Id, facts: &[&Fact], t: &Time) -> Checked<Vec<(&'a str, bool)>> {
        let there = door_2::used(self.frame.kernel, id)?.is_some();
        let typed = facts.iter().any(|f| f.property == TYPE);
        let types = self.frame.types(id, t, None)?;
        let mut most = 0;
        let mut out = Vec::new();
        let mut could = Vec::new();
        for (role, declared) in &self.kind.entities {
            let new = is_new(declared, typed);
            // A new one was nothing before (FACT-5).
            if new && there {
                continue;
            }
            let parts = || {
                self.kind
                    .given
                    .values()
                    .filter(|g| g.entity.as_deref() == Some(role))
            };
            let any = parts().any(|g| g.which_property.is_some());
            let has = |f: &&&Fact| {
                f.property == TYPE && new
                    || any
                    || parts().any(|g| g.property.as_ref() == Some(&f.property))
                    || self.fixed(role, &f.property).is_some()
            };
            let has = facts.iter().filter(has).count();
            if has > most || out.is_empty() {
                most = has;
                out.clear();
            }
            if has == most {
                out.push((role.as_str(), new));
            }
            let of = declared.concept.as_deref();
            let its =
                new || types.is_empty() || of.map_or(Ok(true), |c| self.frame.is_a(&types, c))?;
            if its && self.could(role, declared, new, facts)? {
                could.push((role.as_str(), new));
            }
        }
        Ok(if could.is_empty() { out } else { could })
    }

    /// Whether one taken so could have each of these facts recorded of it.
    fn could(
        &self,
        role: &str,
        declared: &LinkedEntity,
        new: bool,
        facts: &[&Fact],
    ) -> Checked<bool> {
        for f in facts {
            let could = if f.property == TYPE && new {
                match (concept(&f.value), &declared.concept) {
                    (Some(c), Some(of)) => {
                        c == *of
                            || declared.narrower && self.frame.is_a(std::slice::from_ref(&c), of)?
                    }
                    _ => false,
                }
            } else {
                let mut given = self.kind.given.values();
                match self.records_fixed(role, f)? {
                    Some(could) => could,
                    None => given
                        .any(|g| g.entity.as_deref() == Some(role) && self.gives(g, new, f, &[])),
                }
            };
            if !could {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn fixed(&self, role: &str, property: &str) -> Option<&'a Option<FixedValue>> {
        let of = self.kind.fixed.get(role)?;
        of.get(property).map(|f| &f.value)
    }

    /// Whether what the kind fixes records this fact. `None`: a part may
    /// have given it. Of a property with one value none may, beside a fact
    /// the kind fixes of the same sort: the call would state two (FACT-14).
    fn records_fixed(&self, role: &str, f: &Fact) -> Checked<Option<bool>> {
        let of = self.kind.fixed.get(role).and_then(|of| of.get(&f.property));
        let Some(fixed) = of.filter(|of| by_mode(of.mode, f.kind)) else {
            return Ok(None);
        };
        let is = |id: &Id| f.value == Some(Value::Reference(id.clone()));
        let its = match (&f.value, &fixed.value) {
            // Which one it touches, or names, is asked of the call.
            (None, _) | (_, None | Some(FixedValue::Entity(_))) => None,
            (Some(v), Some(FixedValue::Value(of))) => Some(held(of).as_ref() == Some(v)),
            (_, Some(FixedValue::Actor)) => Some(is(self.who.actor)),
            (_, Some(FixedValue::Responsible)) => {
                Some(is(self.who.approver.unwrap_or(self.who.actor)))
            }
        };
        let many = self.frame.property(&f.property)?.is_some_and(|p| p.0.many);
        Ok(match its {
            Some(true) => Some(true),
            _ if many => None,
            its => Some(its.unwrap_or(true)),
        })
    }

    /// Whether one of the calls does: each entity taken as each of what it
    /// could be, the last first. Not by calling itself: an action may have
    /// more entities than a thread has room.
    fn place(&mut self, all: &[Written<'a>], t: &Time) -> Checked<bool> {
        let mut placed: Vec<Placed<'a>> = Vec::new();
        // Which of its roles each was taken as, and the next to try.
        let (mut taken, mut next) = (Vec::new(), 0);
        loop {
            if let Some((id, facts, roles)) = all.get(placed.len()) {
                let free = |role: &str, of: &LinkedEntity| {
                    of.repeats || !placed.iter().any(|p| p.role == role)
                };
                let role = roles
                    .iter()
                    .enumerate()
                    .skip(next)
                    .find_map(|(n, (role, new))| {
                        let of = self.kind.entities.get(*role)?;
                        free(role, of).then_some((n, *role, of, *new))
                    });
                if let Some((n, role, declared, new)) = role {
                    self.steps(1)?;
                    placed.push(Placed {
                        role,
                        declared,
                        id: (*id).clone(),
                        facts: facts.clone(),
                        new,
                        within: None,
                    });
                    taken.push(n);
                    next = 0;
                    continue;
                }
                if next == 0 {
                    // One too many.
                    self.keep(vec![misplaced(facts[0])]);
                }
            } else {
                let mut call = placed.clone();
                self.spoken_of(&mut call)?;
                if self.within(&mut call, t)? {
                    return Ok(true);
                }
            }
            let Some(last) = taken.pop() else {
                return Ok(false);
            };
            placed.pop();
            next = last + 1;
        }
    }

    /// Those of the call that nothing is written of, but a fixed reference to
    /// one of its entities names: that very entity is meant.
    fn spoken_of(&self, all: &mut Vec<Placed<'a>>) -> Checked<()> {
        let mut at = 0;
        while let Some(p) = all.get(at).cloned() {
            at += 1;
            for f in p.facts {
                let Some(Some(FixedValue::Entity(role))) = self.fixed(p.role, &f.property) else {
                    continue;
                };
                let known = self.kind.entities.get_key_value(role);
                let (Some((role, declared)), Some(Value::Reference(id))) = (known, &f.value) else {
                    continue;
                };
                let room = declared.repeats || !all.iter().any(|x| x.role == role);
                if !room || all.iter().any(|x| x.id == *id) {
                    continue;
                }
                let there = door_2::used(self.frame.kernel, id)?.is_some();
                let new = is_new(declared, !there);
                if new && there {
                    continue;
                }
                all.push(Placed {
                    role,
                    declared,
                    id: id.clone(),
                    facts: Vec::new(),
                    new,
                    within: None,
                });
            }
        }
        Ok(())
    }

    /// Whether one of these does: each belonging, where those repeat, to the
    /// one its own fixed reference names, else to each in turn.
    fn within(&mut self, all: &mut [Placed<'a>], t: &Time) -> Checked<bool> {
        let of: Vec<Vec<Id>> = all.iter().map(|p| self.outer(p, all)).collect();
        let mut taken = vec![0; all.len()];
        for (p, of) in all.iter_mut().zip(&of) {
            p.within = of.first().cloned();
        }
        self.steps(all.len())?;
        loop {
            if self.fits(all, t)? {
                return Ok(true);
            }
            let mut at = all.len();
            loop {
                let Some(before) = at.checked_sub(1) else {
                    return Ok(false);
                };
                at = before;
                self.steps(1)?;
                let more = taken[at] + 1 < of[at].len();
                taken[at] = if more { taken[at] + 1 } else { 0 };
                all[at].within = of[at].get(taken[at]).cloned();
                if more {
                    break;
                }
            }
        }
    }

    /// Those one may belong to; none where that is not asked, or where
    /// nothing is written of any.
    fn outer(&self, p: &Placed<'a>, all: &[Placed<'a>]) -> Vec<Id> {
        let repeats = |o: &&str| self.kind.entities.get(*o).is_some_and(|e| e.repeats);
        let Some(outer) = p.declared.within.as_deref().filter(repeats) else {
            return Vec::new();
        };
        let named =
            p.facts
                .iter()
                .find_map(|f| match (self.fixed(p.role, &f.property), &f.value) {
                    (Some(Some(FixedValue::Entity(role))), Some(Value::Reference(id)))
                        if role == outer =>
                    {
                        Some(id.clone())
                    }
                    _ => None,
                });
        let each = || {
            let of = all.iter().filter(|x| x.role == outer);
            of.map(|x| x.id.clone()).collect()
        };
        named.map_or_else(each, |id| vec![id])
    }

    /// Whether this call records every fact written.
    fn fits(&mut self, all: &[Placed<'a>], t: &Time) -> Checked<bool> {
        self.steps(all.len())?;
        let mut call = Call {
            kind: String::new(),
            valid: Some(t.clone()),
            entities: BTreeMap::new(),
        };
        for p in all {
            let one = self.one(p, t)?;
            let of = call.entities.entry(p.role.to_owned()).or_default();
            of.push(one);
        }
        let records = match expand_some(self.frame, self.ids, self.kind, &call, self.who) {
            Ok(x) => x.facts,
            Err(Stop::Rejected(wrong)) => {
                self.keep(wrong);
                return Ok(false);
            }
            Err(stop) => return Err(stop),
        };
        // A call that states two values for one is no call (FACT-14).
        let mut two = Vec::new();
        one_value(self.frame, &records, &BTreeMap::new(), &mut two)?;
        if !two.is_empty() {
            self.keep(self.action.facts.iter().map(misplaced).collect());
            return Ok(false);
        }
        let mut wrong = Vec::new();
        let mut left: BTreeMap<&Id, Vec<&Fact>> = BTreeMap::new();
        for r in &records {
            left.entry(&r.entity).or_default().push(r);
        }
        for f in &self.action.facts {
            let of = left.entry(&f.entity).or_default();
            match of.iter().position(|r| same(r, f)) {
                Some(n) => {
                    of.swap_remove(n);
                }
                None => wrong.push(misplaced(f)),
            }
        }
        if wrong.is_empty() {
            return Ok(true);
        }
        self.keep(wrong);
        Ok(false)
    }

    fn keep(&mut self, wrong: Vec<Reason>) {
        if self.nearest.as_ref().is_none_or(|n| wrong.len() < n.len()) {
            self.nearest = Some(wrong);
        }
    }

    /// An entity of the call, with what its facts say each part gave.
    fn one(&self, p: &Placed<'a>, t: &Time) -> Checked<One> {
        let mut parts: BTreeMap<&'a String, Vec<&'a Fact>> = BTreeMap::new();
        for f in &p.facts {
            if self.records_fixed(p.role, f)?.is_some() {
                continue;
            }
            // One that may name any property is left to what no other names.
            for any in [false, true] {
                let part = self.kind.given.iter().find(|(name, g)| {
                    g.entity.as_deref() == Some(p.role)
                        && g.which_property.is_some() == any
                        && self.gives(g, p.new, f, parts.get(name).map_or(&[], Vec::as_slice))
                });
                if let Some((name, _)) = part {
                    parts.entry(name).or_default().push(f);
                    break;
                }
            }
        }
        let mut given = BTreeMap::new();
        for (name, facts) in parts {
            if let Some(g) = self.kind.given.get(name) {
                given.insert(name.clone(), self.part(g, &p.id, &facts, t)?);
            }
        }
        let stated = p.facts.iter().find(|f| f.property == TYPE);
        let stated = stated.and_then(|f| concept(&f.value)).filter(|_| p.new);
        let concept = match (stated, &p.declared.concept) {
            (Some(c), Some(of))
                if c != *of
                    && p.declared.narrower
                    && self.frame.is_a(std::slice::from_ref(&c), of)? =>
            {
                Some(c)
            }
            _ => None,
        };
        Ok(One {
            id: Some(p.id.clone()),
            new: p.new && p.declared.is == Some(EntityIs::ExistingOrNew),
            concept,
            within: p.within.clone(),
            given,
        })
    }

    /// Whether a part may have given this fact, beside those it has: what
    /// [`expand_some`] makes of it is asked after.
    fn gives(&self, g: &LinkedGiven, new: bool, f: &Fact, has: &[&Fact]) -> bool {
        // One value, or one for each fact.
        let room = g.many || g.which_property.is_some() || has.is_empty();
        let property = match (&g.property, g.which_property) {
            (Some(p), _) => *p == f.property,
            (None, Some(which)) => {
                let setting = door_10::is_setting(self.frame.graph, &self.frame.set, &f.property);
                f.property != TYPE
                    && has.iter().all(|h| h.property == f.property)
                    && setting.is_ok_and(|s| s == (which == Which::Setting))
            }
            (None, None) => false,
        };
        by_mode(g.mode, f.kind) && room && property && (new || !g.when_new)
    }

    /// What a part gave, for these facts of one property.
    fn part(&self, g: &LinkedGiven, entity: &Id, facts: &[&Fact], t: &Time) -> Checked<Part> {
        let property = &facts[0].property;
        let of = |f: &&Fact| match &f.target {
            Some(t) if f.value.is_none() => self.touched.get(t).and_then(|f| f.value.clone()),
            _ => f.value.clone(),
        };
        let ended = |f: &&&Fact| f.kind == FactKind::Ending;
        let mut values: Vec<Value> = Vec::new();
        let many = self.frame.property(property)?.is_some_and(|p| p.0.many);
        if g.mode.is_none() && many {
            // The whole of what holds from then on: what held, but for what
            // is ended, and what is stated.
            let gone: Vec<&Id> = facts.iter().filter_map(|f| f.target.as_ref()).collect();
            let held = self.frame.holds(entity, property, t, None)?;
            let stay = held.into_iter().filter(|h| !gone.contains(&&h.fact.id));
            values.extend(stay.filter_map(|h| h.fact.value));
            values.extend(facts.iter().filter(|f| !ended(f)).filter_map(of));
        } else {
            values.extend(facts.iter().filter_map(of));
        }
        let mut one_each: Vec<Value> = Vec::new();
        for v in values {
            if !one_each.contains(&v) {
                one_each.push(v);
            }
        }
        let first = one_each.first().cloned();
        Ok(match (&g.property, first) {
            (None, first) => Part::Of(property.clone(), first),
            (Some(_), Some(first)) if !g.many => Part::Value(first),
            (Some(_), _) => Part::List(one_each),
        })
    }
}

/// The kinds of fact that a part, or a fixed fact, of this mode records.
fn by_mode(mode: Option<Mode>, kind: FactKind) -> bool {
    use FactKind::{Correction, Ending, Replacement, Retraction, Statement};
    match mode {
        None => matches!(kind, Statement | Replacement | Ending),
        Some(Mode::Add) => kind == Statement,
        Some(Mode::End) => kind == Ending,
        Some(Mode::Retract) => kind == Retraction,
        Some(Mode::Correct) => kind == Correction,
    }
}

/// Whether one taken so is new; `typed`: a type is stated of it.
fn is_new(declared: &LinkedEntity, typed: bool) -> bool {
    match declared.is {
        Some(EntityIs::New) => true,
        Some(EntityIs::ExistingOrNew) => typed,
        _ => false,
    }
}

/// The same fact, but for its own identifier, and the version it names.
fn same(a: &Fact, b: &Fact) -> bool {
    a.kind == b.kind
        && a.entity == b.entity
        && a.property == b.property
        && a.valid == b.valid
        && a.value == b.value
        && a.target == b.target
}
