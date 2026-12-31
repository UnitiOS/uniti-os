//! **A proposal, and what is done once it is approved** (D-21, D-94; F-11,
//! F-61, F-62).
//!
//! 1. *Made:* the action proposed is turned into facts and **checked through
//!    every stage, as if its approver had approved it now**; what would be
//!    refused is refused at once, and nothing waits. Its facts are kept in
//!    the proposing action, apart, and never read as true.
//! 2. *Approved:* the approval is recorded; then the action, **exactly as it
//!    was proposed**, is checked through every stage again, with the state of
//!    that moment (D-93, point 5), and recorded — or refused, and the
//!    proposal is ended (D-94, point 7). The life of its task is not asked
//!    again (D-95, point 7).
//!
//! The two of approving are two actions: a program stopped between them
//! leaves an approval with no action, which reads "failed to record", and is
//! proposed again.

use std::collections::BTreeMap;

use kernel::{Action, AsOf, Fact, FactKind, Holding, Id, Kernel, Time, Value};
use kernel::{door_1, door_2, door_10, door_13};
use model_store::door_8;

use crate::agents::{PROPOSE, Standing, created, reference, still_there};
use crate::answer::{Checked, Code, Made, Reason, Source, Stop, Warning, fault};
use crate::call::misfit;
use crate::fences::{APPROVE, may_change, may_repair};
use crate::gate::{Beside, rest, stages};
use crate::ids::Ids;
use crate::sent::{By, Call, Content, One, Part, Proposes, Sent};
use crate::state::{Frame, TYPE};
use crate::words::{self, Says};

const APPROVER: &str = "uniti-base/approvals/approver";
const APPROVES: &str = "uniti-base/approvals/approves";
/// That a proposal is carried out only once its approval is there.
const OWN_ACTS: &str = "uniti-base/approvals/own_acts_only_proposal";
const CARRIED_OUT: &str = "uniti-base/approvals/carried_out";

/// The proposing action, `action`, checked; and the one it proposes, kept in
/// it as far as it became facts.
pub(crate) fn propose(
    frame: &Frame<'_>,
    ids: &mut Ids,
    sent: &Sent,
    (proposes, standing): (&Proposes, &Standing),
    action: &mut Action,
    (warnings, new): Beside<'_>,
) -> Checked<()> {
    let one = |id: Option<&Id>, given| One {
        id: id.cloned(),
        given,
        ..One::default()
    };
    let approver = Part::Value(Value::Reference(standing.person.clone()));
    let approver = BTreeMap::from([("approver".to_owned(), approver)]);
    let call = Call {
        kind: PROPOSE.to_owned(),
        valid: None,
        entities: BTreeMap::from([
            ("proposal".to_owned(), vec![one(None, approver)]),
            (
                "task".to_owned(),
                vec![one(Some(&standing.task), BTreeMap::new())],
            ),
        ]),
    };
    let of = Sent {
        content: Content::Call(call),
        ..sent.clone()
    };
    let itself = stages(
        frame,
        ids,
        &By::Doors,
        &of,
        action,
        (&mut *warnings, &mut *new),
    );

    let of = Sent {
        approver: Some(standing.person.clone()),
        request_key: None,
        name: proposes.name.clone(),
        reason: proposes.reason.clone(),
        confidence: None,
        authority: None,
        attachments: Vec::new(),
        content: Content::Call(proposes.call.clone()),
        ..sent.clone()
    };
    let mut tried = Action {
        id: ids.fresh().map_err(fault)?,
        name: of.name.clone(),
        reason: of.reason.clone(),
        confidence: None,
        authority: None,
        request_key: None,
        sent: None,
        kind: Some(proposes.call.kind.clone()),
        proposed: None,
        attachments: Vec::new(),
        facts: Vec::new(),
        ..action.clone()
    };
    let mut made = Vec::new();
    let beside = (warnings, &mut made);
    let proposed = stages(frame, ids, &By::Doors, &of, &mut tried, beside);
    if let Some(kept) = &mut action.proposed {
        kept.facts = tried.facts;
    }
    if matches!(proposed, Err(Stop::Rejected(_))) {
        // A reason may name one of these: it is of what the agent sent.
        new.extend(made);
    }
    both(itself, proposed)
}

