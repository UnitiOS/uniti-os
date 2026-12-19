//! **Formulas computed over facts** (`form/06`): the plans of a module set,
//! walked over what the kernel holds at one point of asking.
//!
//! | Rule | Here |
//! |---|---|
//! | A `let`, and an argument of a helper, is computed only where it is used (CALC-51) | [`Later`] |
//! | A rule that comes back to itself for the same entity is a cycle (CALC-12, `form/06` §2.9) | [`Frame`], the rules being worked out |
//! | Of members with no order, every one is computed; of several that fail, the topmost reason is told, and for entities that of the first by the tie-breaker (CALC-52) | `members` |
//! | `before_action` reads the facts without the action being checked (§2.12) | `Env::before` |

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use evaluator_value::{Reason, Time};
use kernel::{Action, Id};
use model_store::door_14::{
    BinaryOp, Combine, Node, Operation, Plans, Read, Rule, RuleKind, Type, Value as Written,
};

use crate::ask;
use crate::card::fits;
use crate::facts::{self, Facts};
use crate::operations as op;
use crate::value::{Computed, Fault, Members, Stop, Value, not, wrong};
use crate::written::{unit, written};

/// The stack one answer may take, of the two megabytes a thread has at
/// least: past it the answer is a fault, never a stop of the program.
const ROOM: usize = 1 << 20;

/// A question's own values, beside the facts.
#[derive(Clone, Copy, Default)]
pub struct Asker<'a> {
    /// Who reads, in the condition of a read rule.
    pub reader: Option<&'a Id>,
    /// When the question is asked.
    pub question_time: Option<&'a Time>,
}

pub struct Evaluator<'a> {
    pub plans: &'a Plans,
    pub zone: i64,
    /// With the action being checked, if one is.
    pub now: Facts<'a>,
    /// Without it.
    pub before: Option<Facts<'a>>,
    pub action: Option<&'a Action>,
    pub asker: Asker<'a>,
    /// In an example, the entities by their local names.
    pub names: Option<&'a BTreeMap<String, Id>>,
    /// Where the stack began.
    base: usize,
}

/// A name's value: worked out, or when it is first used.
#[derive(Clone)]
pub enum Bound<'p> {
    Value(Value),
    Later(Rc<Later<'p>>),
}

/// With the rules being worked out where it was written, not where it is
/// used: `scale(b.base)` given to `scale` is no cycle.
pub struct Later<'p> {
    node: &'p Node,
    env: Env<'p>,
    done: RefCell<Option<Computed<Value>>>,
}

struct Local<'p> {
    value: Bound<'p>,
    outer: Locals<'p>,
}

type Locals<'p> = Option<Rc<Local<'p>>>;

/// A rule being worked out, and the one that uses it.
struct Frame<'p> {
    rule: &'p str,
    entity: Option<Id>,
    args: Vec<Bound<'p>>,
    by: Option<Rc<Frame<'p>>>,
}

/// Where a node is computed.
#[derive(Clone)]
pub struct Env<'p> {
    t: Time,
    this: Option<Id>,
    locals: Locals<'p>,
    /// Inside `before_action`, or a constraint read before the action.
    before: bool,
    frames: Option<Rc<Frame<'p>>>,
    /// The open computed property whose contributions are gathered here.
    open: Option<&'p str>,
}

impl Env<'_> {
    pub fn at(t: Time, before: bool) -> Self {
        Env {
            t,
            this: None,
            locals: None,
            before,
            frames: None,
            open: None,
        }
    }
}

/// The address of something on the stack of the caller.
fn here() -> usize {
    let here = 0u8;
    &raw const here as usize
}

