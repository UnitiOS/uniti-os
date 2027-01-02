//! Stage 3 — **fences** (D-93): whether one may try this at all. Any of them
//! closed, checking stops, so that nothing of what the rules would say is
//! learnt by one who may not try.
//!
//! None stands in an example kernel, where the actor is only a name (D-88)
//! and the results are the standard's (D-98), but the change rules: they are
//! content, which its examples prove.
//!
//! What an agent may try is in `agents`.

use std::collections::{BTreeMap, BTreeSet};

use evaluator::door_3;
use kernel::{Action, Fact, FactKind, Holding, Id, Time, door_7};
use model_store::{door_8, door_10};

use crate::agents::PROPOSE;
use crate::answer::{Checked, Code, Reason, Source, Stop};
use crate::call::misfit;
use crate::sent::{By, Call, Content, Given, One, Part, Sent};
use crate::state::{Frame, TYPE, concept, touched};
use crate::words::{self, Says};

const MAY_ADD_FACTS: &str = "uniti-base/permissions/may_add_facts_directly";
const MAY_FREEZE: &str = "uniti-base/permissions/may_freeze";
const MAY_INSTALL: &str = "uniti-base/permissions/may_install";
const MAY_REPAIR: &str = "uniti-base/permissions/may_repair";
/// Changed only by installing (F-7): no right, and no kind of action, does.
const INSTALLED: [&str; 2] = [
    "uniti-base/system/installed_application",
    "uniti-base/system/installed_set",
];
pub const FOUND: &str = "uniti-base/permissions/found";
pub const REPAIRS: [&str; 2] = [
    "uniti-base/system/correct_value",
    "uniti-base/system/retract_value",
];
pub const APPROVE: &str = "uniti-base/approvals/approve";
/// The acts of identity (D-178): made on the system's own pages, confirmed
/// there, and submitted by identity alone (F-26).
pub const CONFIRMED: [&str; 6] = [
    APPROVE,
    "uniti-base/system/allow_client",
    "uniti-base/system/invite",
    "uniti-base/system/mark_client_kind",
    "uniti-base/system/register_passkey",
    "uniti-base/system/revoke_passkey",
];

fn refuse(code: Code, why: &str) -> Reason {
    Reason::new(Source::Code(code), 3, why)
}

/// **Who may try at all, asked before anything else**: what rests on the one
/// who sends and the kind of action alone, not on what is recorded. A kind
/// is turned into facts, and their form checked, against what the kernel
/// holds; so one who may not try would learn of it from the refusal — what
/// somebody's e-mail is, by guessing it (D-93, point 1; F-13, 9; F-43).
///
/// Every kernel but that of an example, and after its birth; of whoever is no
/// agent.
pub fn may_try(frame: &Frame<'_>, by: &By, sent: &Sent) -> Checked<()> {
    let responsible = &sent.actor;
    let reason = match &sent.content {
        // A person acts alone, and names no approver until there is one
        // to be proved (stage 3): naming one opens nothing.
        _ if sent.approver.is_some() => {
            let why = "no approval by the one named is recorded";
            refuse(Code::ApprovalMissing, why).part("approver")
        }
        // Not by the right to add facts, and nothing else beside it.
        Content::Facts(facts) if matches!(by, By::Install) => {
            let of_it = |f: &Given| INSTALLED.contains(&f.property.as_str());
            // The next version of the application is frozen by it (D-167).
            let mut may = facts.iter().all(of_it);
            for right in [MAY_INSTALL, MAY_FREEZE] {
                may = may && frame.may(right, responsible)?;
            }
            if may {
                return Ok(());
            }
            misfit(INSTALLED[0], words::INSTALLING)
        }
        _ if matches!(by, By::Install) => misfit(INSTALLED[0], words::INSTALLING),
        Content::Facts(_) if !frame.may(MAY_ADD_FACTS, responsible)? => refuse(
            Code::NoRightAddFacts,
            "facts are added directly only by one who has the right",
        ),
        Content::Facts(facts) if let Some(p) = setting(frame, facts)? => {
            misfit(&p, Says::Setting.of(&frame.label(&p)?))
        }
        Content::Call(c) if c.kind == FOUND => misfit(FOUND, words::FOUNDED),
        Content::Call(c) if CONFIRMED.contains(&c.kind.as_str()) && !matches!(by, By::Identity) => {
            refuse(Code::NotConfirmed, words::CONFIRM)
        }
        Content::Call(c) if c.kind == PROPOSE => misfit(PROPOSE, words::PROPOSING),
        // Handing a person's own act to another comes with "my list".
        Content::Propose(_) => misfit(PROPOSE, words::PROPOSING),
        Content::Call(c) => match may_repair(frame, &c.kind, responsible)? {
            Some(reason) => reason,
            None => return Ok(()),
        },
        Content::Facts(_) => return Ok(()),
    };
    Err(Stop::Rejected(vec![reason]))
}

