//! **Running the examples of a module** (door 4), each in a kernel of its own
//! by the route of its kind: `compute`, `accept`, `reject`, `call`, and `sees`.
//!
//! **Three outcomes** (F-70): passed; failed, with what differs; not run, with
//! why. *Not run* is never told as passed, and neither is a fault of the
//! system: that is an [`Error`], and no outcome of any example.

use std::collections::BTreeMap;
use std::path::Path;

use evaluator::door_6::{self, Answer as Computed, Refusal};
use kernel::{AsOf, FactKind, Id, Time, Value as Held, door_13};
use model_store::ModelStore;
use model_store::door_1::SetFingerprint;
use model_store::door_42::{
    Called, Closed, ClosedWhy, Example, ExampleAction, ExampleCall, ExampleFact, FactKind as Kind,
    Given as Wrote, NotRun, Outcome as Expected, RejectedBy, Sees, Value, examples,
};
use read_gate::door_1::{Asked, OnBehalf, Why};
use write_gate::door_1::{
    By, Call, Content, Given, NotStarted, One, Part, Sent, Starting, identifier,
};
use write_gate::{Answer, Fault, Reason, Recorded, Source};

use crate::made::TYPE;
use crate::{Error, Made, Names};

/// What came of one example.
#[derive(Debug)]
pub enum Outcome {
    Passed {
        /// The reasons of the rejection it expects that came only because the
        /// constraint could not be computed, or its result is empty (CALC-39):
        /// it passes, and whoever reads it is told that the rule itself did
        /// not say no.
        not_computable: Vec<Reason>,
    },
    Failed {
        differs: Vec<Differs>,
        /// Which entity each identifier in them is.
        names: BTreeMap<String, Id>,
    },
    NotRun(NotRun),
}

/// Where an example came out otherwise than it expects.
#[derive(Debug)]
pub enum Differs {
    /// It writes this, which is no time or zone, or no value a fact holds.
    Unwritten(String),
    /// A starting fact, by its label, cannot be recorded: the rule, and why.
    Start {
        label: String,
        rule: &'static str,
        why: String,
    },
    /// Its action is of a time before its last starting fact. Nothing is
    /// recorded before what is recorded (FACT-15), so that it would be tried
    /// at this time instead, in seconds.
    Earlier { written: i64, last: i64 },
    /// Its action could not be checked, for what a rule read is not as its
    /// form says (F-67): why; and the starting facts, by their label, whose
    /// value is not of its card.
    Values {
        why: String,
        starting: BTreeMap<String, String>,
    },
    /// No attempt at all: what is wrong with what it sends (D-92).
    NotTaken(String),
    /// Rejected, where it expects it recorded, or for other reasons than the
    /// one it names.
    Rejected(Vec<Reason>),
    /// Recorded, where it expects it rejected.
    Recorded,
    /// What its call recorded is not exactly what it expects.
    Facts(door_6::Differs),
    /// A question, by its place, was answered otherwise.
    Question { which: usize, given: Computed },
    /// This question cannot be asked, or compared, as it is written.
    NotAsked { which: usize, why: String },
    /// A reader was told otherwise, by the place of the question: why it is
    /// closed, or that it is visible.
    Seen { which: usize, given: Option<Why> },
}

/// Every example of `module`, of the set `set`, by its address. `folder` is
/// where their kernels stand while they run; nothing of them is left there.
pub fn run(
    graph: &ModelStore,
    set: &SetFingerprint,
    module: &str,
    folder: &Path,
) -> Result<BTreeMap<String, Outcome>, Error> {
    let mut out = BTreeMap::new();
    for (address, example) in examples(graph, set, module)? {
        let outcome = match example {
            Err(why) => Outcome::NotRun(why),
            Ok(e) => match one(graph, set, &e, folder) {
                Ok(outcome) => outcome,
                Err(why) => return Err(Error::Running(address, Box::new(why))),
            },
        };
        out.insert(address, outcome);
    }
    Ok(out)
}

