//! What each operation of a formula takes and gives (`form/06` §2.5 – §2.8;
//! the extensions of the rule language): a value of another kind is refused
//! (CALC-9), and so are two numbers whose units certainly differ (CALC-24),
//! a time shifted by what is no duration (CALC-53), a fold with no order
//! (CALC-18), and contributions combined otherwise than by one of the five
//! (CALC-34). Directions mixed are a warning (CALC-31).

use crate::rules::{Env, Rules, UNITS};
use crate::set::{Found, Kind};
use crate::units::{group, written};
use crate::uses::At;
use crate::value::{Clock, Dim, Num, Slot, Step, Ty, Val};
use crate::written::{argument_number, written_number};
use model_store_ir::{Argument, BinaryOp, Direction, Node, Powers};
use shared::unit::Group;
use std::collections::BTreeMap;

/// How many steps of a fold are looked ahead, at most.
const STEPS_AHEAD: usize = 8;

type Named<'a> = Option<&'a BTreeMap<String, Argument>>;

/// A collection: its members, whether it has an order, whether they were
/// chosen by a condition.
struct Members {
    of: Val,
    ordered: bool,
    chosen: bool,
}

impl Members {
    fn with(self, of: Val) -> Val {
        Val::of(Ty::Collection {
            of: Box::new(of),
            ordered: self.ordered,
            chosen: self.chosen,
        })
    }
}

