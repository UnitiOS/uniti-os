//! The facts a formula reads, from the kernel, at one point of knowledge —
//! each question asked once for one answer, or for all of one request.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use evaluator_value::{Number, Range, Reason, Time, Unit};
use kernel::{Action, AsOf, Holding, Id, Kernel, door_2, door_3, door_4};

use crate::operations::{asked, record};
use crate::value::{Computed, Value, not, wrong};

/// The basic property *type*, owned by the form (FACT-7).
pub const TYPE: &str = "standard/type";

/// A type in force of an entity, with what breaks a tie (`form/06` §2.6).
#[derive(Clone, Debug)]
pub struct TypeFact {
    pub concept: Rc<str>,
    /// When it is valid from, when it was recorded: in seconds.
    valid: i64,
    recorded: i64,
}

type Types = Rc<BTreeMap<Id, Vec<TypeFact>>>;

/// The properties whose values were read, by the entity they are of.
pub type Read = BTreeMap<Id, BTreeSet<String>>;

/// Computed properties, each with how deep that went.
type Results = HashMap<(String, Id, Time), (Value, usize)>;

/// The entities of a concept at a time, by the tie-breaker.
type Of = HashMap<(String, Time), Rc<Vec<Id>>>;

type Kept<T> = RefCell<HashMap<(Id, String, Time), T>>;

/// What is known at one point: what is recorded up to *R*, with, for a
/// check, the action being checked.
pub struct Facts<'a> {
    kernel: &'a Kernel,
    r: AsOf,
    plus: Option<&'a Action>,
    zone: i64,
    holds: Kept<Rc<Vec<Holding>>>,
    /// Every entity with a type, at a time.
    every: RefCell<HashMap<Time, Types>>,
    pub of: RefCell<Of>,
    /// What was read as a history, or computed.
    noted: RefCell<Read>,
    /// Computed properties without parameters, worked out, each with how deep
    /// that went: what is asked first never moves the limit (F-39).
    pub results: RefCell<Results>,
}

