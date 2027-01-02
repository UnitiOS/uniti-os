//! One action sent, from the door to the record (D-93): admission, frame,
//! form, fences, structure, constraints, proof of approval, outcome.

use evaluator::door_3;
use kernel::{
    Action, Closed, FactKind, Id, Kernel, Proposed, door_1, door_8 as rejections, door_13,
};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::{ModelStore, door_8};
use reactions_and_clock::{Clock, door_1 as the_clock};

use crate::agents::{self, PROPOSE, created};
use crate::answer::{
    Answer, Checked, Code, Fault, Reason, Recorded, Rejection, Source, Stop, Warning, fault, time,
};
use crate::call::{Who, counted, expand, misfit};
use crate::ids::Ids;
use crate::proposal::Proof;
use crate::sent::{By, Content, Given, Sent};
use crate::state::Frame;
use crate::{fences, fitting, form, proposal, record, structure, words};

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
    made.map_err(|e| Fault::System(e.to_string().into()))
}

/// The result of an action sent before, by its request key (door 2), for
/// whom it was done: of an agent, `person` is the one of the task it shows
/// (F-72).
pub fn by_key(
    kernel: &Kernel,
    actor: &Id,
    person: Option<&Id>,
    key: &str,
) -> Result<Option<Answer>, Fault> {
    Ok(first(kernel, actor, person, key)?.map(|(answer, _)| answer))
}

fn for_whom(kernel: &Kernel, actor: &Id, task: Option<&Id>) -> Result<Option<Id>, Fault> {
    agents::works_for(kernel, actor, task).map_err(|e| not_told(kernel, &e))
}

/// Whether what an actor did was for this person (F-72): the one it names,
/// or else the one of its task. **A task that does not tell is nobody's**.
/// With neither, it was done for whoever acted, and `person` is none.
fn is_for(
    kernel: &Kernel,
    actor: &Id,
    person: Option<&Id>,
    (named, task): (Option<Id>, Option<Id>),
) -> Result<bool, Fault> {
    Ok(match (named, &task) {
        (None, None) => person.is_none(),
        (None, Some(_)) => {
            let told = for_whom(kernel, actor, task.as_ref())?;
            told.is_some() && told.as_ref() == person
        }
        (named, _) => named.as_ref() == person,
    })
}

/// The first result of a request key, and the fingerprint of what was sent
/// under it, where one is kept: gone with a value erased, there is nothing
/// left to compare with (F-38). **For whom it was is asked first**: of
/// another's, nothing but that the key was used (F-72).
fn first(
    kernel: &Kernel,
    actor: &Id,
    person: Option<&Id>,
    key: &str,
) -> Result<Option<(Answer, Option<String>)>, Fault> {
    let failed = |e: kernel::Error| not_told(kernel, &e);
    // One found here is the first result, whatever closes writing; that a key
    // was never used, door 1 says only where that is known.
    let rejected = rejections::by_request_key(kernel, actor, key).map_err(failed)?;
    if let Some((_, mut of)) = rejected {
        let names = (of.tried.on_behalf_of.clone(), of.tried.task.clone());
        if !is_for(kernel, actor, person, names)? {
            return Ok(Some((Answer::KeyReused, None)));
        }
        let sent = of.tried.sent.take();
        return match record::first(of) {
            Ok(rejection) => Ok(Some((Answer::Rejected(rejection), sent))),
            Err(Stop::Fault(f)) => Err(f),
            Err(_) => Err(Fault::System("a rejection that cannot be read".into())),
        };
    }
    let recorded = door_1::by_request_key(kernel, actor, key).map_err(failed)?;
    let Some((position, action, at)) = recorded else {
        return Ok(None);
    };
    // Where the kernel cannot tell, that is said: it is neither theirs nor
    // another's.
    let done = door_1::done_for(kernel, &action).map_err(failed)?;
    let done = done.ok_or_else(|| Fault::System("an action found is not there".into()))?;
    let by_agent = done.person.is_some();
    if !is_for(kernel, actor, person, (done.person, done.task))? {
        return Ok(Some((Answer::KeyReused, None)));
    }
    let sent = door_1::sent(kernel, &action).map_err(failed)?;
    // Theirs, from here on. That it is recorded is known, and told also where
    // what it proposed cannot be read: past a break of the chain.
    let made = match by_agent {
        true => proposal::made(kernel, position).ok().flatten(),
        false => None,
    };
    let offset = shared::written::offset_seconds(&door_13::state(kernel).zone);
    let recorded = offset.and_then(|o| shared::written::write_instant(at, o));
    let answer = Answer::First {
        action,
        position,
        recorded: recorded.ok_or_else(|| Fault::System("a time not of a date".into()))?,
        made,
    };
    Ok(Some((answer, sent)))
}

