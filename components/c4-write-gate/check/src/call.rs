//! **From a call to facts** (D-159): which facts a call records is fixed by
//! its kind's declaration, the call, and what is in force at the action's
//! place in the order. The kind judges nothing; a call that does not fit it,
//! or the state it meets, is refused (`action_not_fitting_kind`).
//!
//! | Mode | A property with one value | With many |
//! |---|---|---|
//! | set | A statement, or a replacement of the value in force | What is not in the list ends, what is new is stated |
//! | `add` | — | A statement, refused if in force already |
//! | `end`, `retract` | Of the value in force | Of each value given; a fixed fact without one, of all |
//! | `correct` | Of the value in force | — |

use std::collections::{BTreeMap, BTreeSet};

use kernel::{Fact, FactKind, Holding, Id, Time, Value};
use model_store::door_8::{ActionKind, EntityIs, FixedValue, LinkedEntity, Mode, Which};
use model_store::{door_8, door_10};

use crate::answer::{Checked, Code, Reason, Source, Stop, fault};
use crate::ids::Ids;
use crate::sent::{Call, One, Part};
use crate::state::{Frame, TYPE, held};
use crate::words::{self, Says};

const NOT_AS_ASKED: &str = "not given as this part is";

/// Who a fixed fact may speak of.
pub struct Who<'a> {
    pub actor: &'a Id,
    pub approver: Option<&'a Id>,
    pub reason: bool,
}

pub struct Expanded {
    pub facts: Vec<Fact>,
    /// The entities created, by their name in the kind.
    pub new: Vec<(String, Id)>,
}

pub(crate) fn misfit(part: &str, why: impl Into<String>) -> Reason {
    Reason::new(Source::Code(Code::ActionNotFittingKind), 3, why).part(part)
}

/// The most facts one action holds (C6, limits). A door counts them before
/// they are sent here; this is the gate's own count, **of a call alone**,
/// which is gone through many times before it is facts. Facts sent as written
/// are counted by the door, and not again.
const MOST: usize = 10_000;

/// **How many a call gives is judged before any of them is** — looked up,
/// compared, or given an identifier — so that a call of a third of a million
/// where one may stand costs no more than counting them, while the kernel is
/// held for writing. It rests on the call and its kind alone, so that whoever
/// may try is told it, and nothing recorded with it.
pub(crate) fn counted(frame: &Frame<'_>, call: &Call) -> Checked<()> {
    let kind = door_8::kind(frame.graph, &frame.set, &call.kind)?;
    let (mut wrong, mut all) = (Vec::new(), 0_usize);
    for (role, ones) in &call.entities {
        // One of nothing is gone through too.
        all += ones.len().max(1);
        for (_, part) in ones.iter().flat_map(|one| &one.given) {
            all += match part {
                Part::List(of) => of.len().max(1),
                Part::Value(_) | Part::Of(..) => 1,
            };
        }
        let Some(kind) = &kind else { continue };
        if kind.entities.get(role).is_some_and(|e| !e.repeats) && ones.len() > 1 {
            let why = format!("given {} times, not once", ones.len());
            wrong.push(misfit(role, why));
            continue;
        }
        let one_value = |part: &str| kind.given.get(part).is_some_and(|g| !g.many);
        let listed: BTreeSet<&String> = ones
            .iter()
            .flat_map(|one| &one.given)
            .filter(|(part, of)| matches!(of, Part::List(_)) && one_value(part))
            .map(|(part, _)| part)
            .collect();
        wrong.extend(listed.into_iter().map(|part| misfit(part, NOT_AS_ASKED)));
    }
    if wrong.is_empty() && all > MOST {
        let why = format!("it holds {all} parts, where an action holds at most {MOST} facts");
        wrong.push(misfit(&call.kind, why));
    }
    match wrong.is_empty() {
        true => Ok(()),
        false => Err(Stop::Rejected(wrong)),
    }
}

/// One entity of the call, with its identifier.
struct Instance<'a> {
    role: &'a str,
    declared: &'a LinkedEntity,
    id: Id,
    one: &'a One,
    new: bool,
    parent: Option<Id>,
}

