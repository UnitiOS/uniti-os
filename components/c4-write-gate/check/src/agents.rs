//! Stage 3, for an agent — **what one that is not responsible alone may
//! try** (D-26, D-83, D-95; F-10, F-11, F-62, F-71), asked before anything it sent
//! is held against what is recorded.
//!
//! As far as slice 4 of stage 1: an agent in a chat, with no workflow. It
//! works under a task its person opened, and **every writing of it is a
//! proposal**, for that person to approve; it touches only what is there for
//! it, and changes only what is open to it, reading for that person. *Not yet:* workflows, their limits, and approval by another
//! (stage 3).

use std::collections::BTreeSet;

use kernel::{AsOf, Fact, Id, Kernel, Time, Value, door_2};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::{door_8, door_13};
use read_gate::door_9;

use crate::answer::{Checked, Code, Reason, Source, Stop, fault};
use crate::call::{counted, misfit};
use crate::fences::{APPROVE, CONFIRMED, FOUND, may_repair};
use crate::sent::{Call, Content, One, Part, Proposes, Sent};
use crate::state::{Frame, TYPE};
use crate::words;

pub const PROPOSE: &str = "uniti-base/approvals/propose";
const AGENT: &str = "uniti-base/system/agent";
const FOR_PERSON: &str = "uniti-base/system/for_person";
const LIVES_UNTIL: &str = "uniti-base/system/lives_until";

/// Under which task an agent acts, and for whom.
#[derive(Clone, Debug)]
pub struct Standing {
    pub task: Id,
    pub person: Id,
}

fn refuse(code: Code, why: &str) -> Stop {
    Stop::Rejected(vec![Reason::new(Source::Code(code), 3, why)])
}

/// For whom an actor works, by the task named with it, ended or not; `None`
/// where that is not its own. **An error is the kernel's as it is**, for
/// whoever asks to tell what is known of a request key by then.
pub fn works_for(
    kernel: &Kernel,
    actor: &Id,
    task: Option<&Id>,
) -> Result<Option<Id>, kernel::Error> {
    let Some(task) = task else {
        return Ok(None);
    };
    // As of the last action: a task named was made by then.
    let last = kernel::door_13::last_recorded(kernel)?.unwrap_or_default();
    let at = shared::written::write_instant(last, 0).and_then(|w| Time::parse(&w));
    let no_instant = || std::io::Error::other(format!("no instant {last}"));
    let at = at.ok_or_else(|| kernel::Error::Io(no_instant()))?;
    let ask = |property: &str| door_2::Ask {
        entity: task.clone(),
        property: property.to_owned(),
        t: at.clone(),
        r: AsOf::Position(kernel::door_13::state(kernel).last),
    };
    let asked = [ask(AGENT), ask(FOR_PERSON)];
    let held = door_2::holds(kernel, &asked, None)?;
    let mut held = held.into_iter().map(|of| {
        let value = of.into_iter().next().and_then(|h| h.fact.value);
        value.as_ref().and_then(reference)
    });
    let (agent, person) = (held.next().flatten(), held.next().flatten());
    Ok(person.filter(|_| agent.as_ref() == Some(actor)))
}

/// `None` for whoever is no agent. **An agent acts under a task that lives,
/// and is its own** (D-95, points 1 and 2); that none is, is told in the same
/// words whatever is missing.
pub fn standing(frame: &Frame<'_>, sent: &Sent) -> Checked<Option<Standing>> {
    let types = frame.types(&sent.actor, &frame.recorded, None)?;
    let types: Vec<&str> = types.iter().map(String::as_str).collect();
    if door_13::actor(frame.graph, &frame.set, &types)? != Some(door_13::Actor::Agent) {
        return match &sent.task {
            None => Ok(None),
            Some(_) => Err(Stop::Door("a task is an agent's".into())),
        };
    }
    let ended = || refuse(Code::TaskLife, "it has no task that has not ended");
    let task = sent.task.as_ref().ok_or_else(ended)?;
    let one = |property| -> Checked<Option<Value>> {
        let held = frame.holds(task, property, &frame.recorded, None)?;
        Ok(held.into_iter().next().and_then(|h| h.fact.value))
    };
    let own = one(AGENT)? == Some(Value::Reference(sent.actor.clone()));
    let lives = match one(LIVES_UNTIL)? {
        Some(Value::Instant(until)) => {
            shared::written::instant_seconds(&until) > Some(frame.seconds(&frame.recorded))
        }
        _ => false,
    };
    match one(FOR_PERSON)? {
        Some(Value::Reference(person)) if own && lives => Ok(Some(Standing {
            task: task.clone(),
            person,
        })),
        _ => Err(ended()),
    }
}