impl<'a> Evaluator<'a> {
    pub fn new(plans: &'a Plans, now: Facts<'a>, zone: i64) -> Evaluator<'a> {
        Evaluator {
            plans,
            zone,
            now,
            before: None,
            action: None,
            asker: Asker::default(),
            names: None,
            base: here(),
        }
    }

    fn facts(&self, env: &Env<'_>) -> Computed<&Facts<'a>> {
        match (env.before, &self.before) {
            (false, _) => Ok(&self.now),
            (true, Some(before)) => Ok(before),
            (true, None) => wrong("before_action is read only while an action is checked"),
        }
    }

    fn room(&self) -> Computed<()> {
        if self.base.abs_diff(here()) > ROOM {
            return Err(Stop::Fault(Fault::TooDeep));
        }
        Ok(())
    }

    /// The places of two choices in the list they share, if its order means
    /// something.
    fn places(&self, a: &str, b: &str) -> Option<(usize, usize)> {
        self.plans.ordered.values().find_map(|l| {
            let place = |c: &str| l.iter().position(|x| x == c);
            Some((place(a)?, place(b)?))
        })
    }

    // Entities and properties.

    fn is_a(&self, env: &Env<'_>, entity: &Id, concept: &str) -> Computed<bool> {
        let types = self.facts(env)?.types(entity, &env.t)?;
        Ok(types.iter().any(|f| self.plans.is_a(&f.concept, concept)))
    }

    /// The entities of a concept or one below it at *T*, by the tie-breaker.
    pub fn entities(&self, env: &Env<'_>, concept: &str) -> Computed<Vec<Id>> {
        let facts = self.facts(env)?;
        let every = facts.every(&env.t)?;
        let mut out = Vec::new();
        for (entity, types) in every.iter() {
            if types.iter().any(|f| self.plans.is_a(&f.concept, concept)) {
                out.push(facts.tie(entity, &env.t)?);
            }
        }
        out.sort();
        Ok(out.into_iter().map(|(_, _, e)| e).collect())
    }

    fn property(&self, env: &Env<'_>, entity: &Id, address: &str, of: &Type) -> Computed<Value> {
        let held = self.facts(env)?.holds(entity, address, &env.t)?;
        if of.many {
            let values = held.iter().map(facts::value).collect::<Computed<_>>()?;
            return Ok(Value::collection(values, false));
        }
        match held.as_slice() {
            [] => Ok(Value::Empty),
            [one] => facts::value(one),
            _ => wrong(format!(
                "{} has two values of {address} (FACT-14)",
                entity.as_str()
            )),
        }
    }

    /// What a property, a computed property, or a helper gives for an
    /// entity.
    pub fn of_entity(
        &self,
        env: &Env<'a>,
        entity: &Id,
        address: &str,
        args: &'a [Node],
    ) -> Computed<Value> {
        if let Some(of) = self.plans.properties.get(address) {
            return self.property(env, entity, address, of);
        }
        let (address, rule) = self.named(address)?;
        let args = self.given(env, args, rule.kind == RuleKind::Helper)?;
        self.rule(env, address, rule, Some(entity), args)
    }

    /// A rule, by its address.
    pub fn named(&self, address: &str) -> Computed<(&'a str, &'a Rule)> {
        match self.plans.rules.get_key_value(address) {
            Some((address, rule)) => Ok((address, rule)),
            None => wrong(format!("{address} is not in the module set")),
        }
    }

    /// The arguments of a rule: of a helper, computed where they are used.
    fn given(&self, env: &Env<'a>, args: &'a [Node], later: bool) -> Computed<Vec<Bound<'a>>> {
        args.iter()
            .map(|node| {
                if later {
                    return Ok(self.later(env, node));
                }
                Ok(Bound::Value(self.eval(env, node)?))
            })
            .collect()
    }

    fn later(&self, env: &Env<'a>, node: &'a Node) -> Bound<'a> {
        Bound::Later(Rc::new(Later {
            node,
            env: env.clone(),
            done: RefCell::new(None),
        }))
    }

    fn force(&self, b: &Bound<'a>) -> Computed<Value> {
        let later = match b {
            Bound::Value(v) => return Ok(v.clone()),
            Bound::Later(l) => l,
        };
        let done = later.done.borrow().clone();
        if let Some(done) = done {
            return done;
        }
        let result = self.eval(&later.env, later.node);
        *later.done.borrow_mut() = Some(result.clone());
        result
    }

    /// The result of a rule for an entity, at *T* (`form/06` §2.3).
    pub fn rule(
        &self,
        env: &Env<'a>,
        address: &'a str,
        rule: &'a Rule,
        entity: Option<&Id>,
        args: Vec<Bound<'a>>,
    ) -> Computed<Value> {
        self.room()?;
        if args.len() != rule.parameters {
            return wrong(format!("{address} takes {} parameters", rule.parameters));
        }
        if let Some(concept) = &rule.concept {
            // CALC-54: for an entity that is not of its concept, empty.
            match entity {
                Some(e) if self.is_a(env, e, concept)? => {}
                _ => return Ok(Value::Empty),
            }
        }
        let keep = match (rule.kind, entity) {
            (RuleKind::Computed { .. }, Some(e)) if args.is_empty() => {
                Some((address.to_owned(), e.clone(), env.t.clone()))
            }
            _ => None,
        };
        if let Some(key) = &keep {
            let known = self.facts(env)?.results.borrow().get(key).cloned();
            if let Some(v) = known {
                return Ok(v);
            }
        }
        self.no_cycle(env, address, entity, &args)?;
        let locals = args.iter().fold(None, |outer, value| {
            let value = value.clone();
            Some(Rc::new(Local { value, outer }))
        });
        let inside = Env {
            t: env.t.clone(),
            this: entity.cloned(),
            locals,
            before: env.before,
            frames: Some(Rc::new(Frame {
                rule: address,
                entity: entity.cloned(),
                args,
                by: env.frames.clone(),
            })),
            open: (rule.kind == RuleKind::Computed { open: true }).then_some(address),
        };
        let found = self.eval(&inside, &rule.formula)?;
        let result = match (rule.kind, &rule.result) {
            (RuleKind::Constraint { .. } | RuleKind::Condition, _) => {
                Value::YesNo(found.yes_no(address)?)
            }
            (RuleKind::Computed { .. }, Some(of)) => fits(address, of, found, true)?,
            (RuleKind::Helper, Some(of)) => fits(address, of, found, false)?,
            // A contribution: held against the card of what it adds to.
            _ => found,
        };
        // Only what was worked out: a failure may be told otherwise where
        // another rule began.
        if let Some(key) = keep {
            let results = &self.facts(env)?.results;
            results.borrow_mut().insert(key, result.clone());
        }
        Ok(result)
    }

    fn no_cycle(
        &self,
        env: &Env<'a>,
        address: &str,
        entity: Option<&Id>,
        args: &[Bound<'a>],
    ) -> Computed<()> {
        let all = |of: &[Bound<'a>]| -> Computed<Vec<Value>> {
            of.iter().map(|b| self.force(b)).collect()
        };
        let mut at = env.frames.as_ref();
        while let Some(f) = at {
            if f.rule == address
                && f.entity.as_ref() == entity
                && (args.is_empty() || all(&f.args)? == all(args)?)
            {
                let of = entity.map(Id::as_str).unwrap_or("nothing");
                return not(
                    Reason::Cycle,
                    format!("{address} of {of} comes back to itself"),
                );
            }
            at = f.by.as_ref();
        }
        Ok(())
    }

    /// The contributions to the open property being worked out, of the
    /// modules of the set, with no order (`form/06` §2.11).
    fn contributions(&self, env: &Env<'a>) -> Computed<Value> {
        let Some(to) = env.open else {
            return wrong("contributions are read only in the rule of an open property");
        };
        let of = self.plans.rules.get(to).and_then(|r| r.result.as_ref());
        let (mut out, mut failed) = (Vec::new(), Vec::new());
        for from in self.plans.contributions.get(to).into_iter().flatten() {
            let (from, rule) = self.named(from)?;
            let one = self
                .rule(env, from, rule, env.this.as_ref(), Vec::new())
                .and_then(|v| match of {
                    Some(of) => fits(from, of, v, false),
                    None => Ok(v),
                });
            match one {
                Ok(v) => out.push(v),
                Err(e) => failed.push(e),
            }
        }
        if !failed.is_empty() {
            return Err(op::topmost(failed));
        }
        Ok(Value::collection(out, false))
    }

    // Nodes.

    pub fn eval(&self, env: &Env<'a>, n: &'a Node) -> Computed<Value> {
        self.room()?;
        match n {
            Node::Value(Written::Entity(e)) => ask::named(self.names, e),
            Node::Value(v) => written(v),
            Node::Local(n) => {
                let mut at = env.locals.as_ref();
                for _ in 0..*n {
                    at = at.and_then(|l| l.outer.as_ref());
                }
                match at {
                    Some(l) => self.force(&l.value),
                    None => wrong("a local name with no value"),
                }
            }
            Node::Choice(c) => Ok(Value::Choice(c.as_str().into())),
            Node::Kind(k) => Ok(Value::Kind(k.as_str().into())),
            Node::This => match &env.this {
                Some(e) => Ok(Value::Entity(e.clone())),
                None => wrong("`this` outside a rule of a concept"),
            },
            Node::T => Ok(Value::Time(env.t.clone())),
            Node::ThisAction => match self.action {
                Some(_) => Ok(Value::Action),
                None => wrong("this_action is read only while an action is checked"),
            },
            Node::Contributions => self.contributions(env),
            Node::Reader => match self.asker.reader {
                Some(e) => Ok(Value::Entity(e.clone())),
                None => wrong("`reader` is read only in the condition of a read rule"),
            },
            Node::QuestionTime => match self.asker.question_time {
                Some(t) => Ok(Value::Time(t.clone())),
                None => wrong("`question_time` is read only in the condition of a read rule"),
            },
            Node::Get {
                from,
                name,
                read,
                args,
            } => self.get(env, from, name, read, args.as_deref()),
            Node::Helper { rule, args } => {
                let (address, rule) = self.named(rule)?;
                let args = self.given(env, args, true)?;
                self.rule(env, address, rule, None, args)
            }
            Node::Negate(x) => Ok(Value::Number(self.eval(env, x)?.number("−")?.neg())),
            Node::Not(x) => Ok(Value::YesNo(!self.eval(env, x)?.yes_no("`not`")?)),
            Node::Binary { op, a, b } => self.binary(env, *op, a, b),
            Node::If {
                condition,
                then,
                otherwise,
            } => {
                let chosen = self.eval(env, condition)?.yes_no("`if`")?;
                self.eval(env, if chosen { then } else { otherwise })
            }
            Node::With {
                record,
                name,
                value,
            } => op::with(self.eval(env, record)?, name, self.eval(env, value)?),
            Node::Let { value, body } => {
                let value = self.later(env, value);
                self.eval(&bind(env, value), body)
            }
            Node::Record(parts) => {
                let mut out = Vec::with_capacity(parts.len());
                for (name, v) in parts {
                    out.push((name.as_str(), self.eval(env, v)?));
                }
                Ok(op::record(out))
            }
            Node::List(members) => {
                let of = members.iter().map(|m| self.eval(env, m));
                Ok(Value::collection(of.collect::<Computed<_>>()?, true))
            }
            Node::NotBuilt(what) => Err(Stop::Fault(Fault::NotBuilt(what.clone()))),
            Node::Operation { op, args } => self.operation(env, *op, args),
            _ => self.gathered(env, n),
        }
    }

    fn body(&self, env: &Env<'a>, body: &'a Node, member: &Value) -> Computed<Value> {
        self.eval(&bind(env, Bound::Value(member.clone())), body)
    }

    fn get(
        &self,
        env: &Env<'a>,
        from: &'a Node,
        name: &str,
        read: &'a Read,
        args: Option<&'a [Node]>,
    ) -> Computed<Value> {
        match self.eval(env, from)? {
            Value::Empty => Ok(Value::Empty),
            Value::Entity(e) => match read {
                Read::Property(address) | Read::Rule(address) => {
                    self.of_entity(env, &e, address, args.unwrap_or(&[]))
                }
                Read::Part => wrong(format!("{name} is no property of an entity")),
            },
            Value::Action => self.of_action(name),
            v if args.is_some() => wrong(format!("{} takes no parameters", v.word())),
            v => op::part(&v, name),
        }
    }

    /// The parts of `this_action` (`form/06` §2.12; D-89, F-22).
    fn of_action(&self, name: &str) -> Computed<Value> {
        let Some(a) = self.action else {
            return wrong("this_action is read only while an action is checked");
        };
        let entity = |e: Option<&Id>| e.map_or(Value::Empty, |e| Value::Entity(e.clone()));
        Ok(match name {
            "actor" => entity(Some(&a.actor)),
            "approver" => entity(a.approver.as_ref()),
            "task" => entity(a.task.as_ref()),
            "on_behalf_of" => entity(a.on_behalf_of.as_ref()),
            "kind" => match &a.kind {
                Some(k) => Value::Kind(k.as_str().into()),
                None => Value::Empty,
            },
            "recorded" => match Time::read(&a.recorded) {
                Some(t) => Value::Time(t),
                None => return wrong("the action has no recorded time"),
            },
            _ => return wrong(format!("the action has no part {name}")),
        })
    }

    fn binary(&self, env: &Env<'a>, o: BinaryOp, a: &'a Node, b: &'a Node) -> Computed<Value> {
        use std::cmp::Ordering::{Greater, Less};
        // The right side only if it is needed (§2.5).
        if matches!(o, BinaryOp::And | BinaryOp::Or) {
            let left = self.eval(env, a)?.yes_no(o.word())?;
            if left == (o == BinaryOp::Or) {
                return Ok(Value::YesNo(left));
            }
            return Ok(Value::YesNo(self.eval(env, b)?.yes_no(o.word())?));
        }
        let (a, b) = (self.eval(env, a)?, self.eval(env, b)?);
        let places = |a: &str, b: &str| self.places(a, b);
        let order = || op::order(&a, &b, self.zone, &places);
        Ok(Value::YesNo(match o {
            BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply | BinaryOp::Divide => {
                return op::arithmetic(o, a, b);
            }
            BinaryOp::Equal => op::equal(&a, &b, self.zone)?,
            BinaryOp::NotEqual => !op::equal(&a, &b, self.zone)?,
            BinaryOp::In => op::within(&a, &b, self.zone)?,
            BinaryOp::Less => order()? == Less,
            BinaryOp::AtMost => order()? != Greater,
            BinaryOp::Greater => order()? == Greater,
            BinaryOp::AtLeast | BinaryOp::And | BinaryOp::Or => order()? != Less,
        }))
    }

    fn operation(&self, env: &Env<'a>, o: Operation, args: &'a [Node]) -> Computed<Value> {
        let given = args.iter().map(|a| self.eval(env, a));
        op::of_values(o, given.collect::<Computed<_>>()?, self.zone)
    }

    // Collections, and the operations that read facts.

    /// The members of a collection, each with what a binding gives for it.
    fn members(
        &self,
        env: &Env<'a>,
        of: &'a Node,
        body: Option<&'a Node>,
        what: &str,
    ) -> Computed<(Members, Vec<Value>)> {
        let k = self.eval(env, of)?.members(what)?;
        let Some(body) = body else {
            let values = k.of.to_vec();
            return Ok((k, values));
        };
        if k.ordered {
            let values = k.of.iter().map(|m| self.body(env, body, m));
            let values = values.collect::<Computed<_>>()?;
            return Ok((k, values));
        }
        let (mut values, mut failed) = (Vec::new(), Vec::new());
        for m in k.of.iter() {
            match self.body(env, body, m) {
                Ok(v) => values.push(v),
                Err(e) => failed.push((m, e)),
            }
        }
        if failed.is_empty() {
            return Ok((k, values));
        }
        let fault = |e: &Stop| matches!(e, Stop::Fault(_));
        if failed.len() > 1 && entities(&k) && !failed.iter().any(|f| fault(&f.1)) {
            // The reason of the first by the tie-breaker.
            let facts = self.facts(env)?;
            let mut ties = Vec::new();
            for (m, e) in failed {
                if let Value::Entity(id) = m {
                    ties.push((facts.tie(id, &env.t)?, e));
                }
            }
            ties.sort_by(|a, b| a.0.cmp(&b.0));
            return Err(ties.swap_remove(0).1);
        }
        Err(op::topmost(failed.into_iter().map(|f| f.1).collect()))
    }

    /// As [`Self::members`], for an operation that uses every value: among
    /// members with no order, an empty one is told before any other reason.
    fn used(
        &self,
        env: &Env<'a>,
        of: &'a Node,
        body: Option<&'a Node>,
        what: &str,
    ) -> Computed<Vec<Value>> {
        let (k, values) = self.members(env, of, body, what)?;
        if !k.ordered && !entities(&k) && values.iter().any(Value::is_empty) {
            return not(
                Reason::EmptyValue,
                format!("an empty value used for {what}"),
            );
        }
        Ok(values)
    }

    fn gathered(&self, env: &Env<'a>, n: &'a Node) -> Computed<Value> {
        let places = |a: &str, b: &str| self.places(a, b);
        match n {
            Node::All { concept, condition } => {
                let mut out = Vec::new();
                for e in self.entities(env, concept)? {
                    let e = Value::Entity(e);
                    let chosen = match condition {
                        Some(c) => self.body(env, c, &e)?.yes_no("`all`")?,
                        None => true,
                    };
                    if chosen {
                        out.push(e);
                    }
                }
                Ok(Value::collection(out, false))
            }
            Node::Each { of, body, merged } => {
                let what = if *merged { "each_merged" } else { "each" };
                let (k, values) = self.members(env, of, Some(body), what)?;
                if !*merged {
                    return Ok(Value::collection(values, k.ordered));
                }
                let mut out = Vec::new();
                for v in values {
                    out.extend(v.members(what)?.of.iter().cloned());
                }
                Ok(Value::collection(out, k.ordered))
            }
            Node::Group { of, by } => {
                let (k, keys) = self.members(env, of, Some(by), "group")?;
                let pairs = k.of.iter().cloned().zip(keys).collect();
                op::group(pairs, k.ordered, self.zone)
            }
            Node::Combine { how, of, body } => {
                let what = match how {
                    Combine::Sum => "sum",
                    Combine::Min => "min",
                    Combine::Max => "max",
                    Combine::AllMatch => "all_match",
                    Combine::AnyMatch => "any_match",
                };
                let values = self.used(env, of, body.as_deref(), what)?;
                op::combine(*how, values, self.zone, &places)
            }
            Node::OfTwo { larger, a, b } => {
                let values = vec![self.eval(env, a)?, self.eval(env, b)?];
                op::pick(*larger, values, self.zone, &places)
            }
            Node::Fold {
                of,
                order_by,
                initial,
                step,
            } => self.fold(env, of, order_by.as_deref(), initial, step),
            Node::At { time, body } => {
                // A range is read at its start (§2.7).
                let t = match self.eval(env, time)?.used("at")? {
                    Value::Time(t) => t,
                    Value::Range(r) => r.start().clone(),
                    v => return wrong(format!("at takes a time or a range, not {}", v.word())),
                };
                self.eval(&Env { t, ..env.clone() }, body)
            }
            Node::BeforeAction(x) => {
                if env.before {
                    return wrong("before_action is read once, while an action is checked");
                }
                let before = Env {
                    before: true,
                    frames: None,
                    ..env.clone()
                };
                self.eval(&before, x)
            }
            Node::History {
                from,
                property,
                range,
            } => {
                let x = self.eval(env, from)?;
                let range = self.eval(env, range)?.range("history")?;
                let many = self.plans.properties.get(property).is_some_and(|p| p.many);
                match x {
                    Value::Empty => Ok(Value::Empty),
                    Value::Entity(e) => self.facts(env)?.history(&e, property, &range, many),
                    v => wrong(format!("history reads an entity, not {}", v.word())),
                }
            }
            Node::Convert { value, to } => {
                let n = self.eval(env, value)?.number("convert")?;
                Ok(Value::Number(n.convert(&unit(to)?)?))
            }
            Node::Difference { a, b, unit: u } => {
                let (a, b) = (self.eval(env, a)?, self.eval(env, b)?);
                let (a, b) = (a.time("difference")?, b.time("difference")?);
                Ok(Value::Number(a.until(&b, &unit(u)?, self.zone)?))
            }
            Node::Span { range, unit: u } => {
                let r = self.eval(env, range)?.range("span")?;
                Ok(Value::Number(r.span(&unit(u)?, self.zone)?))
            }
            _ => wrong("a node of no known kind"),
        }
    }

    /// Level 2 (`form/06` §2.6): the members in order, by a key, then by the
    /// tie-breaker, one after another.
    fn fold(
        &self,
        env: &Env<'a>,
        of: &'a Node,
        order_by: Option<&'a Node>,
        initial: &'a Node,
        step: &'a Node,
    ) -> Computed<Value> {
        let k = self.eval(env, of)?.members("fold")?;
        let members = match order_by {
            None if !k.ordered => {
                return wrong("a fold over a collection with no order names order_by (CALC-18)");
            }
            None => k.of.to_vec(),
            Some(key) => self.sorted(env, &k, key)?,
        };
        let mut state = self.eval(env, initial)?;
        for m in members {
            let with_state = bind(env, Bound::Value(state));
            state = self.eval(&bind(&with_state, Bound::Value(m)), step)?;
        }
        Ok(state)
    }

    fn sorted(&self, env: &Env<'a>, k: &Members, key: &'a Node) -> Computed<Vec<Value>> {
        let facts = self.facts(env)?;
        let mut keyed = Vec::with_capacity(k.of.len());
        for (n, m) in k.of.iter().enumerate() {
            keyed.push((n, m.clone(), self.body(env, key, m)?));
        }
        let places = |a: &str, b: &str| self.places(a, b);
        let ties = |x: &Id, y: &Id| -> Computed<std::cmp::Ordering> {
            Ok(facts.tie(x, &env.t)?.cmp(&facts.tie(y, &env.t)?))
        };
        let mut compare = |a: &(usize, Value, Value), b: &(usize, Value, Value)| {
            let by_key = match (&a.2, &b.2) {
                (Value::Entity(x), Value::Entity(y)) => ties(x, y)?,
                (x, y) => op::order(x, y, self.zone, &places)?,
            };
            if by_key.is_ne() {
                return Ok(by_key);
            }
            match (&a.1, &b.1) {
                (Value::Entity(x), Value::Entity(y)) => ties(x, y),
                _ if k.ordered => Ok(a.0.cmp(&b.0)),
                // No operation can tell them apart: stricter than `=`.
                (x, y) if x == y => Ok(std::cmp::Ordering::Equal),
                _ => not(
                    Reason::UndefinedOrder,
                    "two members tie, are no entities, and their collection has no order",
                ),
            }
        };
        let sorted = op::sort(&keyed, &mut compare)?;
        Ok(sorted.into_iter().map(|(_, m, _)| m).collect())
    }
}

fn bind<'p>(env: &Env<'p>, value: Bound<'p>) -> Env<'p> {
    Env {
        locals: Some(Rc::new(Local {
            value,
            outer: env.locals.clone(),
        })),
        ..env.clone()
    }
}

fn entities(k: &Members) -> bool {
    k.of.iter().all(|m| matches!(m, Value::Entity(_)))
}
