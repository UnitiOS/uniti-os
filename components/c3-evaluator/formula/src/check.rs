//! **An action held against the constraints** of its module set, before it
//! is recorded (`form/06` §2.12; D-104, D-109): each constraint read after
//! the action — the kernel plus the action — and, where it counts, before.
//!
//! | Constraint | Read for | At |
//! |---|---|---|
//! | That reads the action (CALC-57) | The entities the action touches | The times the action touches |
//! | Any other | Every entity of its concept | Those times, and every later valid time of a fact |
//!
//! One not computable, or empty, is not met, with its reason (CALC-39); one
//! whose computing meets an operation not built yet ends the checking in a
//! fault. One
//! not met before either is an old violation: reported, and it refuses
//! nothing. **What was read is not given yet** (the read set, D-97): in slice
//! 1 of stage 1 one action at a time is checked and recorded.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use evaluator_value::{Reason, Time};
use kernel::{Action, AsOf, FactKind, Id, Kernel, door_2, door_4, door_13};
use model_store::door_14::{Address, Plans, Rule, RuleKind};

use crate::compute::{Env, Evaluator};
use crate::facts::{Facts, TYPE, time};
use crate::value::{Computed, Fault, Place, Stop, Value, wrong};

/// A constraint not met (CALC-41).
#[derive(Clone, Debug, PartialEq)]
pub struct NotMet {
    pub constraint: Address,
    /// The module it comes from, with its exact version: `owner/module@v1`.
    pub module: String,
    pub entity: Id,
    /// The valid time at which it fails.
    pub at: Time,
    /// Its message, by language.
    pub message: BTreeMap<String, String>,
    /// Why, if it could not be computed, or gave nothing.
    pub reason: Option<(Reason, String, Option<Place>)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Checked {
    /// What refuses the action: met before it, or not read before it.
    pub refused: Vec<NotMet>,
    /// Not met before it either (`form/06` §2.12, step 4).
    pub old: Vec<NotMet>,
    /// A constraint read the recorded time of the action: it is checked
    /// again at the time given in the end (F-22).
    pub by_recorded_time: bool,
}

/// Checks an action not yet recorded, after the last one recorded. Every
/// fact it touches is recorded already (FACT-9).
pub fn check(kernel: &Kernel, plans: &Plans, action: &Action) -> Result<Checked, Fault> {
    Check::new(kernel, plans, action)
        .and_then(|c| c.run())
        .map_err(|stop| match stop {
            Stop::Fault(f) => f,
            Stop::Reason { reason, detail, .. } => {
                Fault::Wrong(format!("{}: {detail}", reason.written()))
            }
        })
}

struct Check<'a> {
    plans: &'a Plans,
    action: &'a Action,
    evaluator: Evaluator<'a>,
    /// The times the action touches, in order (`form/04` §2.7).
    touched: Vec<Time>,
    /// Those, and every later valid time of a fact.
    from_then: Vec<Time>,
}