pub(crate) fn one(
    graph: &ModelStore,
    set: &SetFingerprint,
    e: &Example,
    folder: &Path,
) -> Result<Outcome, Error> {
    let names = Names::of(e)?;
    if shared::written::offset_seconds(&e.zone).is_none() {
        return Ok(Outcome::Failed {
            differs: vec![Differs::Unwritten(e.zone.clone())],
            names: names.all().clone(),
        });
    }
    // A name of its own, so that what a program cut off left is not met.
    let folder = folder.join(identifier()?.as_str());
    let mut made = Made::born(graph, set, (&folder, &e.zone))?;
    let mut running = Running::new((graph, set), (e, &names), &mut made);
    let ran = running.all();
    let (differs, not_computable) = (running.differs, running.not_computable);
    let discarded = made.discard();
    match ran {
        Err(Stop::Error(e)) => {
            return Err(match discarded {
                Ok(()) => e,
                Err(left) => Error::Left(Box::new(e), Box::new(left)),
            });
        }
        Err(Stop::Differs) | Ok(()) => discarded?,
        Err(Stop::NotRun(why)) => {
            discarded?;
            return Ok(Outcome::NotRun(why));
        }
    }
    Ok(match differs.is_empty() {
        true => Outcome::Passed { not_computable },
        false => Outcome::Failed {
            differs,
            names: names.all().clone(),
        },
    })
}

/// A fault of the write gate: the example's own where it lies in the values
/// a rule read, for starting facts enter unchecked (F-67); else the system's.
pub(crate) fn faulted(
    (graph, set): (&ModelStore, &SetFingerprint),
    e: &Example,
    names: &Names,
    fault: Fault,
) -> Result<Differs, Error> {
    let why = match fault {
        Fault::System(cause) if cause.in_the_values => cause.why,
        fault => return Err(fault.into()),
    };
    let mut starting = BTreeMap::new();
    for f in e.facts.iter().filter(|f| f.property != TYPE) {
        let Some(value) = f.value.as_ref().and_then(|v| names.held(v)) else {
            continue;
        };
        if let Some(why) = door_6::misfit(graph, set, &f.property, &value)? {
            starting.insert(f.label.clone(), why);
        }
    }
    Ok(Differs::Values { why, starting })
}

/// The call of an example that has one, made ready but not sent: its starting
/// facts recorded in `made`, their identifiers in the order written.
#[cfg(test)]
pub(crate) fn ready(
    (graph, set): (&ModelStore, &SetFingerprint),
    (e, names): (&Example, &Names),
    made: &mut Made,
) -> (Vec<Id>, (i64, By, Sent)) {
    let mut running = Running::new((graph, set), (e, names), made);
    let sends = |r: &mut Running<'_>| {
        r.start()?;
        r.sends(e.call.as_ref().expect("a call"))
    };
    let Ok(sent) = sends(&mut running) else {
        panic!("not ready: {:?}", running.differs);
    };
    let ids = e
        .facts
        .iter()
        .map(|f| running.labels[f.label.as_str()].clone());
    (ids.collect(), sent)
}

/// Why it goes no further: a fault, or something that differs, and is told;
/// or it needs what is not built.
enum Stop {
    Error(Error),
    Differs,
    NotRun(NotRun),
}

impl<E: Into<Error>> From<E> for Stop {
    fn from(e: E) -> Stop {
        Stop::Error(e.into())
    }
}

type Step<T> = Result<T, Stop>;

struct Running<'a> {
    graph: &'a ModelStore,
    set: &'a SetFingerprint,
    e: &'a Example,
    names: &'a Names,
    made: &'a mut Made,
    /// The identifier of each starting fact, by its label.
    labels: BTreeMap<&'a str, Id>,
    differs: Vec<Differs>,
    /// Of a rejection as expected.
    not_computable: Vec<Reason>,
}

