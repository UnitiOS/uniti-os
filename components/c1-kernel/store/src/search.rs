//! **Door 11 — search by written values** (D-122, D-198, D-364; F-6): a
//! text, the kind of match, the searchable properties the read gate lets
//! the asker read, optionally concepts, a limit → the entities with the
//! property and value matched, **at the latest *R* only**. The search index
//! (`kernel-index`) gives the values that match; reading at *T* keeps those
//! that hold; the read gate filtered the properties before, so the limit
//! counts only what the asker may see (D-119).
//!
//! **The time *T* is the caller's**, like every time the kernel is given:
//! the kernel keeps no clock. A search at a past *R* is not this door's: it
//! takes door 3 with a text filter.

use std::collections::HashMap;

use kernel_form::{Id, TYPE_PROPERTY, Time, Value};

pub use kernel_index::Match;

use crate::reading::Frames;
use crate::{AsOf, Error, Holding, Kernel};

/// One search.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Search {
    pub text: String,
    /// The weakest match wanted: `Part` finds the exact and the word starts
    /// too.
    pub matching: Match,
    /// Properties marked `searchable`, narrowed by the read gate to those
    /// the asker may read.
    pub properties: Vec<String>,
    /// Only entities whose type fact names one of these concepts.
    pub concepts: Option<Vec<String>>,
    /// The valid time at which a value must hold.
    pub t: Time,
    /// The most entities to give.
    pub limit: usize,
}

/// An entity found, with every value of it that matched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub entity: Id,
    /// How well its best match matches.
    pub how: Match,
    /// The property and the fact in force, with its provenance — best match
    /// first.
    pub matched: Vec<(String, Holding)>,
}

impl Kernel {
    /// **Door 11.** The entities in order of their best match: exact, then
    /// the start of a word, then a part; then by the value written. Refused
    /// while a value in force of one of the properties cannot be read, or a
    /// value found is not what the search index took (F-21).
    pub fn search(&self, s: &Search) -> Result<Vec<Found>, Error> {
        self.ready()?;
        if let Some(p) = s
            .properties
            .iter()
            .find(|p| !self.index.searchable().contains(*p))
        {
            return Err(Error::NotSearchable(p.clone()));
        }
        let mut out: Vec<Found> = Vec::new();
        if s.limit == 0 {
            return Ok(out);
        }
        let candidates = self
            .index
            .search(&s.text, s.matching, &s.properties)
            .map_err(Error::Index)?;
        let r = AsOf::Position(self.last());
        self.every_value_read(&s.t, r, Some(&s.properties))?;
        let mut frames = Frames::new();
        let mut of_concept: HashMap<Id, bool> = HashMap::new();
        for c in candidates {
            let placed = out.iter().position(|f| f.entity == c.entity);
            if placed.is_none() && out.len() >= s.limit {
                continue;
            }
            if let Some(concepts) = &s.concepts {
                let of = match of_concept.get(&c.entity) {
                    Some(of) => *of,
                    None => {
                        let of = self.is_of(&c.entity, concepts, &s.t, r)?;
                        of_concept.insert(c.entity.clone(), of);
                        of
                    }
                };
                if !of {
                    continue;
                }
            }
            let rows = self.rows(&c.entity, &c.property)?;
            let many = self.many(&c.property)?;
            let held = self
                .in_force(&rows, &s.t, r, many)
                .into_iter()
                .find(|&(i, redacted)| !redacted && rows[i].fact.id == c.fact);
            let Some((i, _)) = held else {
                continue;
            };
            let holding = self.holding(&rows[i], false, &mut frames, None)?;
            if !matches!(&holding.fact.value, Some(Value::Text { text, .. }) if *text == c.written)
            {
                return Err(crate::damaged(holding.position, &c.fact));
            }
            match placed {
                Some(at) => out[at].matched.push((c.property, holding)),
                None => out.push(Found {
                    entity: c.entity,
                    how: c.rank,
                    matched: vec![(c.property, holding)],
                }),
            }
        }
        Ok(out)
    }

    /// Whether the type fact of `entity` in force names one of `concepts`
    /// — the address of a concept, held as a choice is (`form/03` §2.1).
    fn is_of(&self, entity: &Id, concepts: &[String], t: &Time, r: AsOf) -> Result<bool, Error> {
        let rows = self.rows(entity, TYPE_PROPERTY)?;
        let many = self.many(TYPE_PROPERTY)?;
        for (i, redacted) in self.in_force(&rows, t, r, many) {
            if !redacted
                && let Value::Choice(concept) = self.value(rows[i].position, &rows[i].fact.id)?
                && concepts.contains(&concept)
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
