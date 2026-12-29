//! **The starting facts of an example** (F-67; PROOF-30, D-108): the one way
//! by which facts are recorded without being checked, and at times their
//! writer states.
//!
//! **Whether it may be used is read from the kernel itself**, never from who
//! calls: only one of the kind *example*, which fixes its kind at its birth
//! and is never evidence, and only while it is empty. The times stated have a
//! type of their own, [`Starting`], which no door reads from outside and which
//! [`crate::Sent`] never holds.
//!
//! One action per recorded time, in their order, split only where a fact
//! touches another of the same time, into as many as the chain needs: a fact
//! touches only what an earlier action recorded (FACT-9). All or nothing.
//!
//! **Not checked:** constraints, required properties, change rules, and
//! fences (PROOF-30, D-95); nor what the standard asks of a fact by itself or
//! beside others: that a replacement or an ending is later than its target
//! (FACT-10), that a correction has a value to correct (FACT-11), that no
//! retraction is retracted (FACT-13), that one value holds at a time
//! (FACT-14), that a redaction stays (FACT-24), and that a value fits its
//! type (VALUE-2). What the kernel guards holds, and a property or a concept
//! that is not in the set is refused, since a fact names the version it uses.

use std::collections::BTreeMap;

use kernel::door_1::{self, AddError, KernelError};
use kernel::door_9::Kind;
use kernel::{Action, Fact, FactKind, Id, Kernel, Time, Value, door_13};
use model_store::ModelStore;
use model_store::door_1::{At, SetFingerprint, SetResolver};

use crate::answer::{Fault, Stop};
use crate::form::{not_installed, version};
use crate::gate::not_added;
use crate::ids::Ids;
use crate::state::{TYPE, concept};

/// Where they come from (PROOF-10).
const SOURCE: &str = "example";

/// A starting fact, with the time it is recorded as the example states it.
#[derive(Clone, Debug)]
pub struct Starting {
    pub entity: Id,
    pub property: String,
    pub value: Option<Value>,
    pub valid: Time,
    pub recorded: Time,
    pub kind: FactKind,
    /// The one it touches, by its place in the same list: the gate gives the
    /// identifiers.
    pub target: Option<usize>,
}

/// Why none of them is recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotStarted {
    /// The kernel is not an example's.
    NotAnExample,
    /// Something is recorded in it already.
    Begun,
    /// One is not a fact that can be recorded: its place in the list, the
    /// rule of the standard, or `form`, and why.
    Fact {
        which: usize,
        rule: &'static str,
        why: String,
    },
    Fault(Fault),
}

/// Records them; gives the identifier of each, in the order given.
pub fn start<R: SetResolver<Kernel>>(
    kernel: &mut Kernel,
    graph: &ModelStore,
    sets: &R,
    facts: &[Starting],
) -> Result<Vec<Id>, NotStarted> {
    let state = door_13::state(kernel);
    if state.kind != Kind::Example {
        return Err(NotStarted::NotAnExample);
    }
    if state.last != 0 {
        return Err(NotStarted::Begun);
    }
    let zone = shared::written::offset_seconds(&state.zone);
    let zone = zone.ok_or_else(|| system("the kernel's zone is not one"))?;
    let set = match sets.set(kernel, At::Current) {
        Ok(Some(set)) => set,
        _ => return Err(system("which module set the example uses cannot be read")),
    };
    let mut ids = Ids::open().map_err(|e| system(e.to_string()))?;
    let mut given = Vec::new();
    for _ in facts {
        given.push(ids.fresh().map_err(|e| system(e.to_string()))?);
    }
    let mut actions: BTreeMap<(i64, usize), Vec<Fact>> = BTreeMap::new();
    for (which, f) in facts.iter().enumerate() {
        let at = place(facts, which, zone)?;
        let made = Fact {
            id: given[which].clone(),
            entity: f.entity.clone(),
            property: f.property.clone(),
            value: f.value.clone(),
            valid: f.valid.clone(),
            kind: f.kind,
            target: f.target.map(|t| given[t].clone()),
            version: used((graph, &set), facts, which)?,
        };
        actions.entry(at).or_default().push(made);
    }
    if actions.is_empty() {
        return Ok(given);
    }
    // A name for the example, new, so that no rule takes it for anyone in it.
    let actor = ids.fresh().map_err(|e| system(e.to_string()))?;
    let mut group = Vec::new();
    for ((recorded, _), facts) in actions {
        let recorded = shared::written::write_instant(recorded, zone);
        let recorded = recorded.ok_or_else(|| system("a recorded time not of a date"))?;
        let id = ids.fresh().map_err(|e| system(e.to_string()))?;
        group.push(action(id, recorded, &actor, facts));
    }
    match door_1::add(kernel, 0, &group) {
        Ok(_) => Ok(given),
        Err(e) => Err(refused(e, &given)),
    }
}

