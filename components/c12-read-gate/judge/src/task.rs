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
    whose(&held, agent, now)
}

/// By what is recorded of the task: whose it is, for whom, until when, and
/// under which workflow.
fn whose(held: &[Answer], agent: &Id, now: &Time) -> Result<Id, Error> {
    let [of, person, until, workflow] = held else {
        return Err(Error::Wrong("four were asked".into()));
    };
    let own = matches!(of, Answer::Value(Value::Entity(id)) if id == agent);
    let lives = match until {
        Answer::Value(Value::Time(Moment::Instant(until))) => {
            now.seconds(0).is_some_and(|now| until.second(false) > now)
        }
        _ => false,
    };
    if !own || !lives {
        return Err(Error::TaskLife);
    }
    // For no person, a woken agent's; and what a workflow narrows is not
    // known yet: nothing, never too much.
    match (person, workflow) {
        (Answer::Value(Value::Entity(person)), Answer::Value(Value::Empty)) => Ok(person.clone()),
        _ => Err(Error::Agent),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No act records them yet: a woken agent's task is for no person, and
    /// workflows are not kept.
    #[test]
    fn a_task_for_no_person_or_with_a_workflow_reads_nothing_yet() {
        let id = |n: u8| Id::parse(&format!("00000000-0000-4000-8000-0000000000{n:02}"));
        let (agent, person) = (id(1).expect("one"), id(2).expect("two"));
        let now = Time::parse("2026-12-28T09:00:00+07:00").expect("a time");
        let is = |id: &Id| Answer::Value(Value::Entity(id.clone()));
        let none = || Answer::Value(Value::Empty);
        let named = || {
            Answer::Value(Value::Text {
                text: "demo/narrow".into(),
                lang: None,
            })
        };
        let until = |t: &str| {
            let t = Moment::read(t).expect("a time");
            Answer::Value(Value::Time(t))
        };
        let (lives, ended) = ("2026-12-28T10:00:00+07:00", "2026-12-28T09:00:00+07:00");
        let told = |of: [Answer; 4]| whose(&of, &agent, &now);
        let found = told([is(&agent), is(&person), until(lives), none()]);
        assert_eq!(found.expect("hers"), person);
        for (whom, workflow) in [(none(), none()), (is(&person), named())] {
            let found = told([is(&agent), whom.clone(), until(lives), workflow.clone()]);
            assert!(matches!(found, Err(Error::Agent)));
            // Never told of one that has ended, or is another's.
            let found = told([is(&agent), whom.clone(), until(ended), workflow.clone()]);
            assert!(matches!(found, Err(Error::TaskLife)));
            let found = told([is(&person), whom, until(lives), workflow]);
            assert!(matches!(found, Err(Error::TaskLife)));
        }
    }
}
