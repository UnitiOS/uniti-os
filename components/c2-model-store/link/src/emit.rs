//! The emitter for the evaluator — stage 5 of the one compiler: from a
//! linked set to its [`Plans`]. It changes no meaning and judges nothing: the
//! linker and the checks of formulas did. Of a set with findings it gives
//! what it can; a name not found becomes a node that computes nothing.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use model_store_ir::{
    Argument, Body, Example, ExampleKind, Fact, Module, Node as Written, Outcome, Value,
};

use crate::plan::{
    Closed, Combine, ExampleAction, ExampleFact, Expected, Node, Operation, Plans, Question, Read,
    Rule, RuleKind, Seen, Sees, Type,
};
use crate::rules::UNITS;
use crate::set::{Address, Found, Kind, LinkedType, Linker, Set};

/// The basic property *type*, owned by the form (FACT-7).
const TYPE: &str = "standard/type";

/// The plans of `set`, linked from the versions in `store`.
pub fn plans(set: &Set, store: &[&Module]) -> Plans {
    let l = Linker::of(set, store);
    let mut out = Plans {
        concepts: set
            .concepts
            .iter()
            .map(|(a, c)| (a.clone(), c.parent.clone()))
            .collect(),
        contributions: set.contributions.clone(),
        changes: set.change_rules.clone(),
        ordered: set
            .choice_lists
            .iter()
            .filter(|(_, l)| l.ordered)
            .map(|(a, l)| (a.clone(), l.choices.clone()))
            .collect(),
        ..Plans::default()
    };
    for (address, p) in &set.properties {
        if let (false, Some(t)) = (p.computed, &p.value_type) {
            out.properties.insert(address.clone(), of_type(t));
        }
    }
    for m in l.members.values() {
        let e = Emitter::of(&l, m);
        for (name, card) in m.cards.iter().flatten() {
            let address = format!("{}/{name}", m.address.as_deref().unwrap_or_default());
            if let Some(rule) = e.rule(set, &address, &card.body) {
                out.rules.insert(address, rule);
            }
        }
    }
    out
}

/// The examples of `module`, a member of `set`, that compute, accept,
/// reject, or say who sees (door 16). One of a kind built later, or replaced, is left out.
pub fn examples(
    set: &Set,
    store: &[&Module],
    module: &str,
) -> BTreeMap<Address, crate::plan::Example> {
    let l = Linker::of(set, store);
    let Some(m) = l.members.get(module).copied() else {
        return BTreeMap::new();
    };
    let e = Emitter::of(&l, m);
    let cards = m.cards.iter().flatten();
    cards
        .filter_map(|(name, card)| match &card.body {
            Body::Example(x) => Some((format!("{module}/{name}"), e.example(x)?)),
            _ => None,
        })
        .collect()
}

/// What a kernel is told of a recorded property, and a birth of a setting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    pub many: bool,
    pub searchable: bool,
    /// The default of a setting, its choice by its address.
    pub default: Option<Value>,
}

/// Every recorded property of the set (doors 36 and 40).
pub fn recorded(set: &Set, store: &[&Module]) -> BTreeMap<Address, Recorded> {
    let l = Linker::of(set, store);
    let mut out = BTreeMap::new();
    for m in l.members.values() {
        let e = Emitter::of(&l, m);
        let module = m.address.as_deref().unwrap_or_default();
        for (name, card) in m.cards.iter().flatten() {
            let Body::Property(p) = &card.body else {
                continue;
            };
            let default = p.default.as_ref().filter(|_| p.setting);
            let one = Recorded {
                many: p.value_type.as_ref().is_some_and(|t| t.many),
                searchable: p.searchable,
                default: default.map(|v| e.value(v)),
            };
            out.insert(format!("{module}/{name}"), one);
        }
    }
    out
}

fn of_type(t: &LinkedType) -> Type {
    Type {
        kind: t.kind,
        to: t.to.clone(),
        quantity: t.quantity.clone(),
        direction: t.direction,
        many: t.many,
    }
}

struct Emitter<'a> {
    l: &'a Linker<'a>,
    m: &'a Module,
    /// What the rule being emitted reads.
    reads: RefCell<BTreeSet<Address>>,
    /// The entities of the example being emitted, by their local names.
    entities: RefCell<BTreeSet<String>>,
}

impl<'a> Emitter<'a> {
    fn of(l: &'a Linker<'a>, m: &'a Module) -> Emitter<'a> {
        Emitter {
            l,
            m,
            reads: RefCell::default(),
            entities: RefCell::default(),
        }
    }
}

type Names = Vec<String>;

impl Emitter<'_> {
    fn concept(&self, name: &str) -> Option<Address> {
        match self.l.lookup(self.m, name, Kind::Concept) {
            Found::One(a, _) => Some(a),
            _ => None,
        }
    }