fn take<R: SetResolver<Kernel>>(
    kernel: &mut Kernel,
    graph: &ModelStore,
    sets: &R,
    clock: &Clock,
    by: &By,
    sent: &Sent,
) -> Result<Answer, Fault> {
    if let Some(why) = no_example(kernel, by, sent) {
        return Ok(Answer::Door(why.to_owned()));
    }
    if let Some(key) = &sent.request_key {
        let person = for_whom(kernel, &sent.actor, sent.task.as_ref())?;
        let person = person.as_ref();
        if let Some((answer, before)) = first(kernel, &sent.actor, person, key)? {
            let other = before.is_some_and(|before| sent.is_other(&before, person));
            return Ok(if other { Answer::KeyReused } else { answer });
        }
    }
    if let Some(closed) = closed(kernel) {
        return Err(closed);
    }
    let judged = judged(kernel, graph, sets, clock, by, sent);
    let approves = match &judged {
        Ok(Judged::Passed(action, new, _)) => {
            let approval = new.first().map(|(_, id)| id.clone());
            proposal::approves(action).zip(approval)
        }
        _ => None,
    };
    let mut answer = outcome(kernel, judged)?;
    // Approved, and recorded so; then what was approved, an action of its
    // own, whatever becomes of it.
    if let (Answer::Recorded(done), Some((proposal, approval))) = (&mut answer, approves) {
        let again = judged_again(kernel, graph, sets, clock, (&proposal, &approval));
        let told = outcome(kernel, again).unwrap_or_else(Answer::Fault);
        done.carried_out = Some(Box::new(told));
    }
    Ok(answer)
}

/// Why this is not sent as an example's action (F-69): asked before anything
/// else, so that nothing of it is recorded, nor kept as rejected.
fn no_example(kernel: &Kernel, by: &By, sent: &Sent) -> Option<&'static str> {
    let By::Example { kind, .. } = by else {
        return None;
    };
    if door_13::state(kernel).kind != door_13::Kind::Example {
        Some("an example's action is recorded in the kernel of an example only")
    } else if sent.request_key.is_some() {
        Some("an example has no request key")
    } else if kind.is_some() && !matches!(sent.content, Content::Facts(_)) {
        Some("a call names its kind itself")
    } else {
        None
    }
}

/// The kind of action it is sent as.
fn called<'s>(by: &'s By, sent: &'s Sent) -> Option<&'s str> {
    match (&sent.content, by) {
        (Content::Call(call), _) => Some(&call.kind),
        (Content::Propose(_), _) => Some(PROPOSE),
        (Content::Facts(_), By::Example { kind, .. }) => kind.as_deref(),
        (Content::Facts(_), _) => None,
    }
}

/// What was judged, recorded: as an action, or as one rejected.
fn outcome(kernel: &mut Kernel, judged: Checked<Judged>) -> Result<Answer, Fault> {
    let checked_at = door_13::state(kernel).last;
    let (action, new, warnings) = match judged {
        Ok(Judged::Passed(action, new, warnings)) => (action, new, warnings),
        Ok(Judged::Rejected(tried, rejection)) => {
            // Kept before it is told: one that cannot be is no result yet.
            let kept = record::record(tried, &rejection);
            rejections::keep(kernel, &kept).map_err(not_added)?;
            return Ok(Answer::Rejected(rejection));
        }
        Err(Stop::Fault(f)) => return Err(f),
        Err(Stop::Door(why)) => return Ok(Answer::Door(why)),
        Err(Stop::AsWritten) => return Ok(Answer::AsWritten),
        Err(Stop::TooManyWays) => return Ok(Answer::TooManyWays),
        Err(Stop::Rejected(_)) => {
            return Err(Fault::System("rejected, and nothing was tried".into()));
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
        carried_out: None,
    }))
}

