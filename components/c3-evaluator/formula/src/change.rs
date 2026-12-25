//! **Who may change what is recorded** (F-56): the change rules of a module
//! set, asked of the one who acts, before anything sent is compared with what
//! is recorded.
//!
//! A rule is read for an entity whose guarded property the action touches, as
//! everything stood before the action, at the time it is recorded (F-22).
//! **Every rule that guards it must say yes**: a module may tighten what
//! another guards, and never loosen it. One not computable, or empty, does
//! not say yes (CALC-39), nor one whose computing ends at a limit.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use evaluator_value::Time;
use kernel::{Action, AsOf, Id, Kernel, door_13};
use model_store::door_14::Plans;

use crate::check::NotMet;
use crate::compute::{Env, Evaluator};
use crate::facts::Facts;
use crate::value::{Fault, Stop, Value};

/// One entity there already, and what an action touches of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Touched {
    pub properties: BTreeSet<String>,
    /// Every concept it is said to be of, at whatever valid time.
    pub concepts: BTreeSet<String>,
}

/// Every rule that says no, by its address, then by the entity. `action`:
/// who acts, for whom, and when it is recorded; its facts are never read.
pub fn may_change(
    kernel: &Kernel,
    plans: &Plans,
    action: &Action,
    touched: &BTreeMap<Id, Touched>,
) -> Result<Vec<NotMet>, Fault> {
    let state = door_13::state(kernel);
    let zone = shared::written::offset_seconds(&state.zone)
        .ok_or_else(|| Fault::Wrong(format!("{:?} is not a time zone", state.zone)))?;
    let at = Time::read(&action.recorded)
        .ok_or_else(|| Fault::Wrong("the action has no recorded time".into()))?;
    let facts = Facts::new(kernel, AsOf::Position(state.last), None, zone);
    let mut evaluator = Evaluator::new(plans, Rc::new(facts), zone);
    evaluator.action = Some(action);
    let mut out = Vec::new();
    for (address, guarded) in &plans.changes {
        let of = plans.rules.get(address);
        let Some((rule, concept)) = of.and_then(|r| Some((r, r.concept.as_ref()?))) else {
            return Err(Fault::Wrong(format!("{address} is not whole")));
        };
        for (entity, touched) in touched {
            let is = touched.concepts.iter().any(|c| plans.is_a(c, concept));
            if !is || touched.properties.is_disjoint(guarded) {
                continue;
            }
            let env = Env::at(at.clone(), false);
            let reason = match evaluator.rule(&env, address, rule, Some(entity), Vec::new()) {
                Ok(Value::YesNo(true)) => continue,
                Ok(_) => None,
                Err(Stop::Reason { reason, detail, at }) => {
                    Some((reason, detail, at.map(|at| (*at).clone())))
                }
                // A number too large, or rules too deep, cannot tell either
                // (F-45, 2): an error here would say what is recorded.
                Err(Stop::Fault(Fault::TooLarge | Fault::TooDeep)) => None,
                Err(Stop::Fault(f)) => return Err(f),
            };
            out.push(NotMet {
                constraint: address.clone(),
                module: rule.module.clone(),
                entity: entity.clone(),
                at: at.clone(),
                message: rule.message.clone(),
                reason,
            });
        }
    }
    Ok(out)
}