    fn rule(&self, set: &Set, address: &str, body: &Body) -> Option<Rule> {
        let (kind, concept, parameters, result, formula, message) = match body {
            Body::Computed(c) => (
                RuleKind::Computed {
                    open: c.open == Some(true),
                },
                c.concept.as_ref(),
                c.parameters.as_ref(),
                set.properties
                    .get(address)
                    .and_then(|p| p.value_type.as_ref()),
                c.rule.formula.as_ref(),
                None,
            ),
            Body::Helper(h) => (
                RuleKind::Helper,
                h.concept.as_ref(),
                h.parameters.as_ref(),
                set.helpers.get(address).and_then(|h| h.result.as_ref()),
                h.rule.formula.as_ref(),
                None,
            ),
            Body::Constraint(c) => {
                let (mut action, mut recorded) = (false, false);
                if let Some(f) = &c.rule.formula {
                    f.each(&mut |n| match n {
                        Written::ThisAction => action = true,
                        Written::Call { name, .. } if name == "before_action" => action = true,
                        // `this_action` may stand under a local name: any
                        // part so named, in a rule that reads the action.
                        Written::Get { name, .. } if name == "recorded" => recorded = true,
                        _ => {}
                    });
                }
                (
                    RuleKind::Constraint {
                        reads_action: action,
                        reads_recorded: action && recorded,
                    },
                    c.concept.as_ref(),
                    None,
                    None,
                    c.rule.formula.as_ref(),
                    c.message.clone(),
                )
            }
            Body::Contribution(c) => {
                let to = c.to.as_ref();
                let adds_to =
                    to.and_then(|(_, p)| match self.l.lookup(self.m, p, Kind::AnyProperty) {
                        Found::One(a, _) => set.properties.get(&a),
                        _ => None,
                    });
                (
                    RuleKind::Contribution,
                    to.map(|(c, _)| c),
                    None,
                    adds_to.and_then(|p| p.value_type.as_ref()),
                    c.rule.formula.as_ref(),
                    None,
                )
            }
            Body::ReadRule(r) => (
                RuleKind::Condition,
                r.concept.as_ref(),
                None,
                None,
                r.condition.as_ref(),
                None,
            ),
            Body::ChangeRule(r) => (
                RuleKind::Change,
                r.concept.as_ref(),
                None,
                None,
                r.condition.as_ref(),
                r.message.clone(),
            ),
            _ => return None,
        };
        let concept = match concept {
            Some(c) => Some(self.concept(c)?),
            None => None,
        };
        let mut names: Names = parameters.into_iter().flatten().cloned().collect();
        self.reads.take();
        Some(Rule {
            kind,
            module: format!(
                "{}@{}",
                self.m.address.as_deref().unwrap_or_default(),
                self.m.version.as_deref().unwrap_or_default()
            ),
            concept,
            parameters: names.len(),
            result: result.map(of_type),
            formula: self.node(&mut names, formula?),
            reads: self.reads.take(),
            message: message.unwrap_or_default(),
        })
    }

    fn boxed(&self, names: &mut Names, n: &Written) -> Box<Node> {
        Box::new(self.node(names, n))
    }

    fn several(&self, names: &mut Names, of: &[Written]) -> Vec<Node> {
        of.iter().map(|n| self.node(names, n)).collect()
    }

