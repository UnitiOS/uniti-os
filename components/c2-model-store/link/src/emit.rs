//! The emitter for the evaluator — stage 5 of the one compiler: from a
//! linked set to its [`Plans`]. It changes no meaning and judges nothing: the
//! linker and the checks of formulas did. Of a set with findings it gives
//! what it can; a name not found becomes a node that computes nothing.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use model_store_check::whole;
use model_store_ir::{Argument, Body, Module, Node as Written, Value};

use crate::plan::{Combine, Node, NotRun, Operation, Plans, Read, Rule, RuleKind, Type, Unbuilt};
use crate::rules::UNITS;
use crate::set::{Address, Found, Kind, LinkedType, Linker, Set};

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
            let Some((kind, rule)) = e.rule(set, &address, &card.body) else {
                continue;
            };
            if let Some(why) = e.unbuilt.take() {
                out.unbuilt.insert(address.clone(), Unbuilt { kind, why });
            }
            if let Some(rule) = rule {
                out.rules.insert(address, rule);
            }
        }
    }
    out.who = crate::who::who_acts(set, &out);
    out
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

pub(crate) struct Emitter<'a> {
    pub(crate) l: &'a Linker<'a>,
    pub(crate) m: &'a Module,
    /// The entities of the example being emitted, by their local names.
    pub(crate) entities: RefCell<BTreeSet<String>>,
    /// Why (see [`Self::why`]) the rule or formula being emitted computes
    /// nothing.
    pub(crate) unbuilt: RefCell<Option<NotRun>>,
}

impl<'a> Emitter<'a> {
    pub(crate) fn of(l: &'a Linker<'a>, m: &'a Module) -> Emitter<'a> {
        Emitter {
            l,
            m,
            entities: RefCell::default(),
            unbuilt: RefCell::default(),
        }
    }
}

type Names = Vec<String>;

/// The operations of the form whose computing is built in a later stage.
const LATER: [&str; 14] = [
    "atan", "contains", "cos", "cut", "exp", "filter", "iterate", "join", "length", "ln", "pi",
    "root", "sin", "text",
];

impl Emitter<'_> {
    fn concept(&self, name: &str) -> Option<Address> {
        match self.l.lookup(self.m, name, Kind::Concept) {
            Found::One(a, _) => Some(a),
            _ => None,
        }
    }