impl<'a> Check<'a> {
    fn new(kernel: &'a Kernel, plans: &'a Plans, action: &'a Action) -> Computed<Check<'a>> {
        let state = door_13::state(kernel);
        let Some(zone) = shared::written::offset_seconds(&state.zone) else {
            return wrong(format!("{:?} is not a time zone", state.zone));
        };
        let now = Facts::new(kernel, AsOf::Position(state.last + 1), Some(action), zone);
        let mut evaluator = Evaluator::new(plans, Rc::new(now), zone);
        evaluator.before = Some(Facts::new(kernel, AsOf::Position(state.last), None, zone));
        evaluator.action = Some(action);

        let mut touched: Vec<kernel::Time> = action.facts.iter().map(|f| f.valid.clone()).collect();
        let targets = action.facts.iter().filter(|f| {
            use FactKind::{Correction, Redaction, Retraction};
            matches!(f.kind, Correction | Retraction | Redaction)
        });
        let targets: Vec<Id> = targets.filter_map(|f| f.target.clone()).collect();
        for found in door_2::facts(kernel, &targets)? {
            match found {
                Some(h) => touched.push(h.fact.valid),
                None => return wrong("a fact it touches is not recorded (FACT-9)"),
            }
        }
        let seconds = |t: &kernel::Time| t.seconds(zone).unwrap_or(i64::MIN);
        let later = match touched.iter().min_by_key(|t| seconds(t)) {
            Some(first) => door_4::later(kernel, first, Some(action))?,
            None => return wrong("an action with no fact"),
        };
        let in_order = |times: Vec<kernel::Time>| -> Computed<Vec<Time>> {
            let mut times = times;
            times.sort_by(|a, b| (seconds(a), a.as_str()).cmp(&(seconds(b), b.as_str())));
            times.dedup();
            times.iter().map(time).collect()
        };
        let from_then = in_order(touched.iter().cloned().chain(later).collect())?;
        Ok(Check {
            plans,
            action,
            evaluator,
            touched: in_order(touched)?,
            from_then,
        })
    }

    fn run(&self) -> Computed<Checked> {
        let mut out = Checked::default();
        // Of a draft: with no formula there is no rule to hold it against.
        let no_rule = self.plans.unbuilt.iter().find(|(address, u)| {
            matches!(u.kind, RuleKind::Constraint { .. })
                && !self.plans.rules.contains_key(*address)
        });
        if let Some((address, u)) = no_rule {
            return Err(Stop::Fault(Fault::NotBuilt(format!(
                "{address}: {}",
                u.why
            ))));
        }
        let entities: BTreeSet<&Id> = self.action.facts.iter().map(|f| &f.entity).collect();
        for (address, rule) in &self.plans.rules {
            let RuleKind::Constraint {
                reads_action,
                reads_recorded,
            } = rule.kind
            else {
                continue;
            };
            let Some(concept) = &rule.concept else {
                return wrong(format!("{address} names no concept"));
            };
            if reads_action {
                for t in &self.touched {
                    let of = &Env::at(t.clone(), false);
                    for entity in self.evaluator.entities(of, concept)?.iter() {
                        if !entities.contains(entity) {
                            continue;
                        }
                        out.by_recorded_time |= reads_recorded;
                        if let Some(n) = self.not_met(address, rule, entity, t, false)? {
                            out.refused.push(n);
                        }
                    }
                }
            } else if !self.the_same(address, rule) {
                for t in &self.from_then {
                    self.before_and_after(address, rule, concept, t, &mut out)?;
                }
            }
        }
        Ok(out)
    }

    fn before_and_after(
        &self,
        address: &'a str,
        rule: &'a Rule,
        concept: &str,
        t: &Time,
        out: &mut Checked,
    ) -> Computed<()> {
        let there = self
            .evaluator
            .entities(&Env::at(t.clone(), true), concept)?;
        let there: BTreeSet<&Id> = there.iter().collect();
        let now = &Env::at(t.clone(), false);
        for entity in self.evaluator.entities(now, concept)?.iter() {
            let Some(after) = self.not_met(address, rule, entity, t, false)? else {
                continue;
            };
            let old =
                there.contains(entity) && self.not_met(address, rule, entity, t, true)?.is_some();
            if old {
                out.old.push(after);
            } else {
                out.refused.push(after);
            }
        }
        Ok(())
    }

    /// Whether its result is proved the same before and after (decision
    /// 0047): the action says nothing of a type, nor of a property it reads.
    ///
    /// Also of one that needs an operation built in a later stage: what it
    /// reads is known all the same. **Never of one that lacks a part**, or
    /// names what is not found: what that would read is not known. It is
    /// computed, and where computing meets that part, nothing is recorded.
    fn the_same(&self, address: &str, rule: &Rule) -> bool {
        if self.plans.lacking(std::iter::once(address)).is_some() {
            return false;
        }
        let reads = self.plans.may_read(rule);
        let touches = |p: &str| p == TYPE || reads.contains(p);
        !self.action.facts.iter().any(|f| touches(&f.property))
    }

    fn not_met(
        &self,
        address: &'a str,
        rule: &'a Rule,
        entity: &Id,
        t: &Time,
        before: bool,
    ) -> Computed<Option<NotMet>> {
        let env = Env::at(t.clone(), before);
        let found = self
            .evaluator
            .rule(&env, address, rule, Some(entity), Vec::new());
        let reason = match found {
            Ok(Value::YesNo(true)) => return Ok(None),
            Ok(_) => None,
            Err(Stop::Reason { reason, detail, at }) => {
                Some((reason, detail, at.map(|at| (*at).clone())))
            }
            Err(fault) => return Err(fault),
        };
        Ok(Some(NotMet {
            constraint: address.to_owned(),
            module: rule.module.clone(),
            entity: entity.clone(),
            at: t.clone(),
            message: rule.message.clone(),
            reason,
        }))
    }
}
