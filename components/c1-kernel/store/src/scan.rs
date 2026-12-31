//! **Door 3 — scan one property** (D-48, D-364; F-16): every entity with
//! its facts in force for one property at *T*, as known at *R*, optionally
//! only those whose value a filter lets through. The evaluator's door: the
//! kernel filters, the evaluator joins and computes (D-155).
//!
//! **Values are compared as written, with no conversion**: a number only
//! with a number of the same unit, a text with its language, an instant by
//! the moment it names. A redacted value is not known, so no filter lets it
//! through; with no filter it comes marked redacted.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::ops::Bound;

use kernel_form::{Action, Id, TYPE_PROPERTY, Time, Value};
use kernel_index::{Match, Row, Typed};
use shared::written;

use crate::reading::{Frames, Plus};
use crate::{AsOf, Error, Holding, Kernel, damaged};

/// Which values a scan gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Filter {
    /// Equal to a value.
    Equal(Value),
    /// Equal to one of a set.
    OneOf(Vec<Value>),
    /// Between two bounds, each with or without its own value, or open on
    /// one side: numbers in the same unit, dates, or instants.
    Range(Bound<Value>, Bound<Value>),
    /// A value is there, whatever it is.
    Present,
    /// A text that matches at least as well as this, as search does; the
    /// property need not be marked `searchable`.
    Text(String, Match),
}

/// One scan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scan {
    pub property: String,
    pub t: Time,
    pub r: AsOf,
    pub filter: Option<Filter>,
}

/// How two values compare as written; `None` if they are not of one kind
/// with an order — numbers of one unit, dates, instants.
fn order(a: &Value, b: &Value) -> Option<Ordering> {
    match (a, b) {
        (Value::Number { number: a, unit: u }, Value::Number { number: b, unit: w }) if u == w => {
            written::compare_numbers(a, b)
        }
        (Value::Date(a), Value::Date(b)) => {
            Some(written::date_days(a)?.cmp(&written::date_days(b)?))
        }
        (Value::Instant(a), Value::Instant(b)) => {
            Some(written::instant_seconds(a)?.cmp(&written::instant_seconds(b)?))
        }
        _ => None,
    }
}

fn equal(a: &Value, b: &Value) -> bool {
    a == b || order(a, b) == Some(Ordering::Equal)
}

impl Filter {
    /// A filter that can let nothing through by mistake is refused: a range
    /// with no bound, of values with no order, or of two kinds or units.
    fn check(&self) -> Result<(), Error> {
        let Filter::Range(from, to) = self else {
            return Ok(());
        };
        let value = |b: &Bound<Value>| match b {
            Bound::Included(v) | Bound::Excluded(v) => Some(v.clone()),
            Bound::Unbounded => None,
        };
        let (low, high) = (value(from), value(to));
        let sound = match (&low, &high) {
            (Some(a), Some(b)) => order(a, b).is_some(),
            (Some(v), None) | (None, Some(v)) => order(v, v).is_some(),
            (None, None) => false,
        };
        if sound { Ok(()) } else { Err(Error::NotARange) }
    }

    fn lets(&self, v: &Value) -> bool {
        match self {
            Filter::Equal(x) => equal(v, x),
            Filter::OneOf(xs) => xs.iter().any(|x| equal(v, x)),
            Filter::Range(from, to) => {
                let above = |b: &Value, or_equal: bool| match order(v, b) {
                    Some(Ordering::Greater) => true,
                    Some(Ordering::Equal) => or_equal,
                    _ => false,
                };
                let below = |b: &Value, or_equal: bool| match order(v, b) {
                    Some(Ordering::Less) => true,
                    Some(Ordering::Equal) => or_equal,
                    _ => false,
                };
                (match from {
                    Bound::Included(b) => above(b, true),
                    Bound::Excluded(b) => above(b, false),
                    Bound::Unbounded => true,
                }) && match to {
                    Bound::Included(b) => below(b, true),
                    Bound::Excluded(b) => below(b, false),
                    Bound::Unbounded => true,
                }
            }
            Filter::Present => true,
            Filter::Text(asked, weakest) => match v {
                Value::Text { text, .. } => {
                    kernel_index::matches(text, asked).is_some_and(|m| m <= *weakest)
                }
                _ => false,
            },
        }
    }
}

impl Kernel {
    /// **Door 3.** The entities in order of their identifier, each with its
    /// facts in force that the filter lets through, with their provenance;
    /// an entity with none is left out.
    pub fn with_property(
        &self,
        scan: &Scan,
        plus: Option<&Action>,
    ) -> Result<Vec<(Id, Vec<Holding>)>, Error> {
        self.scanned(scan, None, plus)
    }