    fn node(&self, names: &mut Names, n: &Written) -> Node {
        match n {
            Written::Value(v) => Node::Value(self.value(v)),
            Written::Name(name) => self.name(names, name),
            Written::This => Node::This,
            Written::T => Node::T,
            Written::ThisAction => Node::ThisAction,
            Written::Contributions => Node::Contributions,
            Written::Reader => Node::Reader,
            Written::QuestionTime => Node::QuestionTime,
            Written::Subject | Written::SubjectKey => Node::NotBuilt("subject".into()),
            Written::Hole => Node::NotBuilt("a hole".into()),
            Written::Get { from, name, args } => Node::Get {
                from: self.boxed(names, from),
                name: name.clone(),
                read: self.read(name),
                args: args.as_ref().map(|a| self.several(names, a)),
            },
            Written::Call {
                name,
                args,
                named: by_name,
            } => self
                .call(names, name, args, by_name.as_ref())
                .unwrap_or_else(|| Node::NotBuilt(name.clone())),
            Written::Helper { name, args } => match self.l.lookup(self.m, name, Kind::Helper) {
                Found::One(rule, _) => {
                    self.reads.borrow_mut().insert(rule.clone());
                    Node::Helper {
                        rule,
                        args: self.several(names, args),
                    }
                }
                _ => Node::NotBuilt(name.clone()),
            },
            Written::Negate(x) => Node::Negate(self.boxed(names, x)),
            Written::Not(x) => Node::Not(self.boxed(names, x)),
            Written::Binary { op, a, b } => Node::Binary {
                op: *op,
                a: self.boxed(names, a),
                b: self.boxed(names, b),
            },
            Written::If {
                condition,
                then,
                otherwise,
            } => Node::If {
                condition: self.boxed(names, condition),
                then: self.boxed(names, then),
                otherwise: self.boxed(names, otherwise),
            },
            Written::With {
                record,
                name,
                value,
            } => Node::With {
                record: self.boxed(names, record),
                name: name.clone(),
                value: self.boxed(names, value),
            },
            Written::Let { name, value, body } => {
                let value = self.boxed(names, value);
                names.push(name.clone());
                let body = self.boxed(names, body);
                names.pop();
                Node::Let { value, body }
            }
            Written::Record(parts) => Node::Record(
                parts
                    .iter()
                    .map(|(k, v)| (k.clone(), self.node(names, v)))
                    .collect(),
            ),
            Written::List(members) => Node::List(self.several(names, members)),
        }
    }

    /// The names an example writes as values: a choice, a concept.
    fn value(&self, v: &Value) -> Value {
        match v {
            Value::Choice(c) => Value::Choice(match self.l.lookup(self.m, c, Kind::Choice) {
                Found::One(a, _) => a,
                _ => unit_choice(c).unwrap_or_else(|| c.clone()),
            }),
            Value::Concept(c) => Value::Concept(self.concept(c).unwrap_or_else(|| c.clone())),
            v => v.clone(),
        }
    }

    fn name(&self, names: &Names, name: &str) -> Node {
        if let Some(n) = names.iter().rev().position(|n| n == name) {
            return Node::Local(n);
        }
        if self.entities.borrow().contains(name) {
            return Node::Value(Value::Entity(name.into()));
        }
        match self.l.lookup(self.m, name, Kind::Choice) {
            Found::One(a, _) => Node::Choice(a),
            Found::Other(a, Kind::Action) => Node::Kind(a),
            _ => unit_choice(name).map_or_else(|| Node::NotBuilt(name.into()), Node::Choice),
        }
    }

    fn read(&self, name: &str) -> Read {
        let read = match self.l.lookup(self.m, name, Kind::AnyProperty) {
            Found::One(a, Kind::Property) => Read::Property(a),
            Found::One(a, _) | Found::Other(a, Kind::Helper) => Read::Rule(a),
            _ => Read::Part,
        };
        if let Read::Property(a) | Read::Rule(a) = &read {
            self.reads.borrow_mut().insert(a.clone());
        }
        read
    }