enum Judged {
    Passed(Action, Vec<(String, Id)>, Vec<Warning>),
    Rejected(record::Tried, Rejection),
}

fn judged<R: SetResolver<Kernel>>(
    kernel: &Kernel,
    graph: &ModelStore,
    sets: &R,
    clock: &Clock,
    by: &By,
    sent: &Sent,
) -> Checked<Judged> {
    let now = the_clock::instant(clock);
    let frame = Frame::new(kernel, graph, clock, set(kernel, sets, by)?, now)?;
    let birth = matches!(by, By::Birth { .. });
    if let By::Example {
        kind: Some(kind), ..
    } = by
        && door_8::kind(graph, &frame.set, kind)?.is_some_and(|k| k.as_written)
    {
        return Err(Stop::AsWritten);
    }
    may_enter(&frame, birth, sent)?;
    let mut ids = Ids::open().map_err(fault)?;
    let mut tried = head(&frame, &mut ids, by, sent)?;
    let (mut warnings, mut new) = (Vec::new(), Vec::new());
    let beside = (&mut warnings, &mut new);
    let checked = check(&frame, &mut ids, by, sent, &mut tried, beside);
    told(&frame, checked, tried, called(by, sent), (new, warnings))
}

/// An approved action, checked again at this moment (D-93, point 5).
fn judged_again<R: SetResolver<Kernel>>(
    kernel: &Kernel,
    graph: &ModelStore,
    sets: &R,
    clock: &Clock,
    of: (&Id, &Id),
) -> Checked<Judged> {
    let now = the_clock::instant(clock);
    let frame = Frame::new(kernel, graph, clock, set(kernel, sets, &By::Doors)?, now)?;
    let mut ids = Ids::open().map_err(fault)?;
    let (mut tried, since) = proposal::approved(&frame, &mut ids, of)?;
    let kind = tried.kind.clone();
    let new = created(&tried.facts);
    let mut warnings = Vec::new();
    let missing = proposal::proved(&frame, &tried)?;
    let proof = Proof::Held(missing.into_iter().collect());
    let checked = proposal::check_again(&frame, &mut tried, &since, proof, &mut warnings);
    told(&frame, checked, tried, kind.as_deref(), (new, warnings))
}

/// A proposal that waits for one person's yes.
#[derive(Clone, Debug, PartialEq)]
pub struct Waiting {
    /// The action that proposes it.
    pub action: Id,
    /// Why it would be refused if they approved it now: of this moment, and
    /// no promise.
    pub refused: Option<Rejection>,
    /// The order number of the state it was checked against (D-98).
    pub checked_at: u64,
    /// What would be told beside its recording.
    pub warnings: Vec<Warning>,
}