/// Why the one responsible may not do this kind, where it repairs a value and
/// they may not (F-13).
pub fn may_repair(frame: &Frame<'_>, kind: &str, responsible: &Id) -> Checked<Option<Reason>> {
    if !REPAIRS.contains(&kind) || frame.may(MAY_REPAIR, responsible)? {
        return Ok(None);
    }
    Ok(Some(refuse(Code::NoRightRepair, words::REPAIR)))
}

/// **A setting has one way to change, "change a setting"** (C2, settings,
/// point 5; F-47, 3): never by a fact added directly, whoever adds it. Asked
/// here, before what is recorded, so that nothing is told of its value.
fn setting(frame: &Frame<'_>, facts: &[Given]) -> Checked<Option<String>> {
    for f in facts {
        if door_10::is_setting(frame.graph, &frame.set, &f.property)? {
            return Ok(Some(f.property.clone()));
        }
    }
    Ok(None)
}

/// **Who may change what is recorded is asked of the one who acts, whatever
/// the value** (F-44, F-47, F-56): by the change rules of the modules, in
/// their words, before anything sent is compared with what is recorded — "no
/// such value is in force" would tell one who guesses wrong from one who
/// guesses right. **The gate names no property and no role**: what is
/// guarded, and who may, is content. It looks at what is stated, not at the
/// name of the kind (F-14). Of a new entity no rule is asked (F-23, 2).
///
/// `action`: who acts; `stated`: the properties of whom it touches.
pub fn may_change(frame: &Frame<'_>, action: &Action, stated: &[(Id, String)]) -> Checked<()> {
    let mut touched: BTreeMap<Id, door_3::Touched> = BTreeMap::new();
    for (entity, property) in stated {
        let of = touched.entry(entity.clone()).or_default();
        of.properties.insert(property.clone());
    }
    for (entity, of) in &mut touched {
        let periods = frame.types_over_time(entity, None)?;
        of.concepts = periods.into_iter().flat_map(|(_, types)| types).collect();
    }
    touched.retain(|_, of| !of.concepts.is_empty());
    if touched.is_empty() {
        return Ok(());
    }
    let refused = door_3::may_change(frame.kernel, frame.graph, &frame.set, action, &touched)?;
    let told = |n| {
        let mut reason = Reason::unmet(n, 3)?;
        // Why a rule cannot tell says something of what is recorded: not to
        // one who may not try.
        reason.not_computable = None;
        Ok(reason)
    };
    let reasons: Checked<Vec<Reason>> = refused.into_iter().map(told).collect();
    match reasons? {
        reasons if reasons.is_empty() => Ok(()),
        reasons => Err(Stop::Rejected(reasons)),
    }
}

/// Which properties of whom this is to state or end, from the declaration of
/// its kind alone; nothing of a new one.
pub fn stated(frame: &Frame<'_>, content: &Content) -> Checked<Vec<(Id, String)>> {
    let call: &Call = match content {
        Content::Facts(facts) => {
            let of = facts.iter().map(|f| (f.entity.clone(), f.property.clone()));
            return Ok(of.collect());
        }
        Content::Call(call) => call,
        // Checked as the two calls it is made of.
        Content::Propose(_) => return Ok(Vec::new()),
    };
    let is_new = |of: &door_8::LinkedEntity| of.is == Some(door_8::EntityIs::New);
    let mut out = Vec::new();
    let Some(kind) = door_8::kind(frame.graph, &frame.set, &call.kind)? else {
        return Ok(out);
    };
    for (role, ones) in &call.entities {
        let new = |one: &One| one.new || kind.entities.get(role).is_some_and(is_new);
        for one in ones.iter().filter(|one| !new(one)) {
            let Some(id) = &one.id else { continue };
            let fixed = kind.fixed.get(role).into_iter().flat_map(|of| of.keys());
            let given = one.given.iter().filter_map(|(part, value)| match value {
                Part::Of(property, _) => Some(property),
                _ => kind.given.get(part)?.property.as_ref(),
            });
            out.extend(fixed.chain(given).map(|p| (id.clone(), p.clone())));
        }
    }
    Ok(out)
}

