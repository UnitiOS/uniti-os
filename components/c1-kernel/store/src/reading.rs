//! **The doors that read facts** — 2, 4, 5, 10 —, all by the one question
//! of reading at two times (D-45, `kernel-read`), over the per-entity index:
//! the facts of one entity and property, then the standard's steps. Every
//! fact in force comes with its provenance (CALC-44) and, unless redacted,
//! its value. Whether a property holds one value or many comes from the
//! register (D-46), never from the asker.
//!
//! **"Plus this action"** (D-104): doors 2 – 5 and 10 may be asked as if one action,
//! not recorded, followed the last one — a layer for one question, nothing
//! kept. Its facts are read by the same steps, from the action itself.

use std::collections::HashMap;

use kernel_form::{Action, Fact, Id, Time, Use, Value};
use kernel_index::{Framing, Row};
use kernel_read::{AsOf, Entry, Question, holds};
use kernel_values::Getting;

use crate::{Error, Kernel, damaged, value_of, words_back};

/// One question of door 2: which facts hold for `property` of `entity`, at
/// valid time `t`, as known at `r`?
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub entity: Id,
    pub property: String,
    pub t: Time,
    pub r: AsOf,
}

/// A fact in force, with its provenance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holding {
    /// The fact; its value put back, `None` when redacted.
    pub fact: Fact,
    /// The value was redacted: the fact stays in force, its value is not
    /// given (D-55, D-231).
    pub redacted: bool,
    /// Its action's place in the order.
    pub position: u64,
    /// Its action — actor, recorded time, source, name, reason, and the
    /// rest —, without its facts.
    pub action: Action,
}

/// From `from` on, until the next period, these facts hold (door 4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Period {
    pub from: Time,
    pub holding: Vec<Holding>,
}

/// Whatever was ever recorded: past a break of the chain it is not known.
const LATEST: AsOf = AsOf::Position(u64::MAX);

/// The rows in force, by their place in `rows`, and whether each is
/// redacted.
pub(crate) type InForce = Vec<(usize, bool)>;

/// What one question reads of the values and the actions, each action once;
/// the store and the indexes are asked with one writing for all of them.
pub(crate) struct Frames<'a> {
    kernel: &'a Kernel,
    of: HashMap<u64, Action>,
    values: Option<Getting<'a>>,
    frames: Option<Framing<'a>>,
}

impl<'a> Frames<'a> {
    pub(crate) fn new(kernel: &'a Kernel) -> Frames<'a> {
        Frames {
            kernel,
            of: HashMap::new(),
            values: None,
            frames: None,
        }
    }

    fn values(&mut self) -> Result<&mut Getting<'a>, Error> {
        let values = match self.values.take() {
            Some(values) => values,
            None => self.kernel.values.getting()?,
        };
        Ok(self.values.insert(values))
    }

    /// The value of a fact recorded.
    pub(crate) fn value(&mut self, position: u64, fact: &Id) -> Result<Value, Error> {
        value_of(self.values()?, fact)?.ok_or_else(|| damaged(position, fact))
    }

    /// The action at `position`, with its words, without its facts and what
    /// it proposes.
    fn provenance(&mut self, position: u64) -> Result<Action, Error> {
        if let Some(a) = self.of.get(&position) {
            return Ok(a.clone());
        }
        let framing = match self.frames.take() {
            Some(framing) => framing,
            None => self.kernel.index.framing().map_err(Error::Index)?,
        };
        let found = self.frames.insert(framing).frame(position);
        let missing = || Error::ValueMissing {
            position,
            key: "the action's frame".to_owned(),
        };
        let mut a = found.map_err(Error::Index)?.ok_or_else(missing)?;
        words_back(self.values()?, position, &mut a)?;
        self.of.insert(position, a.clone());
        Ok(a)
    }
}

/// What one question reads beside what is recorded: an action not yet
/// recorded, as if it followed the last one.
pub(crate) struct Plus<'a> {
    pub action: &'a Action,
    /// The action without its facts and what it proposes: what each of its
    /// facts is given with.
    frame: Action,
    pub position: u64,
    pub recorded: i64,
}

impl Plus<'_> {
    /// Its facts of one property, as the index would give them.
    pub(crate) fn rows(&self, property: &str, entity: Option<&Id>) -> Vec<(Id, Row)> {
        let facts = self.action.facts.iter().enumerate();
        facts
            .filter(|(_, f)| f.property == property && entity.is_none_or(|e| *e == f.entity))
            .map(|(place, f)| {
                let row = Row {
                    fact: f.clone(),
                    position: self.position,
                    recorded: self.recorded,
                    place,
                };
                (f.entity.clone(), row)
            })
            .collect()
    }
}

