//! Stage 2 — **the form of facts, and the fit of their values** (D-93): the
//! standard's rules that need only the facts before the action. Any of them
//! broken, checking stops: the state after a wrong action has no defined
//! reading.

use std::collections::{BTreeMap, HashSet};

use kernel::{Action, Fact, FactKind, Holding, Id, door_2};
use model_store::door_1::SetFingerprint;
use model_store::{ModelStore, door_6, door_7, door_13};

use crate::answer::{Checked, Reason, Source, Stop};
use crate::state::{Frame, TYPE, concept, written};
use crate::words::{self, Says};

fn broken(rule: &'static str, why: impl Into<String>) -> Reason {
    Reason::new(Source::Rule(rule.to_owned()), 2, why)
}

/// Checks the facts, and fills in the version each uses. Gives the facts the
/// action touches, by identifier. `new`: the entities it creates.
pub fn check(
    frame: &Frame<'_>,
    action: &mut Action,
    new: &[(String, Id)],
    birth: bool,
) -> Checked<BTreeMap<Id, Holding>> {
    let mut out: Vec<Reason> = Vec::new();
    for (name, id) in new {
        if door_2::used(frame.kernel, id)?.is_some() {
            let reason = broken("FACT-5", "the identifier of a new entity is used");
            out.push(reason.at(id, &frame.recorded).part(name));
        }
    }
    // Told alone: that a value is in force too would say what is recorded of
    // the one there is (D-93, point 1).
    if !out.is_empty() {
        return Err(Stop::Rejected(out));
    }
    // Each with the first fact that names it.
    let mut entities: BTreeMap<&Id, &Fact> = BTreeMap::new();
    for f in &action.facts {
        entities.entry(&f.entity).or_insert(f);
    }
    for (_, id) in new {
        entities.remove(id);
    }
    for (id, f) in entities {
        use door_2::Use;
        if let Some(Use::Action | Use::Fact) = door_2::used(frame.kernel, id)? {
            let reason = broken("FACT-5", "the identifier is that of something else");
            out.push(reason.at(id, &f.valid).part(&f.property));
        }
    }
    let targets = targets(frame, action)?;
    versions(frame, action, &targets, &mut out)?;
    for f in &action.facts {
        let mut say = |rule, why: &str| {
            let reason = broken(rule, why).at(&f.entity, &f.valid);
            out.push(reason.part(&f.property));
        };
        let of = |says: Says| Ok::<_, Stop>(says.of(&frame.label(&f.property)?));
        match (&f.value, f.kind.has_value()) {
            (Some(v), true) => {
                // One not recorded at all was told with its version.
                let known = f.property != TYPE && !f.version.is_empty();
                match (v.check(), written(v)) {
                    (Err(why), _) => say("VALUE-1", why),
                    (Ok(()), _) if !known => {}
                    (Ok(()), None) => say("VALUE-5", &of(Says::Value("VALUE-5"))?),
                    (Ok(()), Some(v)) => {
                        if let Err(m) = door_7::fits(frame.graph, &frame.set, &f.property, &v)? {
                            say(m.rule, &of(Says::Value(m.rule))?);
                        }
                    }
                }
            }
            (None, false) => {}
            _ => say(
                "FACT-2",
                "a value is stated exactly where its kind states one",
            ),
        }
        use FactKind::{Correction, Ending, Redaction, Replacement, Retraction};
        if f.property == TYPE && matches!(f.kind, Replacement | Ending) {
            say(
                "CONCEPT-14",
                "a type is never replaced or ended: it is corrected or retracted",
            );
        }
        if f.kind == FactKind::Statement {
            if f.target.is_some() {
                say("FACT-9", "a statement touches no fact");
            }
            continue;
        }
        let Some(t) = target(f, &targets) else {
            say(
                "FACT-9",
                "it names one fact recorded before, of the same property",
            );
            continue; // a target that does not count says nothing more
        };
        if matches!(f.kind, Replacement | Ending)
            && frame.seconds(&f.valid) <= frame.seconds(&t.valid)
        {
            say("FACT-10", &of(Says::TooEarly)?);
        }
        if f.kind == Correction && !t.kind.has_value() {
            say("FACT-11", "only a fact with a value is corrected");
        }
        if f.kind == Retraction && t.kind == Retraction {
            say("FACT-13", "a retraction is not retracted");
        }
        if matches!(f.kind, Correction | Retraction) && t.kind == Redaction {
            say("FACT-24", "a redaction stays");
        }
    }
    one_value(frame, &action.facts, &targets, &mut out)?;
    if !frame.example {
        provenance(frame, action, birth, &mut out)?;
    }
    if out.is_empty() {
        Ok(targets)
    } else {
        Err(Stop::Rejected(out))
    }
}

fn targets(frame: &Frame<'_>, action: &Action) -> Checked<BTreeMap<Id, Holding>> {
    let named = action.facts.iter().filter_map(|f| f.target.clone());
    let named: Vec<Id> = named.collect();
    let found = door_2::facts(frame.kernel, &named)?;
    let pairs = named.into_iter().zip(found);
    Ok(pairs.filter_map(|(id, h)| Some((id, h?))).collect())
}

/// The fact it names, if it counts: recorded before, of the same entity and
/// property (FACT-9).
fn target<'t>(f: &Fact, targets: &'t BTreeMap<Id, Holding>) -> Option<&'t Fact> {
    let target = f.target.as_ref().and_then(|t| targets.get(t));
    let same = |t: &&Fact| t.entity == f.entity && t.property == f.property;
    target.map(|h| &h.fact).filter(same)
}

