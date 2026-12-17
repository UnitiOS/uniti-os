//! **The doors that read facts** — 2, 4, 5, 10 —, all by the one question
//! of reading at two times (D-45, `kernel-read`), over the per-entity index:
//! the facts of one entity and property, then the standard's steps. Every
//! fact in force comes with its provenance (CALC-44) and, unless redacted,
//! its value. Whether a property holds one value or many comes from the
//! register (D-46), never from the asker.

use std::collections::HashMap;

use kernel_form::{Action, Fact, Id, Time, Value};
use kernel_index::Row;
use kernel_read::{AsOf, Entry, Question, holds};

use crate::{Error, Kernel};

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

/// The rows in force, by their place in `rows`, and whether each is
/// redacted.
pub(crate) type InForce = Vec<(usize, bool)>;

/// The actions met while answering, read once each.
pub(crate) type Frames = HashMap<u64, Action>;

impl Kernel {
    pub(crate) fn many(&self, property: &str) -> Result<bool, Error> {
        self.values
            .many(property)?
            .ok_or_else(|| Error::Unregistered(property.to_owned()))
    }

    pub(crate) fn rows(&self, entity: &Id, property: &str) -> Result<Vec<Row>, Error> {
        self.index.facts(entity, property).map_err(Error::Index)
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
        frames: &mut Frames,
    ) -> Result<Holding, Error> {
        let mut fact = row.fact.clone();
        if fact.kind.has_value() && !redacted {
            fact.value = Some(self.value(row.position, &fact.id)?);
        }
        let action = match frames.get(&row.position) {
            Some(a) => a.clone(),
            None => {
                let a = self.provenance(row.position)?;
                frames.insert(row.position, a.clone());
                a
            }
        };
        Ok(Holding {
            fact,
            redacted,
            position: row.position,
            action,
        })
    }

    /// The action at `position`, with its words, without its facts.
    fn provenance(&self, position: u64) -> Result<Action, Error> {
        let missing = || Error::ValueMissing {
            position,
            key: "the action's frame".to_owned(),
        };
        let frame = self
            .index
            .frame(position)
            .map_err(Error::Index)?
            .ok_or_else(missing)?;
        let mut a = frame.action;
        if frame.has_name {
            a.name = Some(self.text(position, kernel_journal::name_key(&a.id))?);
        }
        if frame.has_reason {
            a.reason = Some(self.text(position, kernel_journal::reason_key(&a.id))?);
        }
        Ok(a)
    }

    fn answer(
        &self,
        rows: &[Row],
        t: &Time,
        r: AsOf,
        many: bool,
        frames: &mut Frames,
    ) -> Result<Vec<Holding>, Error> {
        self.in_force(rows, t, r, many)
            .into_iter()
            .map(|(i, redacted)| self.holding(&rows[i], redacted, frames))
            .collect()
    }

    /// **Door 2 — facts that hold**, for many questions at once: one answer
    /// per question, in the same order (D-45, D-48).
    pub fn holds(&self, asks: &[Ask]) -> Result<Vec<Vec<Holding>>, Error> {
        for a in asks {
            self.ready_at(a.r)?;
        }
        let mut frames = Frames::new();
        asks.iter()
            .map(|a| {
                let many = self.many(&a.property)?;
                let rows = self.rows(&a.entity, &a.property)?;
                self.answer(&rows, &a.t, a.r, many, &mut frames)
            })
            .collect()
    }

    /// **Door 5 — the whole entity**: every property of `entity` with facts
    /// in force at `t` as known at `r`, in order of address.
    pub fn entity(
        &self,
        entity: &Id,
        t: &Time,
        r: AsOf,
    ) -> Result<Vec<(String, Vec<Holding>)>, Error> {
        self.ready_at(r)?;
        let mut frames = Frames::new();
        let mut out = Vec::new();
        for property in self.index.properties(entity).map_err(Error::Index)? {
            let many = self.many(&property)?;
            let rows = self.rows(entity, &property)?;
            let holding = self.answer(&rows, t, r, many, &mut frames)?;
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
    ) -> Result<Vec<Period>, Error> {
        self.ready_at(r)?;
        let many = self.many(property)?;
        let rows = self.rows(entity, property)?;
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
        points.sort_by_key(|p| p.0);
        points.dedup_by_key(|p| p.0);
        let mut frames = Frames::new();
        let mut out = Vec::new();
        let mut before: Option<InForce> = None;
        for (_, t) in points {
            let now = self.in_force(&rows, &t, r, many);
            if before.as_ref() == Some(&now) {
                continue;
            }
            let holding = now
                .iter()
                .map(|&(i, redacted)| self.holding(&rows[i], redacted, &mut frames))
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
    ) -> Result<Vec<Vec<Holding>>, Error> {
        self.ready_at(r)?;
        self.every_value_read(t, r, properties)?;
        let mut frames = Frames::new();
        let mut out = Vec::new();
        for target in referred {
            let mut found = Vec::new();
            let indexed = self.index.referring(target).map_err(Error::Index)?;
            for (entity, property, facts) in indexed {
                if properties.is_some_and(|ps| !ps.contains(&property)) {
                    continue;
                }
                let many = self.many(&property)?;
                let rows = self.rows(&entity, &property)?;
                let points = Value::Reference(target.clone());
                for h in self.answer(&rows, t, r, many, &mut frames)? {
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