impl<'a> Running<'a> {
    fn new(
        (graph, set): (&'a ModelStore, &'a SetFingerprint),
        (e, names): (&'a Example, &'a Names),
        made: &'a mut Made,
    ) -> Running<'a> {
        Running {
            graph,
            set,
            e,
            names,
            made,
            labels: BTreeMap::new(),
            differs: Vec::new(),
            not_computable: Vec::new(),
        }
    }

    fn all(&mut self) -> Step<()> {
        self.start()?;
        if let Some(a) = &self.e.action {
            self.action(a)?;
        }
        if let Some(c) = &self.e.call {
            self.call(c)?;
        }
        if let Some(s) = &self.e.sees {
            self.sees(s)?;
        }
        let (kernel, all) = (self.made.kernel(), self.names.all());
        let asked = door_6::questions(kernel, self.graph, self.set, &self.e.questions, all)?;
        let otherwise = asked.into_iter().enumerate().filter(|(_, a)| !a.passed);
        self.differs
            .extend(otherwise.map(|(which, a)| match a.given {
                Ok(given) => Differs::Question { which, given },
                Err(why) => Differs::NotAsked { which, why },
            }));
        Ok(())
    }

    fn differs<T>(&mut self, what: Differs) -> Step<T> {
        self.differs.push(what);
        Err(Stop::Differs)
    }

    fn time(&mut self, written: &str) -> Step<Time> {
        match Time::parse(written) {
            Some(t) => Ok(t),
            None => self.differs(Differs::Unwritten(written.to_owned())),
        }
    }

    /// A recorded time, in seconds; a date begins in the example's zone.
    fn seconds(&mut self, written: &str) -> Step<i64> {
        let zone = shared::written::offset_seconds(&self.e.zone);
        let t = self.time(written)?;
        match zone.and_then(|zone| t.seconds(zone)) {
            Some(at) => Ok(at),
            None => self.differs(Differs::Unwritten(written.to_owned())),
        }
    }

    fn held(&mut self, value: &Value) -> Step<Held> {
        match self.names.held(value) {
            Some(held) => Ok(held),
            None => self.differs(Differs::Unwritten(format!("{value:?}"))),
        }
    }

    /// Every name the example writes is among its names.
    fn id(&self, name: &str) -> Step<Id> {
        let found = self.names.id(name).cloned();
        found.ok_or_else(|| Fault::System(format!("no identifier for {name:?}").into()).into())
    }

    fn who(&self, name: &Option<String>) -> Step<Option<Id>> {
        name.as_deref().map(|n| self.id(n)).transpose()
    }

    fn start(&mut self) -> Step<()> {
        let of = self.e;
        let mut facts = Vec::with_capacity(of.facts.len());
        for f in &of.facts {
            let target = f.target.as_ref();
            let place = |t: &String| of.facts.iter().position(|f| f.label == *t);
            facts.push(Starting {
                entity: self.id(&f.entity)?,
                property: f.property.clone(),
                value: self.value(f)?,
                valid: self.time(&f.valid)?,
                recorded: self.time(&f.recorded)?,
                kind: kind(f.kind),
                target: target.and_then(place),
            });
        }
        match self.made.start(self.graph, &facts) {
            Ok(given) => {
                let labels = of.facts.iter().map(|f| f.label.as_str());
                self.labels = labels.zip(given).collect();
                Ok(())
            }
            Err(NotStarted::Fact { which, rule, why }) => {
                let label = of.facts.get(which).map(|f| f.label.clone());
                self.differs(Differs::Start {
                    label: label.unwrap_or_default(),
                    rule,
                    why,
                })
            }
            Err(NotStarted::Fault(f)) => Err(f.into()),
            Err(why) => Err(Fault::System(format!("not started: {why:?}").into()).into()),
        }
    }

    /// The kind its written facts are of.
    fn kind(&self) -> String {
        let action = self.e.action.as_ref();
        action.and_then(|a| a.kind.clone()).unwrap_or_default()
    }

    fn value(&mut self, f: &ExampleFact) -> Step<Option<Held>> {
        f.value.as_ref().map(|v| self.held(v)).transpose()
    }

    /// The action of an example that accepts or rejects: its facts as they
    /// are written, under the kind it names, if any (F-69).
    fn action(&mut self, a: &ExampleAction) -> Step<()> {
        let mut facts = Vec::with_capacity(a.facts.len());
        for f in &a.facts {
            let target = match &f.target {
                None => None,
                Some(label) => Some(match self.labels.get(label.as_str()) {
                    Some(id) => id.clone(),
                    // One of its own facts, which an action never touches:
                    // for the gate to refuse.
                    None => identifier()?,
                }),
            };
            facts.push(Given {
                entity: self.id(&f.entity)?,
                property: f.property.clone(),
                value: self.value(f)?,
                valid: Some(self.time(&f.valid)?),
                kind: kind(f.kind),
                target,
            });
        }
        let by = By::Example {
            kind: a.kind.clone(),
            on_behalf_of: self.who(&a.on_behalf_of)?,
        };
        let sent = Sent {
            task: self.who(&a.task)?,
            approver: self.who(&a.approver)?,
            reason: a.reason.clone(),
            ..sent(self.actor(&a.actor)?, Content::Facts(facts))
        };
        let at = self.seconds(&a.recorded)?;
        self.submitted(at, &by, sent, a.rejected_by.as_ref())?;
        Ok(())
    }

    /// What its call sends, and when.
    fn sends(&mut self, c: &ExampleCall) -> Step<(i64, By, Sent)> {
        let mut entities = BTreeMap::new();
        for (role, called) in &c.entities {
            let mut given = Vec::with_capacity(called.len());
            for one in called {
                given.push(self.called(one)?);
            }
            entities.insert(role.clone(), given);
        }
        let call = Call {
            kind: c.kind.clone(),
            valid: c.valid.as_deref().map(|t| self.time(t)).transpose()?,
            entities,
        };
        let by = By::Example {
            kind: None,
            on_behalf_of: self.who(&c.on_behalf_of)?,
        };
        let sent = Sent {
            task: self.who(&c.task)?,
            approver: self.who(&c.approver)?,
            reason: c.reason.clone(),
            ..sent(self.actor(&c.actor)?, Content::Call(call))
        };
        Ok((self.seconds(&c.recorded)?, by, sent))
    }

    fn call(&mut self, c: &ExampleCall) -> Step<()> {
        let (at, by, sent) = self.sends(c)?;
        let (wanted, rejected_by) = match &c.result {
            Expected::Recorded(facts) => (facts.as_slice(), None),
            Expected::RejectedBy(by) => (&[][..], Some(by)),
        };
        let Some(recorded) = self.submitted(at, &by, sent, rejected_by)? else {
            return Ok(());
        };
        let of = (recorded.position, wanted);
        let names = self.names.all();
        let found = door_6::recorded(self.made.kernel(), self.graph, self.set, of, names)?;
        if !found.nothing() {
            self.differs.push(Differs::Facts(found));
        }
        Ok(())
    }

    /// What a reader sees, and why not the rest (D-181): an agent, with whom
    /// the example says it reads for.
    fn sees(&mut self, s: &Sees) -> Step<()> {
        let (reader, person) = (self.id(&s.reader)?, self.who(&s.on_behalf_of)?);
        let on_behalf = person
            .as_ref()
            .map_or(OnBehalf::Themselves, OnBehalf::Example);
        let at = self.seconds(&s.read_at)?;
        for (which, q) in s.questions.iter().enumerate() {
            let t = self.time(&q.t)?;
            let asked = Asked {
                reader: &reader,
                on_behalf,
                now: None,
                t: Some(&t),
                r: Some(AsOf::Instant(self.seconds(&q.r)?)),
            };
            let of = (&self.id(&q.entity)?, q.property.as_deref());
            let given = self.made.why(self.graph, at, &asked, of)?;
            if given != q.closed.as_ref().map(why) {
                self.differs.push(Differs::Seen { which, given });
            }
        }
        Ok(())
    }

    fn called(&mut self, c: &Called) -> Step<One> {
        let mut given = BTreeMap::new();
        for (part, wrote) in &c.given {
            let held = match wrote {
                Wrote::One(v) => Part::Value(self.held(v)?),
                Wrote::Many(of) => {
                    let of = of.iter().map(|v| self.held(v));
                    Part::List(of.collect::<Step<_>>()?)
                }
                Wrote::Named { property, value } => {
                    Part::Of(property.clone(), Some(self.held(value)?))
                }
            };
            given.insert(part.clone(), held);
        }
        Ok(One {
            id: self.who(&c.id)?,
            new: c.new,
            concept: c.concept.clone(),
            within: self.who(&c.within)?,
            given,
        })
    }

    /// Who acts; where the example names nobody, one nobody in it is.
    fn actor(&self, name: &Option<String>) -> Step<Id> {
        match self.who(name)? {
            Some(id) => Ok(id),
            None => Ok(identifier()?),
        }
    }

    /// Submits it: gives what was recorded, if that was expected; nothing if
    /// it was rejected as expected. Of an approval, `carried_out` is not
    /// looked at: another action, which the example says nothing of.
    fn submitted(
        &mut self,
        at: i64,
        by: &By,
        sent: Sent,
        rejected_by: Option<&RejectedBy>,
    ) -> Step<Option<Recorded>> {
        let last = door_13::last_recorded(self.made.kernel()).map_err(Error::from)?;
        if let Some(last) = last.filter(|last| *last > at) {
            return self.differs(Differs::Earlier { written: at, last });
        }
        match (self.made.submit(self.graph, at, by, sent), rejected_by) {
            (Some(Answer::Recorded(r)), None) => Ok(Some(r)),
            (Some(Answer::Recorded(_)), Some(_)) => self.differs(Differs::Recorded),
            (Some(Answer::Rejected(r)), wanted) => {
                let refusals: Vec<Refusal<'_>> = r.reasons.iter().map(refusal).collect();
                let (kernel, names) = (self.made.kernel(), self.names.all());
                let as_expected = match wanted {
                    None => false,
                    Some(by) => door_6::rejected(kernel, by, &refusals, names)?,
                };
                match as_expected {
                    true => {
                        let reasons = r.reasons.into_iter();
                        let of_none = reasons.filter(|r| r.not_computable.is_some());
                        self.not_computable.extend(of_none);
                        Ok(None)
                    }
                    false => self.differs(Differs::Rejected(r.reasons)),
                }
            }
            (Some(Answer::Door(why)), _) => self.differs(Differs::NotTaken(why)),
            (Some(Answer::Fault(f)), _) => {
                let told = faulted((self.graph, self.set), self.e, self.names, f)?;
                self.differs(told)
            }
            // Door 42 leaves such an example out; if it is met, it is told so.
            (Some(Answer::AsWritten), _) => Err(Stop::NotRun(NotRun::Later(format!(
                "a kind of action whose facts are given as written, `{}`",
                self.kind()
            )))),
            (Some(Answer::TooManyWays), _) => Err(Stop::NotRun(NotRun::TooManyWays(self.kind()))),
            // One action, sent once, under no request key: none of these.
            (
                other @ (None | Some(Answer::First { .. } | Answer::NotTried | Answer::KeyReused)),
                _,
            ) => Err(Fault::System(format!("no outcome: {other:?}").into()).into()),
        }
    }
}