/// Whether it may try this at all. `Some`: what it proposes.
pub fn may_try<'s>(
    frame: &Frame<'_>,
    sent: &'s Sent,
    standing: &Standing,
) -> Checked<&'s Proposes> {
    let proposes = match &sent.content {
        Content::Propose(proposes) => proposes,
        Content::Facts(_) => {
            let why = "facts are added directly only by a person who has the right";
            return Err(refuse(Code::NoRightAddFacts, why));
        }
        Content::Call(c) if c.kind == APPROVE => {
            let why = "a person approves, on the system's own page";
            return Err(refuse(Code::ApprovalThroughAgentDoor, why));
        }
        Content::Call(_) => {
            let why = "an agent proposes this, and its person approves it";
            return Err(refuse(Code::ProposalOnly, why));
        }
    };
    let kind = proposes.call.kind.as_str();
    let stop = |reason: Reason| Err(Stop::Rejected(vec![reason]));
    if CONFIRMED.contains(&kind) {
        let why = "confirmed only on the system's own page";
        return Err(refuse(Code::NotConfirmed, why));
    }
    if kind == FOUND {
        return stop(misfit(FOUND, "only at the birth of a kernel"));
    }
    if kind == PROPOSE {
        return stop(misfit(PROPOSE, "a proposal is not proposed"));
    }
    // Approved at once, by the one it works for (F-62): checked as if
    // another had approved it, it would tell what only that one may know.
    let approvers = [&sent.approver, &proposes.approver];
    if approvers
        .into_iter()
        .flatten()
        .any(|a| *a != standing.person)
    {
        let why = "the one the agent works for approves, and no other yet";
        return stop(misfit("approver", why));
    }
    // The action recorded in the end would hold neither: how sure an agent
    // is, it says in its reason (C6, agents at work, point 6).
    for (part, given) in [
        ("confidence", &sent.confidence),
        ("authority", &sent.authority),
    ] {
        if given.is_some() {
            return stop(misfit(part, "a proposal says it in its reason"));
        }
    }
    // Until it is decided who opens the file of a proposal, and how long it
    // is held and kept (F-61, 5; slice 5a).
    if let Some(file) = proposes.attachments.first().or(sent.attachments.first()) {
        return stop(misfit(file.as_str(), "a proposal names no file yet"));
    }
    if let Some(reason) = may_repair(frame, kind, &standing.person)? {
        return stop(reason);
    }
    counted(frame, &proposes.call)?;
    let named = named(frame, &proposes.call)?;
    there(frame, &sent.actor, standing, named)?;
    open(frame, &sent.actor, standing, &proposes.call)?;
    Ok(proposes)
}

/// The set in force where the action is checked: no other is asked for.
struct InForce(SetFingerprint);

impl SetResolver<Kernel> for InForce {
    type Error = std::convert::Infallible;

    fn set(&self, _: &Kernel, _: At) -> Result<Option<SetFingerprint>, Self::Error> {
        Ok(Some(self.0.clone()))
    }
}

/// **An agent touches only what is there for it** (D-186, D-201), by the read
/// gate's verdict. One that does not exist is not there either, and told in
/// the same words (D-207).
fn there(frame: &Frame<'_>, agent: &Id, standing: &Standing, all: BTreeSet<Id>) -> Checked<()> {
    let all: Vec<&Id> = all.iter().collect();
    if all.is_empty() {
        return Ok(());
    }
    let set = InForce(frame.set.clone());
    let from = (&set, frame.clock);
    let (at, now) = ((frame.kernel, frame.graph), frame.seconds(&frame.recorded));
    let whom = (agent, &standing.person);
    let found = door_9::there(at, from, whom, now, &all).map_err(fault)?;
    let not = all.iter().zip(found).filter(|(_, there)| !there);
    let not = not.map(|(id, _)| {
        let reason = Reason::new(Source::Code(Code::NotThere), 3, words::NOT_THERE);
        reason.at(id, &frame.recorded)
    });
    match not.collect::<Vec<_>>() {
        reasons if reasons.is_empty() => Ok(()),
        reasons => Err(Stop::Rejected(reasons)),
    }
}

/// **An agent names no value of what is closed to it** (F-71): turned into
/// facts, a value named is compared with the one recorded, and the refusal
/// would tell a right guess from a wrong one. Asked of everything the call
/// states or ends, at once, by its kind's declaration and before any value is
/// read, so that what is told rests on nothing recorded there.
///
/// *Not asked again when it is approved*: a person then sees it, and wills it.
fn open(frame: &Frame<'_>, agent: &Id, standing: &Standing, call: &Call) -> Checked<()> {
    let all = touches(frame, call)?;
    if all.is_empty() {
        return Ok(());
    }
    let set = InForce(frame.set.clone());
    let from = (&set, frame.clock);
    let at = (frame.kernel, frame.graph);
    let when = (frame.seconds(&frame.recorded), call.valid.as_ref());
    let whom = (agent, &standing.person);
    let of: Vec<(&Id, &str)> = all.iter().map(|(id, p, _)| (id, p.as_str())).collect();
    let found = door_9::open(at, from, whom, when, &of).map_err(fault)?;
    let not = all.iter().zip(found).filter(|(_, open)| !open);
    let told: BTreeSet<(&Id, &str)> = not.map(|((id, _, part), _)| (id, part.as_str())).collect();
    let reasons = told.into_iter().map(|(id, part)| {
        let reason = Reason::new(Source::Code(Code::Closed), 3, words::CLOSED);
        reason.at(id, &frame.recorded).part(part)
    });
    match reasons.collect::<Vec<_>>() {
        reasons if reasons.is_empty() => Ok(()),
        reasons => Err(Stop::Rejected(reasons)),
    }
}

