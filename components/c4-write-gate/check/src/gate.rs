//! One action sent, from the door to the record (D-93): admission, frame,
//! form, fences, structure, constraints, proof of approval, outcome.

use evaluator::door_3;
use kernel::{Action, Closed, FactKind, Id, Kernel, door_1, door_13};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::{ModelStore, door_8};
use reactions_and_clock::{Clock, door_1 as the_clock};

use crate::answer::{
    Answer, Checked, Code, Fault, Reason, Recorded, Rejection, Source, Stop, Warning, fault, time,
};
use crate::call::{Who, expand, misfit};
use crate::ids::Ids;
use crate::sent::{By, Content, Given, Sent};
use crate::state::Frame;
use crate::{fences, form, structure};

/// What the correction of the time zone does beside recording it is not
/// built yet (D-54; slice 5 of stage 1).
const TIME_ZONE: &str = "uniti-base/system/time_zone";
const ORGANISATION: &str = "uniti-base/system/Organisation";

/// What follows one that is not recorded (D-93, point 4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum After {
    /// The rest are not tried.
    #[default]
    Stop,
    Continue,
}

/// Takes the actions one at a time, in the order given, each with its own
/// outcome. They need not sit next to each other in the order.
///
/// **The kernel is held for writing from the first check to the recording**,
/// so nothing enters between the two: the read set of D-97 is not needed
/// yet, and the recorded time checked is the one given (F-22).
pub fn submit<R: SetResolver<Kernel>>(
    kernel: &mut Kernel,
    graph: &ModelStore,
    sets: &R,
    clock: &Clock,
    by: &By,
    sent: &[Sent],
    after: After,
) -> Vec<Answer> {
    let mut stopped = false;
    let one = |one: &Sent| {
        if stopped {
            return Answer::NotTried;
        }
        let answer = match take(kernel, graph, sets, clock, by, one) {
            Ok(answer) => answer,
            Err(fault) => Answer::Fault(fault),
        };
        let done = matches!(answer, Answer::Recorded(_) | Answer::First { .. });
        stopped = !done && after == After::Stop;
        answer
    };
    sent.iter().map(one).collect()
}

/// An identifier for an entity the caller creates, where it must be known
/// before the action is sent: the founder, who is the actor of the birth.
pub fn identifier() -> Result<Id, Fault> {
    let made = Ids::open().and_then(|mut ids| ids.fresh());
    made.map_err(|e| Fault::System(e.to_string()))
}

/// The result of an action sent before, by its request key (door 2).
pub fn by_key(kernel: &Kernel, actor: &Id, key: &str) -> Result<Option<Answer>, Fault> {
    match door_1::by_request_key(kernel, actor, key) {
        Ok(None) => Ok(None),
        Ok(Some((position, action, at))) => {
            let offset = shared::written::offset_seconds(&door_13::state(kernel).zone);
            let recorded = offset.and_then(|o| shared::written::write_instant(at, o));
            Ok(Some(Answer::First {
                action,
                position,
                recorded: recorded.ok_or_else(|| Fault::System("a time not of a date".into()))?,
            }))
        }
        Err(e) => Err(closed(kernel).unwrap_or_else(|| Fault::System(e.to_string()))),
    }
}

fn take<R: SetResolver<Kernel>>(
    kernel: &mut Kernel,
    graph: &ModelStore,
    sets: &R,
    clock: &Clock,
    by: &By,
    sent: &Sent,
) -> Result<Answer, Fault> {
    if let Some(key) = &sent.request_key
        && let Some(first) = by_key(kernel, &sent.actor, key)?
    {
        return Ok(first);
    }
    if let Some(closed) = closed(kernel) {
        return Err(closed);
    }
    let now = the_clock::instant(clock);
    let (mut warnings, mut made) = (Vec::new(), Vec::new());
    let checked = set(kernel, sets, by)
        .and_then(|set| Frame::new(kernel, graph, set, now))
        .and_then(|frame| check(&frame, by, sent, (&mut warnings, &mut made)));
    let checked_at = door_13::state(kernel).last;
    let (action, new) = match checked {
        Ok(passed) => passed,
        Err(Stop::Fault(f)) => return Err(f),
        Err(Stop::Door(why)) => return Ok(Answer::Door(why)),
        Err(Stop::Rejected(reasons)) => {
            return Ok(Answer::Rejected(Rejection {
                checked_at,
                new: made,
                reasons,
                warnings,
            }));
        }
    };
    let (id, recorded) = (action.id.clone(), action.recorded.clone());
    let position = door_1::add(kernel, checked_at, &[action]).map_err(not_added)?;
    Ok(Answer::Recorded(Recorded {
        action: id,
        position,
        recorded,
        new,
        warnings,
    }))
}

