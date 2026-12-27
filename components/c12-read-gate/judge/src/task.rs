//! **For whom an agent reads** (D-95, D-180): the person its task is for,
//! by a task that is its own and has not ended — **an ended task reads
//! nothing**, the floor (D-178). Identity lets none in either; it is asked
//! here again, by what is recorded, whatever let it in.

use evaluator::door_1::values;
use evaluator::door_4::Answer;
use evaluator::{Time as Moment, Value};
use kernel::{AsOf, Id, Kernel, Time};
use model_store::ModelStore;
use model_store::door_1::SetFingerprint;

use crate::Error;

const AGENT: &str = "uniti-base/system/agent";
const FOR_PERSON: &str = "uniti-base/system/for_person";
const LIVES_UNTIL: &str = "uniti-base/system/lives_until";
const WORKFLOW: &str = "uniti-base/system/workflow";

/// `at`: the time of reading, by the latest there is to know. That none is
/// its own, or it has ended, is told in the same words.
pub fn person(
    (kernel, graph, set): (&Kernel, &ModelStore, &SetFingerprint),
    agent: &Id,
    task: &Id,
    (now, latest): (&Time, AsOf),
) -> Result<Id, Error> {
    let of = [AGENT, FOR_PERSON, LIVES_UNTIL, WORKFLOW];
    let held = values(kernel, graph, set, task, &of, (now, latest))?;
    let [of, person, until, workflow] = &held[..] else {
        return Err(Error::Wrong("four were asked".into()));
    };
    let own = matches!(of, Answer::Value(Value::Entity(id)) if id == agent);
    let lives = match until {
        Answer::Value(Value::Time(Moment::Instant(until))) => {
            now.seconds(0).is_some_and(|now| until.second(false) > now)
        }
        _ => false,
    };
    let Answer::Value(Value::Entity(person)) = person else {
        return Err(Error::TaskLife);
    };
    if !own || !lives {
        return Err(Error::TaskLife);
    }
    // What a workflow narrows is not known yet: nothing, never too much.
    match workflow {
        Answer::Value(Value::Empty) => Ok(person.clone()),
        _ => Err(Error::Agent),
    }
}