/// "Would this be accepted now?" of a proposal (door 3): every stage, and
/// nothing recorded. `None`: nothing of it waits for this person.
pub fn check_only<R: SetResolver<Kernel>>(
    kernel: &Kernel,
    graph: &ModelStore,
    sets: &R,
    clock: &Clock,
    (proposal, person): (&Id, &Id),
) -> Result<Option<Waiting>, Fault> {
    let checked = || -> Checked<Option<Waiting>> {
        let now = the_clock::instant(clock);
        let frame = Frame::new(kernel, graph, clock, set(kernel, sets, &By::Doors)?, now)?;
        let Some(action) = proposal::waits(&frame, proposal, person)? else {
            return Ok(None);
        };
        // First the approval, whose own rules may refuse it (D-94): then
        // nothing of the two would be recorded.
        let approval = proposal::approval(proposal, person);
        let approval = judged(kernel, graph, sets, clock, &By::Identity, &approval)?;
        let (refused, warnings) = match approval {
            Judged::Rejected(_, rejection) => (Some(rejection), Vec::new()),
            Judged::Passed(_, _, mut warned) => {
                let mut ids = Ids::open().map_err(fault)?;
                let of = (proposal, proposal);
                let (mut tried, since) = proposal::approved(&frame, &mut ids, of)?;
                proposal::before_approval(&mut tried);
                let kind = tried.kind.clone();
                let new = created(&tried.facts);
                let mut warnings = Vec::new();
                let proof = Proof::Awaited(proposal);
                let checked =
                    proposal::check_again(&frame, &mut tried, &since, proof, &mut warnings);
                match told(&frame, checked, tried, kind.as_deref(), (new, warnings))? {
                    Judged::Rejected(_, rejection) => (Some(rejection), Vec::new()),
                    Judged::Passed(_, _, warnings) => {
                        warned.extend(warnings);
                        (None, warned)
                    }
                }
            }
        };
        Ok(Some(Waiting {
            action,
            checked_at: frame.last,
            refused,
            warnings,
        }))
    };
    checked().map_err(|e| match e {
        Stop::Fault(f) => f,
        _ => Fault::System("a proposal that cannot be checked".into()),
    })
}

fn told(
    frame: &Frame<'_>,
    checked: Checked<()>,
    tried: Action,
    called: Option<&str>,
    (new, warnings): (Vec<(String, Id)>, Vec<Warning>),
) -> Checked<Judged> {
    match checked {
        Ok(()) => Ok(Judged::Passed(tried, new, warnings)),
        Err(Stop::Rejected(reasons)) => {
            let rejection = Rejection {
                first: false,
                checked_at: frame.last,
                new,
                reasons,
                warnings,
            };
            Ok(Judged::Rejected(
                record::named(frame, tried, called)?,
                rejection,
            ))
        }
        Err(stop) => Err(stop),
    }
}

/// What is told where a request key, or whose it is, cannot be read: that
/// writing is closed, if it is, before anything else.
fn not_told(kernel: &Kernel, e: &kernel::Error) -> Fault {
    closed(kernel).unwrap_or_else(|| not_found(e))
}

