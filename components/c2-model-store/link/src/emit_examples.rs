//! The emitter of **examples** (doors 16 and 42): an example with its names
//! resolved, or **why it is not run** — never left out without a word (F-70).
//!
//! A name that is found nowhere is told here where the example rests on it:
//! what it starts from, what it asks, what it expects. In what it tries —
//! the values of its action, or of its call — a value stays as it is written:
//! to refuse it is the write gate's, and an example may be there to show it.

use std::collections::{BTreeMap, BTreeSet};

use model_store_ir::{
    Action, Body, Call, CallEntity, Example, ExampleKind, Fact, GivenValue, Module,
    Outcome as Written, Status, Value,
};
use shared::json::Json;

use crate::emit::{Emitter, unit_choice};
use crate::plan::{
    self, Called, Closed, ExampleAction, ExampleCall, ExampleFact, Expected, Given, NotRun,
    Outcome, Plans, Question, Read, RecordedFact, RejectedBy, RuleKind, Seen, Sees,
};
use crate::set::{Address, Found, Kind, Linker, Set};

/// The basic property *type*, owned by the form (FACT-7).
const TYPE: &str = "standard/type";

type Told<T> = Result<T, NotRun>;

/// Every example of `module`, a member of `set` whose plans are `plans`.
pub fn examples(
    set: &Set,
    plans: &Plans,
    store: &[&Module],
    module: &str,
) -> BTreeMap<Address, Told<plan::Example>> {
    let l = Linker::of(set, store);
    let Some(m) = l.members.get(module).copied() else {
        return BTreeMap::new();
    };
    let one = |body: &Body| match body {
        Body::Example(e) => {
            let example = Emitter::of(&l, m).example(set, e);
            Some(example.and_then(|e| computed(plans, e)))
        }
        Body::NotYetRead { form, parts } if form == "example" => Some(Err(later(parts))),
        _ => None,
    };
    let cards = m.cards.iter().flatten();
    cards
        .filter_map(|(name, card)| Some((format!("{module}/{name}"), one(&card.body)?)))
        .collect()
}

/// An example of a kind read in a later stage, by its parts as written.
fn later(parts: &[(String, Json)]) -> NotRun {
    let part = |name: &str| parts.iter().find(|p| p.0 == name)?.1.as_text();
    match (part("status"), part("kind")) {
        (Some("replaced"), _) => NotRun::Replaced,
        (_, kind) => NotRun::Later(format!(
            "an example of the kind `{}`",
            kind.unwrap_or_default()
        )),
    }
}

/// The example, if everything it may compute is built: what it asks; the
/// constraints and change rules of the set, any of which an action may meet;
/// the read rules, any of which may open or close.
fn computed(plans: &Plans, e: plan::Example) -> Told<plan::Example> {
    let judges = plans.rules.iter().filter(|(_, rule)| match e.kind {
        ExampleKind::Compute => false,
        ExampleKind::Sees => rule.kind == RuleKind::Condition,
        ExampleKind::Accept | ExampleKind::Reject | ExampleKind::Call => {
            matches!(rule.kind, RuleKind::Constraint { .. } | RuleKind::Change)
        }
    });
    let asked = e.questions.iter().map(|q| &q.property);
    let seen = e.sees.iter().flat_map(|s| &s.questions);
    let asked = asked.chain(seen.filter_map(|q| q.property.as_ref()));
    let roots = asked.chain(judges.map(|(address, _)| address));
    match plans.not_built(roots.map(String::as_str)) {
        None => Ok(e),
        Some((rule, what)) => Err(NotRun::Later(format!(
            "the operation `{what}`, in `{rule}`"
        ))),
    }
}

/// The value of `part`, or that it is not written.
fn need<'a, T>(part: &'a Option<T>, what: &'static str) -> Told<&'a T> {
    part.as_ref().ok_or(NotRun::Lacks(what))
}

/// Whether it is written as a rule of the standard is, `CONCEPT-18`.
fn of_the_standard(rule: &str) -> bool {
    rule.split_once('-').is_some_and(|(words, n)| {
        !words.is_empty()
            && words.bytes().all(|b| b.is_ascii_uppercase())
            && !n.is_empty()
            && n.bytes().all(|b| b.is_ascii_digit())
    })
}

