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
//! **No choice is final while another is left** ([`Ways`]): so the order in
//! which the facts are written says nothing.
//!
//! *Not asked:* whether that call would record more, as what its kind
//! requires and is not written. Examples of the kind `call` prove that.

use std::collections::{BTreeMap, BTreeSet};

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
    let mut many = BTreeSet::new();
    for p in action.facts.iter().map(|f| f.property.as_str()) {
        if !many.contains(p) && frame.property(p)?.is_some_and(|p| p.0.many) {
            many.insert(p);
        }
    }
    let (mut met, mut again) = (BTreeSet::new(), BTreeSet::new());
    for f in &action.facts {
        let says = (&f.entity, &f.property, &f.target, format!("{:?}", f.value));
        if !met.insert(says) {
            again.insert(&f.id);
        }
    }
    let mut search = Search {
        frame,
        ids,
        action,
        kind,
        who,
        touched: BTreeMap::new(),
        many,
        again,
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
    for t in search.times() {
        let mut all = Vec::new();
        for (id, facts) in &entities {
            let roles = search.roles(id, facts, &t)?;
            all.push((*id, facts.clone(), roles));
        }
        if search.place(&all, &t)? {
            return Ok(());
        }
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

/// An entity known to be this one of the kind, by a fact.
type Named<'a> = (&'a str, Id, &'a Fact);

/// What a kind fixes, beside a fact of the same property.
enum Fixes {
    /// Nothing of this sort.
    Nothing,
    /// This fact.
    This,
    /// Another value.
    Another,
    /// This one or another: the call says.
    MayBe,
}

/// The choices made for one call, each with how many there were, in the order
/// they are met; asked again, the same are given up to the last, which is the
/// next one.
#[derive(Default)]
struct Ways {
    taken: Vec<(usize, usize)>,
    met: usize,
}

impl Ways {
    /// Which of so many is taken here.
    fn pick(&mut self, of: usize) -> usize {
        if of < 2 {
            return 0;
        }
        self.met += 1;
        if self.met > self.taken.len() {
            self.taken.push((0, of));
        }
        self.taken[self.met - 1].0
    }

    /// Whether there is another way, to be gone through from the start.
    fn next(&mut self) -> bool {
        self.met = 0;
        while let Some((taken, of)) = self.taken.pop() {
            if taken + 1 < of {
                self.taken.push((taken + 1, of));
                return true;
            }
        }
        false
    }
}

struct Search<'a, 'i> {
    frame: &'a Frame<'a>,
    ids: &'i mut Ids,
    action: &'a Action,
    kind: &'a ActionKind,
    who: &'a Who<'a>,
    /// The facts replaced, ended, corrected, or retracted.
    touched: BTreeMap<Id, Fact>,
    /// Which properties of the facts written have many values.
    many: BTreeSet<&'a str>,
    /// Those that may say what one before them says, which a call records
    /// twice only where it is given twice.
    again: BTreeSet<&'a Id>,
    /// Those left.
    steps: usize,
    /// What the call that came nearest leaves unmet.
    nearest: Option<Vec<Reason>>,
}

impl<'a> Search<'a, '_> {
    /// The valid times the call could be of: the one stated; where every
    /// fact takes that of its target, the first at which all of those may
    /// hold, and that of recording, for a call that states none.
    fn times(&self) -> Vec<Time> {
        let own = |f: &&Fact| !matches!(f.kind, FactKind::Correction | FactKind::Retraction);
        if let Some(stated) = self.action.facts.iter().find(own) {
            return vec![stated.valid.clone()];
        }
        let begins = self.touched.values().map(|f| &f.valid);
        let latest = begins.max_by_key(|t| self.frame.seconds(t));
        let mut out: Vec<Time> = latest.into_iter().cloned().collect();
        out.push(self.frame.recorded.clone());
        out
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
        let types = self.frame.types(id, t, None)?;
        let mut most = 0;
        let mut out = Vec::new();
        let mut could = Vec::new();
        for (role, declared) in &self.kind.entities {
            let new = is_new(declared, there);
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
    /// **Only what is certain says no**: what cannot be told of one fact
    /// alone is left to the call.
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
                let many = self.many(&f.property);
                let mut given = self.kind.given.values();
                match self.fixes(role, f, many) {
                    Fixes::This | Fixes::MayBe => true,
                    Fixes::Another | Fixes::Nothing => given.any(|g| {
                        g.entity.as_deref() == Some(role) && self.gives(g, new, f, (&[], many))
                    }),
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

    /// Whether the property, one of the facts written, has many values.
    fn many(&self, property: &str) -> bool {
        self.many.contains(property)
    }

    /// What it is about: its value, or, where it only ends or retracts, that
    /// of the fact it touches.
    fn value<'f>(&'f self, f: &'f Fact) -> Option<&'f Value> {
        let touched = || self.touched.get(f.target.as_ref()?)?.value.as_ref();
        f.value.as_ref().or_else(touched)
    }

    /// What a fixed reference from one of these to one of those records:
    /// certainly that very one, being the only one, or that above it; or
    /// those of several that belong to it, if any. `None`: nothing ever.
    fn reaches(&self, from: &str, to: &str) -> Option<bool> {
        let entities = &self.kind.entities;
        let above = |role: &str, of: &str| {
            let up = |r: &&'a str| entities.get(*r)?.within.as_deref();
            let first = entities.get(role).and_then(|e| e.within.as_deref());
            let mut all = std::iter::successors(first, up).take(entities.len());
            all.any(|r| r == of)
        };
        let certain = above(from, to) || entities.get(to).is_some_and(|e| !e.repeats);
        (certain || above(to, from)).then_some(certain)
    }

    /// Whom the kind has this fact refer to: one it names so, and which.
    fn refers<'f>(&'f self, role: &str, f: &'f Fact, many: bool) -> Option<(&'a str, &'f Id)> {
        let fixed = self.kind.fixed.get(role)?.get(&f.property)?;
        match (&fixed.value, self.value(f)) {
            (Some(FixedValue::Entity(of)), Some(Value::Reference(id)))
                if by_mode(fixed.mode, f.kind, many) && self.reaches(role, of).is_some() =>
            {
                Some((of, id))
            }
            _ => None,
        }
    }

    /// What the kind fixes of this fact's property, beside the fact.
    fn fixes(&self, role: &str, f: &Fact, many: bool) -> Fixes {
        let of = self.kind.fixed.get(role).and_then(|of| of.get(&f.property));
        let Some(fixed) = of.filter(|of| by_mode(of.mode, f.kind, many)) else {
            return Fixes::Nothing;
        };
        let value = self.value(f);
        let is = |id: &Id| value == Some(&Value::Reference(id.clone()));
        let this = match (value, &fixed.value) {
            (_, Some(FixedValue::Entity(of))) if self.reaches(role, of).is_none() => {
                return Fixes::Nothing;
            }
            // Which one it touches, or names, is asked of the call.
            (None, _) | (_, None | Some(FixedValue::Entity(_))) => return Fixes::MayBe,
            (Some(v), Some(FixedValue::Value(of))) => held(of).as_ref() == Some(v),
            (_, Some(FixedValue::Actor)) => is(self.who.actor),
            (_, Some(FixedValue::Responsible)) => is(self.who.approver.unwrap_or(self.who.actor)),
        };
        if this { Fixes::This } else { Fixes::Another }
    }

    /// One taken as this, and those that it names so for certain: by the
    /// reference the kind fixes to it alone, where its property has one value.
    /// Each with the fact that says so.
    fn names(&self, role: &'a str, id: &Id, facts: &[&'a Fact]) -> Vec<Named<'a>> {
        let mut out = vec![(role, id.clone(), facts[0])];
        for f in facts {
            let many = self.many(&f.property);
            if let Some((of, id)) = self.refers(role, f, many)
                && !many
                && self.reaches(role, of) == Some(true)
            {
                out.push((of, id.clone(), f));
            }
        }
        out
    }

    /// The first of these that says otherwise than those before: that
    /// another is the only one of its sort, or that one is of two.
    fn clash(&self, of: &[Named<'a>], before: &[Named<'a>]) -> Option<&'a Fact> {
        let only = |role: &str| self.kind.entities.get(role).is_some_and(|e| !e.repeats);
        let otherwise = |a: &Named<'_>, b: &Named<'_>| match a.0 == b.0 {
            true => a.1 != b.1 && only(a.0),
            false => a.1 == b.1,
        };
        let one = |n: &&Named<'a>| before.iter().any(|b| otherwise(n, b));
        of.iter().find(one).map(|n| n.2)
    }

    /// Whether one of the calls does: each entity taken as each of what it
    /// could be, the last first. Not by calling itself: an action may have
    /// more entities than a thread has room.
    fn place(&mut self, all: &[Written<'a>], t: &Time) -> Checked<bool> {
        let mut placed: Vec<Placed<'a>> = Vec::new();
        // Which of its roles each was taken as, and the next to try; what is
        // known by then of who is what, and how much of it before each.
        let (mut taken, mut next) = (Vec::new(), 0);
        let mut known: Vec<Named<'a>> = Vec::new();
        loop {
            if let Some((id, facts, roles)) = all.get(placed.len()) {
                let mut wrong = None;
                let mut found = None;
                for (n, (role, new)) in roles.iter().enumerate().skip(next) {
                    let names = self.names(role, id, facts);
                    match self.clash(&names, &known) {
                        Some(f) => wrong = wrong.or(Some(f)),
                        None => {
                            found = Some((n, *role, *new, names));
                            break;
                        }
                    }
                }
                if let Some((n, role, new, names)) = found
                    && let Some(declared) = self.kind.entities.get(role)
                {
                    self.steps(1)?;
                    placed.push(Placed {
                        role,
                        declared,
                        id: (*id).clone(),
                        facts: facts.clone(),
                        new,
                        within: None,
                    });
                    taken.push((n, known.len()));
                    for (role, id, f) in names {
                        if !known.iter().any(|k| k.0 == role && k.1 == id) {
                            known.push((role, id, f));
                        }
                    }
                    next = 0;
                    continue;
                }
                if next == 0 {
                    self.keep(vec![misplaced(wrong.unwrap_or(facts[0]))]);
                }
            } else {
                let mut ways = Ways::default();
                loop {
                    let mut call = placed.clone();
                    self.spoken_of(&mut call, &mut ways)?;
                    self.within(&mut call, &mut ways);
                    if self.fits(&call, &mut ways, t)? {
                        return Ok(true);
                    }
                    if !ways.next() {
                        break;
                    }
                }
            }
            let Some((last, before)) = taken.pop() else {
                return Ok(false);
            };
            placed.pop();
            known.truncate(before);
            next = last + 1;
        }
    }

    /// Those of the call that nothing is written of, but a fixed reference to
    /// one of its entities names: that very entity is meant, unless a part
    /// may have given the same. What is certain goes first.
    fn spoken_of(&self, all: &mut Vec<Placed<'a>>, ways: &mut Ways) -> Checked<()> {
        let mut certain = Vec::new();
        let mut maybe = Vec::new();
        for p in all.iter() {
            for f in &p.facts {
                let many = self.many(&f.property);
                let Some((role, id)) = self.refers(p.role, f, many) else {
                    continue;
                };
                // Of one value there is no other, by whatever it is given.
                let one = !many && self.reaches(p.role, role) == Some(true);
                if !one && !self.parts(p.role, (p.new, many), f, &[]).is_empty() {
                    maybe.push((role, id.clone()));
                } else {
                    certain.push((role, id.clone()));
                }
            }
        }
        let sure = certain.len();
        for (n, (role, id)) in certain.into_iter().chain(maybe).enumerate() {
            let Some(declared) = self.kind.entities.get(role) else {
                continue;
            };
            let room = declared.repeats || !all.iter().any(|x| x.role == role);
            if !room || all.iter().any(|x| x.id == id) {
                continue;
            }
            let there = door_2::used(self.frame.kernel, &id)?.is_some();
            let new = is_new(declared, there);
            if new && there || n >= sure && ways.pick(2) == 1 {
                continue;
            }
            all.push(Placed {
                role,
                declared,
                id,
                facts: Vec::new(),
                new,
                within: None,
            });
        }
        Ok(())
    }

    /// Each belongs, where those repeat, to the one its own fixed reference
    /// names, else to any; to none, where nothing is written of any.
    fn within(&self, all: &mut [Placed<'a>], ways: &mut Ways) {
        for n in 0..all.len() {
            let p = &all[n];
            let repeats = |o: &&str| self.kind.entities.get(*o).is_some_and(|e| e.repeats);
            let Some(outer) = p.declared.within.as_deref().filter(repeats) else {
                continue;
            };
            let of = |f: &&'a Fact| self.refers(p.role, f, self.many(&f.property));
            let mut refers = p.facts.iter().filter_map(of);
            let named = refers.find(|r| r.0 == outer).map(|r| r.1.clone());
            all[n].within = match named {
                Some(id) => Some(id),
                None => {
                    let of = || all.iter().filter(|x| x.role == outer);
                    let which = ways.pick(of().count());
                    of().nth(which).map(|x| x.id.clone())
                }
            };
        }
    }

    /// Whether this call records every fact written.
    fn fits(&mut self, all: &[Placed<'a>], ways: &mut Ways, t: &Time) -> Checked<bool> {
        self.steps(all.len())?;
        let mut call = Call {
            kind: String::new(),
            valid: Some(t.clone()),
            entities: BTreeMap::new(),
        };
        for p in all {
            let one = self.one(p, all, ways, t)?;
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

    /// The parts that may have given this fact, but for those just like one of
    /// them; what may name any property last, for what no other names.
    /// `has`: what each was given already.
    fn parts(
        &self,
        role: &str,
        (new, many): (bool, bool),
        f: &Fact,
        has: &[(&'a String, Vec<&'a Fact>)],
    ) -> Vec<&'a String> {
        let mut out: Vec<(&'a String, &'a LinkedGiven)> = Vec::new();
        for (name, g) in &self.kind.given {
            let has = has.iter().find(|h| h.0 == name);
            let has = has.map_or(&[][..], |h| h.1.as_slice());
            let alike = |o: &LinkedGiven| (o.mode, o.many, o.which_property.is_some());
            if g.entity.as_deref() == Some(role)
                && self.gives(g, new, f, (has, many))
                && !out.iter().any(|o| alike(o.1) == alike(g))
            {
                out.push((name, g));
            }
        }
        out.sort_by_key(|(_, g)| g.which_property.is_some());
        out.into_iter().map(|(name, _)| name).collect()
    }

    /// An entity of the call, with what its facts say each part gave.
    fn one(&self, p: &Placed<'a>, all: &[Placed<'a>], ways: &mut Ways, t: &Time) -> Checked<One> {
        let mut parts: Vec<(&'a String, Vec<&'a Fact>)> = Vec::new();
        for f in &p.facts {
            let many = self.many(&f.property);
            // The kind records it by itself: for certain, but for one of
            // several entities, of which it takes those that belong to this.
            let there = |role: &str, id: &Id| all.iter().any(|x| x.role == role && x.id == *id);
            let own = !self.again.contains(&f.id);
            let maybe = match (self.fixes(p.role, f, many), self.refers(p.role, f, many)) {
                (Fixes::This, _) | (Fixes::MayBe, None) if own => continue,
                (Fixes::MayBe, Some((role, id))) if own => {
                    let sure = self.reaches(p.role, role) == Some(true);
                    if sure && (!many || there(role, id)) {
                        continue;
                    }
                    there(role, id)
                }
                _ => false,
            };
            let parts_of = self.parts(p.role, (p.new, many), f, &parts);
            let mut of: Vec<Option<&String>> = maybe.then_some(None).into_iter().collect();
            of.extend(parts_of.into_iter().map(Some));
            let Some(name) = of.get(ways.pick(of.len())).copied().flatten() else {
                continue;
            };
            match parts.iter_mut().find(|has| has.0 == name) {
                Some(has) => has.1.push(f),
                None => parts.push((name, vec![f])),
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
    fn gives(&self, g: &LinkedGiven, new: bool, f: &Fact, (has, many): (&[&Fact], bool)) -> bool {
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
        let twice = self.again.contains(&f.id) && has.iter().any(|h| same(h, f));
        by_mode(g.mode, f.kind, many) && room && !twice && property && (new || !g.when_new)
    }

    /// What a part gave, for these facts of one property.
    fn part(&self, g: &LinkedGiven, entity: &Id, facts: &[&Fact], t: &Time) -> Checked<Part> {
        let property = &facts[0].property;
        let of = |f: &&Fact| self.value(f).cloned();
        let ended = |f: &&&Fact| f.kind == FactKind::Ending;
        let mut values: Vec<Value> = Vec::new();
        let many = self.many(property);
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

/// Whether a part, or a fixed fact, of this mode may record a fact of this
/// kind, of a property with `many` values or one.
fn by_mode(mode: Option<Mode>, kind: FactKind, many: bool) -> bool {
    use FactKind::{Correction, Ending, Replacement, Retraction, Statement};
    match mode {
        None if many => matches!(kind, Statement | Ending),
        None => matches!(kind, Statement | Replacement),
        Some(Mode::Add) => kind == Statement,
        Some(Mode::End) => kind == Ending,
        Some(Mode::Retract) => kind == Retraction,
        Some(Mode::Correct) => kind == Correction,
    }
}

/// Whether one taken so is new; `there`: it was there before.
fn is_new(declared: &LinkedEntity, there: bool) -> bool {
    match declared.is {
        Some(EntityIs::New) => true,
        Some(EntityIs::ExistingOrNew) => !there,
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
