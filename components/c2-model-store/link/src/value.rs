//! What is known of a value of a formula before it is computed: its type,
//! the unit and direction of a number, whether it is certainly `this`, and
//! the properties whose value it passes on unchanged (`computed.1`,
//! `computed.2`). What is not known — a helper's parameter — is
//! [`Ty::Unknown`], and is never held against the author: only what is
//! certainly wrong is refused.
//!
//! A helper is looked at once. Where it reads a part of a parameter, that is
//! kept as it is written ([`Part`]), and followed in what the helper is given
//! at each call: `p.city` is the city of a customer, and nothing else of them.

use crate::set::{Address, LinkedType};
use crate::units::{Measures, measures, multiplied};
use model_store_ir::{Direction, Powers, TypeKind};
use std::collections::BTreeMap;
use std::rc::Rc;

/// How many parts within parts of one value are followed.
const MOST_PARTS: usize = 256;
/// How many properties of each mark one value is said to pass on: each alone
/// is reason enough to refuse.
const MOST_PROPERTIES: usize = 8;
/// How many parts of parameters one value is followed into, and how deep.
const MOST_WAYS: usize = 64;
/// In the rule of an open property, one contribution, followed as if it were
/// a parameter: whether the rule hands it on as it is.
pub(crate) const CONTRIBUTION: usize = usize::MAX;
const DEEPEST: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Val {
    pub ty: Ty,
    /// What it certainly is, by whatever name it is read.
    pub same: Option<Slot>,
    /// What the whole of it passes on; its parts have their own.
    pub passes: Passes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Slot {
    This,
    T,
    Parameter(usize),
}

/// The values passed on unchanged.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Passes {
    pub properties: BTreeMap<Address, Marks>,
    pub parts: Vec<Part>,
    /// It is past what is followed one by one: whatever is read of it may
    /// pass on all of this.
    pub past: bool,
}

/// Why a property is looked at: the others are not kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Marks {
    pub personal: bool,
    pub named_only: bool,
}