/// Every reason of two that are checked together: where one stopped, what
/// was gathered of the other is left (D-93).
fn both(a: Checked<()>, b: Checked<()>) -> Checked<()> {
    match (a, b) {
        (Ok(()), b) => b,
        (a, Ok(())) => a,
        (Err(Stop::Rejected(mut a)), Err(Stop::Rejected(b))) => {
            a.extend(b);
            if a.iter().any(|r| r.stage <= 3) {
                a.retain(|r| r.stage <= 3);
            }
            Err(Stop::Rejected(a))
        }
        (Err(Stop::Rejected(_)), b) => b,
        (a, _) => a,
    }
}

/// The proposal an action approves, if it approves one.
pub(crate) fn approves(action: &Action) -> Option<Id> {
    let approving = action.kind.as_deref() == Some(APPROVE);
    let of = |f: &&Fact| approving && f.property == APPROVES;
    let of = action.facts.iter().find(of)?;
    of.value.as_ref().and_then(reference)
}

/// When an action was proposed, and its place in the order.
pub(crate) struct Since {
    recorded: Time,
    position: u64,
}

/// The action a proposal holds, as it is recorded once approved: its own
/// facts, given new identifiers, and that the proposal was carried out.
/// `approval`: the entity that approves it, recorded just before.
pub(crate) fn approved(
    frame: &Frame<'_>,
    ids: &mut Ids,
    (proposal, approval): (&Id, &Id),
) -> Checked<(Action, Since)> {
    let one = |entity: &Id, property: &str| -> Checked<_> {
        let held = frame.holds(entity, property, &frame.recorded, None)?;
        Ok(held.into_iter().next())
    };
    let missing = || fault("an approved proposal with nothing proposed");
    let names = one(proposal, APPROVER)?.ok_or_else(missing)?;
    let approver = names.fact.value.as_ref().and_then(reference);
    let approver = approver.ok_or_else(missing)?;
    let since = Since {
        recorded: Time::parse(&names.action.recorded).ok_or_else(missing)?,
        position: names.position,
    };
    let by = names.action;
    let proposed = door_1::proposed(frame.kernel, &by.id)?.ok_or_else(missing)?;
    let mut facts = proposed.facts;
    facts.push(Fact {
        id: ids.fresh().map_err(fault)?,
        entity: proposal.clone(),
        property: CARRIED_OUT.to_owned(),
        value: Some(Value::YesNo(true)),
        valid: frame.recorded.clone(),
        kind: FactKind::Statement,
        target: None,
        version: String::new(),
    });
    for f in &mut facts {
        f.id = ids.fresh().map_err(fault)?;
        f.version = String::new();
    }
    let action = Action {
        id: ids.fresh().map_err(fault)?,
        recorded: frame.recorded.as_str().to_owned(),
        actor: by.actor,
        on_behalf_of: by.on_behalf_of,
        approver: Some(approver),
        approval: Some(approval.as_str().to_owned()),
        source: by.source,
        name: proposed.name,
        reason: proposed.reason,
        confidence: None,
        authority: None,
        task: by.task,
        request_key: None,
        sent: None,
        kind: Some(proposed.kind),
        attachments: proposed.attachments,
        facts,
        proposed: None,
    };
    Ok((action, since))
}

/// Stage 6, the proof of approval (D-94, point 4): the approval is there, of this
/// proposal, recorded by the approver it names, by the act that only the
/// system's own page submits.
pub(crate) fn proved(frame: &Frame<'_>, action: &Action) -> Checked<Option<Reason>> {
    let carried = |f: &&Fact| f.property == CARRIED_OUT;
    let proposal = action.facts.iter().find(carried).map(|f| &f.entity);
    let approval = action.approval.as_deref().and_then(Id::parse);
    if let (Some(proposal), Some(approval)) = (proposal, approval) {
        let held = frame.holds(&approval, APPROVES, &frame.recorded, None)?;
        let proves = |h: &kernel::Holding| {
            h.fact.value.as_ref().and_then(reference).as_ref() == Some(proposal)
                && Some(&h.action.actor) == action.approver.as_ref()
                && h.action.kind.as_deref() == Some(APPROVE)
        };
        if held.iter().any(proves) {
            return Ok(None);
        }
    }
    let by = Source::Code(Code::ApprovalMissing);
    let missing = Reason::new(by, 6, words::NOT_APPROVED);
    Ok(Some(missing.part("approver")))
}