    /// **Door 3, of concepts** (F-97): the entities whose type in force names
    /// one of `concepts`, in the order of their identifiers, each with every
    /// type in force of it — what a scan of the property *type* gives, those
    /// of no such concept left out. **They are not read, so what else is
    /// recorded costs nothing**. One whose type is not known, or not to be
    /// read, may be of any of them, and is given. One whose value does not
    /// say what the indexes took from it is damaged: whoever asks for what it
    /// was is refused, as at door 10 (F-21).
    pub fn of_concepts(
        &self,
        concepts: &[String],
        t: &Time,
        r: AsOf,
        plus: Option<&Action>,
    ) -> Result<Vec<(Id, Vec<Holding>)>, Error> {
        let scan = Scan {
            property: TYPE_PROPERTY.to_owned(),
            t: t.clone(),
            r,
            filter: None,
        };
        self.scanned(&scan, Some(concepts), plus)
    }

    fn scanned(
        &self,
        scan: &Scan,
        concepts: Option<&[String]>,
        plus: Option<&Action>,
    ) -> Result<Vec<(Id, Vec<Holding>)>, Error> {
        self.ready_at(scan.r)?;
        let plus = self.plus(plus)?;
        let plus = plus.as_ref();
        if let Some(f) = &scan.filter {
            f.check()?;
        }
        let many = self.many(&scan.property)?;
        let mut frames = Frames::new(self);
        let mut out = Vec::new();
        let mut failed = None;
        let mut added: BTreeMap<Id, Vec<Row>> = BTreeMap::new();
        for (entity, row) in plus.map_or_else(Vec::new, |p| p.rows(&scan.property, None)) {
            added.entry(entity).or_default().push(row);
        }
        // `said`: the concept the indexes took from each of the first rows.
        let mut entity = |entity: Id, rows: Vec<Row>, said: &[Option<String>]| {
            let mut held = Vec::new();
            for (i, redacted) in self.in_force(&rows, &scan.t, scan.r, many) {
                let row = &rows[i];
                let holding = match &scan.filter {
                    Some(_) if redacted => continue,
                    None => self.holding(row, redacted, &mut frames, plus),
                    // The value first: the provenance only of what is given.
                    Some(f) => match value_in(row, &mut frames, plus) {
                        Ok(v) if !f.lets(&v) => continue,
                        Ok(_) => self.holding(row, redacted, &mut frames, plus),
                        Err(e) => Err(e),
                    },
                };
                let said = said.get(i).and_then(Option::as_ref);
                let sound = |h: &Holding| match (said, &h.fact.value) {
                    (Some(said), Some(Value::Choice(c))) => said == c,
                    (Some(_), Some(_)) => false,
                    _ => true,
                };
                match holding {
                    Ok(h) if !sound(&h) => {
                        failed = Some(damaged(row.position, &row.fact.id));
                        return false;
                    }
                    Ok(h) => held.push(h),
                    Err(e) => {
                        failed = Some(e);
                        return false;
                    }
                }
            }
            let of = |h: &Holding| match (concepts, &h.fact.value) {
                (Some(of), Some(Value::Choice(c))) => of.contains(c),
                _ => true,
            };
            if held.iter().any(of) {
                out.push((entity, held));
            }
            true
        };
        let mut whole = true;
        match concepts {
            // Of what is withheld the indexes may still say what it was.
            Some(of) if self.withheld.is_empty() => {
                let mut typed = |e: Id, held: Vec<Typed>, more: Option<Vec<Row>>| {
                    let of = held.into_iter().map(|t| (t.row, t.concept));
                    let (mut rows, said): (Vec<Row>, Vec<_>) = of.unzip();
                    rows.extend(more.into_iter().flatten());
                    whole = entity(e, rows, &said);
                    whole
                };
                let asked = self.index.each_of(of, |e, held| {
                    let more = added.remove(&e);
                    typed(e, held, more)
                });
                asked.map_err(Error::Index)?;
                // Of another concept so far, or new.
                let others: Vec<Id> = added.keys().cloned().collect();
                let asked = self.index.types_of(&others, |e, held| {
                    let more = added.remove(&e);
                    typed(e, held, more)
                });
                asked.map_err(Error::Index)?;
            }
            _ => {
                let asked = self.index.each_with(&scan.property, |e, mut rows| {
                    rows.extend(added.remove(&e).into_iter().flatten());
                    whole = entity(e, rows, &[]);
                    whole
                });
                asked.map_err(Error::Index)?;
            }
        }
        // What only the action speaks of.
        for (e, rows) in added {
            whole = whole && entity(e, rows, &[]);
        }
        if let Some(e) = failed {
            return Err(e);
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(out)
    }
}

/// The value of a row in force, of the action not yet recorded or not.
fn value_in(row: &Row, frames: &mut Frames<'_>, plus: Option<&Plus<'_>>) -> Result<Value, Error> {
    match (plus, &row.fact.value) {
        (Some(p), Some(v)) if p.position == row.position => Ok(v.clone()),
        _ => frames.value(row.position, &row.fact.id),
    }
}