/// A part of what a helper is given as a parameter.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Part {
    pub parameter: usize,
    pub path: Vec<Step>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Step {
    /// A member of a collection.
    Member,
    /// A name after a dot, with what it gives if it is read on an entity.
    Name(String, Option<Rc<Val>>),
    /// Past what is followed: some part of it, however deep, not known which.
    /// It is the whole of its path.
    Somewhere,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Ty {
    /// Anything: known only when computed.
    Unknown,
    /// No value at all: `not_computable`, a member of `[]`.
    Never,
    /// One of several, of different kinds, not known which.
    Either(Vec<Val>),
    Number(Num),
    Text,
    YesNo,
    Time(Clock),
    /// With its list, where known.
    Choice(Option<Address>),
    /// With its concept, where known.
    Entity(Option<Address>),
    /// Its start and its end.
    Range(Box<[Val; 2]>),
    Collection {
        of: Box<Val>,
        ordered: bool,
        /// Its members were chosen by a condition.
        chosen: bool,
    },
    Record {
        parts: BTreeMap<String, Val>,
        /// What the other parts are read from; with none, it has no others.
        rest: Option<Box<Val>>,
    },
    Action,
    /// A kind of action, as `this_action.kind` names it.
    ActionKind,
    /// `contributions`, read by a name of its own.
    Contributions,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Clock {
    Date,
    Instant,
    Either,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Num {
    pub dim: Dim,
    /// The direction of the property it is read from; none once it was
    /// chosen, mixed, or worked out (`form/06` §2.10).
    pub direction: Option<Direction>,
    /// It terminates as a decimal, as far as is known (CALC-21).
    pub exact: bool,
    /// It may be a zero without a unit (CALC-55).
    pub bare_zero: bool,
}

/// The unit of a number, as far as it is known.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Dim {
    Unknown,
    /// A zero written without a unit: it takes the unit of the other number.
    Zero,
    /// A quantity — empty for a number without a unit — and its unit, where
    /// the rule writes it.
    Known {
        quantity: Powers,
        unit: Option<Powers>,
    },
    /// A unit with no quantity, IDR·hour/day.
    Nothing(Powers),
}

impl Passes {
    /// Adds a property; whether it is new.
    pub fn property(&mut self, address: &str, marks: Marks) -> bool {
        let many = |of: fn(&Marks) -> bool| {
            self.properties.values().filter(|m| of(m)).count() >= MOST_PROPERTIES
        };
        let wanted = (marks.personal && !many(|m| m.personal))
            || (marks.named_only && !many(|m| m.named_only));
        if !wanted || self.properties.contains_key(address) {
            return false;
        }
        self.properties.insert(address.to_string(), marks);
        true
    }

    /// Adds all of another's; whether anything is new.
    pub fn add(&mut self, other: &Passes) -> bool {
        let mut grown = other.past && !self.past;
        self.past |= other.past;
        for (p, marks) in &other.properties {
            grown |= self.property(p, *marks);
        }
        for part in &other.parts {
            if let Some(old) = self.parts.iter_mut().find(|p| p.same_way(part)) {
                if part.opens().len() > old.opens().len() {
                    *old = part.clone();
                    grown = true;
                }
            } else if self.parts.len() < MOST_WAYS || part.past() {
                self.parts.push(part.clone());
                grown = true;
            } else {
                grown |= self.past_the_limit(part);
            }
        }
        grown
    }

    /// A part not followed further: nothing is lost, and it is no longer
    /// exact. It passes on the property it is read by the name of, and
    /// whatever any part of the parameter does.
    fn past_the_limit(&mut self, part: &Part) -> bool {
        let mut grown = false;
        for (p, marks) in part.opens() {
            grown |= self.property(&p, marks);
        }
        let known = |p: &Part| p.past() && p.parameter == part.parameter;
        if !self.parts.iter().any(known) {
            self.parts.push(Part {
                parameter: part.parameter,
                path: vec![Step::Somewhere],
            });
            grown = true;
        }
        grown
    }

    /// What a part of the value passes on.
    fn within(&self, step: &Step) -> Passes {
        let mut out = Passes {
            properties: self.properties.clone(),
            parts: Vec::new(),
            past: self.past,
        };
        for p in &self.parts {
            let mut p = p.clone();
            if p.past() {
                out.parts.push(p);
                continue;
            }
            p.path.push(step.clone());
            if p.path.len() > DEEPEST {
                out.past_the_limit(&p);
            } else {
                out.parts.push(p);
            }
        }
        out
    }

    /// Every property passed on, a parameter read by the name of a property
    /// taken for an entity.
    pub fn opens(&self) -> BTreeMap<Address, Marks> {
        let mut out = self.properties.clone();
        out.extend(self.parts.iter().flat_map(Part::opens));
        out
    }
}

impl Part {
    /// By the same names.
    pub fn same_way(&self, other: &Part) -> bool {
        self.parameter == other.parameter
            && self.path.len() == other.path.len()
            && self.path.iter().zip(&other.path).all(|way| match way {
                (Step::Name(a, _), Step::Name(b, _)) => a == b,
                (Step::Member, Step::Member) | (Step::Somewhere, Step::Somewhere) => true,
                _ => false,
            })
    }

    pub fn past(&self) -> bool {
        matches!(self.path.as_slice(), [Step::Somewhere])
    }

    fn opens(&self) -> BTreeMap<Address, Marks> {
        let read = |s: &Step| matches!(s, Step::Name(_, Some(_)));
        let Some(last) = self.path.iter().rposition(read) else {
            return BTreeMap::new();
        };
        let entity = Val::of(Ty::Entity(None));
        let v = self.path[last..]
            .iter()
            .fold(entity, |v, s| v.step(s).unwrap_or_else(Val::unknown));
        v.all_passes().opens()
    }

    /// The part, in what the parameters are given.
    pub fn of(self, on: &Val, args: &[Val], now: bool) -> Val {
        if self.past() {
            return args
                .get(self.parameter)
                .map_or_else(Val::unknown, Val::somewhere_in);
        }
        let mut v: Option<Val> = None;
        for step in self.path {
            let step = match step {
                Step::Name(n, Some(entity)) => {
                    let entity = Rc::unwrap_or_clone(entity);
                    Step::Name(n, Some(Rc::new(entity.given(on, args, now).small())))
                }
                s => s,
            };
            // Only the part is copied, never all it is a part of.
            let whole = v.as_ref().or(args.get(self.parameter));
            v = Some(
                whole
                    .and_then(|w| w.step(&step))
                    .unwrap_or_else(Val::unknown),
            );
        }
        v.or_else(|| args.get(self.parameter).cloned())
            .unwrap_or_else(Val::unknown)
    }
}

impl Val {
    pub fn of(ty: Ty) -> Val {
        Val {
            ty,
            same: None,
            passes: Passes::default(),
        }
    }

    pub fn unknown() -> Val {
        Val::of(Ty::Unknown)
    }

    pub fn parameter(n: usize) -> Val {
        Val {
            ty: Ty::Unknown,
            same: Some(Slot::Parameter(n)),
            passes: Passes {
                parts: vec![Part {
                    parameter: n,
                    path: Vec::new(),
                }],
                ..Passes::default()
            },
        }
    }

    pub fn number(num: Num) -> Val {
        Val::of(Ty::Number(num))
    }

    pub fn time(clock: Clock) -> Val {
        Val::of(Ty::Time(clock))
    }

    /// A range of two times: if one is an instant, both are.
    pub fn range(start: Val, end: Val) -> Val {
        let clock = match (&start.ty, &end.ty) {
            (Ty::Time(a), Ty::Time(b)) => a.or(*b),
            _ => Clock::Either,
        };
        Val::of(Ty::Range(Box::new([start, end].map(|v| Val {
            ty: Ty::Time(clock),
            same: None,
            passes: v.passes,
        }))))
    }

    pub fn collection(of: Val, ordered: bool) -> Val {
        Val::of(Ty::Collection {
            of: Box::new(of),
            ordered,
            chosen: false,
        })
    }

    pub fn record<const N: usize>(parts: [(&str, Val); N]) -> Val {
        Val::of(Ty::Record {
            parts: parts.map(|(k, v)| (k.to_string(), v)).into(),
            rest: None,
        })
    }

    pub fn passing(mut self, passes: &Passes) -> Val {
        self.passes.add(passes);
        self
    }

    /// The values it is made of.
    fn inner(&self) -> Vec<&Val> {
        match &self.ty {
            Ty::Either(of) => of.iter().collect(),
            Ty::Range(of) => of.iter().collect(),
            Ty::Collection { of, .. } => vec![of],
            Ty::Record { parts, rest } => parts.values().chain(rest.as_deref()).collect(),
            _ => Vec::new(),
        }
    }

    fn inner_mut(&mut self) -> Vec<&mut Val> {
        match &mut self.ty {
            Ty::Either(of) => of.iter_mut().collect(),
            Ty::Range(of) => of.iter_mut().collect(),
            Ty::Collection { of, .. } => vec![of],
            Ty::Record { parts, rest } => parts.values_mut().chain(rest.as_deref_mut()).collect(),
            _ => Vec::new(),
        }
    }

    /// Everything passed on, in its members and parts too.
    pub fn all_passes(&self) -> Passes {
        let mut out = self.passes.clone();
        for v in self.inner() {
            out.add(&v.all_passes());
        }
        out
    }

    /// A member of it, or the part of a name; `None` where it certainly has
    /// none.
    pub fn step(&self, step: &Step) -> Option<Val> {
        let entity = match step {
            Step::Name(_, Some(e)) => Some(e.as_ref()),
            _ => None,
        };
        let inner = match (&self.ty, step) {
            (Ty::Never, _) => return Some(Val::of(Ty::Never)),
            (Ty::Either(of), _) => {
                let mut all = of.iter().filter_map(|v| v.step(step));
                let first = all.next()?;
                all.fold(first, Val::or).passing(&self.passes.within(step))
            }
            (Ty::Unknown, _) => {
                let mut v = Val::unknown();
                v.passes = self.passes.within(step);
                // Read by the name of a property, it is an entity: what led
                // to it is not passed on.
                // Past what is followed, nothing is left out.
                if let Some(e) = entity {
                    if v.passes.past || v.passes.parts.iter().any(Part::past) {
                        v.passes.add(&e.all_passes());
                    } else {
                        v.passes.properties.clear();
                        if v.passes.parts.is_empty() {
                            v.passes = e.all_passes();
                        }
                    }
                }
                return Some(v);
            }
            (Ty::Entity(_), Step::Name(..)) => {
                return Some(entity.cloned().unwrap_or_else(Val::unknown));
            }
            (Ty::Collection { of, .. }, Step::Member) => of.as_ref().clone(),
            (Ty::Range(of), Step::Name(n, _)) if n == "start" => of[0].clone(),
            (Ty::Range(of), Step::Name(n, _)) if n == "end" => of[1].clone(),
            (Ty::Record { parts, rest }, Step::Name(n, _)) => match (parts.get(n), rest) {
                (Some(v), _) => v.clone(),
                (None, Some(rest)) => rest.step(step)?,
                (None, None) => return None,
            },
            _ => return None,
        };
        Some(inner.passing(&self.passes.within(step)))
    }

    /// What a helper gives, read on `on` and given `args`; `now` unless it is
    /// read at another time.
    pub fn given(mut self, on: &Val, args: &[Val], now: bool) -> Val {
        match self.same {
            Some(Slot::Parameter(n)) => {
                return args.get(n).cloned().unwrap_or_else(Val::unknown);
            }
            Some(Slot::This) => {
                return Val {
                    ty: self.ty,
                    ..on.clone()
                };
            }
            Some(Slot::T) if !now => self.same = None,
            _ => {}
        }
        for v in self.inner_mut() {
            let inner = std::mem::replace(v, Val::unknown());
            *v = inner.given(on, args, now);
        }
        let parts = std::mem::take(&mut self.passes.parts);
        if parts.is_empty() {
            return self;
        }
        let unknown = self.ty == Ty::Unknown;
        if unknown && self.passes.properties.is_empty() {
            self.ty = Ty::Never;
        }
        for part in parts {
            let v = part.of(on, args, now);
            let holds = matches!(
                v.ty,
                Ty::Collection { .. } | Ty::Record { .. } | Ty::Range(_)
            );
            if unknown
                || (holds && std::mem::discriminant(&v.ty) == std::mem::discriminant(&self.ty))
            {
                self = self.or(v);
            } else {
                self.passes.add(&v.all_passes());
            }
        }
        self
    }

    /// Of a record or a collection of very many parts within parts, only
    /// what it passes on is kept: a record of two of the last, fifty times
    /// over, would have 2^50 parts.
    pub fn bounded(self) -> Val {
        let mut left = MOST_PARTS;
        if self.count(&mut left) {
            self
        } else {
            self.flat()
        }
    }

    /// As [`Self::bounded`], for what is kept beside a name in every part
    /// read by it.
    pub fn small(self) -> Val {
        let mut left = MOST_PARTS;
        if self.count(&mut left) {
            self
        } else {
            self.flat()
        }
    }

    /// Some part of it, not known which.
    fn somewhere_in(&self) -> Val {
        Val {
            ty: Ty::Unknown,
            same: None,
            passes: self.all_past(),
        }
    }

    /// Everything passed on, in no more than a few parts.
    fn all_past(&self) -> Passes {
        let all = self.all_passes();
        let mut passes = Passes {
            past: true,
            ..Passes::default()
        };
        for (p, marks) in &all.properties {
            passes.property(p, *marks);
        }
        for part in &all.parts {
            passes.past_the_limit(part);
        }
        passes
    }

    /// Whether it has no more parts than are left.
    fn count(&self, left: &mut usize) -> bool {
        if *left == 0 {
            return false;
        }
        *left -= 1;
        self.inner().into_iter().all(|v| v.count(left))
            && self.passes.parts.iter().flat_map(|p| &p.path).all(|s| {
                let Step::Name(_, Some(v)) = s else {
                    return true;
                };
                v.count(left)
            })
    }

    fn flat(self) -> Val {
        let passes = self.all_past();
        let ty = match self.ty {
            Ty::Collection {
                of,
                ordered,
                chosen,
            } => {
                return Val::of(Ty::Collection {
                    of: Box::new(of.flat()),
                    ordered,
                    chosen,
                })
                .passing(&passes);
            }
            Ty::Record { .. } => Ty::any_record(),
            Ty::Range(_) => Ty::any_range(),
            Ty::Either(_) => Ty::Unknown,
            other => other,
        };
        Val {
            ty,
            same: self.same,
            passes,
        }
    }

    /// Every number in it taken to end as a decimal.
    pub fn rounded(&mut self) {
        if let Ty::Number(n) = &mut self.ty {
            n.exact = true;
        }
        self.inner_mut().into_iter().for_each(Val::rounded);
    }

    /// One of two values, not known which: the branches of `if`, the
    /// members of a list, the state of a fold.
    pub fn or(self, other: Val) -> Val {
        let alone = |v: Val| match v.ty {
            Ty::Either(of) if v.passes == Passes::default() => of,
            Ty::Either(of) => of.into_iter().map(|o| o.passing(&v.passes)).collect(),
            Ty::Never => Vec::new(),
            _ => vec![v],
        };
        let mut all = alone(self);
        for b in alone(other) {
            let kind = std::mem::discriminant(&b.ty);
            match all
                .iter_mut()
                .find(|a| std::mem::discriminant(&a.ty) == kind)
            {
                Some(a) => {
                    let one = std::mem::replace(a, Val::of(Ty::Never));
                    *a = one.or_alike(b);
                }
                None => all.push(b),
            }
        }
        match all.len() {
            0 => Val::of(Ty::Never),
            1 => all.remove(0),
            _ => Val::of(Ty::Either(all)),
        }
    }

    /// One of two values of one kind.
    fn or_alike(self, other: Val) -> Val {
        let ty = match (self.ty, other.ty) {
            (Ty::Number(a), Ty::Number(b)) => Ty::Number(a.or(b)),
            (Ty::Time(a), Ty::Time(b)) => Ty::Time(a.or(b)),
            (Ty::Range(a), Ty::Range(b)) => {
                let ([a, c], [b, d]) = (*a, *b);
                Ty::Range(Box::new([a.or(b), c.or(d)]))
            }
            (Ty::Choice(a), Ty::Choice(b)) => Ty::Choice(if a == b { a } else { None }),
            (Ty::Entity(a), Ty::Entity(b)) => Ty::Entity(if a == b { a } else { None }),
            (
                Ty::Collection {
                    of: a,
                    ordered: x,
                    chosen: p,
                },
                Ty::Collection {
                    of: b,
                    ordered: y,
                    chosen: q,
                },
            ) => Ty::Collection {
                of: Box::new(a.or(*b)),
                // Not certainly without an order, if one of them has one.
                ordered: x || y,
                chosen: p || q,
            },
            (
                Ty::Record {
                    parts: mut a,
                    rest: x,
                },
                Ty::Record { parts: b, rest: y },
            ) => {
                // A part only one of them has may be read: it is certainly
                // missing only where neither has it.
                for (k, v) in b {
                    let v = match a.remove(&k) {
                        Some(w) => w.or(v),
                        None => v,
                    };
                    a.insert(k, v);
                }
                let rest = match (x, y) {
                    (Some(x), Some(y)) => Some(Box::new(x.or(*y))),
                    (x, y) => x.or(y),
                };
                Ty::Record { parts: a, rest }
            }
            (a, _) => a,
        };
        Val {
            ty,
            same: self.same.filter(|s| other.same == Some(*s)),
            passes: self.passes,
        }
        .passing(&other.passes)
    }

    /// What a value of a value type is.
    pub fn declared(t: &LinkedType) -> Val {
        let one = Val::of(match t.kind {
            TypeKind::Text => Ty::Text,
            TypeKind::YesNo => Ty::YesNo,
            TypeKind::Date => Ty::Time(Clock::Date),
            TypeKind::Instant => Ty::Time(Clock::Instant),
            TypeKind::Choice => Ty::Choice(t.to.clone()),
            TypeKind::Reference => Ty::Entity(t.to.clone()),
            TypeKind::Range => Ty::any_range(),
            TypeKind::Record => Ty::any_record(),
            TypeKind::Collection => Ty::Collection {
                of: Box::new(Val::unknown()),
                ordered: true,
                chosen: true,
            },
            TypeKind::Number => Ty::Number(Num {
                dim: match (&t.quantity, t.direction) {
                    (Some(q), _) => Dim::Known {
                        quantity: q.clone(),
                        unit: None,
                    },
                    // A helper's number with no direction says nothing of
                    // its unit.
                    (None, None) => Dim::Unknown,
                    (None, Some(_)) => Dim::plain(),
                },
                direction: t.direction,
                exact: true,
                bare_zero: false,
            }),
        });
        if t.many {
            Val::collection(one, false)
        } else {
            one
        }
    }

    /// What it certainly is if what it is read on is an entity: `p.me`, where
    /// the helper `me` gives `this`, is `p`.
    pub fn is(&self) -> Option<Slot> {
        self.same.or_else(|| match self.passes.parts.as_slice() {
            [one] if self.ty == Ty::Unknown => match one.path.last() {
                Some(Step::Name(_, Some(e))) => e.is(),
                _ => None,
            },
            _ => None,
        })
    }

    /// An entity, or a collection of them; or it may be one.
    pub fn holds_entities(&self) -> bool {
        match &self.ty {
            Ty::Entity(_) => true,
            Ty::Either(of) => of.iter().any(Val::holds_entities),
            Ty::Collection { of, .. } => of.holds_entities(),
            _ => false,
        }
    }

    /// The parameter it is read from by the names of entities only: if the
    /// parameter is an entity, so is this.
    pub fn of_parameter(&self) -> Option<usize> {
        match (&self.ty, self.passes.parts.as_slice()) {
            (Ty::Unknown, [one]) if self.passes.properties.is_empty() => one
                .path
                .iter()
                .all(|s| match s {
                    Step::Member => true,
                    Step::Name(_, e) => e.as_deref().is_some_and(Val::holds_entities),
                    Step::Somewhere => false,
                })
                .then_some(one.parameter),
            _ => None,
        }
    }
}

/// A date and an instant are compared freely: a date is read as the start of
/// its day.
impl Clock {
    pub fn or(self, other: Clock) -> Clock {
        if self == other { self } else { Clock::Either }
    }
}

impl Dim {
    pub fn plain() -> Dim {
        Dim::Known {
            quantity: Powers::new(),
            unit: Some(Powers::new()),
        }
    }

    /// A unit as the rule writes it; an unknown code is the error.
    pub fn written(unit: &Powers) -> Result<Dim, String> {
        Ok(match measures(unit)? {
            Measures::Quantity(quantity) => Dim::Known {
                quantity,
                unit: Some(unit.clone()),
            },
            Measures::Nothing => Dim::Nothing(unit.clone()),
        })
    }

    /// `times` is 1 to multiply, -1 to divide.
    pub fn multiplied(&self, other: &Dim, times: i64) -> Dim {
        let plain = Dim::plain();
        let one = |d: &Dim| match d {
            Dim::Zero => Some((Some(Powers::new()), Some(Powers::new()))),
            Dim::Known { quantity, unit } => Some((Some(quantity.clone()), unit.clone())),
            Dim::Nothing(unit) => Some((None, Some(unit.clone()))),
            Dim::Unknown => None,
        };
        // A zero without a unit stays one, however often it is taken.
        match (self, other) {
            (Dim::Zero, d) if *d == plain => return Dim::Zero,
            (d, Dim::Zero) if times > 0 && (*d == plain || *d == Dim::Zero) => return Dim::Zero,
            (d, o) if *o == plain => return d.clone(),
            _ => {}
        }
        let (Some((qa, ua)), Some((qb, ub))) = (one(self), one(other)) else {
            return Dim::Unknown;
        };
        if let (Some(ua), Some(ub)) = (&ua, &ub) {
            return Dim::written(&multiplied(ua, ub, times)).unwrap_or(Dim::Unknown);
        }
        match (qa, qb) {
            (Some(a), Some(b)) => Dim::Known {
                quantity: multiplied(&a, &b, times),
                unit: None,
            },
            _ => Dim::Unknown,
        }
    }

    /// The unit of two numbers that must have the same one; `None` where
    /// theirs certainly differ (CALC-24).
    pub fn same(&self, other: &Dim) -> Option<Dim> {
        match (self, other) {
            (Dim::Unknown | Dim::Zero, d) | (d, Dim::Unknown | Dim::Zero) => Some(d.clone()),
            (Dim::Nothing(a), Dim::Nothing(b)) => (a == b).then(|| self.clone()),
            (Dim::Nothing(_), Dim::Known { unit, .. }) => unit.is_none().then(|| self.clone()),
            (Dim::Known { unit, .. }, Dim::Nothing(_)) => unit.is_none().then(|| other.clone()),
            (
                Dim::Known {
                    quantity: a,
                    unit: u,
                },
                Dim::Known {
                    quantity: b,
                    unit: v,
                },
            ) => {
                if a != b || (u.is_some() && v.is_some() && u != v) {
                    return None;
                }
                Some(Dim::Known {
                    quantity: a.clone(),
                    unit: u.clone().or_else(|| v.clone()),
                })
            }
        }
    }
}

impl Num {
    pub fn plain() -> Num {
        Num::with(Dim::plain())
    }

    pub fn with(dim: Dim) -> Num {
        Num {
            dim,
            direction: None,
            exact: true,
            bare_zero: false,
        }
    }

    /// One of two numbers: of the unit of both, where theirs is the same, and
    /// otherwise not known — which of them it is may hang on what it is used
    /// with.
    fn or(self, other: Num) -> Num {
        let dim = match (self.dim, other.dim) {
            (
                Dim::Known {
                    quantity: a,
                    unit: u,
                },
                Dim::Known {
                    quantity: b,
                    unit: v,
                },
            ) if a == b => Dim::Known {
                quantity: a,
                unit: u.filter(|u| v.as_ref() == Some(u)),
            },
            (a, b) if a == b => a,
            _ => Dim::Unknown,
        };
        Num {
            dim,
            direction: self.direction.filter(|d| other.direction == Some(*d)),
            exact: self.exact && other.exact,
            bare_zero: self.bare_zero || other.bare_zero,
        }
    }
}

impl Ty {
    pub fn any_record() -> Ty {
        Ty::Record {
            parts: BTreeMap::new(),
            rest: Some(Box::new(Val::unknown())),
        }
    }

    pub fn any_range() -> Ty {
        Ty::Range(Box::new([
            Val::time(Clock::Either),
            Val::time(Clock::Either),
        ]))
    }

    /// For a finding: "a number", "a text".
    pub fn word(&self) -> &'static str {
        match self {
            Ty::Unknown | Ty::Either(_) => "a value not known yet",
            Ty::Never => "no value",
            Ty::Number(_) => "a number",
            Ty::Text => "a text",
            Ty::YesNo => "yes or no",
            Ty::Time(Clock::Date) => "a date",
            Ty::Time(Clock::Instant) => "an instant",
            Ty::Time(Clock::Either) => "a time",
            Ty::Choice(_) => "a choice",
            Ty::Entity(_) => "an entity",
            Ty::Range(_) => "a range",
            Ty::Collection { .. } => "a collection",
            Ty::Record { .. } => "a record",
            Ty::Action => "the action",
            Ty::ActionKind => "a kind of action",
            Ty::Contributions => "the contributions",
        }
    }

    /// Known only when computed, or no value: nothing is certainly wrong.
    pub fn open(&self) -> bool {
        matches!(self, Ty::Unknown | Ty::Never | Ty::Either(_))
    }
}