impl<'a> Facts<'a> {
    pub fn new(kernel: &'a Kernel, r: AsOf, plus: Option<&'a Action>, zone: i64) -> Facts<'a> {
        Facts {
            kernel,
            r,
            plus,
            zone,
            holds: RefCell::default(),
            every: RefCell::default(),
            of: RefCell::default(),
            noted: RefCell::default(),
            results: RefCell::default(),
        }
    }

    /// The facts in force for a property of an entity at `t`, by valid time,
    /// then the order in which they were recorded.
    pub fn holds(&self, entity: &Id, property: &str, t: &Time) -> Computed<Rc<Vec<Holding>>> {
        let key = (entity.clone(), property.to_owned(), t.clone());
        if let Some(found) = self.holds.borrow().get(&key) {
            return Ok(found.clone());
        }
        let ask = door_2::Ask {
            entity: entity.clone(),
            property: property.to_owned(),
            t: asked(t, false),
            r: self.r,
        };
        let mut found = door_2::holds(self.kernel, &[ask], self.plus)?;
        let found = Rc::new(found.pop().unwrap_or_default());
        self.holds.borrow_mut().insert(key, found.clone());
        Ok(found)
    }

    /// Every property asked for so far, recorded or computed, but the types:
    /// whether it was shown, compared, or only counted, and also where it has
    /// no value, which may be what is told.
    pub fn read(&self) -> Read {
        let mut out = self.noted.borrow().clone();
        for (entity, property, _) in self.holds.borrow().keys() {
            if property != TYPE {
                let of = out.entry(entity.clone()).or_default();
                of.insert(property.clone());
            }
        }
        out
    }

    /// One read otherwise than by [`Facts::holds`].
    pub fn note(&self, entity: &Id, property: &str) {
        let mut noted = self.noted.borrow_mut();
        let of = noted.entry(entity.clone()).or_default();
        of.insert(property.to_owned());
    }

    fn type_fact(&self, h: &Holding) -> Computed<TypeFact> {
        let Some(kernel::Value::Choice(concept)) = &h.fact.value else {
            return wrong(format!(
                "a type of {} names no concept",
                h.fact.entity.as_str()
            ));
        };
        let recorded = shared::written::instant_seconds(&h.action.recorded);
        Ok(TypeFact {
            concept: concept.as_str().into(),
            valid: h.fact.valid.seconds(self.zone).unwrap_or(i64::MIN),
            recorded: recorded.unwrap_or(i64::MIN),
        })
    }

    /// The types of an entity at `t`, the earliest first.
    pub fn types(&self, entity: &Id, t: &Time) -> Computed<Vec<TypeFact>> {
        if let Some(every) = self.every.borrow().get(t) {
            return Ok(every.get(entity).cloned().unwrap_or_default());
        }
        let held = self.holds(entity, TYPE, t)?;
        held.iter().map(|h| self.type_fact(h)).collect()
    }

    /// Every entity with a type at `t`.
    pub fn every(&self, t: &Time) -> Computed<Types> {
        if let Some(found) = self.every.borrow().get(t) {
            return Ok(found.clone());
        }
        let scan = door_3::Scan {
            property: TYPE.to_owned(),
            t: asked(t, false),
            r: self.r,
            filter: None,
        };
        let mut out = BTreeMap::new();
        for (entity, held) in door_3::scan(self.kernel, &scan, self.plus)? {
            let types = held.iter().map(|h| self.type_fact(h));
            out.insert(entity, types.collect::<Computed<Vec<_>>>()?);
        }
        let out = Rc::new(out);
        self.every.borrow_mut().insert(t.clone(), out.clone());
        Ok(out)
    }

    /// Where an entity stands when nothing else orders it (`form/06` §2.6):
    /// its earliest type, when that was recorded, its identifier.
    pub fn tie(&self, entity: &Id, t: &Time) -> Computed<(i64, i64, Id)> {
        match self.types(entity, t)?.first() {
            Some(f) => Ok((f.valid, f.recorded, entity.clone())),
            None => not(
                Reason::UndefinedOrder,
                format!(
                    "{} has no type at {t}, so no place in the order",
                    entity.as_str()
                ),
            ),
        }
    }

    /// `history(x.s, in: r)`: each value with the time it held, cut to the
    /// range.
    pub fn history(
        &self,
        entity: &Id,
        property: &str,
        range: &Range,
        many: bool,
    ) -> Computed<Value> {
        let (from, until) = (asked(range.start(), false), asked(range.end(), true));
        let periods = door_4::history(
            self.kernel,
            entity,
            property,
            &from,
            &until,
            self.r,
            self.plus,
        )?;
        self.note(entity, property);
        // The range as it was asked, at its two ends.
        let mut points = vec![range.start().clone()];
        for p in periods.iter().skip(1) {
            points.push(time(&p.from)?);
        }
        points.push(range.end().clone());
        // All dates, or all instants.
        if points.iter().any(|t| matches!(t, Time::Instant(_))) {
            points = points.iter().map(|t| t.to_instant(self.zone)).collect();
        }
        // Each fact in force, from which point, up to which.
        let mut found: Vec<(&Holding, usize, usize)> = Vec::new();
        for (n, p) in periods.iter().enumerate() {
            for h in &p.holding {
                let same = |f: &&mut (&Holding, usize, usize)| f.0.fact.id == h.fact.id && f.2 == n;
                match found.iter_mut().find(same) {
                    Some(f) => f.2 = n + 1,
                    None => found.push((h, n, n + 1)),
                }
            }
        }
        let records = found.into_iter().map(|(h, a, b)| {
            let held = Range::new(&points[a], &points[b], self.zone)?;
            Ok(record(vec![
                ("value", value(h)?),
                ("range", Value::Range(held)),
            ]))
        });
        Ok(Value::collection(records.collect::<Computed<_>>()?, !many))
    }
}

/// The value of a fact in force. One redacted cannot be used (`form/01`
/// §2.5, step 4).
pub fn value(h: &Holding) -> Computed<Value> {
    if h.redacted {
        let why = format!("the value of {} was redacted", h.fact.property);
        return not(Reason::Redacted, why);
    }
    match &h.fact.value {
        Some(v) => read(v),
        None => wrong(format!("a fact of {} has no value", h.fact.property)),
    }
}

/// A time as the kernel gives it.
pub fn time(t: &kernel::Time) -> Computed<Time> {
    match Time::read(t.as_str()) {
        Some(t) => Ok(t),
        None => wrong(format!("{:?} is not a time", t.as_str())),
    }
}

/// A value as a fact holds it.
pub(crate) fn read(v: &kernel::Value) -> Computed<Value> {
    use kernel::Value as K;
    Ok(match v {
        K::Text { text, lang } => Value::Text {
            text: text.as_str().into(),
            lang: lang.as_deref().map(Into::into),
        },
        K::Number { number, unit } => {
            // How a fact writes a unit is decided before the write gate
            // checks one (F-19, point 6); until then, as it is shown.
            let of = match unit {
                Some(u) => Unit::read(u),
                None => Some(Unit::None),
            };
            let Some(of) = of else {
                return wrong(format!("{unit:?} is not a unit"));
            };
            match Number::read(number, of)? {
                Some(n) => Value::Number(n),
                None => return wrong(format!("{number:?} is not a number")),
            }
        }
        K::YesNo(x) => Value::YesNo(*x),
        K::Date(s) | K::Instant(s) => match Time::read(s) {
            Some(t) => Value::Time(t),
            None => return wrong(format!("{s:?} is not a time")),
        },
        K::Choice(c) => Value::Choice(c.as_str().into()),
        K::Reference(id) => Value::Entity(id.clone()),
    })
}
