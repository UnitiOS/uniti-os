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
use crate::units::{of_card, written};
use crate::uses::{At, Given, Use, levels, recursion};
use crate::value::{CONTRIBUTION, Clock, Dim, Marks, Num, Part, Passes, Slot, Step, Ty, Val};
use model_store_ir::{Body, Direction, Module, Node, Powers, TypeKind, Value};
use model_store_text::Finding;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

/// The code list a unit is a choice of (`content/code-lists` §3).
pub(crate) const UNITS: &str = "uniti/unit/Unit";

/// Where a formula is, and what its names mean there.
pub(crate) struct Env<'a> {
    pub m: &'a Module,
    /// The rule, for what uses what.
    rule: Address,
    path: String,
    this: This,
    pub locals: Vec<(String, Val)>,
    /// In the rule of an open computed property: one contribution.
    pub contribution: Option<Val>,
    /// The time it is read at, and whether inside `before_action`.
    pub at: At,
    pub before: bool,
}

#[derive(Clone)]
enum This {
    /// A helper without a concept has none.
    None,
    Of(Option<Address>),
}

pub(crate) struct Rules<'l, 'a> {
    pub l: &'l mut Linker<'a>,
    pub set: &'l Set,
    warnings: Vec<Finding>,
    warned: BTreeSet<(String, String)>,
    /// What the formula of each helper gives, its parameters not known.
    helpers: BTreeMap<Address, Val>,
    /// What each helper of the loop being worked out passes on, as far as
    /// found.
    passed: BTreeMap<Address, Passes>,
    uses: Vec<Use>,
    /// The rules each helper reads on a part of a record it is given: known
    /// to be used only where the part is an entity, at a call.
    reads: BTreeMap<Address, Vec<Read>>,
    /// Those of the helper being worked out.
    reading: Vec<Read>,
    calls: usize,
    /// The open properties that hand a contribution on as it is; and what
    /// each contribution passes on.
    hands_on: BTreeSet<Address>,
    contributed: Vec<Contributed<'a>>,
    /// Above zero while looking ahead: findings are not kept.
    pub silent: usize,
    /// Looking ahead inside a fold, where one pass over the folds within is
    /// enough: so nested folds cost no more than their number.
    pub ahead: bool,
}

/// A rule read on a part of what a helper is given.
#[derive(Clone)]
struct Read {
    on: Part,
    to: Address,
    /// The helpers it calls in turn that read it.
    through: BTreeSet<Address>,
}

/// How many of them are followed for one helper.
const MOST_READS: usize = 64;

struct Contributed<'a> {
    m: &'a Module,
    path: String,
    to: Address,
    passes: BTreeMap<Address, Marks>,
}

/// What a rule must give, and the checks that say so.
struct Want<'t> {
    of: &'t LinkedType,
    kind: &'static str,
    unit: &'static str,
    /// The value of a property, which terminates (CALC-21).
    last: bool,
}

/// Checks every formula of the set; gives the warnings, and the level of
/// every rule.
pub(crate) fn check<'a>(
    l: &mut Linker<'a>,
    set: &Set,
    members: &[&'a Module],
) -> (Vec<Finding>, BTreeMap<Address, u8>) {
    let mut r = Rules {
        l,
        set,
        warnings: Vec::new(),
        warned: BTreeSet::new(),
        helpers: BTreeMap::new(),
        passed: BTreeMap::new(),
        uses: Vec::new(),
        reads: BTreeMap::new(),
        reading: Vec::new(),
        calls: 0,
        hands_on: BTreeSet::new(),
        contributed: Vec::new(),
        silent: 0,
        ahead: false,
    };
    r.work_out_helpers();
    r.reading.clear();
    for m in members {
        for (name, card) in m.cards.iter().flatten() {
            r.card(m, name, &card.body);
        }
    }
    r.contributions();
    let between = r.between(&r.uses);
    let (warnings, uses) = (r.warnings, r.uses);
    recursion(l, set, &uses);
    (warnings, levels(members, &uses, &between))
}