/// The version of the module of a property; of a type, that of the concept it
/// states. `None`: it is not installed.
pub(crate) fn version(
    (graph, set): (&ModelStore, &SetFingerprint),
    property: &str,
    stated: Option<&str>,
) -> Checked<Option<String>> {
    if property != TYPE {
        return Ok(door_7::recorded(graph, set, property)?.map(|p| p.1));
    }
    let of = |c| door_6::version(graph, set, c);
    Ok(stated.map(of).transpose()?.flatten())
}

/// The rule that one of no version breaks, and why.
pub(crate) fn not_installed(property: &str) -> (&'static str, &'static str) {
    match property == TYPE {
        true => ("FACT-7", "a type states a concept that is installed"),
        false => (
            "CONCEPT-6",
            "no recorded property of this address is installed",
        ),
    }
}

/// The version of the module of each property; of a type, that of its
/// concept. A fact that states no value is of the version of its target,
/// where the model has the property no more.
fn versions(
    frame: &Frame<'_>,
    action: &mut Action,
    targets: &BTreeMap<Id, Holding>,
    out: &mut Vec<Reason>,
) -> Checked<()> {
    for f in &mut action.facts {
        let target = f.target.as_ref().and_then(|t| targets.get(t));
        // One that states a value states a concept of its own.
        let touched = target.filter(|_| f.property == TYPE && !f.kind.has_value());
        let of_target = touched.and_then(|h| concept(&h.fact.value));
        let stated = concept(&f.value).or(of_target);
        let version = version((frame.graph, &frame.set), &f.property, stated.as_deref())?;
        let of_target = target.map(|h| h.fact.version.clone());
        match version.or(of_target.filter(|_| !f.kind.has_value())) {
            Some(v) => f.version = v,
            // It touches nothing recorded, which is told below.
            None if !f.kind.has_value() => {}
            None => {
                let (rule, why) = not_installed(&f.property);
                let reason = broken(rule, why).at(&f.entity, &f.valid);
                out.push(reason.part(&f.property));
            }
        }
    }
    Ok(())
}

/// FACT-14: of a property with one value, a second one in force is never
/// stated. "In force" is read before the action, at the valid time of the
/// fact.
pub(crate) fn one_value(
    frame: &Frame<'_>,
    facts: &[Fact],
    targets: &BTreeMap<Id, Holding>,
    out: &mut Vec<Reason>,
) -> Checked<()> {
    let mut stated: HashSet<(&Id, &str, i64)> = HashSet::new();
    for f in facts {
        let one = match f.property == TYPE {
            true => false,
            false => frame.property(&f.property)?.is_some_and(|p| !p.0.many),
        };
        if !one || !f.kind.has_value() {
            continue;
        }
        let now = match f.kind {
            FactKind::Correction => Vec::new(),
            _ => frame.holds(&f.entity, &f.property, &f.valid, None)?,
        };
        let mut say = |why: &str| {
            let reason = broken("FACT-14", why).at(&f.entity, &f.valid);
            out.push(reason.part(&f.property));
        };
        let its_target = |h: &Holding| Some(&h.fact.id) == f.target.as_ref();
        match f.kind {
            FactKind::Statement if !now.is_empty() => {
                say("a value is in force: it is replaced or corrected");
            }
            // A target that does not count says nothing more.
            FactKind::Replacement
                if target(f, targets).is_some() && !now.iter().any(its_target) =>
            {
                say("what it replaces is not in force then");
            }
            _ => {}
        }
        if !stated.insert((&f.entity, &f.property, frame.seconds(&f.valid))) {
            say("two values for one property at one time");
        }
    }
    Ok(())
}

/// FACT-20 and FACT-21. The source (FACT-19) is held at the door.
fn provenance(
    frame: &Frame<'_>,
    action: &Action,
    birth: bool,
    out: &mut Vec<Reason>,
) -> Checked<()> {
    use FactKind::{Correction, Redaction, Retraction};
    let repairs = |k: FactKind| matches!(k, Correction | Retraction | Redaction);
    let reason = action.reason.as_deref().unwrap_or("").trim();
    if reason.is_empty() && action.facts.iter().any(|f| repairs(f.kind)) {
        out.push(broken("FACT-21", words::REASON).part("reason"));
    }
    // At the birth alone, the actor is created in the same action (D-41) —
    // and after a wrong action, nothing is defined.
    if birth && !out.is_empty() {
        return Ok(());
    }
    let after = birth.then_some(action);
    let types = frame.types(&action.actor, &frame.recorded, after)?;
    let types: Vec<&str> = types.iter().map(String::as_str).collect();
    let actor = door_13::actor(frame.graph, &frame.set, &types)?;
    if actor == Some(door_13::Actor::Person) {
        return Ok(());
    }
    // An agent's is the one it works for: whether they approved is asked
    // apart, stage 6. Outside systems, and the system itself, act later.
    if let (Some(door_13::Actor::Agent), Some(approver)) = (actor, &action.approver) {
        let types = frame.types(approver, &frame.recorded, None)?;
        let types: Vec<&str> = types.iter().map(String::as_str).collect();
        if door_13::actor(frame.graph, &frame.set, &types)? == Some(door_13::Actor::Person) {
            return Ok(());
        }
    }
    let why = "the actor is not responsible alone: an approver is named";
    out.push(broken("FACT-20", why).part("approver"));
    Ok(())
}