/// **It still fits its kind** (D-93, stage 3; D-159). At its own date, what
/// it ends, retracts, or corrects is in force, and what it adds is not, as
/// asked of any call. And **nothing it touches has changed since it was
/// proposed**: what it replaces, ends, or repairs, in force then, is in force
/// now; and what it adds, or gives where there was nothing, is not there now
/// either. What was proposed is never changed to fit: it is refused.
fn still_fits(frame: &Frame<'_>, facts: &[Fact], since: &Since) -> Checked<()> {
    let mut out = Vec::new();
    for f in facts.iter().filter(|f| f.property != TYPE) {
        let many = frame.property(&f.property)?.is_some_and(|p| p.0.many);
        // What of the property's values this fact is about.
        let meant = |held: Vec<Holding>| {
            held.iter().any(|h| match (&f.target, many) {
                (Some(target), _) => h.fact.id == *target,
                (None, true) => h.fact.value == f.value,
                (None, false) => true,
            })
        };
        let at = |t: &Time| -> Checked<bool> {
            Ok(meant(frame.holds(&f.entity, &f.property, t, None)?))
        };
        let ask = door_2::Ask {
            entity: f.entity.clone(),
            property: f.property.clone(),
            t: since.recorded.clone(),
            r: AsOf::Position(since.position),
        };
        let then = door_2::holds(frame.kernel, &[ask], None)?;
        let then = meant(then.into_iter().flatten().collect());
        let now = at(&frame.recorded)?;
        // One value over another at its own date, stage 2 asks (FACT-14).
        let says = match f.kind {
            FactKind::Ending | FactKind::Retraction | FactKind::Correction if !at(&f.valid)? => {
                Says::NotNow
            }
            FactKind::Statement if many && at(&f.valid)? => Says::Already,
            _ if f.target.is_some() && then && !now => Says::Changed,
            _ if f.target.is_none() && now && !then => Says::Changed,
            _ => continue,
        };
        let why = says.of(&frame.label(&f.property)?);
        out.push(misfit(&f.property, why).at(&f.entity, &f.valid));
    }
    match out.is_empty() {
        true => Ok(()),
        false => Err(Stop::Rejected(out)),
    }
}

/// The proposal made by the action at this position, if it made one: it alone
/// names an approver there, so the last named by then is its own.
pub(crate) fn made(kernel: &Kernel, position: u64) -> Result<Option<Made>, kernel::Error> {
    let named = door_2::last_of(kernel, APPROVER, AsOf::Position(position))?;
    let Some(named) = named.filter(|h| h.position == position) else {
        return Ok(None);
    };
    let proposal = named.fact.entity;
    let state = door_13::state(kernel);
    let now = door_13::last_recorded(kernel)?
        .zip(shared::written::offset_seconds(&state.zone))
        .and_then(|(now, offset)| shared::written::write_instant(now, offset))
        .and_then(|now| Time::parse(&now));
    let Some(now) = now else { return Ok(None) };
    let waits = !is_approved(kernel, &proposal, &now, AsOf::Position(state.last))?;
    Ok(Some(Made { proposal, waits }))
}

fn is_approved(kernel: &Kernel, of: &Id, t: &Time, r: AsOf) -> Result<bool, kernel::Error> {
    let by = [APPROVES.to_owned()];
    let of = std::slice::from_ref(of);
    let approvals = door_10::referring(kernel, of, t, r, Some(&by), None)?;
    Ok(approvals.iter().any(|of| !of.is_empty()))
}