    /// `None`: an operation not built yet, or written as no checked formula
    /// is.
    fn call(
        &self,
        names: &mut Names,
        op: &str,
        args: &[Argument],
        named: Option<&BTreeMap<String, Argument>>,
    ) -> Option<Node> {
        let value = |names: &mut Names, n: usize| match args.get(n) {
            Some(Argument::Node(a)) => Some(self.boxed(names, a)),
            _ => None,
        };
        let by_name = |n: &str| named.and_then(|a| a.get(n));
        let value_named = |names: &mut Names, n: &str| match by_name(n) {
            Some(Argument::Node(a)) => Some(self.boxed(names, a)),
            _ => None,
        };
        let unit = |a: Option<&Argument>| match a {
            Some(Argument::Unit(u)) => Some(u.clone()),
            _ => None,
        };
        let combine = |names: &mut Names, how| {
            Some(Node::Combine {
                how,
                of: value(names, 0)?,
                body: match args.get(1) {
                    Some(a) => Some(self.bound(names, Some(a))?),
                    None => None,
                },
            })
        };
        let simple = |names: &mut Names, op| {
            let mut given = Vec::new();
            for n in 0..args.len() {
                given.push(*value(names, n)?);
            }
            Some(Node::Operation { op, args: given })
        };
        let with = |names: &mut Names, op, by: &str| {
            Some(Node::Operation {
                op,
                args: vec![*value(names, 0)?, *value_named(names, by)?],
            })
        };
        match op {
            "all" => {
                let Some(Argument::Node(Written::Name(k))) = args.first() else {
                    return None;
                };
                Some(Node::All {
                    concept: self.concept(k)?,
                    condition: match args.get(1) {
                        Some(a) => Some(self.bound(names, Some(a))?),
                        None => None,
                    },
                })
            }
            "each" | "each_merged" => Some(Node::Each {
                of: value(names, 0)?,
                body: self.bound(names, args.get(1))?,
                merged: op == "each_merged",
            }),
            "group" => Some(Node::Group {
                of: value(names, 0)?,
                by: self.bound(names, by_name("by"))?,
            }),
            "sum" => combine(names, Combine::Sum),
            "all_match" => combine(names, Combine::AllMatch),
            "any_match" => combine(names, Combine::AnyMatch),
            "min" | "max" => match args.get(1) {
                Some(Argument::Node(_)) => Some(Node::OfTwo {
                    larger: op == "max",
                    a: value(names, 0)?,
                    b: value(names, 1)?,
                }),
                _ if op == "max" => combine(names, Combine::Max),
                _ => combine(names, Combine::Min),
            },
            "fold" => Some(Node::Fold {
                of: value(names, 0)?,
                order_by: match by_name("order_by") {
                    Some(a) => Some(self.bound(names, Some(a))?),
                    None => None,
                },
                initial: value_named(names, "initial")?,
                step: self.bound(names, by_name("step"))?,
            }),
            "at" => Some(Node::At {
                time: value(names, 0)?,
                body: value(names, 1)?,
            }),
            "before_action" => Some(Node::BeforeAction(value(names, 0)?)),
            "history" => {
                let Some(Argument::Node(Written::Get {
                    from,
                    name,
                    args: None,
                })) = args.first()
                else {
                    return None;
                };
                let Read::Property(property) = self.read(name) else {
                    return None;
                };
                Some(Node::History {
                    from: self.boxed(names, from),
                    property,
                    range: value_named(names, "in")?,
                })
            }
            "convert" => Some(Node::Convert {
                value: value(names, 0)?,
                to: unit(by_name("to"))?,
            }),
            "difference" => Some(Node::Difference {
                a: value(names, 0)?,
                b: value(names, 1)?,
                unit: unit(args.get(2))?,
            }),
            "span" => Some(Node::Span {
                range: value(names, 0)?,
                unit: unit(args.get(1))?,
            }),
            "floor_multiple" => with(names, Operation::FloorMultiple, "of"),
            "split" => with(names, Operation::Split, "step"),
            "single" => simple(names, Operation::Single),
            "count" => simple(names, Operation::Count),
            "exists" => simple(names, Operation::Exists),
            "unit_of" => simple(names, Operation::UnitOf),
            "power" => simple(names, Operation::Power),
            "range" => simple(names, Operation::Range),
            "overlap" => simple(names, Operation::Overlap),
            "append" => simple(names, Operation::Append),
            "not_computable" => simple(names, Operation::NotComputable),
            _ => None,
        }
    }

    /// The body of a binding: one more local name for each it binds, the
    /// last written the nearest.
    fn bound(&self, names: &mut Names, a: Option<&Argument>) -> Option<Box<Node>> {
        let Some(Argument::Bind { names: bound, body }) = a else {
            return None;
        };
        let before = names.len();
        names.extend(bound.iter().cloned());
        let body = self.boxed(names, body);
        names.truncate(before);
        Some(body)
    }

    // Examples.