pub fn check(
    frame: &Frame<'_>,
    action: &Action,
    by: &By,
    targets: &BTreeMap<Id, Holding>,
) -> Checked<()> {
    let mut out = Vec::new();
    for f in &action.facts {
        let installs = matches!(by, By::Birth { .. } | By::Install);
        if INSTALLED.contains(&f.property.as_str()) && !installs {
            let why = Says::Installed.of(&frame.label(&f.property)?);
            out.push(misfit(&f.property, why).at(&f.entity, &f.valid));
        }
    }
    if action.facts.iter().any(|f| f.kind == FactKind::Redaction) {
        // Until a person's presence can be proved (stage 3), none is taken.
        let why = "a value is made unreadable only by a person present";
        out.push(refuse(Code::RedactionNotPresent, why));
    }
    let now = frame.seconds(&frame.recorded);
    for file in &action.attachments {
        if !door_7::held_for(frame.kernel, file, &action.actor, now)? {
            let why = "this file was not uploaded by the actor within the waiting time";
            out.push(refuse(Code::FileNotUploaded, why).part(file.as_str()));
        }
    }
    let mut entities: BTreeMap<&Id, Vec<(&Fact, &Time)>> = BTreeMap::new();
    for (f, t) in touched(action, targets) {
        entities.entry(&f.entity).or_default().push((f, t));
    }
    for (entity, facts) in entities {
        what_it_is(frame, action, entity, &facts, targets, &mut out)?;
    }
    if out.is_empty() {
        Ok(())
    } else {
        Err(Stop::Rejected(out))
    }
}

type Periods = Vec<(Time, BTreeSet<String>)>;

/// The concepts of the configuration layer an entity is of, over the whole of
/// valid time: from each time, up to the next.
fn history(frame: &Frame<'_>, entity: &Id, plus: Option<&Action>) -> Checked<Periods> {
    let periods = frame.types_over_time(entity, plus)?;
    let of = |(from, types): (Time, Vec<String>)| Ok((from, frame.of_the_configuration(&types)?));
    periods.into_iter().map(of).collect()
}

fn at<'p>(frame: &Frame<'_>, periods: &'p Periods, t: &Time) -> Option<&'p BTreeSet<String>> {
    let now = frame.seconds(t);
    let before = periods.iter().take_while(|p| frame.seconds(&p.0) <= now);
    before.last().map(|p| &p.1)
}

/// **What an entity is cannot be taken away to escape its rules** (F-18,
/// F-27), where it is of a concept the mechanisms rest on:
///
/// 1. that is never replaced, ended, corrected, or retracted;
/// 2. nothing is recorded of it at a time when it is not that.
///
/// *Merging two records of one person is to be the one exception* (F-28),
/// with the kind "merge entities" (stage 3).
fn what_it_is(
    frame: &Frame<'_>,
    action: &Action,
    entity: &Id,
    facts: &[(&Fact, &Time)],
    targets: &BTreeMap<Id, Holding>,
    out: &mut Vec<Reason>,
) -> Checked<()> {
    let before = history(frame, entity, None)?;
    let is: BTreeSet<&String> = before.iter().flat_map(|p| &p.1).collect();
    if is.is_empty() {
        return Ok(());
    }
    let after = history(frame, entity, Some(action))?;
    let takes_away = |f: &Fact| f.property == TYPE && f.kind != FactKind::Statement;
    for (f, t) in facts.iter().filter(|(f, _)| takes_away(f)) {
        // The type touched is one of these itself; or, being one of another
        // module below it, it was all that said so.
        let target = f.target.as_ref().and_then(|t| targets.get(t));
        let of = target.and_then(|h| concept(&h.fact.value));
        let itself = of.is_some_and(|c| is.contains(&c));
        let none = BTreeSet::new();
        let less = |t: &Time| {
            let (a, b) = (at(frame, &before, t), at(frame, &after, t));
            !a.unwrap_or(&none).is_subset(b.unwrap_or(&none))
        };
        if itself || before.iter().chain(&after).any(|p| less(&p.0)) {
            out.push(misfit(TYPE, words::WHAT_IT_IS).at(entity, t));
            break;
        }
    }
    // What is erased states nothing, nor does the ending recorded with it.
    let erased = facts.iter().filter(|(f, _)| f.kind == FactKind::Redaction);
    let erased: BTreeSet<&Id> = erased.filter_map(|(f, _)| f.target.as_ref()).collect();
    let mut told: Vec<&Time> = Vec::new();
    for (f, t) in facts {
        let target = f.target.as_ref();
        let with_it = f.kind == FactKind::Ending && target.is_some_and(|t| erased.contains(t));
        if f.kind == FactKind::Redaction || with_it || told.contains(t) {
            continue;
        }
        let then = at(frame, &after, t);
        if is.iter().any(|c| !then.is_some_and(|s| s.contains(*c))) {
            told.push(t);
            let by = Source::Code(Code::BeforeItsConcept);
            let reason = Reason::new(by, 3, words::NOT_YET);
            out.push(reason.at(entity, t).part(&f.property));
        }
    }
    Ok(())
}