impl Kernel {
    /// Whether a property may have many values at once, as registered.
    pub fn many(&self, property: &str) -> Result<bool, Error> {
        self.values
            .many(property)?
            .ok_or_else(|| Error::Unregistered(property.to_owned()))
    }

    pub(crate) fn rows(&self, entity: &Id, property: &str) -> Result<Vec<Row>, Error> {
        self.index.facts(entity, property).map_err(Error::Index)
    }

    fn rows_with(
        &self,
        plus: Option<&Plus<'_>>,
        entity: &Id,
        property: &str,
    ) -> Result<Vec<Row>, Error> {
        let mut rows = self.rows(entity, property)?;
        if let Some(p) = plus {
            rows.extend(p.rows(property, Some(entity)).into_iter().map(|r| r.1));
        }
        Ok(rows)
    }

    /// The layer of one question; `None` without an action. An action whose
    /// recorded time cannot be read is no action.
    pub(crate) fn plus<'a>(&self, action: Option<&'a Action>) -> Result<Option<Plus<'a>>, Error> {
        let Some(action) = action else {
            return Ok(None);
        };
        let recorded = shared::written::instant_seconds(&action.recorded)
            .ok_or_else(|| Error::NotATime(action.recorded.clone()))?;
        let mut frame = action.clone();
        (frame.facts, frame.proposed) = (Vec::new(), None);
        Ok(Some(Plus {
            action,
            frame,
            position: self.indexed + 1,
            recorded,
        }))
    }

    /// The standard's steps over the rows of one entity and property; a value
    /// withheld is given as redacted.
    pub(crate) fn in_force(&self, rows: &[Row], t: &Time, r: AsOf, many: bool) -> InForce {
        let entries: Vec<Entry<'_>> = rows
            .iter()
            .map(|row| Entry {
                fact: &row.fact,
                position: row.position,
                recorded: row.recorded,
                index: row.place,
            })
            .collect();
        let q = Question {
            t,
            r,
            many,
            zone: self.zone_seconds,
        };
        let place: HashMap<(u64, usize), usize> = rows
            .iter()
            .enumerate()
            .map(|(i, row)| ((row.position, row.place), i))
            .collect();
        holds(&entries, &q)
            .iter()
            .filter_map(|h| {
                let i = place.get(&(h.entry.position, h.entry.index))?;
                let redacted = h.redacted || self.withheld(&rows[*i].fact.id);
                Some((*i, redacted))
            })
            .collect()
    }

    pub(crate) fn holding(
        &self,
        row: &Row,
        redacted: bool,
        frames: &mut Frames<'_>,
        plus: Option<&Plus<'_>>,
    ) -> Result<Holding, Error> {
        let added = plus.filter(|p| p.position == row.position);
        let mut fact = row.fact.clone();
        if redacted {
            fact.value = None;
        } else if fact.kind.has_value() && added.is_none() {
            fact.value = Some(frames.value(row.position, &fact.id)?);
        }
        let action = match added {
            Some(p) => p.frame.clone(),
            None => frames.provenance(row.position)?,
        };
        Ok(Holding {
            fact,
            redacted,
            position: row.position,
            action,
        })
    }

    fn answer(
        &self,
        rows: &[Row],
        t: &Time,
        r: AsOf,
        many: bool,
        frames: &mut Frames<'_>,
        plus: Option<&Plus<'_>>,
    ) -> Result<Vec<Holding>, Error> {
        self.in_force(rows, t, r, many)
            .into_iter()
            .map(|(i, redacted)| self.holding(&rows[i], redacted, frames, plus))
            .collect()
    }

    /// **Door 2 — facts that hold**, for many questions at once: one answer
    /// per question, in the same order (D-45, D-48).
    pub fn holds(&self, asks: &[Ask], plus: Option<&Action>) -> Result<Vec<Vec<Holding>>, Error> {
        for a in asks {
            self.ready_at(a.r)?;
        }
        let plus = self.plus(plus)?;
        let mut frames = Frames::new(self);
        asks.iter()
            .map(|a| {
                let many = self.many(&a.property)?;
                let rows = self.rows_with(plus.as_ref(), &a.entity, &a.property)?;
                self.answer(&rows, &a.t, a.r, many, &mut frames, plus.as_ref())
            })
            .collect()
    }

    /// **Door 2, by identifier**: the fact each names, in force or not, with
    /// its provenance; `None` for one not recorded (B-8).
    pub fn facts(&self, named: &[Id]) -> Result<Vec<Option<Holding>>, Error> {
        self.ready_at(LATEST)?;
        let mut frames = Frames::new(self);
        let mut one = |fact: &Id| {
            let Some(row) = self.index.fact(fact).map_err(Error::Index)? else {
                return Ok(None);
            };
            let redacted =
                row.fact.kind.has_value() && (self.withheld(fact) || self.redacted(fact)?);
            self.holding(&row, redacted, &mut frames, None).map(Some)
        };
        named.iter().map(&mut one).collect()
    }

    /// Whether something recorded is a fact of it, or names it as an entity.
    pub fn is_entity(&self, id: &Id) -> Result<bool, Error> {
        Ok(self.used(id)? == Some(Use::Entity))
    }

    /// **Door 2, an identifier alone**: what it is used for, if for
    /// anything (FACT-5, B-9).
    pub fn used(&self, id: &Id) -> Result<Option<Use>, Error> {
        self.ready_at(LATEST)?;
        self.index.used(id).map_err(Error::Index)
    }

    /// **Door 2, the last fact with a value of a property**, of whichever
    /// entity, as known at `r` (B-9): read with no model, as finding the
    /// module set needs (D-65).
    pub fn last_of(&self, property: &str, r: AsOf) -> Result<Option<Holding>, Error> {
        self.ready_at(r)?;
        let up_to = match r {
            AsOf::Position(p) => p,
            AsOf::Instant(_) => u64::MAX,
        };
        let mut last = Ok(None);
        let one = |fact, recorded| {
            if matches!(r, AsOf::Instant(i) if recorded > i) {
                return true;
            }
            let found = self.facts(&[fact]).map(|mut of| of.pop().flatten());
            last = found.map(|h| h.filter(|h| h.fact.kind.has_value()));
            matches!(last, Ok(None))
        };
        self.index
            .last_of(property, up_to, one)
            .map_err(Error::Index)?;
        last
    }

    /// **Door 13, the last recorded time**, in seconds since 1970 UTC; `None`
    /// for an empty kernel (FACT-15, B-9).
    pub fn last_recorded(&self) -> Result<Option<i64>, Error> {
        self.ready_at(LATEST)?;
        let last = self.index.last().map_err(Error::Index)?;
        Ok(last.map(|(_, recorded)| recorded))
    }

    /// **Door 4, the times alone**: every valid time of a fact later than
    /// `after`, as it is written, in order (B-8).
    pub fn later(&self, after: &Time, plus: Option<&Action>) -> Result<Vec<Time>, Error> {
        self.ready_at(LATEST)?;
        let seconds = |t: &Time| t.seconds(self.zone_seconds).unwrap_or(i64::MIN);
        let start = seconds(after);
        // As written, a time is within a day of the same time in UTC.
        let day = shared::written::write_date(start.div_euclid(86_400) - 1).unwrap_or_default();
        let mut out = self.index.valid_from(&day).map_err(Error::Index)?;
        for f in plus.iter().flat_map(|a| &a.facts) {
            if !out.contains(&f.valid) {
                out.push(f.valid.clone());
            }
        }
        out.retain(|t| seconds(t) > start);
        out.sort_by(|a, b| (seconds(a), a.as_str()).cmp(&(seconds(b), b.as_str())));
        Ok(out)
    }

    /// **Door 5 — the whole entity**: every property of `entity` with facts
    /// in force at `t` as known at `r`, in order of address.
    pub fn entity(
        &self,
        entity: &Id,
        t: &Time,
        r: AsOf,
        plus: Option<&Action>,
    ) -> Result<Vec<(String, Vec<Holding>)>, Error> {
        self.ready_at(r)?;
        let plus = self.plus(plus)?;
        let mut frames = Frames::new(self);
        let mut out = Vec::new();
        let mut properties = self.index.properties(entity).map_err(Error::Index)?;
        if let Some(p) = &plus {
            let added = p.action.facts.iter().filter(|f| f.entity == *entity);
            properties.extend(added.map(|f| f.property.clone()));
            properties.sort();
            properties.dedup();
        }
        for property in properties {
            let many = self.many(&property)?;
            let rows = self.rows_with(plus.as_ref(), entity, &property)?;
            let holding = self.answer(&rows, t, r, many, &mut frames, plus.as_ref())?;
            if !holding.is_empty() {
                out.push((property, holding));
            }
        }
        Ok(out)
    }

    /// **Door 4 — history**: what holds for `property` of `entity` across
    /// valid time from `from` up to, not including, `until`, as known at
    /// `r` — one period from `from`, then one at every valid time where it
    /// changes, in order.
    pub fn history(
        &self,
        entity: &Id,
        property: &str,
        from: &Time,
        until: &Time,
        r: AsOf,
        plus: Option<&Action>,
    ) -> Result<Vec<Period>, Error> {
        self.ready_at(r)?;
        let plus = self.plus(plus)?;
        let many = self.many(property)?;
        let rows = self.rows_with(plus.as_ref(), entity, property)?;
        let seconds = |t: &Time| t.seconds(self.zone_seconds).unwrap_or(i64::MIN);
        let (start, end) = (seconds(from), seconds(until));
        if start >= end {
            return Ok(Vec::new());
        }
        let mut points: Vec<(i64, Time)> = vec![(start, from.clone())];
        for row in &rows {
            let s = seconds(&row.fact.valid);
            if start < s && s < end {
                points.push((s, row.fact.valid.clone()));
            }
        }
        // Of one point written several ways the same is told, whatever came
        // first: an instant before a date, so that where days are told no
        // fact there says an instant.
        points.sort_by(|(s, t), (u, v)| {
            let key = |t: &Time| (matches!(t, Time::Date(_)), t.as_str().to_owned());
            s.cmp(u).then_with(|| key(t).cmp(&key(v)))
        });
        points.dedup_by_key(|p| p.0);
        let mut frames = Frames::new(self);
        let mut out = Vec::new();
        let mut before: Option<InForce> = None;
        for (_, t) in points {
            let now = self.in_force(&rows, &t, r, many);
            if before.as_ref() == Some(&now) {
                continue;
            }
            let holding = now
                .iter()
                .map(|&(i, redacted)| self.holding(&rows[i], redacted, &mut frames, plus.as_ref()))
                .collect::<Result<_, _>>()?;
            out.push(Period { from: t, holding });
            before = Some(now);
        }
        Ok(out)
    }

    /// **Door 10 — who refers to these entities**: for each, every fact in
    /// force at `t` as known at `r` whose value refers to it, optionally
    /// only of some properties (D-56). A redacted value refers to no one;
    /// one in force that cannot be read may refer to any, and one that does
    /// not say what the indexes took from it is damaged: the question is
    /// refused (F-21).
    pub fn referring(
        &self,
        referred: &[Id],
        t: &Time,
        r: AsOf,
        properties: Option<&[String]>,
        plus: Option<&Action>,
    ) -> Result<Vec<Vec<Holding>>, Error> {
        self.ready_at(r)?;
        let plus = self.plus(plus)?;
        self.every_value_read(t, r, properties)?;
        let mut frames = Frames::new(self);
        let mut out = Vec::new();
        for target in referred {
            let mut found = Vec::new();
            let mut indexed = self.index.referring(target).map_err(Error::Index)?;
            if let Some(p) = &plus {
                refer_too(&mut indexed, p.action, target);
            }
            for (entity, property, facts) in indexed {
                if properties.is_some_and(|ps| !ps.contains(&property)) {
                    continue;
                }
                let many = self.many(&property)?;
                let rows = self.rows_with(plus.as_ref(), &entity, &property)?;
                let points = Value::Reference(target.clone());
                for h in self.answer(&rows, t, r, many, &mut frames, plus.as_ref())? {
                    let refers = h.fact.value.as_ref() == Some(&points);
                    if !h.redacted && refers != facts.contains(&h.fact.id) {
                        return Err(crate::damaged(h.position, &h.fact.id));
                    }
                    if refers {
                        found.push(h);
                    }
                }
            }
            out.push(found);
        }
        Ok(out)
    }
}

/// What refers to an entity, with the facts of an action not yet recorded.
fn refer_too(indexed: &mut Vec<kernel_index::Referring>, action: &Action, target: &Id) {
    for f in &action.facts {
        if f.value.as_ref() != Some(&Value::Reference(target.clone())) {
            continue;
        }
        let known = indexed
            .iter_mut()
            .find(|(e, p, _)| *e == f.entity && *p == f.property);
        match known {
            Some((_, _, facts)) => facts.push(f.id.clone()),
            None => indexed.push((f.entity.clone(), f.property.clone(), vec![f.id.clone()])),
        }
    }
    indexed.sort();
}