    /// `None` for an example of a form whose running is built later, or one
    /// replaced by another.
    fn example(&self, e: &Example) -> Option<crate::plan::Example> {
        let kind = e.kind?;
        if !matches!(
            kind,
            ExampleKind::Compute | ExampleKind::Accept | ExampleKind::Reject | ExampleKind::Sees
        ) || e.status == Some(model_store_ir::Status::Replaced)
        {
            return None;
        }
        let mut facts = Vec::new();
        self.facts(e, &mut facts, 0)?;
        let action = match &e.action {
            None => None,
            Some(a) => {
                let recorded = a.recorded.clone()?;
                Some(ExampleAction {
                    facts: a
                        .facts
                        .iter()
                        .flatten()
                        .map(|f| self.fact(f, Some(&recorded)))
                        .collect::<Option<_>>()?,
                    recorded,
                    actor: a.actor.clone(),
                    approver: a.approver.clone(),
                    kind: a.action_kind.as_ref().and_then(|k| {
                        match self.l.lookup(self.m, k, Kind::Action) {
                            Found::One(a, _) => Some(a),
                            _ => None,
                        }
                    }),
                    rejected_by: match &a.result {
                        Some(Outcome::RejectedBy {
                            constraint,
                            entity,
                            at,
                        }) => Some((constraint.clone(), entity.clone(), at.clone())),
                        _ => None,
                    },
                })
            }
        };
        let all = facts.iter().chain(action.iter().flat_map(|a| &a.facts));
        *self.entities.borrow_mut() = all.map(|f| f.entity.clone()).collect();
        let sees = match kind {
            ExampleKind::Sees => Some(self.sees(e)?),
            _ => None,
        };
        let computed = e.questions.iter().flatten().filter(|_| sees.is_none());
        let questions = computed.map(|q| {
            let property = match self.read(q.property.as_ref()?) {
                Read::Property(a) | Read::Rule(a) => a,
                Read::Part => return None,
            };
            Some(Question {
                entity: q.entity.clone()?,
                property,
                args: self.several(&mut Names::new(), q.args.as_deref().unwrap_or(&[])),
                t: q.t.clone()?,
                r: q.r.clone()?,
                result: match q.result.as_ref()? {
                    Outcome::Value(n) => Expected::Value(self.node(&mut Names::new(), n)),
                    Outcome::Empty => Expected::Empty,
                    Outcome::NotComputable(why) => Expected::NotComputable(why.clone()),
                    _ => return None,
                },
            })
        });
        Some(crate::plan::Example {
            kind,
            zone: e.zone.clone().unwrap_or_else(|| "+00:00".into()),
            questions: questions.collect::<Option<_>>()?,
            facts,
            action,
            sees,
        })
    }

    fn sees(&self, e: &Example) -> Option<Sees> {
        let questions = e.questions.iter().flatten().map(|q| {
            Some(Seen {
                entity: q.entity.clone()?,
                property: match &q.property {
                    None => None,
                    Some(p) => match self.read(p) {
                        Read::Property(a) | Read::Rule(a) => Some(a),
                        Read::Part => return None,
                    },
                },
                t: q.t.clone()?,
                r: q.r.clone()?,
                closed: match q.result.as_ref()? {
                    Outcome::Visible => None,
                    Outcome::Closed(why) => Some(Closed::Why(*why)),
                    Outcome::ClosedBy(rule) => match self.l.lookup(self.m, rule, Kind::Other) {
                        Found::One(a, _) => Some(Closed::By(a)),
                        _ => return None,
                    },
                    _ => return None,
                },
            })
        });
        Some(Sees {
            reader: e.reader.clone()?,
            read_at: e.read_at.clone()?,
            of_an_agent: e.on_behalf_of.is_some() || e.workflow.is_some(),
            questions: questions.collect::<Option<_>>()?,
        })
    }

    /// The facts an example starts from, those of the example it names
    /// first. The chain ends: the linker checked it (`example.1`).
    fn facts(&self, e: &Example, out: &mut Vec<ExampleFact>, deep: usize) -> Option<()> {
        let Some(facts) = &e.facts else {
            return Some(());
        };
        if let Some(other) = &facts.as_in {
            let Found::One(address, _) = self.l.lookup(self.m, other, Kind::Example) else {
                return None;
            };
            let (module, name) = address.rsplit_once('/')?;
            let m = *self.l.members.get(module)?;
            let Body::Example(other) = &m.cards.as_ref()?.get(name)?.body else {
                return None;
            };
            if deep > self.l.members.len() + m.cards.iter().flatten().count() {
                return None;
            }
            Emitter::of(self.l, m).facts(other, out, deep + 1)?;
        }
        for f in facts.rows.iter().flatten() {
            out.push(self.fact(f, facts.recorded.as_ref())?);
        }
        Some(())
    }

    fn fact(&self, f: &Fact, recorded: Option<&String>) -> Option<ExampleFact> {
        let property = match f.property.as_str() {
            "type" => TYPE.to_owned(),
            p => match self.read(p) {
                Read::Property(a) => a,
                _ => return None,
            },
        };
        Some(ExampleFact {
            label: f.label.clone(),
            entity: f.entity.clone(),
            property,
            value: f.value.as_ref().map(|v| self.value(v)),
            valid: f.valid.clone()?,
            recorded: f.recorded.as_ref().or(recorded)?.clone(),
            kind: f.kind,
            target: f.target.clone(),
        })
    }
}

/// A unit by how a module writes it, as a choice of the list of units:
/// `day` is `uniti/unit/d`.
fn unit_choice(name: &str) -> Option<Address> {
    let unit = &shared::unit::UNITS[shared::unit::place(name)?];
    let (module, _) = UNITS.rsplit_once('/')?;
    Some(format!("{module}/{}", unit.listed))
}
