//! What is known of a value of a formula before it is computed: its type,
//! the unit and direction of a number, and the properties whose value it
//! passes on unchanged (`computed.1`, `computed.2`). What is not known —
//! a helper's parameter — is [`Ty::Unknown`], and is never held against the
//! author: only what is certainly wrong is refused.

use crate::set::{Address, LinkedType};
use crate::units::{Measures, measures, multiplied};
use model_store_ir::{Direction, Powers, TypeKind};
use std::collections::{BTreeMap, BTreeSet};

/// How many parts within parts of one value are followed.
const MOST_PARTS: usize = 256;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Val {
    pub ty: Ty,
    pub passes: BTreeSet<Pass>,
}

/// A value passed on unchanged.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Pass {
    Property(Address),
    /// What a helper is given as its parameter of this place.
    Parameter(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Ty {
    /// Anything: known only when computed.
    Unknown,
    /// No value at all: `not_computable`, a member of `[]`.
    Never,
    Number(Num),
    Text,
    YesNo,
    Time(Clock),
    /// With its list, where known.
    Choice(Option<Address>),
    /// With its concept, where known.
    Entity(Option<Address>),
    Range(Clock),
    Collection {
        of: Box<Val>,
        ordered: bool,
        /// Its members were chosen by a condition.
        chosen: bool,
    },
    /// Its parts, where known.
    Record(Option<BTreeMap<String, Val>>),
    Action,
    /// A kind of action, as `this_action.kind` names it.
    ActionKind,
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

impl Val {
    pub fn of(ty: Ty) -> Val {
        Val {
            ty,
            passes: BTreeSet::new(),
        }
    }

    pub fn unknown() -> Val {
        Val::of(Ty::Unknown)
    }

    pub fn number(num: Num) -> Val {
        Val::of(Ty::Number(num))
    }

    pub fn collection(of: Val, ordered: bool) -> Val {
        Val::of(Ty::Collection {
            of: Box::new(of),
            ordered,
            chosen: false,
        })
    }

    /// Every property passed on, in its members and parts too.
    pub fn all_passes(&self) -> BTreeSet<Pass> {
        let mut out = self.passes.clone();
        match &self.ty {
            Ty::Collection { of, .. } => out.extend(of.all_passes()),
            Ty::Record(Some(parts)) => out.extend(parts.values().flat_map(Val::all_passes)),
            _ => {}
        }
        out
    }

    /// The parameters of a helper replaced by what it is given.
    pub fn given(mut self, args: &[Val]) -> Val {
        let mut passes = BTreeSet::new();
        for p in std::mem::take(&mut self.passes) {
            match p {
                Pass::Parameter(n) => {
                    passes.extend(args.get(n).map(Val::all_passes).unwrap_or_default());
                }
                p => {
                    passes.insert(p);
                }
            }
        }
        self.passes = passes;
        match &mut self.ty {
            Ty::Collection { of, .. } => {
                let inner = std::mem::replace(of.as_mut(), Val::unknown());
                **of = inner.given(args);
            }
            Ty::Record(Some(parts)) => {
                for v in parts.values_mut() {
                    let inner = std::mem::replace(v, Val::unknown());
                    *v = inner.given(args);
                }
            }
            _ => {}
        }
        self
    }

    /// Of a record or a collection of very many parts within parts, only
    /// what it passes on is kept: a record of two of the last, fifty times
    /// over, would have 2^50 parts.
    pub fn bounded(self) -> Val {
        let mut left = MOST_PARTS;
        if self.count(&mut left) {
            return self;
        }
        Val {
            passes: self.all_passes(),
            ty: match self.ty {
                Ty::Record(_) => Ty::Record(None),
                _ => Ty::Unknown,
            },
        }
    }

    /// Whether it has no more parts than are left.
    fn count(&self, left: &mut usize) -> bool {
        if *left == 0 {
            return false;
        }
        *left -= 1;
        match &self.ty {
            Ty::Collection { of, .. } => of.count(left),
            Ty::Record(Some(parts)) => parts.values().all(|v| v.count(left)),
            _ => true,
        }
    }

    /// Every number in it taken to end as a decimal.
    pub fn rounded(&mut self) {
        match &mut self.ty {
            Ty::Number(n) => n.exact = true,
            Ty::Collection { of, .. } => of.rounded(),
            Ty::Record(Some(parts)) => parts.values_mut().for_each(Val::rounded),
            _ => {}
        }
    }

    /// One of two values, not known which: the branches of `if`, the
    /// members of a list, the state of a fold.
    pub fn or(self, other: Val) -> Val {
        let passes = self.passes.union(&other.passes).cloned().collect();
        let ty = match (self.ty, other.ty) {
            (Ty::Never, x) | (x, Ty::Never) => x,
            (Ty::Number(a), Ty::Number(b)) => Ty::Number(a.or(b)),
            (Ty::Time(a), Ty::Time(b)) => Ty::Time(a.or(b)),
            (Ty::Range(a), Ty::Range(b)) => Ty::Range(a.or(b)),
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
            (Ty::Record(Some(a)), Ty::Record(Some(mut b))) if a.keys().eq(b.keys()) => {
                Ty::Record(Some(
                    a.into_iter()
                        .map(|(k, v)| {
                            let w = b.remove(&k).unwrap_or_else(Val::unknown);
                            (k, v.or(w))
                        })
                        .collect(),
                ))
            }
            (Ty::Record(_), Ty::Record(_)) => Ty::Record(None),
            (a, b) if a == b => a,
            _ => Ty::Unknown,
        };
        Val { ty, passes }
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
            TypeKind::Range => Ty::Range(Clock::Either),
            TypeKind::Record => Ty::Record(None),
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
        if *other == plain {
            return match self {
                Dim::Zero => plain,
                d => d.clone(),
            };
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

    fn or(self, other: Num) -> Num {
        Num {
            dim: match (&self.dim, &other.dim) {
                (Dim::Unknown, _) | (_, Dim::Unknown) => Dim::Unknown,
                (a, b) => a.same(b).unwrap_or(Dim::Unknown),
            },
            direction: if self.direction == other.direction {
                self.direction
            } else {
                None
            },
            exact: self.exact && other.exact,
            bare_zero: self.bare_zero || other.bare_zero,
        }
    }
}

impl Ty {
    /// For a finding: "a number", "a text".
    pub fn word(&self) -> &'static str {
        match self {
            Ty::Unknown => "a value not known yet",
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
            Ty::Record(_) => "a record",
            Ty::Action => "the action",
            Ty::ActionKind => "a kind of action",
        }
    }

    /// Known only when computed, or no value: nothing is certainly wrong.
    pub fn open(&self) -> bool {
        matches!(self, Ty::Unknown | Ty::Never)
    }
}