impl<'a> Rules<'_, 'a> {
    fn env(&self, m: &'a Module, name: &str, part: &str, this: This) -> Env<'a> {
        Env {
            m,
            rule: format!("{}/{name}", m.address.as_deref().unwrap_or_default()),
            path: format!("content.{name}.{part}"),
            this,
            locals: Vec::new(),
            contribution: None,
            at: At::Now,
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
                    let one = result.map_or_else(Val::unknown, Val::declared);
                    env.contribution = Some(one.passing(&Val::parameter(CONTRIBUTION).passes));
                    for from in set.contributions.get(&address).into_iter().flatten() {
                        self.uses.push(Use {
                            from: address.clone(),
                            to: from.clone(),
                            at: At::Now,
                            on: Some(Slot::This),
                            on_parameter: None,
                            given: Vec::new(),
                            call: None,
                            of_call: None,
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
                let passes = given.all_passes();
                if passes.parts.iter().any(|p| p.parameter == CONTRIBUTION) {
                    self.hands_on.insert(address.clone());
                }
                self.passed_on(&env, &passes.opens(), c.rule.personal, c.named_only);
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
            Body::ChangeRule(r) => {
                if let Some(condition) = &r.condition {
                    let this = self.this(m, r.concept.as_ref());
                    let mut env = self.env(m, name, "condition", this);
                    self.yes_no(&mut env, condition, "change_rule.2", "the condition");
                }
            }
            Body::Contribution(c) => {
                let Some(formula) = &c.rule.formula else {
                    return;
                };
                let to = c.to.as_ref();
                let this = self.this(m, to.map(|(concept, _)| concept));
                let mut env = self.env(m, name, "formula", this);
                let adds_to = to.and_then(|(_, p)| match self.l.lookup(m, p, Kind::AnyProperty) {
                    Found::One(a, _) => Some(a),
                    _ => None,
                });
                let of = adds_to
                    .as_ref()
                    .and_then(|a| set.properties.get(a)?.value_type.as_ref());
                let given = match of {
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
                if let Some(to) = adds_to {
                    self.contributed.push(Contributed {
                        m,
                        path: env.path.clone(),
                        to,
                        passes: given.all_passes().opens(),
                    });
                }
            }
            _ => {}
        }
    }

    fn parameters(&mut self, env: &mut Env<'a>, names: Option<&Vec<String>>) {
        for (n, p) in names.into_iter().flatten().enumerate() {
            self.bind(env, p, Val::parameter(n));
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
        let once = (f.path.clone(), format!("{} {}", f.check, f.message));
        if self.warned.insert(once) {
            self.warnings.push(f);
        }
    }

    // What a rule gives.

    /// `computed.1` and `computed.2`: what a computed property passes on
    /// unchanged is no more open than where it is read.
    fn passed_on(
        &mut self,
        env: &Env,
        passes: &BTreeMap<Address, Marks>,
        personal: Option<bool>,
        named_only: bool,
    ) {
        for (p, marks) in passes {
            if marks.personal && personal == Some(false) {
                self.bad(
                    env,
                    "computed.1",
                    format!("it passes on {p}, which is personal, and is marked not personal"),
                );
            }
            if marks.named_only && !named_only {
                self.bad(
                    env,
                    "computed.2",
                    format!("it passes on {p}, opened only when named, without that mark"),
                );
            }
        }
    }

    /// The same of a contribution, where what it adds to hands one on as it
    /// is, as the greatest of them: it has no mark of its own.
    fn contributions(&mut self) {
        for c in std::mem::take(&mut self.contributed) {
            let Some(to) = self.set.properties.get(&c.to) else {
                continue;
            };
            if self.hands_on.contains(&c.to) {
                let mut env = self.env(c.m, "", "", This::None);
                env.path = c.path;
                self.passed_on(&env, &c.passes, to.personal, to.named_only);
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
            // Every member written is there: a wrong one is not hidden by a
            // right one.
            if let (Node::List(members), Ty::Collection { of, .. }, true) = (n, &v.ty, want.of.many)
                && matches!(of.ty, Ty::Either(_))
            {
                for m in members {
                    r.silent += 1;
                    let v = r.infer(env, m);
                    r.silent -= 1;
                    r.fits_one(env, &v, want);
                }
            }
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
                let v = self.with_contributions(env, value);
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
            (v, _) if v.open() => return,
            (Ty::Number(_), TypeKind::Number)
            | (Ty::Text, TypeKind::Text)
            | (Ty::YesNo, TypeKind::YesNo)
            | (Ty::Choice(_), TypeKind::Choice)
            | (Ty::Entity(_), TypeKind::Reference)
            | (Ty::Collection { .. }, TypeKind::Collection)
            | (Ty::Record { .. }, TypeKind::Record)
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
            // IDR/USD measures money/money.
            Dim::Nothing(u) if of_card(t.quantity.as_ref(), u) == Ok(true) => {}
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
        let v = self.node(env, n).bounded();
        if v.ty != Ty::Contributions {
            return v;
        }
        self.bad(
            env,
            "CALC-34",
            "contributions are combined with sum, min, max, all_match, or any_match",
        );
        Val::collection(Val::unknown(), false)
    }

    /// As [`Self::infer`], where `contributions` may stand: combined by one
    /// of the five, or given a name.
    pub fn with_contributions(&mut self, env: &mut Env<'a>, n: &'a Node) -> Val {
        match n {
            Node::Contributions | Node::Name(_) => self.node(env, n),
            n => self.infer(env, n),
        }
    }

    fn node(&mut self, env: &mut Env<'a>, n: &'a Node) -> Val {
        match n {
            Node::Value(v) => self.value(env, v),
            Node::Name(name) => self.name(env, name),
            Node::This => match env.this.clone() {
                This::Of(c) => Val {
                    same: Some(Slot::This),
                    ..Val::of(Ty::Entity(c))
                },
                This::None => {
                    self.bad(
                        env,
                        "CALC-9",
                        "`this` is written only in a rule of a concept",
                    );
                    Val::unknown()
                }
            },
            Node::T => Val {
                same: (env.at == At::Now).then_some(Slot::T),
                ..Val::time(Clock::Either)
            },
            Node::QuestionTime => Val::time(Clock::Either),
            Node::ThisAction => Val::of(Ty::Action),
            Node::Contributions => {
                if env.contribution.is_some() {
                    return Val::of(Ty::Contributions);
                }
                self.bad(
                    env,
                    "CALC-49",
                    "contributions are read only in the rule of an open computed property",
                );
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
                    Ty::Record { mut parts, rest } => {
                        if rest.is_none() && !parts.contains_key(name) {
                            self.no_part(env, name, &parts);
                        }
                        parts.insert(name.clone(), v);
                        Val::of(Ty::Record { parts, rest }).passing(&r.passes)
                    }
                    ref t if t.open() => Val::of(Ty::Record {
                        parts: [(name.clone(), v)].into(),
                        rest: Some(Box::new(r)),
                    }),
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
                Val::of(Ty::Record {
                    parts: out,
                    rest: None,
                })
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
            Ty::Entity(concept) => {
                let concept = concept.as_deref();
                self.read(env, &base, concept, name, args, &given)
            }
            // A parameter: an entity, a record, or a range. Nothing is held
            // against it.
            t if t.open() => {
                let entity = self
                    .may_read(env, &base, name, &given)
                    .map(|v| Rc::new(v.small()));
                base.step(&Step::Name(name.to_string(), entity))
                    .unwrap_or_else(Val::unknown)
            }
            Ty::Record { parts, .. } => {
                let part = base.step(&Step::Name(name.to_string(), None));
                part.unwrap_or_else(|| {
                    self.no_part(env, name, parts);
                    Val::unknown()
                })
            }
            Ty::Range(_) if matches!(name, "start" | "end") => base
                .step(&Step::Name(name.to_string(), None))
                .unwrap_or_else(Val::unknown),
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

    fn no_part(&mut self, env: &Env, name: &str, parts: &BTreeMap<String, Val>) {
        let has: Vec<&str> = parts.keys().map(String::as_str).collect();
        let message = format!("the record has no {name}: its parts are {}", has.join(", "));
        self.bad(env, "CALC-9", message);
    }

    /// What a name gives if what it is read on is an entity, which is not
    /// known.
    fn may_read(&mut self, env: &Env, on: &Val, name: &str, given: &[Val]) -> Option<Val> {
        let (Found::One(a, kind) | Found::Other(a, kind @ Kind::Helper)) =
            self.l.lookup(env.m, name, Kind::AnyProperty)
        else {
            return None;
        };
        if self.set.helpers.get(&a).is_some_and(|h| !h.of_a_concept) {
            return None;
        }
        if kind != Kind::Property {
            let call = self.reads_in_a_record(env, &a, on, given);
            // A part of a record takes no parameters: read with some, it is
            // of an entity.
            if on.of_parameter().is_some() || on.holds_entities() || !given.is_empty() {
                self.used(env, &a, on, given, call);
            }
            // By the name of a property or not, a part may be a record's.
            self.reads_later(on, &a, None);
        }
        Some(self.value_of(env, &a, on, given))
    }

    /// What a property or a helper read on an entity gives.
    fn value_of(&mut self, env: &Env, address: &str, on: &Val, given: &[Val]) -> Val {
        if self.set.helpers.contains_key(address) {
            return self.given_by(env, address, on, given);
        }
        let Some(p) = self.set.properties.get(address) else {
            return Val::unknown();
        };
        let mut v = p
            .value_type
            .as_ref()
            .map_or_else(Val::unknown, Val::declared);
        let marks = Marks {
            personal: p.personal == Some(true),
            named_only: p.named_only,
        };
        v.passes.property(address, marks);
        v
    }

    /// `x.s` for an entity: a property, a computed property, or a helper of
    /// its concept.
    pub fn read(
        &mut self,
        env: &Env,
        on: &Val,
        concept: Option<&str>,
        name: &str,
        args: Option<&[Node]>,
        given: &[Val],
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
            let call = self.reads_in_a_record(env, &address, on, given);
            self.used(env, &address, on, given, call);
        }
        self.value_of(env, &address, on, given)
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

    /// A rule read on what may be a part of a record the helper is given.
    /// `through`: the helper it is given to in turn.
    fn reads_later(&mut self, on: &Val, to: &str, through: Option<&str>) {
        if let Ty::Either(of) = &on.ty {
            of.iter().for_each(|v| self.reads_later(v, to, through));
        }
        if on.ty != Ty::Unknown {
            return;
        }
        for part in on.passes.parts.iter().filter(|p| !p.past()) {
            let mut known = self.reading.iter_mut();
            let through = through.map(String::from);
            if let Some(read) = known.find(|r| r.to == to && r.on.same_way(part)) {
                read.through.extend(through);
            } else if self.reading.len() < MOST_READS {
                self.reading.push(Read {
                    on: part.clone(),
                    to: to.to_string(),
                    through: through.into_iter().collect(),
                });
            }
        }
    }

    /// The rules a helper reads on the entities in the records it is given
    /// here: uses of the helper, at this call.
    fn reads_in_a_record(
        &mut self,
        env: &Env,
        helper: &str,
        on: &Val,
        given: &[Val],
    ) -> Option<usize> {
        let mut call = None;
        for read in self.reads.get(helper).cloned().unwrap_or_default() {
            let v = read.on.of(on, given, env.at == At::Now);
            self.reads_later(&v, &read.to, Some(helper));
            if self.silent > 0 || !v.holds_entities() {
                continue;
            }
            let call = *call.get_or_insert_with(|| {
                self.calls += 1;
                self.calls
            });
            let (module, name) = helper.rsplit_once('/').unwrap_or_default();
            self.uses.push(Use {
                from: helper.to_string(),
                to: read.to,
                at: At::Given,
                on: None,
                on_parameter: None,
                given: Vec::new(),
                call: None,
                of_call: Some(call),
                path: format!("content.{name}.formula"),
                module: module.to_string(),
            });
        }
        call
    }

    fn used(&mut self, env: &Env, to: &str, on: &Val, given: &[Val], call: Option<usize>) {
        if self.silent > 0 {
            return;
        }
        let given: Vec<Given> = given
            .iter()
            .map(|v| Given {
                same: v.is(),
                entity: v.holds_entities(),
                of_parameter: v.of_parameter(),
            })
            .collect();
        self.uses.push(Use {
            from: env.rule.clone(),
            to: to.to_string(),
            at: env.at,
            on: on.is(),
            // Read with parameters, it is an entity, whatever the rule is
            // given.
            on_parameter: on.of_parameter().filter(|_| given.is_empty()),
            given,
            call,
            of_call: None,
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
        let nothing = Val::of(Ty::Never);
        let call = self.reads_in_a_record(env, &address, &nothing, &given);
        self.used(env, &address, &nothing, &given, call);
        self.given_by(env, &address, &nothing, &given)
    }

    /// What a helper gives a rule of `env`. That a helper of another module
    /// divides and how it rounds is that module's: no warning of it here.
    ///
    /// The card has the last word on the kind of its value, the formula on
    /// the rest: the parts of a record, the members of a collection, what it
    /// passes on. A helper of the loop being worked out gives what its card
    /// says, and passes on what was found of it so far.
    fn given_by(&mut self, env: &Env, address: &str, on: &Val, given: &[Val]) -> Val {
        let card = self.set.helpers.get(address);
        let card = card
            .and_then(|h| h.result.as_ref())
            .map_or_else(Val::unknown, Val::declared);
        let now = env.at == At::Now;
        let mut v = match self.helpers.get(address) {
            Some(found) => {
                let v = found.clone().given(on, given, now);
                let known = |n: &Num| n.dim != Dim::Unknown;
                let hides = match (&card.ty, &v.ty) {
                    (Ty::Number(c), Ty::Number(f)) => known(c) && !known(f),
                    (Ty::Unknown, _) => false,
                    (c, f) => std::mem::discriminant(c) != std::mem::discriminant(f),
                };
                if hides {
                    let passes = v.all_passes();
                    Val {
                        same: v.same,
                        ..card
                    }
                    .passing(&passes)
                } else {
                    v
                }
            }
            None => {
                let passed = self.passed.get(address).cloned().unwrap_or_default();
                card.passing(&passed).given(on, given, now)
            }
        };
        let module = address.rsplit_once('/').map(|(m, _)| m);
        if module != env.m.address.as_deref() {
            v.rounded();
        }
        v.bounded()
    }

    /// What every helper gives; then what every helper and every computed
    /// property with parameters reads in what it is given.
    fn work_out_helpers(&mut self) {
        self.work_out(false);
        if self.set.properties.values().any(|p| p.parameters > 0) {
            self.work_out(true);
        }
    }

    /// Each after those it uses; again while what those of a loop pass on or
    /// read still grows. A computed property gives what its card says, so it
    /// is only looked at for what it reads (`properties`): a helper is in no
    /// loop by it.
    fn work_out(&mut self, properties: bool) {
        let set = self.set;
        let of: Vec<Worked<'a>> = set
            .helpers
            .keys()
            .chain(set.properties.keys())
            .filter_map(|address| {
                let (module, name) = address.rsplit_once('/')?;
                let m: &'a Module = self.l.members.get(module)?;
                let (name, card) = m.cards.as_ref()?.get_key_value(name)?;
                let (concept, parameters, rule) = match &card.body {
                    Body::Helper(h) => (&h.concept, &h.parameters, &h.rule),
                    Body::Computed(c) if properties && c.parameters.is_some() => {
                        (&c.concept, &c.parameters, &c.rule)
                    }
                    _ => return None,
                };
                Some(Worked {
                    m,
                    name,
                    concept: concept.as_ref(),
                    parameters: parameters.as_ref(),
                    formula: rule.formula.as_ref(),
                })
            })
            .collect();
        let addresses: Vec<String> = of
            .iter()
            .map(|w| format!("{}/{}", w.m.address.as_deref().unwrap_or_default(), w.name))
            .collect();
        let place: BTreeMap<&str, usize> = addresses
            .iter()
            .enumerate()
            .map(|(n, a)| (a.as_str(), n))
            .collect();
        let uses: Vec<Vec<usize>> = of
            .iter()
            .map(|w| {
                let mut out = BTreeSet::new();
                let Some(formula) = w.formula else {
                    return Vec::new();
                };
                let mut may_be = |name: &str, kind: Kind| {
                    if let Found::One(a, _) | Found::Other(a, Kind::Helper) =
                        self.l.lookup(w.m, name, kind)
                        && let Some(n) = place.get(a.as_str())
                    {
                        out.insert(*n);
                    }
                };
                formula.each(&mut |n| match n {
                    Node::Helper { name, .. } => may_be(name, Kind::Helper),
                    Node::Get { name, .. } => {
                        may_be(name, Kind::Helper);
                        may_be(name, Kind::AnyProperty);
                    }
                    _ => {}
                });
                out.into_iter().collect()
            })
            .collect();
        let order = used_first(&uses);
        let in_loops = loops(&uses);
        let mut of_loops: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for &n in &order {
            of_loops.entry(in_loops[n]).or_default().push(n);
        }
        // What a loop uses besides is worked out before the last of it.
        for &n in &order {
            if of_loops[&in_loops[n]].last() != Some(&n) {
                continue;
            }
            let of_loop = &of_loops[&in_loops[n]];
            let mut used_by: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
            for &n in of_loop {
                for u in uses[n].iter().filter(|u| in_loops[**u] == in_loops[n]) {
                    used_by.entry(*u).or_default().push(n);
                }
            }
            // It ends: what can be passed on and read is bounded, and never
            // shrinks.
            let mut gives = BTreeMap::new();
            let mut todo: BTreeSet<usize> = of_loop.iter().copied().collect();
            while !todo.is_empty() {
                let now = std::mem::take(&mut todo);
                for &n in of_loop.iter().filter(|n| now.contains(n)) {
                    let address = &addresses[n];
                    // Those read before are kept.
                    self.reading = self.reads.remove(address).unwrap_or_default();
                    let before = self.reading.len();
                    let v = self.worked_out(&of[n]);
                    let reads = std::mem::take(&mut self.reading);
                    let mut grown = reads.len() > before;
                    self.reads.insert(address.clone(), reads);
                    if properties {
                        if grown {
                            todo.extend(used_by.get(&n).into_iter().flatten());
                        }
                        continue;
                    }
                    if let Some(by) = used_by.get(&n) {
                        let known = self.passed.entry(address.clone()).or_default();
                        grown |= known.add(&v.all_passes());
                        if grown {
                            todo.extend(by);
                        }
                    }
                    gives.insert(n, v);
                }
            }
            for (n, v) in gives {
                self.helpers.insert(addresses[n].clone(), v);
            }
        }
    }

    /// What the formula of a helper gives, its parameters not known.
    fn worked_out(&mut self, w: &Worked<'a>) -> Val {
        let Some(formula) = w.formula else {
            return Val::unknown();
        };
        let this = match w.concept {
            Some(c) => self.this(w.m, Some(c)),
            None => This::None,
        };
        let mut env = self.env(w.m, w.name, "formula", this);
        self.silent += 1;
        self.parameters(&mut env, w.parameters);
        let found = self.infer(&mut env, formula);
        self.silent -= 1;
        found
    }

    /// The helpers a reading goes through on its way to the one a rule calls:
    /// each with the rule read. `pc(r) = pd({you: r})`, `pd(r) = r.you.it`:
    /// what `pc` is given is read in `pd`.
    fn between(&self, uses: &[Use]) -> BTreeSet<(Address, Address)> {
        let mut found = BTreeSet::new();
        let mut todo: Vec<(Address, Address)> = uses
            .iter()
            .filter(|u| u.of_call.is_some())
            .map(|u| (u.from.clone(), u.to.clone()))
            .collect();
        while let Some((helper, to)) = todo.pop() {
            let reads = self.reads.get(&helper).into_iter().flatten();
            for next in reads.filter(|r| r.to == to).flat_map(|r| &r.through) {
                let one = (next.clone(), to.clone());
                if !found.contains(&one) {
                    found.insert(one.clone());
                    todo.push(one);
                }
            }
        }
        found
    }
}

/// A rule with parameters, as it is worked out.
struct Worked<'a> {
    m: &'a Module,
    name: &'a str,
    concept: Option<&'a String>,
    parameters: Option<&'a Vec<String>>,
    formula: Option<&'a Node>,
}