    /// The rule of a card, if it is one, and its kind. Of a draft, what the
    /// rule lacks is kept in `unbuilt`: without its formula there is no rule,
    /// and one that applies to nothing would be asked of nothing.
    fn rule(&self, set: &Set, address: &str, body: &Body) -> Option<(RuleKind, Option<Rule>)> {
        self.unbuilt.take();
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
                if to.is_none() {
                    self.why(NotRun::Lacks("what it adds to".into()));
                }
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
            Body::ChangeRule(r) => {
                if r.properties.is_none() && r.which_property.is_none() {
                    self.why(NotRun::Lacks("the properties".into()));
                }
                (
                    RuleKind::Change,
                    r.concept.as_ref(),
                    None,
                    None,
                    r.condition.as_ref(),
                    r.message.clone(),
                )
            }
            _ => return None,
        };
        let concept = match (concept, kind) {
            (Some(c), _) => match self.concept(c) {
                Some(address) => Some(address),
                None => {
                    self.why(NotRun::NotFound(c.clone()));
                    return Some((kind, None));
                }
            },
            // A helper needs none; what a contribution lacks is told above.
            (None, RuleKind::Helper | RuleKind::Contribution) => None,
            (None, _) => {
                self.why(NotRun::Lacks("the concept".into()));
                None
            }
        };
        let Some(formula) = formula else {
            self.why(NotRun::Lacks("the formula".into()));
            return Some((kind, None));
        };
        let mut names: Names = parameters.into_iter().flatten().cloned().collect();
        let rule = Rule {
            kind,
            module: format!(
                "{}@{}",
                self.m.address.as_deref().unwrap_or_default(),
                self.m.version.as_deref().unwrap_or_default()
            ),
            concept,
            parameters: names.len(),
            result: result.map(of_type),
            formula: self.node(&mut names, formula),
            reads: self.reads(formula),
            message: message.unwrap_or_default(),
        };
        Some((kind, Some(rule)))
    }

    fn boxed(&self, names: &mut Names, n: &Written) -> Box<Node> {
        Box::new(self.node(names, n))
    }

    fn several(&self, names: &mut Names, of: &[Written]) -> Vec<Node> {
        of.iter().map(|n| self.node(names, n)).collect()
    }

    /// Why nothing is computed: the first reason stands, but what is lacking
    /// goes before what is built later. So a rule whose reason is of a later
    /// stage lacks nothing, and all it reads is known.
    fn why(&self, why: NotRun) {
        let mut known = self.unbuilt.borrow_mut();
        let later = |why: &NotRun| matches!(why, NotRun::Later(_));
        if known.as_ref().is_none_or(|k| later(k) && !later(&why)) {
            *known = Some(why);
        }
    }

    fn not_built(&self, what: &str, why: NotRun) -> Node {
        self.why(why);
        Node::NotBuilt(what.to_owned())
    }

    fn not_found(&self, name: &str) -> Node {
        self.not_built(name, NotRun::NotFound(name.to_owned()))
    }

    /// An operation that gives no plan, written as no checked formula is.
    fn no_operation(&self, name: &str) -> Node {
        let lacks = format!("a part of the operation `{name}`");
        self.not_built(name, NotRun::Lacks(lacks))
    }

    /// Whether it is an operation built in a later stage. Written `descending`
    /// a `fold` is one too: without it, it would be gone through in the other
    /// order.
    fn later(name: &str, named: Option<&BTreeMap<String, Argument>>) -> Option<String> {
        let descending = named.is_some_and(|n| n.contains_key("descending"));
        match name {
            "fold" if descending => Some("`descending` of the operation `fold`".into()),
            name if LATER.contains(&name) => Some(format!("the operation `{name}`")),
            _ => None,
        }
    }

    /// A call of an operation built in a later stage: its parts are gone
    /// through all the same, for what they lack.
    fn call_later(
        &self,
        names: &mut Names,
        (name, what): (&str, String),
        args: &[Argument],
        named: Option<&BTreeMap<String, Argument>>,
    ) -> Node {
        let node = self.not_built(name, NotRun::Later(what));
        if !whole(name, args, named) {
            self.no_operation(name);
        }
        for a in args
            .iter()
            .chain(named.into_iter().flat_map(|n| n.values()))
        {
            match a {
                Argument::Node(n) => drop(self.node(names, n)),
                Argument::Bind { .. } => drop(self.bound(names, Some(a))),
                Argument::Unit(_) => {}
            }
        }
        node
    }

    /// The properties, computed properties, and helpers a formula names, in
    /// one walk over it as it is written: also what stands in a part that
    /// gives no plan. The rule reads it, whether or not it can be computed
    /// (CALC-39), and its value is made of it (F-66).
    fn reads(&self, formula: &Written) -> BTreeSet<Address> {
        let mut reads = BTreeSet::new();
        formula.each(&mut |n| match n {
            Written::Get { name, .. } => {
                if let Read::Property(a) | Read::Rule(a) = self.read(name) {
                    reads.insert(a);
                }
            }
            Written::Helper { name, .. } => {
                if let Found::One(rule, _) = self.l.lookup(self.m, name, Kind::Helper) {
                    reads.insert(rule);
                }
            }
            _ => {}
        });
        reads
    }

    pub(crate) fn node(&self, names: &mut Names, n: &Written) -> Node {
        match n {
            Written::Value(v) => Node::Value(self.value(v)),
            Written::Name(name) => self.name(names, name),
            Written::This => Node::This,
            Written::T => Node::T,
            Written::ThisAction => Node::ThisAction,
            Written::Contributions => Node::Contributions,
            Written::Reader => Node::Reader,
            Written::QuestionTime => Node::QuestionTime,
            Written::Subject | Written::SubjectKey => {
                self.not_built("subject", NotRun::Later("the value `subject`".into()))
            }
            Written::Hole => {
                let lacks = NotRun::Lacks("a part of a formula".into());
                self.not_built("a hole", lacks)
            }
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
            } => match Self::later(name, by_name.as_ref()) {
                Some(what) => self.call_later(names, (name, what), args, by_name.as_ref()),
                None if !whole(name, args, by_name.as_ref()) => self.no_operation(name),
                None => self
                    .call(names, name, args, by_name.as_ref())
                    .unwrap_or_else(|| self.no_operation(name)),
            },
            Written::Helper { name, args } => match self.l.lookup(self.m, name, Kind::Helper) {
                Found::One(rule, _) => Node::Helper {
                    rule,
                    args: self.several(names, args),
                },
                _ => self.not_found(name),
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
    pub(crate) fn value(&self, v: &Value) -> Value {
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
            _ => unit_choice(name).map_or_else(|| self.not_found(name), Node::Choice),
        }
    }

    pub(crate) fn read(&self, name: &str) -> Read {
        match self.l.lookup(self.m, name, Kind::AnyProperty) {
            Found::One(a, Kind::Property) => Read::Property(a),
            Found::One(a, _) | Found::Other(a, Kind::Helper) => Read::Rule(a),
            _ => Read::Part,
        }
    }

    /// `None`: written as no checked formula is.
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
                let concept = self.concept(k);
                if concept.is_none() {
                    self.why(NotRun::NotFound(k.clone()));
                }
                Some(Node::All {
                    concept: concept?,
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
}

/// A unit by how a module writes it, as a choice of the list of units:
/// `day` is `uniti/unit/d`.
pub(crate) fn unit_choice(name: &str) -> Option<Address> {
    let unit = &shared::unit::UNITS[shared::unit::place(name)?];
    let (module, _) = UNITS.rsplit_once('/')?;
    Some(format!("{module}/{}", unit.listed))
}