fn why(closed: &Closed) -> Why {
    match closed {
        Closed::Why(ClosedWhy::NoOpening) => Why::NoOpening,
        Closed::Why(ClosedWhy::NotThere) => Why::NotThere,
        Closed::Why(ClosedWhy::Floor) => Why::Floor,
        Closed::By(rule) => Why::ClosedBy(rule.clone()),
    }
}

fn refusal(r: &Reason) -> Refusal<'_> {
    Refusal {
        by: match &r.by {
            Source::Constraint { address, .. } => address,
            Source::Rule(rule) => rule,
            Source::Code(code) => code.word(),
        },
        entity: r.entity.as_ref(),
        at: r.at.as_ref(),
    }
}

fn kind(written: Option<Kind>) -> FactKind {
    match written {
        None => FactKind::Statement,
        Some(Kind::Replacement) => FactKind::Replacement,
        Some(Kind::Ending) => FactKind::Ending,
        Some(Kind::Correction) => FactKind::Correction,
        Some(Kind::Retraction) => FactKind::Retraction,
        Some(Kind::Redaction) => FactKind::Redaction,
    }
}

/// What an example says nothing of is left out.
fn sent(actor: Id, content: Content) -> Sent {
    Sent {
        actor,
        task: None,
        approver: None,
        source: "example".into(),
        request_key: None,
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        attachments: Vec::new(),
        content,
    }
}
