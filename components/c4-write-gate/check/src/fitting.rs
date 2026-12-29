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
use crate::ids::Ids;
use crate::sent::{Call, One, Part};
use crate::state::{Frame, TYPE, concept};

/// The most calls tried of one action. Only a kind with many entities alike
/// has more; what is not found within them does not fit.
const TRIED: usize = 1000;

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
        tried: 0,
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
    let mut all = Vec::new();
    for (id, facts) in entities {
        let roles = search.roles(id, &facts)?;
        all.push((id, facts, roles));
    }
    let t = search.time();
    if search.place(&all, &mut Vec::new(), &t)? {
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
    tried: usize,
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

    /// What an entity could be of the kind: those with a place for the most
    /// of its facts.
    fn roles(&self, id: &Id, facts: &[&Fact]) -> Checked<Vec<(&'a str, bool)>> {
        let there = door_2::used(self.frame.kernel, id)?.is_some();
        let typed = facts.iter().any(|f| f.property == TYPE);
        let mut most = 0;
        let mut out = Vec::new();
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
        }
        Ok(out)
    }

    fn fixed(&self, role: &str, property: &str) -> Option<&'a Option<FixedValue>> {
        let of = self.kind.fixed.get(role)?;
        of.get(property).map(|f| &f.value)
    }

    /// Whether one of the calls does, with those left taken as each of what
    /// they could be.
    fn place(
        &mut self,
        left: &[Written<'a>],
        placed: &mut Vec<Placed<'a>>,
        t: &Time,
    ) -> Checked<bool> {
        let Some(((id, facts, roles), left)) = left.split_first() else {
            let mut all = placed.clone();
            self.spoken_of(&mut all)?;
            return self.within(0, &mut all, t);
        };
        let mut one_too_many = true;
        for (role, new) in roles {
            let Some(declared) = self.kind.entities.get(*role) else {
                continue;
            };
            if !declared.repeats && placed.iter().any(|p| p.role == *role) {
                continue;
            }
            one_too_many = false;
            placed.push(Placed {
                role,
                declared,
                id: (*id).clone(),
                facts: facts.clone(),
                new: *new,
                within: None,
            });
            if self.place(left, placed, t)? {
                return Ok(true);
            }
            placed.pop();
        }
        if one_too_many {
            self.keep(vec![misplaced(facts[0])]);
        }
        Ok(false)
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

    /// Which one each belongs to, where those repeat: the one its own fixed
    /// reference names, else each in turn.
    fn within(&mut self, at: usize, all: &mut Vec<Placed<'a>>, t: &Time) -> Checked<bool> {
        let Some(p) = all.get(at) else {
            return self.fits(all, t);
        };
        let outer = p.declared.within.as_deref();
        let repeats = |o: &&str| self.kind.entities.get(*o).is_some_and(|e| e.repeats);
        let Some(outer) = outer.filter(repeats) else {
            return self.within(at + 1, all, t);
        };
        let named = p
            .facts
            .iter()
            .find_map(|f| match self.fixed(p.role, &f.property) {
                Some(Some(FixedValue::Entity(role))) if role == outer => match &f.value {
                    Some(Value::Reference(id)) => Some(id.clone()),
                    _ => None,
                },
                _ => None,
            });
        let of: Vec<Id> = match named {
            Some(id) => vec![id],
            None => {
                let of = all.iter().filter(|x| x.role == outer);
                of.map(|x| x.id.clone()).collect()
            }
        };
        if of.is_empty() {
            // One that nothing is written of.
            return self.within(at + 1, all, t);
        }
        for id in of {
            all[at].within = Some(id);
            if self.within(at + 1, all, t)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether this call records every fact written.
    fn fits(&mut self, all: &[Placed<'a>], t: &Time) -> Checked<bool> {
        if self.tried >= TRIED {
            return Ok(false);
        }
        self.tried += 1;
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
        let mut records = match expand_some(self.frame, self.ids, self.kind, &call, self.who) {
            Ok(x) => x.facts,
            Err(Stop::Rejected(wrong)) => {
                self.keep(wrong);
                return Ok(false);
            }
            Err(stop) => return Err(stop),
        };
        let mut wrong = Vec::new();
        for f in &self.action.facts {
            match records.iter().position(|r| same(r, f)) {
                Some(n) => {
                    records.swap_remove(n);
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
        // One that may name any property is left to what no other names.
        let named = |f: &&&Fact| self.fixed(p.role, &f.property).is_none();
        let (free, fixed): (Vec<&Fact>, Vec<&Fact>) = p.facts.iter().partition(named);
        for f in free.into_iter().chain(fixed) {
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
        use FactKind::{Correction, Ending, Replacement, Retraction, Statement};
        let by_mode = match g.mode {
            None => matches!(f.kind, Statement | Replacement | Ending),
            Some(Mode::Add) => f.kind == Statement,
            Some(Mode::End) => f.kind == Ending,
            Some(Mode::Retract) => f.kind == Retraction,
            Some(Mode::Correct) => f.kind == Correction,
        };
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
        by_mode && property && (new || !g.when_new)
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
    let of = |f: &Fact| {
        (
            f.kind,
            f.entity.clone(),
            f.property.clone(),
            f.valid.clone(),
        )
    };
    of(a) == of(b) && a.value == b.value && a.target == b.target
}