struct Expansion<'a> {
    frame: &'a Frame<'a>,
    ids: &'a mut Ids,
    t: Time,
    facts: Vec<Fact>,
    wrong: Vec<Reason>,
    /// Everything it gives is known, so that what is not given is lacking.
    whole: bool,
}

pub fn expand(
    frame: &Frame<'_>,
    ids: &mut Ids,
    kind: &ActionKind,
    call: &Call,
    who: &Who<'_>,
) -> Checked<Expanded> {
    expanded(frame, ids, kind, (call, true), who)
}

/// The same of a call of which only a part is known, made of the facts of an
/// example (F-69): what the kind requires and is not given is left open.
pub(crate) fn expand_some(
    frame: &Frame<'_>,
    ids: &mut Ids,
    kind: &ActionKind,
    call: &Call,
    who: &Who<'_>,
) -> Checked<Expanded> {
    expanded(frame, ids, kind, (call, false), who)
}

fn expanded(
    frame: &Frame<'_>,
    ids: &mut Ids,
    kind: &ActionKind,
    (call, whole): (&Call, bool),
    who: &Who<'_>,
) -> Checked<Expanded> {
    if kind.as_written {
        let why = "its facts are given as written; it is not called with parts";
        return Err(Stop::Rejected(vec![misfit(&call.kind, why)]));
    }
    counted(frame, call)?;
    let mut x = Expansion {
        frame,
        ids,
        t: call.valid.clone().unwrap_or_else(|| frame.recorded.clone()),
        facts: Vec::new(),
        wrong: Vec::new(),
        whole,
    };
    if kind.reason_required && !who.reason {
        x.wrong.push(misfit("reason", words::REASON));
    }
    for name in call.entities.keys() {
        if !kind.entities.contains_key(name) {
            x.wrong.push(misfit(name, "not an entity of this kind"));
        }
    }
    let instances = x.instances(kind, call)?;
    for i in &instances {
        x.one(kind, i, &instances, who)?;
    }
    if whole && x.wrong.is_empty() && x.facts.is_empty() {
        x.wrong.push(misfit(&call.kind, words::NOTHING_GIVEN));
    }
    if !x.wrong.is_empty() {
        return Err(Stop::Rejected(x.wrong));
    }
    let new = instances.iter().filter(|i| i.new);
    Ok(Expanded {
        new: new.map(|i| (i.role.to_owned(), i.id.clone())).collect(),
        facts: x.facts,
    })
}

