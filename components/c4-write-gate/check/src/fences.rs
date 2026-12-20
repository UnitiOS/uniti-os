//! Stage 3 — **fences** (D-93): whether one may try this at all. Any of them
//! closed, checking stops, so that nothing of what the rules would say is
//! learnt by one who may not try.
//!
//! None stands in an example kernel: there the actor is only a name (D-88),
//! and the results are the standard's (D-98).
//!
//! *Not yet:* what an agent may do — its task, its limits, its workflow
//! (slice 4 of stage 1, and stage 3).

use std::collections::{BTreeMap, BTreeSet};

use kernel::{Action, Fact, FactKind, Holding, Id, Time, door_7};

use crate::answer::{Checked, Code, Reason, Source, Stop};
use crate::call::misfit;
use crate::sent::{By, Content, Sent};
use crate::state::{Frame, TYPE, concept, touched};

const MAY_ADD_FACTS: &str = "uniti-base/permissions/may_add_facts_directly";
const MAY_REPAIR: &str = "uniti-base/permissions/may_repair";
/// Changed only by installing (F-7): no right, and no kind of action, does.
const INSTALLED: [&str; 2] = [
    "uniti-base/system/installed_application",
    "uniti-base/system/installed_set",
];
pub const FOUND: &str = "uniti-base/permissions/found";
const REPAIRS: [&str; 2] = [
    "uniti-base/system/correct_value",
    "uniti-base/system/retract_value",
];
/// The acts of identity (D-178): made on the system's own pages, confirmed
/// there, and submitted by identity alone (F-26).
const CONFIRMED: [&str; 6] = [
    "uniti-base/approvals/approve",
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
/// Every kernel but that of an example, and after its birth.
pub fn may_try(frame: &Frame<'_>, by: &By, sent: &Sent) -> Checked<()> {
    let responsible = &sent.actor;
    let reason = match &sent.content {
        // No approval can be given yet: the confirmation page comes with
        // slice 3 of stage 1, approving with slice 4. Until then, naming one
        // opens nothing.
        _ if sent.approver.is_some() => {
            let why = "no approval by the one named is recorded";
            refuse(Code::ApprovalMissing, why).part("approver")
        }
        Content::Facts(_) if !frame.may(MAY_ADD_FACTS, responsible)? => refuse(
            Code::NoRightAddFacts,
            "facts are added directly only by one who has the right",
        ),
        Content::Call(c) if c.kind == FOUND => misfit(FOUND, "only at the birth of a kernel"),
        Content::Call(c) if CONFIRMED.contains(&c.kind.as_str()) && !matches!(by, By::Identity) => {
            refuse(
                Code::NotConfirmed,
                "confirmed only on the system's own page",
            )
        }
        Content::Call(c)
            if REPAIRS.contains(&c.kind.as_str()) && !frame.may(MAY_REPAIR, responsible)? =>
        {
            refuse(
                Code::NoRightRepair,
                "a value is repaired by an administrator",
            )
        }
        _ => return Ok(()),
    };
    Err(Stop::Rejected(vec![reason]))
}

pub fn check(
    frame: &Frame<'_>,
    action: &Action,
    by: &By,
    targets: &BTreeMap<Id, Holding>,
) -> Checked<()> {
    let mut out = Vec::new();
    for f in &action.facts {
        if INSTALLED.contains(&f.property.as_str()) && !matches!(by, By::Birth { .. }) {
            let why = "which modules are installed is changed only by installing";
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
            let why = "what this is stays as it was said: the system rests on it";
            out.push(misfit(TYPE, why).at(entity, t));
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
            let why = "nothing is recorded of it at a time when it is not yet what it is";
            let reason = Reason::new(Source::Code(Code::BeforeItsConcept), 3, why);
            out.push(reason.at(entity, t).part(&f.property));
        }
    }
    Ok(())
}