fn why_closed(c: &Closed) -> Fault {
    match c {
        Closed::Chain(_) => Fault::WritingClosed,
        Closed::Storing(_) => Fault::RecordingUnknown,
    }
}

fn closed(kernel: &Kernel) -> Option<Fault> {
    let closed = door_13::state(kernel).writing_closed;
    closed.as_ref().map(why_closed)
}

fn not_added(e: door_1::AddError) -> Fault {
    use door_1::AddError;
    match e {
        AddError::Unknown(_) => Fault::RecordingUnknown,
        AddError::WritingClosed(c) => why_closed(&c),
        // What the kernel guards was checked before, each as a rejection of
        // its own: one that reaches it is missing here.
        AddError::Refused(e) => Fault::System(format!("the kernel refuses it: {e}")),
        AddError::Disk(why) => Fault::System(format!("the disk refused: {why}")),
    }
}

fn set<R: SetResolver<Kernel>>(kernel: &Kernel, sets: &R, by: &By) -> Checked<SetFingerprint> {
    if let By::Birth { set, .. } = by {
        return Ok(set.clone());
    }
    match sets.set(kernel, At::Current) {
        Ok(Some(set)) => Ok(set),
        Ok(None) => Err(fault("the organisation is not born yet")),
        Err(_) => Err(fault("which module set is in use cannot be read")),
    }
}

/// A label: what the system reads, never free writing (F-31).
fn label(s: &str) -> bool {
    !s.is_empty() && !s.chars().any(|c| c.is_whitespace() || c.is_control())
}

type Passed = (Action, Vec<(String, Id)>);

/// What is told beside a refusal: warnings, and the entities it would have
/// made.
type Beside<'a> = (&'a mut Vec<Warning>, &'a mut Vec<(String, Id)>);

/// Every stage; gives the action, ready to be recorded.
fn check(frame: &Frame<'_>, by: &By, sent: &Sent, (warnings, made): Beside<'_>) -> Checked<Passed> {
    let birth = matches!(by, By::Birth { .. });
    may_enter(frame, birth, sent)?;
    if !birth && !frame.example {
        fences::may_try(frame, by, sent)?;
    }
    let mut ids = Ids::open().map_err(fault)?;
    let action = head(frame, &mut ids, sent)?;
    if !birth {
        // Of an example kernel too: they are content, which its examples
        // prove.
        fences::may_change(frame, &action, &fences::stated(frame, &sent.content)?)?;
    }
    let (mut action, new) = as_facts(frame, &mut ids, action, by, sent)?;
    made.clone_from(&new);

    // 2. The form of facts; 3. fences: each stops.
    let targets = form::check(frame, &mut action, &new, birth)?;
    if !birth {
        // Asked again of the facts themselves, for whatever the declaration
        // of the kind did not say.
        let touches = |f: &kernel::Fact| (f.entity.clone(), f.property.clone());
        let stated: Vec<_> = action.facts.iter().map(touches).collect();
        fences::may_change(frame, &action, &stated)?;
    }
    if !frame.example {
        fences::check(frame, &action, by, &targets)?;
    }

    // 4. Structure; 5. constraints: gathered. *Not yet:* 6. the proof of
    // approval, with approving itself (slice 4 of stage 1).
    let retracted = |f: &&kernel::Fact| f.kind == FactKind::Retraction;
    for f in action.facts.iter().filter(retracted) {
        let target = f.target.as_ref().and_then(|t| targets.get(t));
        if target.is_some_and(|h| h.fact.kind == FactKind::Correction) {
            warnings.push(Warning::CorrectionRetracted {
                entity: f.entity.clone(),
                property: f.property.clone(),
            });
        }
    }
    let mut reasons = structure::check(frame, &action, &targets, warnings)?;
    constraints(frame, &action, &mut reasons, warnings)?;
    if !reasons.is_empty() {
        return Err(Stop::Rejected(reasons));
    }
    // The organisation's alone: a time zone of a concept of a module's own is
    // ordinary (CONCEPT-7).
    let mut zone = false;
    for f in action.facts.iter().filter(|f| f.property == TIME_ZONE) {
        let periods = frame.types_over_time(&f.entity, Some(&action))?;
        for (_, types) in periods {
            zone |= frame.is_a(&types, ORGANISATION)?;
        }
    }
    if !birth && !frame.example && zone {
        let why = "the time zone cannot be corrected yet";
        return Err(Stop::Rejected(vec![misfit(TIME_ZONE, why)]));
    }
    Ok((action, new))
}