impl Expansion<'_> {
    fn wrong(&mut self, part: &str, why: impl Into<String>) {
        self.wrong.push(misfit(part, why));
    }

    /// `about`: the address of the property, or the concept, it is about.
    fn says(&mut self, part: &str, says: Says, about: &str) -> Checked<()> {
        let label = self.frame.label(about)?;
        self.wrong(part, says.of(&label));
        Ok(())
    }

    /// That it does not say whom it is about: by the concept it must be of,
    /// where its kind names one.
    fn which(&mut self, i: &LinkedEntity, role: &str) -> Checked<()> {
        match &i.concept {
            Some(concept) => self.says(role, Says::Needed, concept),
            None => {
                self.wrong(role, Says::Needed.of("what this is about"));
                Ok(())
            }
        }
    }

    /// **A setting has one way to change, "change a setting"** (C2, settings,
    /// point 5; F-13, point 9): never a part, or a fixed fact, of another
    /// kind that names it on its card. Whether it is refused.
    fn setting(&mut self, part: &str, property: &str) -> Checked<bool> {
        let setting = door_10::is_setting(self.frame.graph, &self.frame.set, property)?;
        if setting {
            self.says(part, Says::Setting, property)?;
        }
        Ok(setting)
    }

    fn fresh(&mut self) -> Checked<Id> {
        self.ids.fresh().map_err(fault)
    }

    /// Every entity given, with its identifier, and the one it belongs to.
    fn instances<'a>(
        &mut self,
        kind: &'a ActionKind,
        call: &'a Call,
    ) -> Checked<Vec<Instance<'a>>> {
        let mut out: Vec<Instance<'a>> = Vec::new();
        let mut seen: BTreeSet<Id> = BTreeSet::new();
        // A name not given stands for one new entity with nothing given.
        static NOTHING: One = One {
            id: None,
            new: false,
            concept: None,
            within: None,
            given: BTreeMap::new(),
        };
        for (role, declared) in &kind.entities {
            let given = call.entities.get(role).map(Vec::as_slice);
            let always = declared.is == Some(EntityIs::New) && !declared.repeats;
            let given: Vec<&One> = match given {
                Some(given) => given.iter().collect(),
                None if always => vec![&NOTHING],
                None => Vec::new(),
            };
            let lacking = given.is_empty() && !self.whole;
            if !declared.repeats && given.is_empty() && !lacking {
                self.which(declared, role)?;
            }
            for one in given {
                let new = declared.is == Some(EntityIs::New) || one.new;
                if one.new && declared.is != Some(EntityIs::ExistingOrNew) {
                    self.wrong(role, "only one that may be found or created says it is new");
                }
                let id = match &one.id {
                    Some(id) => id.clone(),
                    None if new => self.fresh()?,
                    None => {
                        self.which(declared, role)?;
                        continue;
                    }
                };
                if !seen.insert(id.clone()) {
                    self.wrong(role, words::TWICE);
                }
                out.push(Instance {
                    role,
                    declared,
                    id,
                    one,
                    new,
                    parent: None,
                });
            }
        }
        let placed: Vec<(String, Id)> = out
            .iter()
            .map(|i| (i.role.to_owned(), i.id.clone()))
            .collect();
        let is = |role: &str, id: &Id| placed.iter().any(|p| p.0 == role && p.1 == *id);
        for i in &mut out {
            let outer = i.declared.within.as_deref();
            let repeats = outer.is_some_and(|o| kind.entities.get(o).is_some_and(|e| e.repeats));
            match (outer, &i.one.within) {
                (Some(outer), Some(id)) if repeats && is(outer, id) => i.parent = Some(id.clone()),
                (Some(_), None) if repeats && !self.whole => {}
                (Some(outer), _) if repeats => {
                    self.wrong(
                        i.role,
                        format!("it does not say which {outer} it is within"),
                    );
                }
                (_, Some(_)) => self.wrong(i.role, "what it is within is not asked"),
                (Some(outer), None) => {
                    let only = placed.iter().find(|p| p.0 == outer);
                    i.parent = only.map(|p| p.1.clone());
                }
                (None, None) => {}
            }
        }
        Ok(out)
    }

    fn one(
        &mut self,
        kind: &ActionKind,
        i: &Instance<'_>,
        all: &[Instance<'_>],
        who: &Who<'_>,
    ) -> Checked<()> {
        self.concept(i)?;
        for (name, part) in &i.one.given {
            let Some(g) = kind.given.get(name) else {
                self.wrong(name, "not a part of this kind");
                continue;
            };
            if g.entity.as_deref() != Some(i.role) {
                self.wrong(name, format!("not a part of {}", i.role));
                continue;
            }
            if g.when_new && !i.new {
                self.wrong(name, "given only where its entity is created");
                continue;
            }
            match (part, &g.property, g.which_property) {
                (Part::Of(property, value), None, Some(which)) => {
                    let setting = door_10::is_setting(self.frame.graph, &self.frame.set, property)?;
                    // A setting has one way to change (F-13, point 9).
                    if setting != (which == Which::Setting) {
                        let says = match setting {
                            true => Says::Setting,
                            false => Says::NoSetting,
                        };
                        self.says(name, says, property)?;
                        continue;
                    }
                    let values: Vec<Value> = value.iter().cloned().collect();
                    let listed = g.mode.is_none() && self.many(property)?.unwrap_or(false);
                    self.record(i, property, &values, listed, g.mode, name)?;
                }
                (_, Some(p), _) if self.setting(name, p)? => {}
                (Part::Value(v), Some(p), _) if !g.many => {
                    self.record(i, p, std::slice::from_ref(v), false, g.mode, name)?;
                }
                (Part::List(of), Some(p), _) if g.many => {
                    if of.iter().enumerate().any(|(n, v)| of[..n].contains(v)) {
                        self.wrong(name, "a value is in the list twice");
                        continue;
                    }
                    self.record(i, p, of, true, g.mode, name)?;
                }
                _ => self.wrong(name, NOT_AS_ASKED),
            }
        }
        for (name, g) in &kind.given {
            let asked = self.whole && g.required && (!g.when_new || i.new);
            if g.entity.as_deref() == Some(i.role) && asked && !i.one.given.contains_key(name) {
                match &g.property {
                    Some(property) => self.says(name, Says::Needed, property)?,
                    None => self.wrong(name, Says::Needed.of("the value")),
                }
            }
        }
        for (property, f) in kind.fixed.get(i.role).into_iter().flatten() {
            if self.setting(property, property)? {
                continue;
            }
            let values: Vec<Option<Value>> = match &f.value {
                None => vec![None],
                Some(FixedValue::Value(v)) => match held(v) {
                    Some(v) => vec![Some(v)],
                    None => return Err(fault(format!("{property}: a fixed value of no fact"))),
                },
                Some(FixedValue::Actor) => vec![Some(Value::Reference(who.actor.clone()))],
                Some(FixedValue::Responsible) => {
                    let of = who.approver.unwrap_or(who.actor);
                    vec![Some(Value::Reference(of.clone()))]
                }
                Some(FixedValue::Entity(role)) => related(i, role, all)
                    .into_iter()
                    .map(|id| Some(Value::Reference(id)))
                    .collect(),
            };
            for v in values {
                let v: Vec<Value> = v.into_iter().collect();
                self.record(i, property, &v, false, f.mode, property)?;
            }
        }
        Ok(())
    }

    /// The type of a new entity is stated; one that exists is of the concept
    /// declared. **One that is nothing at all is not judged here**: what
    /// refers to it, or is said of it, is refused at stage 4 (D-207).
    fn concept(&mut self, i: &Instance<'_>) -> Checked<()> {
        let declared = i.declared.concept.as_deref();
        if !i.new {
            if i.one.concept.is_some() {
                self.wrong(i.role, "only a new one names its concept");
            }
            let types = self.frame.types(&i.id, &self.t, None)?;
            if let Some(of) = declared
                && !types.is_empty()
                && !self.frame.is_a(&types, of)?
            {
                self.says(i.role, Says::OfAnother, of)?;
            }
            return Ok(());
        }
        let Some(declared) = declared else {
            self.wrong(i.role, "a new one needs a concept");
            return Ok(());
        };
        let concept = match &i.one.concept {
            None => declared,
            Some(c) if !i.declared.narrower => {
                self.wrong(i.role, format!("it is always of {declared}, not of {c}"));
                return Ok(());
            }
            Some(c) => {
                if !self.frame.is_a(std::slice::from_ref(c), declared)? {
                    self.wrong(i.role, format!("{c} is not below {declared}"));
                }
                c
            }
        };
        let value = Value::Choice(concept.to_owned());
        self.store(&i.id, TYPE, Some(value), FactKind::Statement, None)
    }

    fn many(&self, property: &str) -> Checked<Option<bool>> {
        Ok(self.frame.property(property)?.map(|p| p.0.many))
    }

    fn store(
        &mut self,
        entity: &Id,
        property: &str,
        value: Option<Value>,
        kind: FactKind,
        target: Option<&Holding>,
    ) -> Checked<()> {
        // A correction and a retraction take the valid time of their target.
        let valid = match (kind, target) {
            (FactKind::Correction | FactKind::Retraction, Some(t)) => t.fact.valid.clone(),
            _ => self.t.clone(),
        };
        let id = self.fresh()?;
        self.facts.push(Fact {
            id,
            entity: entity.clone(),
            property: property.to_owned(),
            value,
            valid,
            kind,
            target: target.map(|t| t.fact.id.clone()),
            version: String::new(),
        });
        Ok(())
    }

    /// One part, or one fixed fact, by its mode. `listed`: the values are the
    /// whole of what holds from now on.
    fn record(
        &mut self,
        i: &Instance<'_>,
        property: &str,
        values: &[Value],
        listed: bool,
        mode: Option<Mode>,
        part: &str,
    ) -> Checked<()> {
        let e = &i.id;
        let Some(many) = self.many(property)? else {
            if property == TYPE {
                self.wrong(part, words::SAID_ONCE);
                return Ok(());
            }
            return self.says(part, Says::NotRecorded, property);
        };
        // A new entity has nothing in force, unless its identifier is used
        // already, which stage 2 refuses (FACT-5).
        let current = match i.new {
            true => Vec::new(),
            false => self.frame.holds(e, property, &self.t, None)?,
        };
        let has = |v: &Value| {
            let same = |h: &&Holding| h.fact.value.as_ref() == Some(v);
            current.iter().find(same)
        };
        if !many {
            let value = values.first().cloned();
            return match (mode, value, current.first()) {
                (_, None, _) if matches!(mode, None | Some(Mode::Correct)) => {
                    self.says(part, Says::Needed, property)
                }
                (None, v, None) => self.store(e, property, v, FactKind::Statement, None),
                (None, v, now) => self.store(e, property, v, FactKind::Replacement, now),
                (Some(Mode::Add), ..) => {
                    self.wrong(part, "a value is added only to a property with many");
                    Ok(())
                }
                (Some(_), _, None) => self.says(part, Says::Nothing, property),
                (Some(Mode::Correct), v, now) => {
                    self.store(e, property, v, FactKind::Correction, now)
                }
                // The value in force is the one meant; named, it is that one.
                (Some(_), Some(v), Some(_)) if has(&v).is_none() => {
                    self.says(part, Says::NotNow, property)
                }
                (Some(Mode::End), _, now) => self.store(e, property, None, FactKind::Ending, now),
                (Some(Mode::Retract), _, now) => {
                    self.store(e, property, None, FactKind::Retraction, now)
                }
            };
        }
        match mode {
            None if !listed => self.wrong(part, "a property with many values takes a list"),
            None => {
                for h in &current {
                    let stays = |v: &Value| h.fact.value.as_ref() == Some(v);
                    if !values.iter().any(stays) {
                        self.store(e, property, None, FactKind::Ending, Some(h))?;
                    }
                }
                for v in values {
                    if has(v).is_none() {
                        self.store(e, property, Some(v.clone()), FactKind::Statement, None)?;
                    }
                }
            }
            Some(Mode::Add) => {
                for v in values {
                    if has(v).is_some() {
                        self.says(part, Says::Already, property)?;
                    } else {
                        self.store(e, property, Some(v.clone()), FactKind::Statement, None)?;
                    }
                }
                if values.is_empty() {
                    self.says(part, Says::Needed, property)?;
                }
            }
            Some(Mode::Correct) => {
                self.says(part, Says::OneOfMany, property)?;
            }
            Some(mode) => {
                let kind = match mode {
                    Mode::End => FactKind::Ending,
                    _ => FactKind::Retraction,
                };
                let of = |h: &&Holding| {
                    let is = |v: &Value| h.fact.value.as_ref() == Some(v);
                    values.is_empty() || values.iter().any(is)
                };
                let targets: Vec<&Holding> = current.iter().filter(of).collect();
                if targets.is_empty() || values.iter().any(|v| has(v).is_none()) {
                    self.says(part, Says::NotNow, property)?;
                }
                for h in targets {
                    self.store(e, property, None, kind, Some(h))?;
                }
            }
        }
        Ok(())
    }
}

