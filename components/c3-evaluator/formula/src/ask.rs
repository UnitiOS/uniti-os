//! One question: a rule or a property, of one entity, at one point of asking
//! (D-100, D-101); and the questions of an example, compared with what it
//! expects (`form/08` §2.4).

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;

use evaluator_value::{Reason, Time};
use kernel::{Action, AsOf, Id, Kernel, door_13};
use model_store::door_14::{Node, Plans};
use model_store::door_16::{Expected, Question};

use crate::compute::{Asker, Env, Evaluator};
use crate::facts::{Facts, Read, TypeFact};
use crate::value::{Computed, Fault, Place, Stop, Value, wrong};

/// What a question gives: a value, empty among them, or why there is none.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Value(Value),
    /// With where it arose, if in a rule (CALC-28).
    NotComputable {
        reason: Reason,
        detail: String,
        at: Option<Place>,
    },
}

impl Answer {
    fn of(computed: Computed<Value>) -> Result<Answer, Fault> {
        match computed {
            Ok(v) => Ok(Answer::Value(v)),
            Err(Stop::Reason { reason, detail, at }) => Ok(Answer::NotComputable {
                reason,
                detail,
                at: at.map(|at| (*at).clone()),
            }),
            Err(Stop::Fault(f)) => Err(f),
        }
    }
}

pub(crate) fn zone(kernel: &Kernel) -> Result<i64, Fault> {
    let zone = door_13::state(kernel).zone;
    shared::written::offset_seconds(&zone)
        .ok_or_else(|| Fault::Wrong(format!("{zone:?} is not a time zone")))
}

pub(crate) fn time(written: &str) -> Result<Time, Fault> {
    Time::read(written).ok_or_else(|| Fault::Wrong(format!("{written:?} is not a time")))
}

/// One question of a frozen rule.
#[derive(Clone, Copy, Debug)]
pub struct Ask<'a> {
    /// The address of a property, a computed property, a helper of a
    /// concept, or a read rule, whose condition is computed.
    pub rule: &'a str,
    pub entity: &'a Id,
    pub t: &'a kernel::Time,
    pub r: AsOf,
    /// For the condition of a read rule: who reads, and when they ask.
    pub reader: Option<&'a Id>,
    pub question_time: Option<&'a kernel::Time>,
}

/// The questions of one asker at one *R*, one after another: each fact read,
/// and each rule worked out for an entity, once for all of them. **For one
/// request only**: it holds the kernel, so that nothing is recorded meanwhile.
pub struct Asking<'a> {
    plans: Arc<Plans>,
    facts: Rc<Facts<'a>>,
    zone: i64,
    reader: Option<Id>,
    question_time: Option<Time>,
}

impl<'a> Asking<'a> {
    pub fn new(
        kernel: &'a Kernel,
        plans: Arc<Plans>,
        (r, plus): (AsOf, Option<&'a Action>),
        (reader, question_time): (Option<&Id>, Option<&kernel::Time>),
    ) -> Result<Asking<'a>, Fault> {
        let zone = zone(kernel)?;
        Ok(Asking {
            plans,
            facts: Rc::new(Facts::new(kernel, r, plus, zone)),
            zone,
            reader: reader.cloned(),
            question_time: question_time.map(|t| time(t.as_str())).transpose()?,
        })
    }

    pub fn ask(&self, rule: &str, entity: &Id, t: &kernel::Time) -> Result<Answer, Fault> {
        let mut evaluator = Evaluator::new(&self.plans, self.facts.clone(), self.zone);
        evaluator.asker = Asker {
            reader: self.reader.as_ref(),
            question_time: self.question_time.as_ref(),
        };
        let env = Env::at(time(t.as_str())?, false);
        Answer::of(evaluator.of_entity(&env, entity, rule, &[]))
    }
}