/// What is no attempt at all (D-92).
fn may_enter(frame: &Frame<'_>, birth: bool, sent: &Sent) -> Checked<()> {
    let founding = matches!(&sent.content, Content::Call(c) if c.kind == fences::FOUND);
    let empty = matches!(&sent.content, Content::Facts(f) if f.is_empty());
    let key = sent.request_key.as_deref();
    let why = if !label(&sent.source) {
        "the source is a label, with no space (FACT-19)"
    } else if key.is_some_and(|k| !label(k)) {
        "a request key is a label, with no space"
    } else if birth && frame.last != 0 {
        "the kernel is born already"
    } else if birth && !frame.example && !founding {
        "an organisation is born by its founding"
    } else if empty && !birth {
        "an action records at least one fact"
    } else {
        return Ok(());
    };
    Err(Stop::Door(why.to_owned()))
}

/// Frame (stage 1): who acts, and when it is recorded; no fact yet.
fn head(frame: &Frame<'_>, ids: &mut Ids, sent: &Sent) -> Checked<Action> {
    Ok(Action {
        id: ids.fresh().map_err(fault)?,
        recorded: frame.recorded.as_str().to_owned(),
        actor: sent.actor.clone(),
        on_behalf_of: None,
        approver: sent.approver.clone(),
        approval: None,
        source: sent.source.clone(),
        name: sent.name.clone(),
        reason: sent.reason.clone(),
        confidence: sent.confidence.clone(),
        authority: sent.authority.clone(),
        task: None,
        request_key: sent.request_key.clone(),
        kind: match &sent.content {
            Content::Facts(_) => None,
            Content::Call(call) => Some(call.kind.clone()),
        },
        attachments: sent.attachments.clone(),
        facts: Vec::new(),
    })
}

/// What was sent, a call turned into facts.
fn as_facts(
    frame: &Frame<'_>,
    ids: &mut Ids,
    head: Action,
    by: &By,
    sent: &Sent,
) -> Checked<Passed> {
    let reason = sent.reason.as_deref().unwrap_or("").trim();
    let (mut facts, new, given): (_, _, &[Given]) = match &sent.content {
        Content::Facts(given) => (Vec::new(), Vec::new(), given),
        Content::Call(call) => {
            let Some(kind) = door_8::kind(frame.graph, &frame.set, &call.kind)? else {
                let by = Source::Code(Code::UnknownActionKind);
                let reason = Reason::new(by, 3, "no such kind of action is installed");
                return Err(Stop::Rejected(vec![reason.part(&call.kind)]));
            };
            let who = Who {
                actor: &sent.actor,
                approver: sent.approver.as_ref(),
                reason: !reason.is_empty(),
            };
            let x = expand(frame, ids, &kind, call, &who)?;
            (x.facts, x.new, &[])
        }
    };
    let beside: &[Given] = match by {
        By::Birth { beside, .. } => beside,
        _ => &[],
    };
    for g in given.iter().chain(beside) {
        facts.push(g.fact(ids.fresh().map_err(fault)?, &frame.recorded));
    }
    Ok((Action { facts, ..head }, new))
}

/// 5. Constraints: the evaluator reads every one, before and after (D-109).
fn constraints(
    frame: &Frame<'_>,
    action: &Action,
    reasons: &mut Vec<Reason>,
    warnings: &mut Vec<Warning>,
) -> Checked<()> {
    let checked = door_3::check(frame.kernel, frame.graph, &frame.set, action)?;
    for n in checked.refused {
        reasons.push(Reason::unmet(n, 5)?);
    }
    for n in checked.old {
        warnings.push(Warning::OldViolation {
            at: time(&n.at)?,
            constraint: n.constraint,
            entity: n.entity,
        });
    }
    Ok(())
}
