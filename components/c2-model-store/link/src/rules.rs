//! The formulas of a module set, checked before any is computed: every name
//! refers to content of the rule's own module or of one it uses (CALC-17,
//! NOTATION-9, NOTATION-11), every operation is given what it takes
//! ([`crate::operations`]), and every rule gives what its card says (CALC-8,
//! CALC-24, CALC-33, CALC-37, `read_rule.2`); how rules use one another
//! (CALC-12); and a value opened only when named, or personal, not passed on
//! under a card that opens it (`computed.1`, `computed.2`).
//!
//! **Only what is certainly wrong is refused**, the measure the standard's
//! reference calculator: what it calls written wrongly is a finding here.
//! What a rule may do with a reason, or may never come to, is a warning
//! (CALC-21, CALC-31, CALC-55) and refuses nothing.
//!
//! The formulas and facts of examples are not looked at: an example is run.

use crate::loops::{loops, used_first};
use crate::set::{Address, Found, Kind, LinkedType, Linker, Set};
use crate::units::written;
use crate::value::{Clock, Dim, Num, Pass, Ty, Val};
use model_store_ir::{Body, Direction, Module, Node, Powers, TypeKind, Value};
use model_store_text::Finding;
use std::collections::{BTreeMap, BTreeSet};

/// The code list a unit is a choice of (`content/code-lists` §3).
pub(crate) const UNITS: &str = "uniti/unit/Unit";

/// How often the helpers of a loop are worked out again, at most.
const ROUNDS: usize = 16;

/// Where a formula is, and what its names mean there.
pub(crate) struct Env<'a> {
    pub m: &'a Module,
    /// The rule, for what uses what.
    rule: Address,
    path: String,
    this: This,
    parameters: Vec<String>,
    pub locals: Vec<(String, Val)>,
    /// In the rule of an open computed property: one contribution.
    pub contribution: Option<Val>,
    /// Inside `at`, and inside `before_action`.
    pub at: bool,
    pub before: bool,
}

#[derive(Clone)]
enum This {
    /// A helper without a concept has none.
    None,
    Of(Option<Address>),
}

/// One rule used by another.
struct Use {
    to: Address,
    /// Read at another time.
    at: bool,
    /// Read on `this`, the same entity.
    same_entity: bool,
    /// Given the parameters of the rule that uses it, in their order.
    same_parameters: bool,
    path: String,
    module: String,
}

pub(crate) struct Rules<'l, 'a> {
    pub l: &'l mut Linker<'a>,
    pub set: &'l Set,
    warnings: Vec<Finding>,
    /// What each helper gives, its parameters not known.
    helpers: BTreeMap<Address, Val>,
    /// What each helper in a loop passes on, as far as found.
    passed: BTreeMap<Address, BTreeSet<Pass>>,
    uses: BTreeMap<Address, Vec<Use>>,
    /// Above zero while looking ahead: findings are not kept.
    pub silent: usize,
    /// Looking ahead inside a fold, where one pass over the folds within is
    /// enough: so nested folds cost no more than their number.
    pub ahead: bool,
}

/// What a rule must give, and the checks that say so.
struct Want<'t> {
    of: &'t LinkedType,
    kind: &'static str,
    unit: &'static str,
    /// The value of a property, which terminates (CALC-21).
    last: bool,
}

/// Checks every formula of the set; gives the warnings.
pub(crate) fn check<'a>(l: &mut Linker<'a>, set: &Set, members: &[&'a Module]) -> Vec<Finding> {
    let mut r = Rules {
        l,
        set,
        warnings: Vec::new(),
        helpers: BTreeMap::new(),
        passed: BTreeMap::new(),
        uses: BTreeMap::new(),
        silent: 0,
        ahead: false,
    };
    r.work_out_helpers();
    for m in members {
        for (name, card) in m.cards.iter().flatten() {
            r.card(m, name, &card.body);
        }
    }
    r.recursion();
    r.warnings
}