impl<'a> Rules<'_, 'a> {
    /// An operation given what it does not take.
    pub fn takes(&mut self, env: &Env, what: &str, wants: &str, found: &Ty) {
        self.bad(
            env,
            "CALC-9",
            format!("{what} takes {wants}, not {}", found.word()),
        );
    }

    pub fn condition(&mut self, env: &mut Env<'a>, n: &'a Node, what: &str) {
        let v = self.infer(env, n);
        self.only(env, &v, &Ty::YesNo, what);
    }

    /// Only a value of this one kind.
    fn only(&mut self, env: &Env, v: &Val, kind: &Ty, what: &str) {
        if !(v.ty.open() || v.ty == *kind) {
            self.takes(env, what, kind.word(), &v.ty);
        }
    }

    pub fn number(&mut self, env: &mut Env<'a>, n: &'a Node, what: &str) -> Num {
        let v = self.infer(env, n);
        self.as_number(env, v, what)
    }

    fn as_number(&mut self, env: &Env, v: Val, what: &str) -> Num {
        match v.ty {
            Ty::Number(n) => return n,
            other if other.open() => {}
            other => self.takes(env, what, "a number", &other),
        }
        Num::with(Dim::Unknown)
    }

    /// A number written that must be more than zero.
    fn more_than_zero(
        &mut self,
        env: &Env,
        a: Option<&'a Argument>,
        check: &'static str,
        what: &str,
    ) {
        if argument_number(a).is_some_and(|n| n.zero || n.negative) {
            self.bad(env, check, format!("{what} is more than zero"));
        }
    }

    /// Two numbers that must have one unit.
    fn same_unit(&mut self, env: &Env, a: &Num, b: &Num, what: &str) -> Dim {
        a.dim.same(&b.dim).unwrap_or_else(|| {
            let say = |d: &Dim| match d {
                Dim::Known { unit: Some(u), .. } | Dim::Nothing(u) => written(u),
                Dim::Known { quantity, .. } => written(quantity),
                Dim::Zero | Dim::Unknown => "no unit".into(),
            };
            let message = format!("{what}: {} and {}", say(&a.dim), say(&b.dim));
            self.bad(env, "CALC-24", message);
            Dim::Unknown
        })
    }

    fn no_unit(&mut self, env: &Env, n: &Num, what: &str) {
        let unit = match &n.dim {
            Dim::Known { quantity, .. } if !quantity.is_empty() => written(quantity),
            Dim::Nothing(u) => written(u),
            _ => return,
        };
        self.bad(
            env,
            "CALC-24",
            format!("{what} takes a number without a unit, not one in {unit}"),
        );
    }

    pub fn binary(&mut self, env: &mut Env<'a>, op: BinaryOp, a: &'a Node, b: &'a Node) -> Val {
        use BinaryOp as O;
        match op {
            O::And | O::Or => {
                self.condition(env, a, op.word());
                self.condition(env, b, op.word());
            }
            O::Add | O::Subtract => return self.sum_of_two(env, op, a, b),
            O::Multiply | O::Divide => {
                let x = self.number(env, a, op.word());
                let y = self.number(env, b, op.word());
                let (times, exact) = if op == O::Multiply {
                    (1, y.exact)
                } else {
                    (-1, written_number(b).is_some_and(|n| n.ends))
                };
                let by_zero = op == O::Divide && written_number(b).is_some_and(|n| n.zero);
                if by_zero {
                    self.warn(env, "CALC-28", "divided by zero: never computable");
                }
                // A zero without a unit stays one, unless it is given a unit.
                let plain = |n: &Num| n.dim == Dim::plain() || n.dim == Dim::Zero;
                let bare_zero = !by_zero
                    && ((x.bare_zero && plain(&y))
                        || (op == O::Multiply && y.bare_zero && plain(&x)));
                let dim = self.in_reach(env, x.dim.multiplied(&y.dim, times));
                return Val::number(Num {
                    exact: x.exact && exact,
                    bare_zero,
                    ..Num::with(dim)
                });
            }
            O::Equal | O::NotEqual => {
                let (x, y) = (self.infer(env, a), self.infer(env, b));
                self.equal(env, &x, &y);
            }
            O::Less | O::AtMost | O::Greater | O::AtLeast => {
                let (x, y) = (self.infer(env, a), self.infer(env, b));
                self.orders(env, &x, &y, op.word());
            }
            O::In => {
                let (x, y) = (self.infer(env, a), self.infer(env, b));
                match &y.ty {
                    Ty::Range(_) if x.ty.open() || matches!(x.ty, Ty::Time(_)) => {}
                    Ty::Range(_) => self.takes(env, "`in` a range", "a time", &x.ty),
                    Ty::Collection { of, .. } => self.equal(env, &x, of),
                    other if other.open() => {}
                    other => self.takes(env, "`in`", "a range or a collection", other),
                }
            }
        }
        Val::of(Ty::YesNo)
    }

    fn sum_of_two(&mut self, env: &mut Env<'a>, op: BinaryOp, a: &'a Node, b: &'a Node) -> Val {
        let (x, y) = (self.infer(env, a), self.infer(env, b));
        if let Ty::Time(clock) = x.ty {
            let part_of_a_day = written_number(b).is_some_and(|n| n.part_of_a_day);
            if clock == Clock::Date && part_of_a_day {
                self.warn(
                    env,
                    "CALC-53",
                    "a date moves by whole days only: never computable",
                );
            }
            return self.shifted(env, clock, y, op);
        }
        // A parameter may hold a number or a time.
        if x.ty.open() {
            self.as_number(env, y, op.word());
            return Val::unknown();
        }
        let x = self.as_number(env, x, op.word());
        let y = self.as_number(env, y, op.word());
        let dim = self.same_unit(env, &x, &y, op.word());
        let direction = self.directions(env, op, &x, &y);
        Val::number(Num {
            dim,
            direction,
            exact: x.exact && y.exact,
            bare_zero: x.bare_zero && y.bare_zero,
        })
    }

    /// CALC-31: what is reported before a rule is frozen — an increase added
    /// to a decrease; a number with no direction added or subtracted.
    fn directions(&mut self, env: &Env, op: BinaryOp, x: &Num, y: &Num) -> Option<Direction> {
        use Direction::{Decrease, Increase, NoDirection};
        let (a, b) = (x.direction, y.direction);
        let opposite = matches!(
            (a, b),
            (Some(Increase), Some(Decrease)) | (Some(Decrease), Some(Increase))
        );
        if op == BinaryOp::Add && opposite {
            self.warn(env, "CALC-31", "an increase is added to a decrease");
        }
        if a == Some(NoDirection) || b == Some(NoDirection) {
            self.warn(
                env,
                "CALC-31",
                format!(
                    "{}: a number with no direction, not chosen by what states its direction",
                    op.word()
                ),
            );
        }
        if op == BinaryOp::Add && a == b {
            a
        } else {
            None
        }
    }

    /// A time shifted by a duration (`form/06` §2.7).
    fn shifted(&mut self, env: &Env, clock: Clock, by: Val, op: BinaryOp) -> Val {
        if let Ty::Time(_) = by.ty {
            self.bad(
                env,
                "CALC-9",
                "the length between two times is written with `difference`",
            );
            return Val::unknown();
        }
        let n = self.as_number(env, by, op.word());
        self.duration(env, clock, &n, "a time is shifted by a duration");
        Val::of(Ty::Time(clock))
    }

    /// CALC-53: a duration, and months and years for dates only. That a date
    /// moves by whole days is known only when the number is.
    fn duration(&mut self, env: &Env, clock: Clock, n: &Num, what: &str) {
        let one: Powers = [("duration".to_string(), 1)].into();
        let wrong = match &n.dim {
            Dim::Known { quantity, unit } if *quantity != one => {
                Some(written(unit.as_ref().unwrap_or(quantity)))
            }
            Dim::Nothing(u) => Some(written(u)),
            Dim::Known { unit: Some(u), .. } => return self.calendar(env, clock, u),
            _ => None,
        };
        if let Some(unit) = wrong {
            self.bad(env, "CALC-53", format!("{what}, not by one in {unit}"));
        }
    }

    fn calendar(&mut self, env: &Env, clock: Clock, unit: &Powers) {
        let calendar = |c: &String| matches!(group(c), Ok(Group::Calendar));
        if clock == Clock::Instant && unit.keys().any(calendar) {
            self.bad(
                env,
                "CALC-53",
                "months and years are for dates only, not for an instant",
            );
        }
    }

    /// Whether two values can be compared with `=`.
    fn equal(&mut self, env: &Env, x: &Val, y: &Val) {
        if x.ty.open() || y.ty.open() {
            return;
        }
        match (&x.ty, &y.ty) {
            (Ty::Number(a), Ty::Number(b)) => {
                self.same_unit(env, a, b, "a comparison");
            }
            (Ty::Choice(Some(a)), Ty::Choice(Some(b))) if a != b => self.warn(
                env,
                "VALUE-14",
                format!("a choice of {a} is never one of {b}"),
            ),
            (Ty::Collection { of: a, .. }, Ty::Collection { of: b, .. }) => self.equal(env, a, b),
            // An entity holds its parts: what is read of the action is not
            // a value.
            (a, b)
                if std::mem::discriminant(a) == std::mem::discriminant(b) && *a != Ty::Action => {}
            (a, b) => {
                let message = format!("{} is compared with {}", a.word(), b.word());
                self.bad(env, "CALC-9", message);
            }
        }
    }

    /// Whether two values can be put in order: numbers, times, and choices
    /// of one ordered list.
    fn orders(&mut self, env: &Env, x: &Val, y: &Val, what: &str) {
        for v in [x, y] {
            if !self.has_order(&v.ty) {
                return self.no_order(env, what, &v.ty);
            }
        }
        match (&x.ty, &y.ty) {
            (Ty::Choice(Some(a)), Ty::Choice(Some(b))) if a != b => self.bad(
                env,
                "CALC-9",
                format!("{what}: a choice of {a} and one of {b} have no order"),
            ),
            _ => self.equal(env, x, y),
        }
    }

    fn no_order(&mut self, env: &Env, what: &str, found: &Ty) {
        self.takes(
            env,
            what,
            "numbers, times, or choices of one ordered list",
            found,
        );
    }

    fn has_order(&self, t: &Ty) -> bool {
        match t {
            Ty::Number(_) | Ty::Time(_) | Ty::Choice(None) => true,
            Ty::Choice(Some(list)) => {
                let list = self.set.choice_lists.get(list);
                // A list that is not in the set is known only when computed.
                list.is_none_or(|l| l.ordered)
            }
            t => t.open(),
        }
    }

    // Calls.

    pub fn call(
        &mut self,
        env: &mut Env<'a>,
        op: &'a str,
        args: &'a [Argument],
        named: Named<'a>,
    ) -> Val {
        let arg = |n: usize| args.get(n);
        let by_name = |n: &str| named.and_then(|a| a.get(n));
        match op {
            "all" => self.all(env, args),
            "single" => self.members(env, arg(0), op).of,
            "count" => {
                self.members(env, arg(0), op);
                Val::number(Num::plain())
            }
            "exists" => {
                self.argument(env, arg(0));
                Val::of(Ty::YesNo)
            }
            "unit_of" => {
                let n = self.number_of(env, arg(0), op);
                if let Dim::Known { quantity, .. } = &n.dim
                    && !quantity.is_empty()
                    && !quantity.values().eq([&1])
                {
                    let message = format!("{}: not one unit, never computable", written(quantity));
                    self.warn(env, "CALC-24", message);
                }
                Val::of(Ty::Choice(Some(UNITS.into())))
            }
            "before_action" => {
                if env.before {
                    self.bad(
                        env,
                        "CALC-40",
                        "before_action is not written inside before_action",
                    );
                }
                let outer = std::mem::replace(&mut env.before, true);
                let v = self.argument(env, arg(0));
                env.before = outer;
                v
            }
            "not_computable" => {
                self.text_of(env, arg(0), op);
                Val::of(Ty::Never)
            }
            "each" => {
                let k = self.members(env, arg(0), op);
                let v = self.bound(env, arg(1), std::slice::from_ref(&k.of));
                k.with(v)
            }
            "each_merged" => {
                let k = self.members(env, arg(0), op);
                let v = self.bound(env, arg(1), std::slice::from_ref(&k.of));
                if v.ty.open() || matches!(v.ty, Ty::Collection { .. }) {
                    return k.with(v.step(&Step::Member).unwrap_or_else(Val::unknown));
                }
                self.takes(env, op, "a collection for each member", &v.ty);
                Val::unknown()
            }
            "filter" => {
                let mut k = self.members(env, arg(0), op);
                self.bound_condition(env, arg(1), std::slice::from_ref(&k.of), op);
                k.chosen = true;
                let of = k.of.clone();
                k.with(of)
            }
            "all_match" | "any_match" => {
                let k = self.combined(env, arg(0), op);
                self.bound_condition(env, arg(1), &[k.of], op);
                Val::of(Ty::YesNo)
            }
            "group" => {
                let k = self.members(env, arg(0), op);
                let key = self.bound(env, by_name("by"), std::slice::from_ref(&k.of));
                let of = k.of.clone();
                let parts = [("key", key), ("members", k.with(of))];
                Val::collection(Val::record(parts), false)
            }
            "sum" => {
                let k = self.combined(env, arg(0), op);
                let v = match arg(1) {
                    Some(b) => self.bound(env, Some(b), &[k.of]),
                    None => k.of,
                };
                let mut n = self.as_number(env, v, op);
                if n.direction == Some(Direction::NoDirection) {
                    if !k.chosen {
                        self.warn(
                            env,
                            "CALC-31",
                            "sum: numbers with no direction, not chosen by what states their direction",
                        );
                    }
                    n.direction = None;
                }
                // Over no member, a zero without a unit.
                Val::number(Num {
                    bare_zero: true,
                    ..n
                })
            }
            "min" | "max" => self.least(env, op, args),
            "power" => self.power(env, arg(0), arg(1)),
            "floor_multiple" => {
                let a = self.number_of(env, arg(0), op);
                let b = self.number_of(env, by_name("of"), op);
                self.more_than_zero(env, by_name("of"), "CALC-56", "the multiple");
                let dim = self.same_unit(env, &a, &b, op);
                Val::number(Num {
                    dim,
                    direction: a.direction,
                    exact: b.exact,
                    bare_zero: false,
                })
            }
            "range" => {
                let a = self.time_of(env, arg(0), op);
                let b = self.time_of(env, arg(1), op);
                Val::range(a, b)
            }
            // The later start, and the earlier end.
            "overlap" => {
                let [a, b] = self.range_of(env, arg(0), op);
                let [c, d] = self.range_of(env, arg(1), op);
                Val::range(a.or(c), b.or(d))
            }
            "at" => {
                let t = self.argument(env, arg(0));
                if !(t.ty.open() || matches!(t.ty, Ty::Time(_) | Ty::Range(_))) {
                    self.takes(env, op, "a time or a range", &t.ty);
                }
                let at = match t.same {
                    Some(Slot::T) => At::Now,
                    _ if t.ty.open() => At::Given,
                    _ => At::Other,
                };
                let outer = env.at;
                env.at = outer.max(at);
                let v = self.argument(env, arg(1));
                env.at = outer;
                v
            }
            "append" => {
                let k = self.members(env, arg(0), op);
                let x = self.argument(env, arg(1));
                if !k.ordered {
                    self.bad(env, "CALC-9", "append takes a collection that has an order");
                }
                let of = k.of.clone().or(x);
                k.with(of)
            }
            "difference" => {
                let a = self.time_of(env, arg(0), op);
                let b = self.time_of(env, arg(1), op);
                self.length_in(env, clock_of(&a.or(b)), arg(2))
            }
            "span" => {
                let [a, b] = self.range_of(env, arg(0), op);
                self.length_in(env, clock_of(&a.or(b)), arg(1))
            }
            "split" => {
                let [start, end] = self.range_of(env, arg(0), op);
                let clock = clock_of(&start.clone().or(end.clone()));
                let step = self.number_of(env, by_name("step"), op);
                self.duration(env, clock, &step, "a range is split by a duration");
                self.more_than_zero(env, by_name("step"), "CALC-9", "the step of split");
                // The first starts where the range does, the last ends there.
                let between = Val::time(clock);
                let one = Val::range(start.or(between.clone()), between.or(end));
                Val::collection(one, true)
            }
            "history" => self.history(env, arg(0), by_name("in")),
            "convert" => {
                let n = self.number_of(env, arg(0), op);
                let to = match by_name("to") {
                    Some(Argument::Unit(u)) => self.unit(env, u),
                    _ => Dim::Unknown,
                };
                self.converts(env, &n.dim, &to);
                Val::number(Num { dim: to, ..n })
            }
            "fold" => self.fold(env, arg(0), named),
            "iterate" => {
                let initial = self.argument(env, by_name("initial"));
                let state = self.state(env, initial, |r, env, s| {
                    r.bound(env, by_name("step"), std::slice::from_ref(s))
                });
                self.bound_condition(env, by_name("until"), std::slice::from_ref(&state), op);
                state
            }
            "length" => {
                self.text_of(env, arg(0), op);
                Val::number(Num::plain())
            }
            "cut" => {
                self.text_of(env, arg(0), op);
                for part in ["from", "count"] {
                    let n = self.number_of(env, by_name(part), op);
                    self.no_unit(env, &n, "cut");
                }
                Val::of(Ty::Text)
            }
            "join" => {
                let k = self.members(env, arg(0), op);
                self.only(env, &k.of, &Ty::Text, op);
                let between = self.text_of(env, by_name("with"), op);
                Val::of(Ty::Text)
                    .passing(&k.of.all_passes())
                    .passing(&between.all_passes())
            }
            "contains" => {
                self.text_of(env, arg(0), op);
                self.text_of(env, arg(1), op);
                Val::of(Ty::YesNo)
            }
            "text" => {
                let v = self.argument(env, arg(0));
                match &v.ty {
                    Ty::Number(n) => self.no_unit(env, n, op),
                    Ty::Time(_) | Ty::Choice(_) | Ty::YesNo => {}
                    other if other.open() => {}
                    other => self.takes(env, op, "a number, a time, a choice, or yes or no", other),
                }
                if by_name("zone").is_some() {
                    self.text_of(env, by_name("zone"), "the zone of text");
                }
                Val::of(Ty::Text).passing(&v.all_passes())
            }
            "root" => {
                let x = self.number_of(env, arg(0), op);
                let n = self.number_of(env, arg(1), op);
                self.no_unit(env, &n, "the degree of root");
                if argument_number(arg(1)).is_some_and(|n| !n.whole || n.less_than_two) {
                    self.bad(
                        env,
                        "CALC-9",
                        "the degree of root is a whole number, 2 or more",
                    );
                }
                let to = self.number_of(env, by_name("to"), op);
                if x.dim == Dim::plain() {
                    self.no_unit(env, &to, "the precision of root");
                }
                Val::number(Num::with(to.dim))
            }
            "exp" | "ln" | "sin" | "cos" | "atan" | "pi" => {
                if op != "pi" {
                    let x = self.number_of(env, arg(0), op);
                    self.no_unit(env, &x, op);
                }
                let to = self.number_of(env, by_name("to"), op);
                self.no_unit(env, &to, "the precision");
                Val::number(Num::plain())
            }
            // No other name is an operation: the form readers refuse it.
            _ => Val::unknown(),
        }
    }

    fn argument(&mut self, env: &mut Env<'a>, a: Option<&'a Argument>) -> Val {
        match a {
            Some(Argument::Node(n)) => self.infer(env, n),
            // Missing, or of the wrong kind: NOTATION-15 says so.
            _ => Val::unknown(),
        }
    }

    /// The body of a binding, its names given their values.
    fn bound(&mut self, env: &mut Env<'a>, a: Option<&'a Argument>, values: &[Val]) -> Val {
        let Some(Argument::Bind { names, body }) = a else {
            return Val::unknown();
        };
        let before = env.locals.len();
        for (n, name) in names.iter().enumerate() {
            let v = values.get(n).cloned().unwrap_or_else(Val::unknown);
            self.bind(env, name, v);
        }
        let v = self.infer(env, body);
        env.locals.truncate(before);
        v
    }

    fn bound_condition(
        &mut self,
        env: &mut Env<'a>,
        a: Option<&'a Argument>,
        values: &[Val],
        what: &str,
    ) {
        let v = self.bound(env, a, values);
        self.only(env, &v, &Ty::YesNo, &format!("the condition of {what}"));
    }

    fn members(&mut self, env: &mut Env<'a>, a: Option<&'a Argument>, what: &str) -> Members {
        let v = self.argument(env, a);
        self.members_of(env, &v, what)
    }

    fn members_of(&mut self, env: &Env, v: &Val, what: &str) -> Members {
        // Nothing is held against what is not known.
        let (mut ordered, mut chosen) = (true, true);
        match &v.ty {
            Ty::Collection {
                ordered: o,
                chosen: c,
                ..
            } => (ordered, chosen) = (*o, *c),
            other if other.open() => {}
            other => self.takes(env, what, "a collection", other),
        }
        Members {
            of: v.step(&Step::Member).unwrap_or_else(Val::unknown),
            ordered,
            chosen,
        }
    }

    /// As [`Self::members`], for the five operations that may combine
    /// contributions (CALC-34).
    fn combined(&mut self, env: &mut Env<'a>, a: Option<&'a Argument>, what: &str) -> Members {
        let v = match a {
            Some(Argument::Node(n)) => self.with_contributions(env, n),
            a => self.argument(env, a),
        };
        if let (Ty::Contributions, Some(one)) = (&v.ty, &env.contribution) {
            return Members {
                of: one.clone(),
                ordered: false,
                chosen: true,
            };
        }
        self.members_of(env, &v, what)
    }

    fn all(&mut self, env: &mut Env<'a>, args: &'a [Argument]) -> Val {
        let mut concept = None;
        if let Some(Argument::Node(Node::Name(k))) = args.first() {
            match self.l.lookup(env.m, k, Kind::Concept) {
                Found::One(a, _) => concept = Some(a),
                found => self.not_found(env, k, &found, "a concept"),
            }
        }
        let one = Val::of(Ty::Entity(concept));
        if args.len() > 1 {
            self.bound_condition(env, args.get(1), std::slice::from_ref(&one), "all");
        }
        Val::of(Ty::Collection {
            of: Box::new(one),
            ordered: false,
            chosen: args.len() > 1,
        })
    }

    fn number_of(&mut self, env: &mut Env<'a>, a: Option<&'a Argument>, what: &str) -> Num {
        let v = self.argument(env, a);
        self.as_number(env, v, what)
    }

    fn text_of(&mut self, env: &mut Env<'a>, a: Option<&'a Argument>, what: &str) -> Val {
        let v = self.argument(env, a);
        self.only(env, &v, &Ty::Text, what);
        v
    }

    fn time_of(&mut self, env: &mut Env<'a>, a: Option<&'a Argument>, what: &str) -> Val {
        let v = self.argument(env, a);
        if matches!(v.ty, Ty::Time(_)) {
            return v;
        }
        if !v.ty.open() {
            self.takes(env, what, "a date or an instant", &v.ty);
        }
        Val::time(Clock::Either).passing(&v.all_passes())
    }

    /// The start and the end of a range.
    fn range_of(&mut self, env: &mut Env<'a>, a: Option<&'a Argument>, what: &str) -> [Val; 2] {
        let v = self.argument(env, a);
        if !(v.ty.open() || matches!(v.ty, Ty::Range(_))) {
            self.takes(env, what, "a range", &v.ty);
        }
        ["start", "end"].map(|name| {
            let v = v
                .step(&Step::Name(name.to_string(), None))
                .unwrap_or_else(Val::unknown);
            Val {
                ty: Ty::Time(clock_of(&v)),
                ..v
            }
        })
    }

    /// The length between two times, in the unit written.
    fn length_in(&mut self, env: &Env, clock: Clock, unit: Option<&Argument>) -> Val {
        let Some(Argument::Unit(u)) = unit else {
            return Val::number(Num::with(Dim::Unknown));
        };
        let n = Num::with(self.unit(env, u));
        self.duration(env, clock, &n, "the length between two times is a duration");
        Val::number(n)
    }

    /// A number converts only to a unit of its quantity, and never from one
    /// currency to another (`form/06` §2.5; CALC-25).
    fn converts(&mut self, env: &Env, from: &Dim, to: &Dim) {
        let (
            Dim::Known {
                quantity: a,
                unit: u,
            },
            Dim::Known {
                quantity: b,
                unit: v,
            },
        ) = (from, to)
        else {
            return;
        };
        let currencies = |u: &Powers| -> Powers {
            u.iter()
                .filter(|(c, _)| matches!(group(c), Ok(Group::Money(_))))
                .map(|(c, p)| (c.clone(), *p))
                .collect()
        };
        let exchanged = matches!((u, v), (Some(u), Some(v)) if currencies(u) != currencies(v));
        if a != b || exchanged {
            self.bad(
                env,
                "CALC-24",
                "convert goes between units of one quantity, and never from one currency to another",
            );
            return;
        }
        let months = |u: &Powers| -> i64 {
            let of = u
                .iter()
                .filter(|(c, _)| matches!(group(c), Ok(Group::Calendar)));
            of.map(|(_, p)| *p).sum()
        };
        if matches!((u, v), (Some(u), Some(v)) if months(u) != months(v)) {
            self.warn(
                env,
                "CALC-53",
                "a month has no fixed number of days: never computable",
            );
        }
    }

    fn power(
        &mut self,
        env: &mut Env<'a>,
        a: Option<&'a Argument>,
        n: Option<&'a Argument>,
    ) -> Val {
        let x = self.number_of(env, a, "power");
        let p = self.number_of(env, n, "power");
        self.no_unit(env, &p, "the exponent of power");
        let exponent = argument_number(n);
        if exponent.as_ref().is_some_and(|n| !n.whole) {
            self.bad(
                env,
                "CALC-9",
                "the exponent of power is a whole number: a root is written with `root`",
            );
        }
        let times = exponent.and_then(|n| n.value);
        let raised = |p: &Powers, n: i64| -> Powers {
            p.iter()
                .map(|(k, v)| (k.clone(), v.saturating_mul(n)))
                .filter(|(_, v)| *v != 0)
                .collect()
        };
        let dim = match (&x.dim, times) {
            (d, _) if *d == Dim::plain() => Dim::plain(),
            (Dim::Known { quantity, unit }, Some(n)) => Dim::Known {
                quantity: raised(quantity, n),
                unit: unit.as_ref().map(|u| raised(u, n)),
            },
            _ => Dim::Unknown,
        };
        let dim = self.in_reach(env, dim);
        Val::number(Num {
            exact: x.exact && times.is_none_or(|n| n >= 0),
            ..Num::with(dim)
        })
    }

    /// A unit reaches the power 3 at most (`form/06` §2.8). Past it nothing
    /// is computable, whatever the card says: a warning, since the standard
    /// takes such a rule and answers "not computable" (T2 of its cases).
    fn in_reach(&mut self, env: &Env, dim: Dim) -> Dim {
        let powers = match &dim {
            Dim::Known { quantity, unit } => unit.as_ref().unwrap_or(quantity),
            Dim::Nothing(unit) => unit,
            _ => return dim,
        };
        if powers.values().all(|p| p.unsigned_abs() <= 3) {
            return dim;
        }
        let message = format!("{}: above the power 3, not computable", written(powers));
        self.warn(env, "CALC-24", message);
        Dim::Unknown
    }

    fn least(&mut self, env: &mut Env<'a>, op: &str, args: &'a [Argument]) -> Val {
        if let [a, b @ Argument::Node(_)] = args {
            let (x, y) = (self.argument(env, Some(a)), self.argument(env, Some(b)));
            self.orders(env, &x, &y, op);
            // A zero without a unit takes the unit of the other.
            let bare = |v: &Val| matches!(&v.ty, Ty::Number(n) if n.bare_zero);
            let both = bare(&x) && bare(&y);
            let dim = match (&x.ty, &y.ty) {
                (Ty::Number(x), Ty::Number(y)) => x.dim.same(&y.dim),
                _ => None,
            };
            let mut v = x.or(y);
            if let Ty::Number(n) = &mut v.ty {
                n.bare_zero = both;
                n.dim = dim.unwrap_or(Dim::Unknown);
            }
            return v;
        }
        let k = self.combined(env, args.first(), op);
        let v = match args.get(1) {
            Some(b) => self.bound(env, Some(b), &[k.of]),
            None => k.of,
        };
        if !self.has_order(&v.ty) {
            self.no_order(env, op, &v.ty);
            return Val::unknown();
        }
        v
    }

    /// `history(x.s, in: r)`: of a recorded property only (`form/06` §2.7).
    fn history(
        &mut self,
        env: &mut Env<'a>,
        of: Option<&'a Argument>,
        during: Option<&'a Argument>,
    ) -> Val {
        // The range a value holds in is of its own: that asked for is its limit.
        self.range_of(env, during, "history");
        let [start, end] = [Val::time(Clock::Either), Val::time(Clock::Either)];
        let Some(Argument::Node(Node::Get { from, name, args })) = of else {
            return Val::unknown();
        };
        let x = self.infer(env, from);
        let concept = match &x.ty {
            Ty::Entity(c) => c.clone(),
            other if other.open() => None,
            other => {
                self.takes(env, "history", "a property of an entity", other);
                return Val::unknown();
            }
        };
        let found = self.l.lookup(env.m, name, Kind::AnyProperty);
        let worked_out = matches!(
            found,
            Found::One(_, Kind::Computed) | Found::Other(_, Kind::Helper)
        );
        if worked_out || args.is_some() {
            self.bad(
                env,
                "CALC-9",
                format!("history is only for a recorded property, and {name} is worked out"),
            );
            return Val::unknown();
        }
        let v = self.read(env, &x, concept.as_deref(), name, None, &[]);
        let many = matches!(v.ty, Ty::Collection { .. });
        let value = if many {
            v.step(&Step::Member).unwrap_or_else(Val::unknown)
        } else {
            v
        };
        let parts = [("value", value), ("range", Val::range(start, end))];
        Val::collection(Val::record(parts), !many)
    }

    /// The state of a fold or an iteration: what the start and every step
    /// give, found by looking ahead until a step adds nothing.
    fn state(
        &mut self,
        env: &mut Env<'a>,
        initial: Val,
        mut step: impl FnMut(&mut Self, &mut Env<'a>, &Val) -> Val,
    ) -> Val {
        let mut state = initial;
        if self.ahead {
            state = Val::unknown().passing(&state.all_passes());
        } else {
            self.silent += 1;
            self.ahead = true;
            for _ in 0..STEPS_AHEAD {
                let mut next = step(self, env, &state);
                // A zero without a unit takes that of what is added to it.
                if let (Ty::Number(a), Ty::Number(b)) = (&mut state.ty, &mut next.ty) {
                    if a.dim == Dim::Zero {
                        a.dim = b.dim.clone();
                    } else if b.dim == Dim::Zero {
                        b.dim = a.dim.clone();
                    }
                }
                let more = state.clone().or(next).bounded();
                if more == state {
                    break;
                }
                state = more;
            }
            self.ahead = false;
            self.silent -= 1;
        }
        let last = step(self, env, &state);
        state.or(last)
    }

    fn fold(&mut self, env: &mut Env<'a>, over: Option<&'a Argument>, named: Named<'a>) -> Val {
        let by_name = |n: &str| named.and_then(|a| a.get(n));
        let k = self.members(env, over, "fold");
        match by_name("order_by") {
            Some(key) => {
                let key = self.bound(env, Some(key), std::slice::from_ref(&k.of));
                // An entity is ordered by the tie-breaker (§2.6).
                if !matches!(key.ty, Ty::Entity(_)) && !self.has_order(&key.ty) {
                    self.no_order(env, "order_by", &key.ty);
                }
            }
            None if !k.ordered => self.bad(
                env,
                "CALC-18",
                "fold over a collection with no order names order_by",
            ),
            None => {}
        }
        let initial = self.argument(env, by_name("initial"));
        self.state(env, initial, |r, env, s| {
            r.bound(env, by_name("step"), &[s.clone(), k.of.clone()])
        })
    }
}

/// What is known of a time not known to be a date or an instant.
fn clock_of(v: &Val) -> Clock {
    match v.ty {
        Ty::Time(c) => c,
        _ => Clock::Either,
    }
}