/// What waits for this person's yes: `None` where the proposal is of no one
/// or of another, or is approved already.
pub(crate) fn waits(frame: &Frame<'_>, proposal: &Id, person: &Id) -> Checked<Option<Id>> {
    let held = frame.holds(proposal, APPROVER, &frame.recorded, None)?;
    let theirs = held.into_iter().find(|h| {
        let approver = h.fact.value.as_ref().and_then(reference);
        approver.as_ref() == Some(person)
    });
    let approved = is_approved(frame.kernel, proposal, &frame.recorded, frame.known(None))?;
    Ok(theirs.filter(|_| !approved).map(|h| h.action.id))
}

/// An action as it would be recorded now, before its approval is: the task
/// stands for the approval there is not yet (F-65). What the gate states of
/// it, that it is carried out, stays: with it every rule is asked at this
/// moment too, as it will be when it is recorded.
pub(crate) fn before_approval(action: &mut Action) {
    action.approval = action.task.as_ref().map(|t| t.as_str().to_owned());
}

/// The proof of approval, stage 6.
pub(crate) enum Proof<'a> {
    /// What is missing of it; nothing where it is there, or none is asked.
    Held(Vec<Reason>),
    /// Of this proposal, which nobody has approved yet: asked by "check only".
    Awaited(&'a Id),
}

impl Proof<'_> {
    /// Adds what is missing; or leaves out what says only that the approval
    /// is not there yet. A rule that could not be computed says more.
    pub(crate) fn judge(self, reasons: &mut Vec<Reason>) {
        match self {
            Proof::Held(missing) => reasons.extend(missing),
            Proof::Awaited(proposal) => reasons.retain(|r| {
                let own =
                    matches!(&r.by, Source::Constraint { address, .. } if address == OWN_ACTS);
                !(own && r.entity.as_ref() == Some(proposal) && r.not_computable.is_none())
            }),
        }
    }
}

/// The approval itself, as identity would send it.
pub(crate) fn approval(proposal: &Id, person: &Id) -> Sent {
    let shown = Value::Text {
        text: "sha256:0".into(),
        lang: None,
    };
    let given = BTreeMap::from([("confirmation".to_owned(), Part::Value(shown))]);
    let one = |id: Option<&Id>, given| {
        vec![One {
            id: id.cloned(),
            given,
            ..One::default()
        }]
    };
    let call = Call {
        kind: APPROVE.to_owned(),
        valid: None,
        entities: BTreeMap::from([
            ("approval".to_owned(), one(None, given)),
            ("proposal".to_owned(), one(Some(proposal), BTreeMap::new())),
        ]),
    };
    Sent {
        actor: person.clone(),
        task: None,
        approver: None,
        source: "identity".to_owned(),
        request_key: None,
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        attachments: Vec::new(),
        content: Content::Call(call),
    }
}

/// An approved action, checked through every stage again.
pub(crate) fn check_again(
    frame: &Frame<'_>,
    action: &mut Action,
    since: &Since,
    proof: Proof<'_>,
    warnings: &mut Vec<Warning>,
) -> Checked<()> {
    let kind = action.kind.clone().unwrap_or_default();
    if door_8::kind(frame.graph, &frame.set, &kind)?.is_none() {
        action.kind = None;
        let by = Source::Code(Code::UnknownActionKind);
        let reason = Reason::new(by, 3, words::NO_KIND);
        return Err(Stop::Rejected(vec![reason.part(&kind)]));
    }
    let (Some(task), Some(person)) = (action.task.clone(), action.approver.clone()) else {
        return Err(fault("a proposal with no task or approver"));
    };
    if let Some(reason) = may_repair(frame, &kind, &person)? {
        return Err(Stop::Rejected(vec![reason]));
    }
    let standing = Standing { task, person };
    // What the gate adds itself is not the agent's to see, or not.
    let own: Vec<Fact> = action
        .facts
        .iter()
        .filter(|f| f.property != CARRIED_OUT)
        .cloned()
        .collect();
    still_there(frame, &action.actor, &standing, &own)?;
    // Who may change it, before anything is held against what is recorded
    // (F-43, F-56): the approver may have lost the right since.
    let touches = |f: &Fact| (f.entity.clone(), f.property.clone());
    may_change(frame, action, &own.iter().map(touches).collect::<Vec<_>>())?;
    still_fits(frame, &own, since)?;
    let new = created(&action.facts);
    rest(frame, action, &By::Doors, &new, proof, warnings)
}