/// Which properties of whom a call states or ends, each with the part of the
/// call that says so, or the property itself where its kind fixes it. **Of
/// one its kind creates, nothing**: there is no value of it to compare with;
/// that a call says of itself that one is new opens nothing, as in `named`.
fn touches(frame: &Frame<'_>, call: &Call) -> Checked<Vec<(Id, String, String)>> {
    let mut out = Vec::new();
    let Some(kind) = door_8::kind(frame.graph, &frame.set, &call.kind)? else {
        return Ok(out);
    };
    for (role, ones) in &call.entities {
        let is = kind.entities.get(role).and_then(|e| e.is);
        for one in ones.iter().filter(|one| !creates(is, one)) {
            let Some(id) = &one.id else { continue };
            for property in kind.fixed.get(role).into_iter().flat_map(|of| of.keys()) {
                out.push((id.clone(), property.clone(), property.clone()));
            }
            for (part, value) in &one.given {
                let declared = kind.given.get(part).and_then(|g| g.property.as_ref());
                let named = match value {
                    Part::Of(property, _) => Some(property),
                    _ => None,
                };
                for property in declared.into_iter().chain(named) {
                    out.push((id.clone(), property.clone(), part.clone()));
                }
            }
        }
    }
    Ok(out)
}

/// Whether the kind creates this one, whatever else the call says of it.
fn creates(is: Option<door_8::EntityIs>, one: &One) -> bool {
    match is {
        Some(door_8::EntityIs::New) => true,
        Some(door_8::EntityIs::ExistingOrNew) => one.new,
        _ => false,
    }
}

/// Every entity a call names but those it creates: whom it is about, and
/// whom its values refer to. **Only one that its kind creates is left out,
/// and only where the call names it as nothing else**: what a call says of
/// itself opens nothing, nor that one is new whose identifier is used.
fn named(frame: &Frame<'_>, call: &Call) -> Checked<BTreeSet<Id>> {
    let (mut all, mut told, mut new) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let kind = door_8::kind(frame.graph, &frame.set, &call.kind)?;
    for (role, ones) in &call.entities {
        let declared = kind.as_ref().and_then(|k| k.entities.get(role));
        let is = declared.and_then(|e| e.is);
        for one in ones {
            match creates(is, one) {
                true => new.extend(one.id.clone()),
                false => all.extend(one.id.clone()),
            }
            told.extend(one.within.clone());
            let values = one.given.values().flat_map(|part| match part {
                Part::Value(v) => std::slice::from_ref(v),
                Part::List(of) => of,
                Part::Of(_, v) => v.as_slice(),
            });
            told.extend(values.filter_map(reference));
        }
    }
    for id in told {
        if !new.contains(&id) || door_2::used(frame.kernel, &id)?.is_some() {
            all.insert(id);
        }
    }
    Ok(all)
}

pub fn reference(v: &Value) -> Option<Id> {
    match v {
        Value::Reference(id) => Some(id.clone()),
        _ => None,
    }
}

/// The same of facts proposed before, asked again when they are approved;
/// who acts, and for whom, the kind itself may name.
pub fn still_there(
    frame: &Frame<'_>,
    actor: &Id,
    standing: &Standing,
    facts: &[Fact],
) -> Checked<()> {
    let new = created(facts);
    let subjects = facts.iter().map(|f| f.entity.clone());
    let referred = facts
        .iter()
        .filter_map(|f| f.value.as_ref().and_then(reference));
    let mut all: BTreeSet<Id> = subjects.chain(referred).collect();
    all.retain(|id| id != actor && *id != standing.person && !new.iter().any(|n| n.1 == *id));
    there(frame, actor, standing, all)
}

/// The entities facts create, each by its concept: a type is stated of a new
/// one alone, by a kind of action.
pub fn created(facts: &[Fact]) -> Vec<(String, Id)> {
    let states = |f: &&Fact| f.property == TYPE && f.kind == kernel::FactKind::Statement;
    let of = |f: &Fact| Some((crate::state::concept(&f.value)?, f.entity.clone()));
    facts.iter().filter(states).filter_map(of).collect()
}