impl Emitter<'_> {
    fn found(&self, name: &str, want: Kind) -> Told<Address> {
        match self.l.lookup(self.m, name, want) {
            Found::One(address, _) => Ok(address),
            _ => Err(NotRun::NotFound(name.to_owned())),
        }
    }

    /// What an example says rejects it: a rule of the standard, or a constraint
    /// or a change rule, by its address, so that one of the same name in
    /// another module is never taken for it.
    fn rejected_by(
        &self,
        by: &str,
        entity: &Option<String>,
        at: &Option<String>,
    ) -> Told<RejectedBy> {
        let by = match of_the_standard(by) {
            true => by.to_owned(),
            false => self.found(by, Kind::Other)?,
        };
        Ok((by, entity.clone(), at.clone()))
    }

    /// A property that is recorded, *type* among them.
    fn recorded_property(&self, name: &str) -> Told<Address> {
        match name {
            "type" => Ok(TYPE.to_owned()),
            _ => self.found(name, Kind::Property),
        }
    }

    fn any_property(&self, name: &str) -> Told<Address> {
        match self.read(name) {
            Read::Property(a) | Read::Rule(a) => Ok(a),
            Read::Part => Err(NotRun::NotFound(name.to_owned())),
        }
    }

    /// A value the example rests on: the choice or the concept it names is
    /// there.
    fn known(&self, v: &Value) -> Told<Value> {
        match v {
            Value::Choice(c) if unit_choice(c).is_none() => {
                self.found(c, Kind::Choice).map(Value::Choice)
            }
            Value::Concept(c) => self.found(c, Kind::Concept).map(Value::Concept),
            v => Ok(self.value(v)),
        }
    }

    fn example(&self, set: &Set, e: &Example) -> Told<plan::Example> {
        if e.status == Some(Status::Replaced) {
            return Err(NotRun::Replaced);
        }
        let kind = *need(&e.kind, "the kind")?;
        if e.workflow.is_some() {
            return Err(NotRun::Later("a reader under a workflow".into()));
        }
        let mut facts = Vec::new();
        self.facts(e, &mut facts, 0)?;
        let mut labels = labels(&facts)?;
        let action = match (kind, &e.action) {
            (ExampleKind::Accept | ExampleKind::Reject, a) => {
                let a = need(a, "the action tried")?;
                Some(self.action(set, kind, a, &mut labels)?)
            }
            _ => None,
        };
        let call = match kind {
            ExampleKind::Call => Some(self.example_call(need(&e.call, "the call")?)?),
            _ => None,
        };
        self.know(&facts, action.as_ref(), call.as_ref());
        let asked = e.questions.as_deref().unwrap_or_default();
        if asked.is_empty() && matches!(kind, ExampleKind::Compute | ExampleKind::Sees) {
            return Err(NotRun::Lacks("a question"));
        }
        let (questions, sees) = match kind {
            ExampleKind::Sees => (Vec::new(), Some(self.sees(e, asked)?)),
            _ => {
                let asked = asked.iter().map(|q| self.question(q));
                (asked.collect::<Told<_>>()?, None)
            }
        };
        Ok(plan::Example {
            kind,
            zone: e.zone.clone().unwrap_or_else(|| "+00:00".into()),
            facts,
            action,
            call,
            questions,
            sees,
        })
    }

    /// The entities of the example, by the local names it gives them: what a
    /// result may name.
    fn know(
        &self,
        facts: &[ExampleFact],
        action: Option<&ExampleAction>,
        call: Option<&ExampleCall>,
    ) {
        let mut names = BTreeSet::new();
        let mut held = |v: &Value| {
            if let Value::Entity(name) = v {
                names.insert(name.clone());
            }
        };
        let facts = facts.iter().chain(action.iter().flat_map(|a| &a.facts));
        let facts: Vec<&ExampleFact> = facts.collect();
        facts
            .iter()
            .filter_map(|f| f.value.as_ref())
            .for_each(&mut held);
        let called = call.iter().flat_map(|c| c.entities.values().flatten());
        let called: Vec<&Called> = called.collect();
        for given in called.iter().flat_map(|c| c.given.values()) {
            match given {
                Given::One(v) | Given::Named { value: v, .. } => held(v),
                Given::Many(of) => of.iter().for_each(&mut held),
            }
        }
        names.extend(facts.iter().map(|f| f.entity.clone()));
        names.extend(called.iter().filter_map(|c| c.id.clone()));
        *self.entities.borrow_mut() = names;
    }

    fn question(&self, q: &model_store_ir::Question) -> Told<Question> {
        const WHOLE: &str = "a part of a question";
        let node = |n| {
            self.unbuilt.take();
            let node = self.node(&mut Vec::new(), n);
            match self.unbuilt.take() {
                None => Ok(node),
                Some(what) => Err(NotRun::NotFound(what)),
            }
        };
        let args = q.args.iter().flatten();
        Ok(Question {
            entity: need(&q.entity, WHOLE)?.clone(),
            property: self.any_property(need(&q.property, WHOLE)?)?,
            args: args.map(node).collect::<Told<_>>()?,
            t: need(&q.t, WHOLE)?.clone(),
            r: need(&q.r, WHOLE)?.clone(),
            result: match need(&q.result, WHOLE)? {
                Written::Value(n) => Expected::Value(node(n)?),
                Written::Empty => Expected::Empty,
                Written::NotComputable(why) => Expected::NotComputable(why.clone()),
                _ => return Err(NotRun::Lacks(WHOLE)),
            },
        })
    }

    fn action(
        &self,
        set: &Set,
        kind: ExampleKind,
        a: &Action,
        labels: &mut BTreeSet<String>,
    ) -> Told<ExampleAction> {
        let named = match &a.action_kind {
            None => None,
            Some(k) => Some(self.found(k, Kind::Action)?),
        };
        let written = |k: &&Address| set.action_kinds.get(*k).is_some_and(|k| k.as_written);
        if let Some(k) = named.as_ref().filter(written) {
            return Err(NotRun::Later(format!(
                "a kind of action whose facts are given as written, `{k}`"
            )));
        }
        let recorded = need(&a.recorded, "the recorded time of the action")?;
        let facts = a.facts.iter().flatten();
        let facts = facts.map(|f| self.fact(f, Some(recorded), |v| Ok(self.value(v))));
        let facts = facts.collect::<Told<Vec<_>>>()?;
        labels.extend(facts.iter().map(|f| f.label.clone()));
        targets(&facts, labels)?;
        let rejected_by = match (kind, &a.result) {
            (ExampleKind::Accept, Some(Written::Accepted)) => None,
            (
                ExampleKind::Reject,
                Some(Written::RejectedBy {
                    constraint,
                    entity,
                    at,
                }),
            ) => Some(self.rejected_by(constraint, entity, at)?),
            _ => return Err(NotRun::Lacks("the result of the action")),
        };
        Ok(ExampleAction {
            recorded: recorded.clone(),
            actor: a.actor.clone(),
            approver: a.approver.clone(),
            reason: a.reason.clone(),
            task: a.task.clone(),
            on_behalf_of: a.on_behalf_of.clone(),
            kind: named,
            facts,
            rejected_by,
        })
    }

    fn example_call(&self, c: &Call) -> Told<ExampleCall> {
        let kind = need(&c.action_kind, "the kind of action called")?;
        let entities = c.entities.iter().flatten();
        let entities = entities.map(|(role, given)| {
            let given = given.iter().map(|e| self.called(e));
            Ok((role.clone(), given.collect::<Told<_>>()?))
        });
        let result = match &c.result {
            Some(Written::Recorded(facts)) => {
                let facts = facts.iter().map(|f| {
                    Ok(RecordedFact {
                        entity: f.entity.clone(),
                        property: self.recorded_property(&f.property)?,
                        value: f.value.as_ref().map(|v| self.known(v)).transpose()?,
                        mark: f.mark,
                    })
                });
                Outcome::Recorded(facts.collect::<Told<_>>()?)
            }
            Some(Written::RejectedBy {
                constraint,
                entity,
                at,
            }) => Outcome::RejectedBy(self.rejected_by(constraint, entity, at)?),
            _ => return Err(NotRun::Lacks("the result of the call")),
        };
        Ok(ExampleCall {
            kind: self.found(kind, Kind::Action)?,
            recorded: need(&c.recorded, "the recorded time of the call")?.clone(),
            actor: c.actor.clone(),
            approver: c.approver.clone(),
            reason: c.reason.clone(),
            task: c.task.clone(),
            on_behalf_of: c.on_behalf_of.clone(),
            valid: c.valid.clone(),
            entities: entities.collect::<Told<_>>()?,
            result,
        })
    }

    fn called(&self, e: &CallEntity) -> Told<Called> {
        let given = e.given.iter().flatten().map(|(part, given)| {
            let given = match given {
                GivenValue::One(v) => Given::One(self.value(v)),
                GivenValue::Many(of) => Given::Many(of.iter().map(|v| self.value(v)).collect()),
                GivenValue::Named { property, value } => Given::Named {
                    property: self.recorded_property(property)?,
                    value: self.value(value),
                },
            };
            Ok((part.clone(), given))
        });
        Ok(Called {
            id: e.id.clone(),
            given: given.collect::<Told<_>>()?,
            within: e.within.clone(),
            new: e.new,
            concept: match &e.concept {
                None => None,
                Some(c) => Some(self.found(c, Kind::Concept)?),
            },
        })
    }

    fn sees(&self, e: &Example, asked: &[model_store_ir::Question]) -> Told<Sees> {
        const WHOLE: &str = "a part of a question";
        let questions = asked.iter().map(|q| {
            Ok(Seen {
                entity: need(&q.entity, WHOLE)?.clone(),
                property: match &q.property {
                    None => None,
                    Some(p) => Some(self.any_property(p)?),
                },
                t: need(&q.t, WHOLE)?.clone(),
                r: need(&q.r, WHOLE)?.clone(),
                closed: match need(&q.result, WHOLE)? {
                    Written::Visible => None,
                    Written::Closed(why) => Some(Closed::Why(*why)),
                    Written::ClosedBy(rule) => Some(Closed::By(self.found(rule, Kind::Other)?)),
                    _ => return Err(NotRun::Lacks(WHOLE)),
                },
            })
        });
        Ok(Sees {
            reader: need(&e.reader, "who reads")?.clone(),
            read_at: need(&e.read_at, "the time of reading")?.clone(),
            of_an_agent: e.on_behalf_of.is_some(),
            on_behalf_of: e.on_behalf_of.clone(),
            questions: questions.collect::<Told<_>>()?,
        })
    }

    /// The facts an example starts from, those of the example it names
    /// first. The chain ends: the linker checked it (`example.1`).
    fn facts(&self, e: &Example, out: &mut Vec<ExampleFact>, deep: usize) -> Told<()> {
        let Some(facts) = &e.facts else {
            return Ok(());
        };
        if let Some(other) = &facts.as_in {
            let address = self.found(other, Kind::Example)?;
            let none = || NotRun::NotFound(other.clone());
            let (module, name) = address.rsplit_once('/').ok_or_else(none)?;
            let m = *self.l.members.get(module).ok_or_else(none)?;
            let cards = m.cards.as_ref().ok_or_else(none)?;
            let card = cards.get(name).map(|c| &c.body);
            let other = match card {
                Some(Body::Example(other)) if deep <= self.l.members.len() + cards.len() => other,
                Some(Body::NotYetRead { .. }) => {
                    let what = format!("the facts of `{address}`, of a kind not read yet");
                    return Err(NotRun::Later(what));
                }
                _ => return Err(none()),
            };
            Emitter::of(self.l, m).facts(other, out, deep + 1)?;
        }
        for f in facts.rows.iter().flatten() {
            out.push(self.fact(f, facts.recorded.as_ref(), |v| self.known(v))?);
        }
        Ok(())
    }

    fn fact(
        &self,
        f: &Fact,
        recorded: Option<&String>,
        value: impl Fn(&Value) -> Told<Value>,
    ) -> Told<ExampleFact> {
        let recorded = f.recorded.as_ref().or(recorded);
        Ok(ExampleFact {
            label: f.label.clone(),
            entity: f.entity.clone(),
            property: self.recorded_property(&f.property)?,
            value: f.value.as_ref().map(value).transpose()?,
            valid: need(&f.valid, "the valid time of a fact")?.clone(),
            recorded: recorded
                .ok_or(NotRun::Lacks("the recorded time of a fact"))?
                .clone(),
            kind: f.kind,
            target: f.target.clone(),
        })
    }
}

/// The labels of the facts an example starts from, by which others name them.
fn labels(facts: &[ExampleFact]) -> Told<BTreeSet<String>> {
    let labels = facts.iter().map(|f| f.label.clone()).collect();
    targets(facts, &labels)?;
    Ok(labels)
}

/// Every fact that touches another names one there is.
fn targets(facts: &[ExampleFact], labels: &BTreeSet<String>) -> Told<()> {
    for target in facts.iter().filter_map(|f| f.target.as_ref()) {
        if !labels.contains(target) {
            return Err(NotRun::NotFound(target.clone()));
        }
    }
    Ok(())
}