/// Computes the questions; those that share their asker and *R* share what
/// was read.
pub fn compute(
    kernel: &Kernel,
    plans: &Arc<Plans>,
    asks: &[Ask<'_>],
) -> Result<Vec<Answer>, Fault> {
    let mut out = Vec::with_capacity(asks.len());
    let same = |a: &Ask<'_>, b: &Ask<'_>| {
        (a.r, a.reader, a.question_time) == (b.r, b.reader, b.question_time)
    };
    for asks in asks.chunk_by(same) {
        let (r, asker) = (asks[0].r, (asks[0].reader, asks[0].question_time));
        let asking = Asking::new(kernel, plans.clone(), (r, None), asker)?;
        for a in asks {
            out.push(asking.ask(a.rule, a.entity, a.t)?);
        }
    }
    Ok(out)
}

/// One question, with what was really read for it, also where its computing
/// failed.
pub fn compute_and_read(
    kernel: &Kernel,
    plans: &Plans,
    a: &Ask<'_>,
) -> Result<(Result<Answer, Fault>, Read), Fault> {
    let zone = zone(kernel)?;
    let question_time = a.question_time.map(|t| time(t.as_str())).transpose()?;
    let mut evaluator = Evaluator::new(plans, Rc::new(Facts::new(kernel, a.r, None, zone)), zone);
    evaluator.asker = Asker {
        reader: a.reader,
        question_time: question_time.as_ref(),
    };
    let env = Env::at(time(a.t.as_str())?, false);
    let found = Answer::of(evaluator.of_entity(&env, a.entity, a.rule, &[]));
    Ok((found, evaluator.read()))
}

/// What an entity is at `t`, as known at `r`: its concepts.
pub fn concepts(
    kernel: &Kernel,
    entity: &Id,
    t: &kernel::Time,
    r: AsOf,
) -> Result<Vec<String>, Fault> {
    let facts = Facts::new(kernel, r, None, zone(kernel)?);
    Ok(names(&known(facts.types(entity, &time(t.as_str())?))?))
}

/// The entities of one of these concepts at `t`, as known at `r`, each with
/// every concept it is of.
pub fn entities(
    kernel: &Kernel,
    t: &kernel::Time,
    r: AsOf,
    of: &[String],
) -> Result<BTreeMap<Id, Vec<String>>, Fault> {
    let facts = Facts::new(kernel, r, None, zone(kernel)?);
    let t = time(t.as_str())?;
    let of = known(facts.of_concepts(of, &t))?;
    let named = |id: Id| Ok((id.clone(), names(&known(facts.types(&id, &t))?)));
    of.into_iter().map(named).collect()
}

fn names(types: &[TypeFact]) -> Vec<String> {
    types.iter().map(|f| f.concept.to_string()).collect()
}

/// What an entity is is stated by facts alone: no rule leaves it without an
/// answer.
fn known<T>(types: Computed<T>) -> Result<T, Fault> {
    types.map_err(|stop| match stop {
        Stop::Fault(f) => f,
        Stop::Reason { detail, .. } => Fault::Wrong(detail),
    })
}

/// One question of an example, and what came of it.
#[derive(Clone, Debug)]
pub struct Asked {
    pub passed: bool,
    /// Or why it cannot be asked, or compared, as it is written: an argument
    /// too few, an expected result that cannot be computed.
    pub given: Result<Answer, String>,
}

/// Runs the questions of an example on its kernel, where each entity has
/// the identifier `names` gives its local name. One badly written is told for
/// itself: a fault is of the system.
pub fn questions(
    kernel: &Kernel,
    plans: &Plans,
    questions: &[Question],
    names: &BTreeMap<String, Id>,
) -> Result<Vec<Asked>, Fault> {
    let zone = zone(kernel)?;
    let one = |q: &Question| -> Result<(bool, Answer), Fault> {
        let Some(entity) = names.get(&q.entity) else {
            return Err(Fault::Wrong(format!("{} is no entity here", q.entity)));
        };
        // A date used as an instant is the start of its day (appendix A §2.9).
        let r = time(&q.r)?.to_instant(zone);
        let r = match &r {
            Time::Instant(i) => AsOf::Instant(i.second(false)),
            Time::Date(_) => return Err(Fault::Wrong(format!("{r} is not an instant"))),
        };
        let mut evaluator = Evaluator::new(plans, Rc::new(Facts::new(kernel, r, None, zone)), zone);
        evaluator.names = Some(names);
        let env = Env::at(time(&q.t)?, false);
        let given = Answer::of(evaluator.of_entity(&env, entity, &q.property, &q.args))?;
        let passed = match (&q.result, &given) {
            (Expected::Empty, Answer::Value(v)) => v.is_empty(),
            (Expected::NotComputable(why), Answer::NotComputable { reason, .. }) => {
                why == reason.written()
            }
            (Expected::Value(n), Answer::Value(v)) => {
                same(&expected(&evaluator, &env, n)?, v, zone)
            }
            _ => false,
        };
        Ok((passed, given))
    };
    let told = questions.iter().map(|q| match one(q) {
        Ok((passed, given)) => Ok(Asked {
            passed,
            given: Ok(given),
        }),
        Err(f) if f.of_the_example() => Ok(Asked {
            passed: false,
            given: Err(f.to_string()),
        }),
        Err(f) => Err(f),
    });
    told.collect()
}

pub(crate) fn expected<'a>(
    evaluator: &Evaluator<'a>,
    env: &Env<'a>,
    node: &'a Node,
) -> Result<Value, Fault> {
    match Answer::of(evaluator.eval(env, node))? {
        Answer::Value(v) => Ok(v),
        Answer::NotComputable { detail, .. } => {
            Err(Fault::Wrong(format!("the result expected: {detail}")))
        }
    }
}

/// Exactly equal: a number with its unit, a collection whatever its order
/// (PROOF-5).
pub(crate) fn same(a: &Value, b: &Value, zone: i64) -> bool {
    let times = |a: &Time, b: &Time| {
        matches!(a, Time::Date(_)) == matches!(b, Time::Date(_))
            && a.compare(b, zone) == Ordering::Equal
    };
    match (a, b) {
        (Value::Time(a), Value::Time(b)) => times(a, b),
        (Value::Range(a), Value::Range(b)) => {
            times(a.start(), b.start()) && times(a.end(), b.end())
        }
        (Value::Collection(a), Value::Collection(b)) => {
            let mut left: Vec<&Value> = b.of.iter().collect();
            a.of.len() == left.len()
                && a.of.iter().all(|x| {
                    let found = left.iter().position(|y| same(x, y, zone));
                    found.map(|n| left.remove(n)).is_some()
                })
        }
        (Value::Record(a), Value::Record(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(n, x)| b.iter().any(|(m, y)| n == m && same(x, y, zone)))
        }
        (a, b) => a == b,
    }
}

/// Wrong only where an example is: kept apart, so that no other formula may
/// name an entity.
pub(crate) fn named(names: Option<&BTreeMap<String, Id>>, name: &str) -> Computed<Value> {
    match names.and_then(|n| n.get(name)) {
        Some(id) => Ok(Value::Entity(id.clone())),
        None => wrong(format!("{name} names no entity")),
    }
}
