//! **Which kinds of action who acts may surely not do** (F-96, 4): of the
//! rules held against each, the parts that say the same whatever is sent are
//! asked, once each, of the one who acts, as everything stands now.
//!
//! **Only a plain no counts.** A part that is not computable, or empty, or
//! whose computing ends at a limit, refuses the action too when it is sent
//! (CALC-39); here it says nothing, and the kind is not among them.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use evaluator_value::Time;
use kernel::{Action, AsOf, Kernel, door_13};
use model_store::door_14::{Address, Plans};

use crate::compute::{Env, Evaluator};
use crate::facts::Facts;
use crate::value::{Fault, Value};

/// Each such kind, with the rules that say no. `action`: who acts, for whom,
/// under which task, approved by whom, and when it is recorded; nothing else
/// of it is read.
pub fn may_not(
    kernel: &Kernel,
    plans: &Plans,
    action: &Action,
) -> Result<BTreeMap<Address, BTreeSet<Address>>, Fault> {
    let state = door_13::state(kernel);
    let zone = shared::written::offset_seconds(&state.zone)
        .ok_or_else(|| Fault::Wrong(format!("{:?} is not a time zone", state.zone)))?;
    let at = Time::read(&action.recorded)
        .ok_or_else(|| Fault::Wrong("the action has no recorded time".into()))?;
    let facts = || Facts::new(kernel, AsOf::Position(state.last), None, zone);
    let mut evaluator = Evaluator::new(plans, Rc::new(facts()), zone);
    evaluator.before = Some(facts());
    evaluator.action = Some(action);
    // Nothing is sent yet: before the action and now are the same.
    let env = Env::at(at, false);
    let no: Vec<bool> = plans
        .who
        .parts
        .iter()
        .map(|part| matches!(evaluator.eval(&env, part), Ok(Value::YesNo(false))))
        .collect();
    let mut out = BTreeMap::new();
    for (kind, refusing) in &plans.who.kinds {
        let mut by = BTreeSet::new();
        for every in refusing {
            let said = |any: &Vec<_>| any.iter().any(|s: &model_store::door_14::Sure| no[s.part]);
            if every.iter().all(said) {
                let all = every.iter().flatten().filter(|s| no[s.part]);
                by.extend(all.map(|s| s.rule.clone()));
            }
        }
        if !by.is_empty() {
            out.insert(kind.clone(), by);
        }
    }
    Ok(out)
}