/// Those a fixed fact of `i` speaks of: the one above it, those below it, or
/// the only one there is.
fn related(i: &Instance<'_>, role: &str, all: &[Instance<'_>]) -> Vec<Id> {
    let above = |id: &Id| -> Vec<&Instance<'_>> {
        let mut out: Vec<&Instance<'_>> = Vec::new();
        let mut at = all.iter().find(|x| x.id == *id);
        while let Some(next) = at.and_then(|x| x.parent.as_ref()) {
            at = all.iter().find(|x| x.id == *next);
            match at {
                Some(x) if !out.iter().any(|y| y.id == x.id) => out.push(x),
                _ => break,
            }
        }
        out
    };
    let mine = above(&i.id);
    if let Some(x) = mine.iter().find(|x| x.role == role) {
        return vec![x.id.clone()];
    }
    let named: Vec<&Instance<'_>> = all.iter().filter(|x| x.role == role).collect();
    let below = |x: &&&Instance<'_>| above(&x.id).iter().any(|y| y.id == i.id);
    let under: Vec<Id> = named.iter().filter(below).map(|x| x.id.clone()).collect();
    if !under.is_empty() || named.iter().any(|x| x.declared.repeats) {
        return under;
    }
    named.iter().map(|x| x.id.clone()).collect()
}