impl<'a> Rules<'_, 'a> {
    fn env(&self, m: &'a Module, name: &str, part: &str, this: This) -> Env<'a> {
        Env {
            m,
            rule: format!("{}/{name}", m.address.as_deref().unwrap_or_default()),
            path: format!("content.{name}.{part}"),
            this,
            parameters: Vec::new(),
            locals: Vec::new(),
            contribution: None,
            at: false,
            before: false,
        }
    }

    /// `this` of a rule of a concept; a concept not found is reported where
    /// the card is linked.
    fn this(&self, m: &Module, concept: Option<&String>) -> This {
        This::Of(
            concept.and_then(|c| match self.l.lookup(m, c, Kind::Concept) {
                Found::One(a, _) => Some(a),
                _ => None,
            }),
        )
    }

    fn card(&mut self, m: &'a Module, name: &str, body: &'a Body) {
        let set = self.set;
        let address = format!("{}/{name}", m.address.as_deref().unwrap_or_default());
        match body {
            Body::Computed(c) => {
                let Some(formula) = &c.rule.formula else {
                    return;
                };
                let this = self.this(m, c.concept.as_ref());
                let mut env = self.env(m, name, "formula", this);
                let result = set
                    .properties
                    .get(&address)
                    .and_then(|p| p.value_type.as_ref());
                if c.open == Some(true) {
                    env.contribution = Some(result.map_or_else(Val::unknown, Val::declared));
                    for from in set.contributions.get(&address).into_iter().flatten() {
                        self.uses.entry(address.clone()).or_default().push(Use {
                            to: from.clone(),
                            at: false,
                            same_entity: true,
                            same_parameters: true,
                            path: env.path.clone(),
                            module: m.address.clone().unwrap_or_default(),
                        });
                    }
                }
                self.parameters(&mut env, c.parameters.as_ref());
                let given = match result {
                    Some(of) => self.result(
                        &mut env,
                        formula,
                        &Want {
                            of,
                            kind: "CALC-8",
                            unit: "CALC-24",
                            last: true,
                        },
                    ),
                    None => self.infer(&mut env, formula),
                };
                self.passed_on(&env, &given, c.rule.personal, c.named_only);
            }
            Body::Helper(h) => {
                let Some(formula) = &h.rule.formula else {
                    return;
                };
                let this = match &h.concept {
                    Some(c) => self.this(m, Some(c)),
                    None => This::None,
                };
                let mut env = self.env(m, name, "formula", this);
                self.parameters(&mut env, h.parameters.as_ref());
                match set.helpers.get(&address).and_then(|h| h.result.as_ref()) {
                    Some(of) => self.result(
                        &mut env,
                        formula,
                        &Want {
                            of,
                            kind: "CALC-4",
                            unit: "CALC-24",
                            last: false,
                        },
                    ),
                    None => self.infer(&mut env, formula),
                };
            }
            Body::Constraint(c) => {
                if let Some(formula) = &c.rule.formula {
                    let this = self.this(m, c.concept.as_ref());
                    let mut env = self.env(m, name, "formula", this);
                    self.yes_no(&mut env, formula, "CALC-37", "a constraint");
                }
            }
            Body::ReadRule(r) => {
                if let Some(condition) = &r.condition {
                    let this = self.this(m, r.concept.as_ref());
                    let mut env = self.env(m, name, "condition", this);
                    self.yes_no(&mut env, condition, "read_rule.2", "the condition");
                }
            }
            Body::Contribution(c) => {
                let Some(formula) = &c.rule.formula else {
                    return;
                };
                let to = c.to.as_ref();
                let this = self.this(m, to.map(|(concept, _)| concept));
                let mut env = self.env(m, name, "formula", this);
                let of = to
                    .and_then(|(_, p)| match self.l.lookup(m, p, Kind::AnyProperty) {
                        Found::One(a, _) => set.properties.get(&a),
                        _ => None,
                    })
                    .and_then(|p| p.value_type.as_ref());
                match of {
                    Some(of) => self.result(
                        &mut env,
                        formula,
                        &Want {
                            of,
                            kind: "CALC-33",
                            unit: "CALC-33",
                            last: false,
                        },
                    ),
                    None => self.infer(&mut env, formula),
                };
            }
            _ => {}
        }
    }

    fn parameters(&mut self, env: &mut Env<'a>, names: Option<&Vec<String>>) {
        for (n, p) in names.into_iter().flatten().enumerate() {
            let mut v = Val::unknown();
            v.passes.insert(Pass::Parameter(n));
            self.bind(env, p, v);
            env.parameters.push(p.clone());
        }
    }

    pub fn bad(&mut self, env: &Env, check: &'static str, message: impl Into<String>) {
        if self.silent == 0 {
            self.l.bad(env.m, &env.path, check, message.into());
        }
    }

    pub fn warn(&mut self, env: &Env, check: &'static str, message: impl Into<String>) {
        if self.silent > 0 {
            return;
        }
        let f = self.l.finding(env.m, &env.path, check, message.into());
        if !self.warnings.contains(&f) {
            self.warnings.push(f);
        }
    }

    // What a rule gives.

    /// `computed.1` and `computed.2`: what a computed property passes on
    /// unchanged is no more open than where it is read.
    fn passed_on(&mut self, env: &Env, v: &Val, personal: Option<bool>, named_only: bool) {
        for p in v.all_passes() {
            let Pass::Property(p) = p else { continue };
            let Some(from) = self.set.properties.get(&p) else {
                continue;
            };
            let (is_personal, is_named_only) = (from.personal, from.named_only);
            if is_personal == Some(true) && personal == Some(false) {
                self.bad(
                    env,
                    "computed.1",
                    format!("it passes on {p}, which is personal, and is marked not personal"),
                );
            }
            if is_named_only && !named_only {
                self.bad(
                    env,
                    "computed.2",
                    format!("it passes on {p}, opened only when named, without that mark"),
                );
            }
        }
    }

    /// A formula that gives yes or no.
    fn yes_no(&mut self, env: &mut Env<'a>, n: &'a Node, check: &'static str, what: &str) {
        self.branches(env, n, &mut |r, env, n| {
            let v = r.infer(env, n);
            if !(v.ty.open() || v.ty == Ty::YesNo) {
                r.bad(
                    env,
                    check,
                    format!("{what} gives yes or no, not {}", v.ty.word()),
                );
            }
            v
        });
    }

    /// A formula that gives what its card says.
    fn result(&mut self, env: &mut Env<'a>, n: &'a Node, want: &Want) -> Val {
        self.branches(env, n, &mut |r, env, n| {
            let v = r.infer(env, n);
            r.fits(env, &v, want);
            v
        })
    }

    /// Each branch a formula may end in, apart: a wrong one is not hidden by
    /// a right one.
    pub fn branches(
        &mut self,
        env: &mut Env<'a>,
        n: &'a Node,
        f: &mut dyn FnMut(&mut Self, &mut Env<'a>, &'a Node) -> Val,
    ) -> Val {
        match n {
            Node::If {
                condition,
                then,
                otherwise,
            } => {
                self.condition(env, condition, "the condition of `if`");
                let a = self.branches(env, then, f);
                let b = self.branches(env, otherwise, f);
                a.or(b)
            }
            Node::Let { name, value, body } => {
                let v = self.infer(env, value);
                self.bind(env, name, v);
                let out = self.branches(env, body, f);
                env.locals.pop();
                out
            }
            n => f(self, env, n),
        }
    }

    /// Whether a value fits a value type: its kind, then for a number its
    /// unit, as the reference calculator checks a result.
    fn fits(&mut self, env: &Env, v: &Val, want: &Want) {
        if v.ty.open() {
            return;
        }
        if !want.of.many {
            return self.fits_one(env, v, want);
        }
        match &v.ty {
            Ty::Collection { of, .. } => self.fits_one(env, of, want),
            other => self.bad(
                env,
                want.kind,
                format!(
                    "the result is {}, and its card says many values",
                    other.word()
                ),
            ),
        }
    }

    fn fits_one(&mut self, env: &Env, v: &Val, want: &Want) {
        let t = want.of;
        let ok = match (&v.ty, t.kind) {
            (Ty::Unknown | Ty::Never, _) => return,
            (Ty::Number(_), TypeKind::Number)
            | (Ty::Text, TypeKind::Text)
            | (Ty::YesNo, TypeKind::YesNo)
            | (Ty::Choice(_), TypeKind::Choice)
            | (Ty::Entity(_), TypeKind::Reference)
            | (Ty::Collection { .. }, TypeKind::Collection)
            | (Ty::Record(_), TypeKind::Record)
            | (Ty::Range(_), TypeKind::Range) => true,
            (Ty::Time(c), TypeKind::Date) => *c != Clock::Instant,
            (Ty::Time(c), TypeKind::Instant) => *c != Clock::Date,
            _ => false,
        };
        if !ok {
            let card = Val::declared(&LinkedType {
                many: false,
                ..t.clone()
            });
            return self.bad(
                env,
                want.kind,
                format!(
                    "the result is {}, and its card says {}",
                    v.ty.word(),
                    card.ty.word()
                ),
            );
        }
        match &v.ty {
            Ty::Choice(Some(list)) if t.to.as_ref().is_some_and(|to| to != list) => {
                let to = t.to.as_deref().unwrap_or_default();
                self.bad(
                    env,
                    want.kind,
                    format!("the result is a choice of {list}, and its card says {to}"),
                );
            }
            Ty::Number(n) if t.direction.is_some() => self.fits_number(env, n, want),
            _ => {}
        }
    }

    fn fits_number(&mut self, env: &Env, n: &Num, want: &Want) {
        let t = want.of;
        let card = t.quantity.clone().unwrap_or_default();
        match &n.dim {
            Dim::Known { quantity, unit } if *quantity != card => self.bad(
                env,
                want.unit,
                format!(
                    "the result is in {}, and its card says {}",
                    written(unit.as_ref().unwrap_or(quantity)),
                    written(&card)
                ),
            ),
            Dim::Nothing(u) => self.bad(
                env,
                want.unit,
                format!(
                    "the result is in {}, which measures nothing: different units of one quantity do not cancel each other",
                    written(u)
                ),
            ),
            _ if !card.is_empty() && n.bare_zero => self.warn(
                env,
                "CALC-55",
                "the result may be a zero without a unit, which is not computable: write the zero with its unit",
            ),
            _ => {}
        }
        if want.last && !n.exact {
            self.warn(
                env,
                "CALC-21",
                "the result is divided and not rounded: where it does not end as a decimal, it is not computable",
            );
        }
        let opposite = matches!(
            (n.direction, t.direction),
            (Some(Direction::Increase), Some(Direction::Decrease))
                | (Some(Direction::Decrease), Some(Direction::Increase))
        );
        if want.kind == "CALC-33" && opposite {
            self.bad(
                env,
                "CALC-33",
                "the direction of the contribution is not that of what it adds to",
            );
        }
    }

    // Names.

    /// Binds a local name. NOTATION-11: never the name of a choice visible
    /// from the module.
    pub fn bind(&mut self, env: &mut Env<'a>, name: &str, v: Val) {
        if self.l.sees(env.m, name, Kind::Choice) {
            self.bad(
                env,
                "NOTATION-11",
                format!("the local name {name} is the name of a choice"),
            );
        }
        env.locals.push((name.to_string(), v));
    }

    /// Names of content that are not found, found twice, or of another kind.
    pub fn not_found(&mut self, env: &Env, name: &str, found: &Found, wanted: &str) {
        match found {
            Found::Many(_) => self.bad(
                env,
                "NOTATION-9",
                format!("{name} is in more than one module: write its full address"),
            ),
            Found::One(a, k) | Found::Other(a, k) => {
                let message = format!("{a} is {}, not {wanted}", k.word());
                self.bad(env, "CALC-17", message);
            }
            Found::None => self.bad(
                env,
                "CALC-17",
                format!("{name} is in neither this module nor one it uses"),
            ),
        }
    }

    /// A name without a dot: a local name; a choice, or a kind of action; or
    /// a unit (appendix A §2.5).
    fn name(&mut self, env: &Env, name: &str) -> Val {
        if let Some((_, v)) = env.locals.iter().rev().find(|(n, _)| n == name) {
            return v.clone();
        }
        let unit = shared::unit::place(name).is_some();
        match self.l.lookup(env.m, name, Kind::Choice) {
            Found::One(a, _) => {
                let list = self.list_of(&a);
                if unit && list.as_deref() != Some(UNITS) {
                    self.bad(
                        env,
                        "NOTATION-9",
                        format!(
                            "{name} is a choice and a unit: write the choice with its full address"
                        ),
                    );
                }
                Val::of(Ty::Choice(list))
            }
            // `action_parts.1`: a kind of action named can be told apart.
            Found::Many(of) if of.contains(&Kind::Action) => {
                self.bad(
                    env,
                    "action_parts.1",
                    format!("{name} is in more than one module: write its full address"),
                );
                Val::unknown()
            }
            found @ Found::Many(_) => {
                self.not_found(env, name, &found, "a choice");
                Val::unknown()
            }
            Found::Other(_, Kind::Action) => Val::of(Ty::ActionKind),
            Found::Other(..) | Found::None if unit => Val::of(Ty::Choice(Some(UNITS.into()))),
            Found::Other(..) | Found::None => {
                self.bad(
                    env,
                    "CALC-17",
                    format!("{name} is no local name, choice, or unit known here"),
                );
                Val::unknown()
            }
        }
    }

    /// The list a choice is in.
    fn list_of(&self, choice: &str) -> Option<Address> {
        let mut lists = self.set.choice_lists.iter();
        lists
            .find(|(_, l)| l.choices.iter().any(|c| c == choice))
            .map(|(a, _)| a.clone())
    }

    // Expressions.

    fn value(&mut self, env: &Env, v: &Value) -> Val {
        Val::of(match v {
            Value::Number { number, unit } => {
                let zero = number == "0" && unit.is_none();
                let dim = match unit {
                    None if zero => Dim::Zero,
                    None => Dim::plain(),
                    Some(u) => self.unit(env, u),
                };
                Ty::Number(Num {
                    bare_zero: zero,
                    ..Num::with(dim)
                })
            }
            Value::Percent(_) => Ty::Number(Num::plain()),
            Value::Text { .. } => Ty::Text,
            Value::YesNo(_) => Ty::YesNo,
            Value::Date(_) => Ty::Time(Clock::Date),
            Value::Instant(_) => Ty::Time(Clock::Instant),
            // Not written in a formula: refused by the form readers.
            Value::Choice(_) | Value::Entity(_) | Value::Concept(_) => Ty::Unknown,
        })
    }

    /// NOTATION-8: a unit is written with the codes of the list.
    pub fn unit(&mut self, env: &Env, u: &Powers) -> Dim {
        Dim::written(u).unwrap_or_else(|why| {
            self.bad(env, "NOTATION-8", why);
            Dim::Unknown
        })
    }

    /// What is known of the value of a node.
    pub fn infer(&mut self, env: &mut Env<'a>, n: &'a Node) -> Val {
        self.node(env, n).bounded()
    }

    fn node(&mut self, env: &mut Env<'a>, n: &'a Node) -> Val {
        match n {
            Node::Value(v) => self.value(env, v),
            Node::Name(name) => self.name(env, name),
            Node::This => match env.this.clone() {
                This::Of(c) => Val::of(Ty::Entity(c)),
                This::None => {
                    self.bad(
                        env,
                        "CALC-9",
                        "`this` is written only in a rule of a concept",
                    );
                    Val::unknown()
                }
            },
            Node::T | Node::QuestionTime => Val::of(Ty::Time(Clock::Either)),
            Node::ThisAction => Val::of(Ty::Action),
            Node::Contributions => {
                // The five that combine them take them without coming here.
                if env.contribution.is_some() {
                    self.bad(
                        env,
                        "CALC-34",
                        "contributions are combined with sum, min, max, all_match, or any_match",
                    );
                } else {
                    self.bad(
                        env,
                        "CALC-49",
                        "contributions are read only in the rule of an open computed property",
                    );
                }
                Val::collection(Val::unknown(), false)
            }
            Node::Reader | Node::Subject => Val::of(Ty::Entity(None)),
            Node::SubjectKey | Node::Hole => Val::unknown(),
            Node::Get { from, name, args } => self.get(env, from, name, args.as_deref()),
            Node::Call { name, args, named } => self.call(env, name, args, named.as_ref()),
            Node::Helper { name, args } => self.helper_called(env, name, args),
            Node::Negate(x) => {
                let mut v = self.number(env, x, "negate");
                v.direction = match v.direction {
                    Some(Direction::Increase) => Some(Direction::Decrease),
                    Some(Direction::Decrease) => Some(Direction::Increase),
                    _ => None,
                };
                Val::number(v)
            }
            Node::Not(x) => {
                self.condition(env, x, "`not`");
                Val::of(Ty::YesNo)
            }
            Node::Binary { op, a, b } => self.binary(env, *op, a, b),
            Node::If { .. } | Node::Let { .. } => {
                self.branches(env, n, &mut |r, env, n| r.infer(env, n))
            }
            Node::With {
                record,
                name,
                value,
            } => {
                let r = self.infer(env, record);
                let v = self.infer(env, value);
                match r.ty {
                    // The reference takes a part the record does not have.
                    Ty::Record(Some(mut parts)) => {
                        parts.insert(name.clone(), v);
                        Val::of(Ty::Record(Some(parts)))
                    }
                    Ty::Record(None) | Ty::Unknown | Ty::Never => Val::of(Ty::Record(None)),
                    other => {
                        self.takes(env, "`with`", "a record", &other);
                        Val::unknown()
                    }
                }
            }
            Node::Record(parts) => {
                let mut out = BTreeMap::new();
                for (name, v) in parts {
                    let v = self.infer(env, v);
                    out.insert(name.clone(), v);
                }
                Val::of(Ty::Record(Some(out)))
            }
            Node::List(members) => {
                let mut of = Val::of(Ty::Never);
                for m in members {
                    let v = self.infer(env, m);
                    of = of.or(v);
                }
                Val::collection(of, true)
            }
        }
    }

    // A name after a dot.

    fn get(
        &mut self,
        env: &mut Env<'a>,
        from: &'a Node,
        name: &'a str,
        args: Option<&'a [Node]>,
    ) -> Val {
        let base = self.infer(env, from);
        let given: Vec<Val> = args
            .into_iter()
            .flatten()
            .map(|a| self.infer(env, a))
            .collect();
        if args.is_some() && !(base.ty.open() || matches!(base.ty, Ty::Entity(_))) {
            self.bad(
                env,
                "CALC-9",
                format!("{name}: only a computed property and a helper take parameters"),
            );
            return Val::unknown();
        }
        match &base.ty {
            Ty::Never => base,
            Ty::Entity(concept) => {
                let same = matches!(from, Node::This);
                self.read(env, concept.as_deref(), name, args, &given, same)
            }
            Ty::Unknown => {
                // A parameter: an entity, a record, or a range. What it may
                // pass on is kept; nothing is held against it.
                let mut v = Val::unknown();
                v.passes.clone_from(&base.passes);
                if let Found::One(a, _) = self.l.lookup(env.m, name, Kind::AnyProperty) {
                    v.passes.insert(Pass::Property(a));
                }
                v
            }
            Ty::Record(None) => Val {
                ty: Ty::Unknown,
                passes: base.passes.clone(),
            },
            Ty::Record(Some(parts)) => parts.get(name).cloned().unwrap_or_else(|| {
                let has: Vec<&str> = parts.keys().map(String::as_str).collect();
                let message = format!("the record has no {name}: its parts are {}", has.join(", "));
                self.bad(env, "CALC-9", message);
                Val::unknown()
            }),
            Ty::Range(clock) if matches!(name, "start" | "end") => Val::of(Ty::Time(*clock)),
            Ty::Action if matches!(name, "actor" | "approver" | "task" | "on_behalf_of") => {
                Val::of(Ty::Entity(None))
            }
            Ty::Action if name == "kind" => Val::of(Ty::ActionKind),
            // F-22.
            Ty::Action if name == "recorded" => Val::of(Ty::Time(Clock::Instant)),
            other => {
                let message = format!("{} has no part {name}", other.word());
                self.bad(env, "CALC-9", message);
                Val::unknown()
            }
        }
    }

    /// `x.s` for an entity: a property, a computed property, or a helper of
    /// its concept.
    pub fn read(
        &mut self,
        env: &Env,
        concept: Option<&str>,
        name: &str,
        args: Option<&[Node]>,
        given: &[Val],
        same_entity: bool,
    ) -> Val {
        let set = self.set;
        let (address, kind) = match self.l.lookup(env.m, name, Kind::AnyProperty) {
            Found::One(a, k) | Found::Other(a, k @ Kind::Helper) => (a, k),
            found => {
                self.not_found(env, name, &found, "a property or a helper");
                return Val::unknown();
            }
        };
        let helper = set.helpers.get(&address);
        if helper.is_some_and(|h| !h.of_a_concept) {
            self.bad(
                env,
                "CALC-9",
                format!("{address} is a helper without a concept: it is called by its name"),
            );
            return Val::unknown();
        }
        let property = set.properties.get(&address);
        let takes = helper
            .map(|h| h.parameters)
            .or(property.map(|p| p.parameters))
            .unwrap_or_default();
        if kind == Kind::Property && args.is_some() {
            self.bad(
                env,
                "CALC-9",
                format!("{address} is a recorded property: it takes no parameters"),
            );
        } else if takes != given.len() {
            self.gives(env, &address, takes, given.len());
        }
        if let Some(c) = concept
            && !self.may_have(c, &address)
        {
            self.warn(
                env,
                "CONCEPT-6",
                format!("{address} applies to neither {c} nor a concept above or below it"),
            );
        }
        if kind != Kind::Property {
            self.used(env, &address, same_entity, args.unwrap_or_default());
        }
        if kind == Kind::Helper {
            return self.given_by(env, &address, given);
        }
        let mut v = property
            .and_then(|p| p.value_type.as_ref())
            .map_or_else(Val::unknown, Val::declared);
        let pass = Pass::Property(address);
        match &mut v.ty {
            Ty::Collection { of, .. } => of.passes.insert(pass),
            _ => v.passes.insert(pass),
        };
        v
    }

    fn gives(&mut self, env: &Env, address: &str, takes: usize, given: usize) {
        self.bad(
            env,
            "CALC-9",
            format!("{address} takes {takes} parameters, and is given {given}"),
        );
    }

    /// Whether an entity of a concept may hold a property: it applies to the
    /// concept, to one above it, or to one below it.
    fn may_have(&self, concept: &str, address: &str) -> bool {
        let Some(h) = self.set.helpers.get(address) else {
            return self.set.may_have(concept, address, true);
        };
        h.concept
            .as_ref()
            .is_none_or(|of| self.set.is_a(concept, of) || self.set.is_a(of, concept))
    }

    fn used(&mut self, env: &Env, to: &str, same_entity: bool, args: &[Node]) {
        if self.silent > 0 {
            return;
        }
        let same_parameters = args
            .iter()
            .zip(&env.parameters)
            .all(|(a, p)| matches!(a, Node::Name(n) if n == p));
        self.uses.entry(env.rule.clone()).or_default().push(Use {
            to: to.to_string(),
            at: env.at,
            same_entity,
            same_parameters,
            path: env.path.clone(),
            module: env.m.address.clone().unwrap_or_default(),
        });
    }

    /// A helper without a concept, called by its name.
    fn helper_called(&mut self, env: &mut Env<'a>, name: &'a str, args: &'a [Node]) -> Val {
        let given: Vec<Val> = args.iter().map(|a| self.infer(env, a)).collect();
        let address = match self.l.lookup(env.m, name, Kind::Helper) {
            Found::One(a, _) => a,
            found => {
                self.not_found(env, name, &found, "a helper");
                return Val::unknown();
            }
        };
        let Some(h) = self.set.helpers.get(&address) else {
            return Val::unknown();
        };
        let (of_a_concept, takes) = (h.of_a_concept, h.parameters);
        if of_a_concept {
            self.bad(
                env,
                "CALC-9",
                format!("{address} is a helper of a concept: it is read on an entity"),
            );
            return Val::unknown();
        }
        if takes != args.len() {
            self.gives(env, &address, takes, args.len());
        }
        self.used(env, &address, false, args);
        self.given_by(env, &address, &given)
    }

    /// What a helper gives a rule of `env`. That a helper of another module
    /// divides and how it rounds is that module's: no warning of it here.
    fn given_by(&mut self, env: &Env, address: &str, given: &[Val]) -> Val {
        let mut v = self.helper(address).given(given);
        let module = address.rsplit_once('/').map(|(m, _)| m);
        if module != env.m.address.as_deref() {
            v.rounded();
        }
        v
    }

    /// What a helper gives, as its card says it.
    fn card_of(&self, address: &str) -> Val {
        let card = self.set.helpers.get(address);
        card.and_then(|h| h.result.as_ref())
            .map_or_else(Val::unknown, Val::declared)
    }

    /// What a helper gives. One in a loop with the helper being worked out
    /// gives what its card says, and passes on what was found of it so far.
    fn helper(&mut self, address: &str) -> Val {
        self.helpers.get(address).cloned().unwrap_or_else(|| {
            let mut v = self.card_of(address);
            v.passes
                .extend(self.passed.get(address).into_iter().flatten().cloned());
            v
        })
    }

    /// Works out what every helper gives, each after those it uses; again
    /// while what the helpers of a loop pass on still grows.
    fn work_out_helpers(&mut self) {
        let set = self.set;
        let of: Vec<(&'a Module, &'a str, &'a model_store_ir::Helper)> = set
            .helpers
            .keys()
            .filter_map(|address| {
                let (module, name) = address.rsplit_once('/')?;
                let m: &'a Module = self.l.members.get(module)?;
                let (name, card) = m.cards.as_ref()?.get_key_value(name)?;
                match &card.body {
                    Body::Helper(h) => Some((m, name.as_str(), h)),
                    _ => None,
                }
            })
            .collect();
        let addresses: Vec<String> = of
            .iter()
            .map(|(m, name, _)| format!("{}/{name}", m.address.as_deref().unwrap_or_default()))
            .collect();
        let place: BTreeMap<&str, usize> = addresses
            .iter()
            .enumerate()
            .map(|(n, a)| (a.as_str(), n))
            .collect();
        let uses: Vec<Vec<usize>> = of
            .iter()
            .map(|(m, _, h)| {
                let mut out = BTreeSet::new();
                if let Some(formula) = &h.rule.formula {
                    formula.each(&mut |n| {
                        if let Node::Helper { name, .. } | Node::Get { name, .. } = n
                            && let Found::One(a, _) = self.l.lookup(m, name, Kind::Helper)
                            && let Some(n) = place.get(a.as_str())
                        {
                            out.insert(*n);
                        }
                    });
                }
                out.into_iter().collect()
            })
            .collect();
        let order = used_first(&uses);
        let in_loops = loops(&uses);
        let looped = |n: usize| uses[n].iter().any(|u| in_loops[*u] == in_loops[n]);
        // Each round follows what is passed on once more around a loop. More
        // rounds than this only loops within loops within loops would take.
        for round in 0..=ROUNDS {
            let mut grown = None;
            self.helpers.clear();
            for &n in &order {
                let (m, name, h) = of[n];
                let v = self.worked_out(m, name, h, self.card_of(&addresses[n]));
                if looped(n) {
                    let passes = v.all_passes();
                    let known = self.passed.entry(addresses[n].clone()).or_default();
                    if !passes.is_subset(known) {
                        known.extend(passes);
                        grown = Some((m, name));
                    }
                }
                self.helpers.insert(addresses[n].clone(), v);
            }
            match grown {
                None => return,
                Some((m, name)) if round == ROUNDS => {
                    let env = self.env(m, name, "formula", This::None);
                    self.bad(
                        &env,
                        "CALC-12",
                        "helpers use one another in too many loops to be followed",
                    );
                }
                Some(_) => {}
            }
        }
    }

    /// What the formula of a helper gives: the card has the last word on its
    /// kind, the formula on the rest — the parts of a record, the members of
    /// a collection, what it passes on.
    fn worked_out(
        &mut self,
        m: &'a Module,
        name: &str,
        h: &'a model_store_ir::Helper,
        card: Val,
    ) -> Val {
        let Some(formula) = &h.rule.formula else {
            return card;
        };
        let this = match &h.concept {
            Some(c) => self.this(m, Some(c)),
            None => This::None,
        };
        let mut env = self.env(m, name, "formula", this);
        self.silent += 1;
        self.parameters(&mut env, h.parameters.as_ref());
        let found = self.infer(&mut env, formula);
        self.silent -= 1;
        let known = |n: &Num| n.dim != Dim::Unknown;
        let mut v = match (&card.ty, &found.ty) {
            (Ty::Number(c), Ty::Number(f)) if known(c) && !known(f) => card,
            (Ty::Unknown, _) => found.clone(),
            (c, f) if std::mem::discriminant(c) == std::mem::discriminant(f) => found.clone(),
            _ => card,
        };
        // Also where its card hides the parts that pass them on.
        v.passes.extend(found.all_passes());
        v
    }

    // How rules use one another.

    /// CALC-12: a rule that uses itself, directly or through others, does so
    /// for another entity, at the same time, with the same parameters; a
    /// helper without a concept never does.
    fn recursion(&mut self) {
        let mut place: BTreeMap<&str, usize> = BTreeMap::new();
        for (from, uses) in &self.uses {
            for a in std::iter::once(from).chain(uses.iter().map(|u| &u.to)) {
                let next = place.len();
                place.entry(a).or_insert(next);
            }
        }
        // The loops of any use, and those of the same entity only.
        let in_loops = |same_entity: bool| {
            let mut next = vec![Vec::new(); place.len()];
            for (from, uses) in &self.uses {
                let uses = uses.iter().filter(|u| u.same_entity || !same_entity);
                next[place[from.as_str()]].extend(uses.map(|u| place[u.to.as_str()]));
            }
            loops(&next)
        };
        let (any, same) = (in_loops(false), in_loops(true));
        let mut found: BTreeSet<(String, String, String)> = BTreeSet::new();
        for (from, uses) in &self.uses {
            let no_concept = (self.set.helpers.get(from)).is_some_and(|h| !h.of_a_concept);
            let at = place[from.as_str()];
            for u in uses {
                let to = place[u.to.as_str()];
                if any[at] != any[to] {
                    continue;
                }
                let directly = u.to == *from;
                let why = if no_concept {
                    "a helper without a concept uses itself"
                } else if u.at {
                    "a rule uses itself at another time"
                } else if u.same_entity && same[at] == same[to] {
                    "a rule uses itself for the same entity"
                } else if directly && !u.same_parameters {
                    "a rule uses itself with other parameters"
                } else {
                    continue;
                };
                let message = if directly {
                    why.to_string()
                } else {
                    format!("{why}, through {}", u.to)
                };
                found.insert((u.module.clone(), u.path.clone(), message));
            }
        }
        for (module, path, message) in found {
            let m = self.l.members[&module];
            self.l.bad(m, &path, "CALC-12", message);
        }
    }
}