/// A request key could not be looked for. Where the indexes lack what was
/// recorded, it may be there: never told as not recorded (F-32, F-59).
fn not_found(e: &kernel::Error) -> Fault {
    match e {
        kernel::Error::Behind => Fault::RecordingUnknown,
        e => Fault::System(e.to_string().into()),
    }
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

pub(crate) fn not_added(e: door_1::AddError) -> Fault {
    use door_1::AddError;
    match e {
        AddError::Unknown(_) => Fault::RecordingUnknown,
        AddError::WritingClosed(c) => why_closed(&c),
        // What the kernel guards was checked before, each as a rejection of
        // its own: one that reaches it is missing here.
        AddError::Refused(e) => Fault::System(format!("the kernel refuses it: {e}").into()),
        AddError::Disk(why) => Fault::System(format!("the disk refused: {why}").into()),
    }
}

pub(crate) fn set<R: SetResolver<Kernel>>(
    kernel: &Kernel,
    sets: &R,
    by: &By,
) -> Checked<SetFingerprint> {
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

/// What is told beside a refusal: warnings, and the entities it would have
/// made.
pub(crate) type Beside<'a> = (&'a mut Vec<Warning>, &'a mut Vec<(String, Id)>);

/// Every stage. `action`, the frame at first, holds at any end what was tried
/// as far as it became facts; passed, it is ready to be recorded.
fn check(
    frame: &Frame<'_>,
    ids: &mut Ids,
    by: &By,
    sent: &Sent,
    action: &mut Action,
    beside: Beside<'_>,
) -> Checked<()> {
    let birth = matches!(by, By::Birth { .. });
    if !birth && !frame.example {
        let Some(standing) = agents::standing(frame, &sent.actor, sent.task.as_ref())? else {
            fences::may_try(frame, by, sent)?;
            return stages(frame, ids, by, sent, action, beside);
        };
        action.on_behalf_of = Some(standing.person.clone());
        let proposes = agents::may_try(frame, sent, &standing)?;
        // Its proposing is covered by what its person allowed when the task
        // began (D-297): they approve it, by that. Said of a proposal alone:
        // what may not be tried is kept as it was sent (CALC-42).
        action.approver = Some(standing.person.clone());
        action.approval = Some(standing.task.as_str().to_owned());
        let of = (proposes, &standing);
        return proposal::propose(frame, ids, sent, of, action, beside);
    }
    stages(frame, ids, by, sent, action, beside)
}

/// From what is sent to the whole of it judged, once it may be tried.
pub(crate) fn stages(
    frame: &Frame<'_>,
    ids: &mut Ids,
    by: &By,
    sent: &Sent,
    action: &mut Action,
    (warnings, made): Beside<'_>,
) -> Checked<()> {
    if let Content::Call(call) = &sent.content {
        counted(frame, call)?;
    }
    if !matches!(by, By::Birth { .. }) {
        // Of an example kernel too: they are content, which its examples
        // prove.
        fences::may_change(frame, action, &fences::stated(frame, &sent.content)?)?;
    }
    as_facts(frame, ids, action, by, sent, made)?;
    rest(frame, action, by, made, Proof::Held(Vec::new()), warnings)
}

/// Every stage from the form of its facts on.
pub(crate) fn rest(
    frame: &Frame<'_>,
    action: &mut Action,
    by: &By,
    made: &[(String, Id)],
    proof: Proof<'_>,
    warnings: &mut Vec<Warning>,
) -> Checked<()> {
    let birth = matches!(by, By::Birth { .. });
    // 2. The form of facts; 3. fences: each stops.
    let targets = form::check(frame, action, made, birth)?;
    if !birth {
        // Asked again of the facts themselves, for whatever the declaration
        // of the kind did not say.
        let touches = |f: &kernel::Fact| (f.entity.clone(), f.property.clone());
        let stated: Vec<_> = action.facts.iter().map(touches).collect();
        fences::may_change(frame, action, &stated)?;
    }
    if !frame.example {
        fences::check(frame, action, by, &targets)?;
    }

    // 4. Structure; 5. constraints; 6. the proof of approval: gathered.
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
    let mut reasons = structure::check(frame, action, &targets, warnings)?;
    constraints(frame, action, by, &mut reasons, warnings)?;
    proof.judge(&mut reasons);
    if !reasons.is_empty() {
        return Err(Stop::Rejected(reasons));
    }
    // The organisation's alone: a time zone of a concept of a module's own is
    // ordinary (CONCEPT-7).
    let mut zone = false;
    for f in action.facts.iter().filter(|f| f.property == TIME_ZONE) {
        let periods = frame.types_over_time(&f.entity, Some(action))?;
        for (_, types) in periods {
            zone |= frame.is_a(&types, ORGANISATION)?;
        }
    }
    if !birth && !frame.example && zone {
        return Err(Stop::Rejected(vec![misfit(TIME_ZONE, words::TIME_ZONE)]));
    }
    Ok(())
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

/// Frame (stage 1): who acts, and when it is recorded; and facts sent as
/// written, for they are facts already.
fn head(frame: &Frame<'_>, ids: &mut Ids, by: &By, sent: &Sent) -> Checked<Action> {
    let mut facts = Vec::new();
    if let Content::Facts(given) = &sent.content {
        written(frame, ids, given, &mut facts)?;
    }
    let kind = match (called(by, sent), &sent.content) {
        (Some(PROPOSE), Content::Propose(_)) => Some(PROPOSE.to_owned()),
        // One that is not installed is told apart from the frame.
        (Some(kind), _) => door_8::kind(frame.graph, &frame.set, kind)?
            .is_some()
            .then(|| kind.to_owned()),
        (None, _) => None,
    };
    let on_behalf_of = match by {
        By::Example { on_behalf_of, .. } => on_behalf_of.clone(),
        _ => None,
    };
    let proposed = match &sent.content {
        Content::Propose(p) => Some(Box::new(Proposed {
            kind: p.call.kind.clone(),
            name: p.name.clone(),
            reason: p.reason.clone(),
            attachments: p.attachments.clone(),
            facts: Vec::new(),
        })),
        _ => None,
    };
    // Compared only under a key (D-97, rule c).
    let compared = match &sent.request_key {
        None => None,
        Some(_) => {
            let person = agents::works_for(frame.kernel, &sent.actor, sent.task.as_ref())?;
            Some(sent.fingerprint(person.as_ref()))
        }
    };
    // Whom an agent names is kept too, where it may not (CALC-42).
    let named = match &sent.content {
        Content::Propose(p) => p.approver.clone(),
        _ => None,
    };
    Ok(Action {
        id: ids.fresh().map_err(fault)?,
        recorded: frame.recorded.as_str().to_owned(),
        actor: sent.actor.clone(),
        on_behalf_of,
        approver: sent.approver.clone().or(named),
        approval: None,
        source: sent.source.clone(),
        name: sent.name.clone(),
        reason: sent.reason.clone(),
        confidence: sent.confidence.clone(),
        authority: sent.authority.clone(),
        task: sent.task.clone(),
        request_key: sent.request_key.clone(),
        sent: compared,
        kind,
        proposed,
        attachments: sent.attachments.clone(),
        facts,
    })
}

fn written(
    frame: &Frame<'_>,
    ids: &mut Ids,
    given: &[Given],
    facts: &mut Vec<kernel::Fact>,
) -> Checked<()> {
    for g in given {
        facts.push(g.fact(ids.fresh().map_err(fault)?, &frame.recorded));
    }
    Ok(())
}

/// A call turned into facts, and what a birth records beside it.
fn as_facts(
    frame: &Frame<'_>,
    ids: &mut Ids,
    action: &mut Action,
    by: &By,
    sent: &Sent,
    made: &mut Vec<(String, Id)>,
) -> Checked<()> {
    let reason = sent.reason.as_deref().unwrap_or("").trim();
    let kind = |of: &str| {
        let kind = door_8::kind(frame.graph, &frame.set, of)?;
        kind.ok_or_else(|| {
            let by = Source::Code(Code::UnknownActionKind);
            let reason = Reason::new(by, 3, words::NO_KIND);
            Stop::Rejected(vec![reason.part(of)])
        })
    };
    let who = Who {
        actor: &sent.actor,
        approver: sent.approver.as_ref(),
        reason: !reason.is_empty(),
    };
    match &sent.content {
        // A proposal is two calls, each checked by itself.
        Content::Propose(_) => {}
        Content::Facts(_) => {
            if let Some(of) = called(by, sent) {
                fitting::check(frame, ids, action, &kind(of)?, &who)?;
            }
        }
        Content::Call(call) => {
            let kind = kind(&call.kind)?;
            let x = expand(frame, ids, &kind, call, &who)?;
            action.facts = x.facts;
            *made = x.new;
        }
    }
    if let By::Birth { beside, .. } = by {
        written(frame, ids, beside, &mut action.facts)?;
    }
    Ok(())
}

/// The rule by which what is installed changes only by installing.
const ONLY_BY_INSTALLING: &str = "uniti-base/permissions/own_acts_only_organisation";

/// 5. Constraints: the evaluator reads every one, before and after (D-109).
fn constraints(
    frame: &Frame<'_>,
    action: &Action,
    by: &By,
    reasons: &mut Vec<Reason>,
    warnings: &mut Vec<Warning>,
) -> Checked<()> {
    let checked = door_3::check(frame.kernel, frame.graph, &frame.set, action)?;
    for n in checked.refused {
        // "Only by installing": this is installing, and the fences saw that
        // it states what is installed alone.
        if matches!(by, By::Install) && n.constraint == ONLY_BY_INSTALLING {
            continue;
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_the_indexes_may_lack_is_not_called_unused() {
        let told = not_found(&kernel::Error::Behind);
        assert!(matches!(told, Fault::RecordingUnknown));
        assert!(matches!(
            not_found(&kernel::Error::NotBorn),
            Fault::System(_)
        ));
    }
}