fn system(why: impl Into<String>) -> NotStarted {
    NotStarted::Fault(Fault::System(why.into().into()))
}

fn wrong(which: usize, rule: &'static str, why: &str) -> NotStarted {
    let why = why.to_owned();
    NotStarted::Fact { which, rule, why }
}

/// When it is recorded, and after how many others of that time: those it
/// touches, one through another.
fn place(facts: &[Starting], which: usize, zone: i64) -> Result<(i64, usize), NotStarted> {
    let seconds = |n: usize| {
        let at = facts[n].recorded.seconds(zone);
        at.ok_or_else(|| wrong(n, "form", "the recorded time is no time"))
    };
    let at = seconds(which)?;
    let (mut before, mut of) = (0, which);
    while let Some(target) = facts[of].target {
        if target >= facts.len() {
            return Err(wrong(of, "FACT-9", "it touches no fact of the example"));
        }
        let then = seconds(target)?;
        if then < at {
            break;
        }
        // So many, and still one more: it leads back to itself.
        if then > at || before == facts.len() {
            let why = "what it touches is not recorded before it";
            return Err(wrong(of, "FACT-9", why));
        }
        (before, of) = (before + 1, target);
    }
    Ok((at, before))
}

/// The version it uses: of a type, that of its concept.
fn used(
    of: (&ModelStore, &SetFingerprint),
    facts: &[Starting],
    which: usize,
) -> Result<String, NotStarted> {
    let f = &facts[which];
    let stated = || {
        // One that states no value is of the concept that it touches.
        let target = f.target.filter(|_| !f.kind.has_value());
        concept(target.map_or(&f.value, |t| &facts[t].value))
    };
    let stated = (f.property == TYPE).then(stated).flatten();
    match version(of, &f.property, stated.as_deref()) {
        Ok(Some(version)) => Ok(version),
        Ok(None) => {
            let (rule, why) = not_installed(&f.property);
            Err(wrong(which, rule, why))
        }
        Err(Stop::Fault(f)) => Err(NotStarted::Fault(f)),
        Err(_) => Err(system("a version that cannot be read")),
    }
}

fn action(id: Id, recorded: String, actor: &Id, facts: Vec<Fact>) -> Action {
    Action {
        id,
        recorded,
        actor: actor.clone(),
        on_behalf_of: None,
        approver: None,
        approval: None,
        source: SOURCE.to_owned(),
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        task: None,
        request_key: None,
        sent: None,
        kind: None,
        proposed: None,
        attachments: Vec::new(),
        facts,
    }
}

/// What the kernel's guard refuses is the example's own mistake here, since
/// nothing checked it before.
fn refused(e: AddError, given: &[Id]) -> NotStarted {
    if let AddError::Refused(KernelError::Form {
        fact: Some(fact),
        rule,
        why,
        ..
    }) = &e
        && let Some(which) = given.iter().position(|id| id == fact)
    {
        return wrong(which, rule, why);
    }
    NotStarted::Fault(not_added(e))
}
