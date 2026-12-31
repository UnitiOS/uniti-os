//! **Door 8 — the rejection records** (CALC-42; D-40, D-97, D-98, D-364):
//! what was tried and rejected, a journal of their own beside the
//! organisation's, with a value store of their own (F-58). Never read with
//! the facts, never in the stream of changes (CALC-43).
//!
//! They are kept as actions are: the values first, then the record, durably,
//! chained; one not stored leaves nothing; one of which the disk does not
//! tell closes writing until the kernel is opened again; **a break of their
//! chain closes writing too** — while facts are read as before.
//!
//! **An action is found by its actor and request key** through the value
//! store, in which the key is kept with the position of its record. The
//! records hold the keys too: **where the value store is lost, or an older
//! one is put back, opening takes the keys from the records**, so that no key
//! is ever free again. What it alone held is lost: such a rejection is found,
//! and refused as damaged, never passed over (F-21).
//!
//! *Stated openly:* the journal and the value store of the rejections lost
//! together look like none ever kept; a value store that is there and is no
//! database keeps the kernel from opening, until it is taken away. *Not yet:* reading them for a person,
//! filtered (door 8, C12), and destroying their personal values after a time
//! (D-229) or with a redaction (D-245), for which the record keeps each fact's
//! entity and property.

use std::collections::BTreeMap;
use std::path::Path;

use kernel_form::{Id, KernelError, Rejected};
use kernel_journal::{Broken, Failed, Fault, Journal, value, value_key};
use kernel_values::Values;
use shared::json::Json;

use crate::{
    AddError, Closed, Error, Kernel, REJECTED, REJECTIONS, entry, kept, values_of, words_back,
};

#[derive(Debug)]
pub(crate) struct Rejections {
    journal: Journal<Rejected>,
    values: Values,
}

/// Where a break lies, told from one of the organisation's journal.
fn of_these(b: Broken) -> Broken {
    Broken {
        segment: format!("{REJECTIONS}/{}", b.segment),
        ..b
    }
}

/// Whether a break told lies there.
pub(crate) fn of_the_rejections(b: &Broken) -> bool {
    b.segment.starts_with(&format!("{REJECTIONS}/"))
}

fn of_reading(f: Fault) -> Error {
    match f {
        Fault::Broken(b) => Error::Broken(of_these(b)),
        Fault::Io(e) => Error::Io(e),
    }
}

/// Under which a request key is kept. The actor's identifier has one length.
fn request(actor: &Id, key: &str) -> String {
    format!("key/{actor}/{key}")
}

fn told(action: &Id) -> String {
    format!("{action}/told")
}

impl Rejections {
    /// Made where there are none: a kernel born before they were kept.
    pub fn open(folder: &Path) -> Result<Rejections, Error> {
        let made = !folder.join(REJECTED).is_file();
        let values = Values::open(&folder.join(REJECTED))?;
        let journal = Journal::open(&folder.join(REJECTIONS), values.confirmed()?)?;
        if made {
            kernel_files::sync_dir(folder)?;
        }
        Ok(Rejections { journal, values })
    }

    /// As told before by [`Rejections::broken`], or by a reading.
    pub fn distrust(&mut self, told: Broken) {
        let segment = told.segment.trim_start_matches(&format!("{REJECTIONS}/"));
        let segment = segment.to_owned();
        self.journal.distrust(Broken { segment, ..told });
    }

    pub fn broken(&self) -> Option<Broken> {
        self.journal.broken().cloned().map(of_these)
    }

    /// Follows the whole chain.
    pub fn scan(&self) -> Result<(), Fault> {
        self.journal.scan(|_| {}).map_err(|f| match f {
            Fault::Broken(b) => Fault::Broken(of_these(b)),
            f => f,
        })
    }

    /// Forgets the values of one never confirmed, and takes from the records
    /// the keys that the value store does not know.
    pub fn settle(&mut self) -> Result<(), Error> {
        let last = self.journal.last();
        self.values.forget_after(last)?;
        let known = self.values.confirmed()?;
        if known >= last {
            return Ok(());
        }
        // Of two records of one key, the first is its result.
        let mut keys = BTreeMap::new();
        let read = self.journal.read_from(known + 1, |r| {
            let of = &r.content.tried;
            let key = of.request_key.as_ref();
            if let Some(key) = key.map(|k| request(&of.actor, k)) {
                keys.entry(key).or_insert(r.position);
            }
            true
        });
        read.map_err(of_reading)?;
        let mut entries = Vec::new();
        for (key, position) in keys {
            if self.values.position_of(&key)?.is_none() {
                entries.push(entry(position, key, &Json::YesNo(true)));
            }
        }
        self.values.put(last, &entries)?;
        Ok(())
    }

    /// Whether an action of `actor` with this request key was rejected.
    pub fn holds(&self, actor: &Id, key: &str) -> Result<bool, Error> {
        Ok(self.values.position_of(&request(actor, key))?.is_some())
    }

    /// The record at a position, its values and words put back; one destroyed
    /// is left out.
    fn at(&self, position: u64) -> Result<Rejected, Error> {
        let mut found = None;
        let read = self.journal.read_from(position, |r| {
            found = Some(r.content);
            false
        });
        read.map_err(of_reading)?;
        let missing = |key: String| Error::ValueMissing { position, key };
        let mut of = found.ok_or_else(|| missing("the record".to_owned()))?;
        let values = &mut self.values.getting()?;
        words_back(values, position, &mut of.tried)?;
        let proposed = of.tried.proposed.iter_mut().flat_map(|p| &mut p.facts);
        let facts = of.tried.facts.iter_mut().chain(proposed);
        for f in facts.filter(|f| f.value.is_some()) {
            let key = value_key(&f.id);
            f.value = match kept(values, position, key.clone())? {
                None => None,
                Some(json) => Some(value::read_tried(&json).ok_or_else(|| missing(key))?),
            };
        }
        if of.told.is_some() {
            of.told = kept(values, position, told(&of.tried.id))?;
        }
        Ok(of)
    }
}

impl Kernel {
    /// Keeps an action rejected; gives its position among the rejections. One
    /// whose request key is used already is refused: the first result stands.
    pub fn reject(&mut self, of: &Rejected) -> Result<u64, AddError> {
        let disk = |e: Error| AddError::Disk(e.to_string());
        if let Some(c) = self.closed() {
            return Err(AddError::WritingClosed(c.clone()));
        }
        of.check().map_err(AddError::Refused)?;
        let a = &of.tried;
        if let Some(key) = &a.request_key {
            let recorded = self.by_request_key(&a.actor, key).map_err(disk)?;
            let rejected = self.rejections.holds(&a.actor, key).map_err(disk)?;
            if recorded.is_some() || rejected {
                return Err(AddError::Refused(KernelError::Form {
                    action: a.id.clone(),
                    fact: None,
                    rule: "form",
                    why: "this actor used the request key before".to_owned(),
                }));
            }
        }
        let Rejections { journal, values } = &mut self.rejections;
        let follows = journal.last();
        let position = follows + 1;
        let mut entries = values_of(position, a);
        if let Some(words) = &of.told {
            entries.push(entry(position, told(&a.id), words));
        }
        if let Some(key) = &a.request_key {
            entries.push(entry(position, request(&a.actor, key), &Json::YesNo(true)));
        }
        let mut broken = None;
        let failed = match values.put(follows, &entries) {
            Err(e) => e.to_string(),
            Ok(()) => match journal.append(std::slice::from_ref(of)) {
                Ok(()) => {
                    // Noted at once, for no index follows it: its loss would
                    // else look like a crash. Not noted, the next one does.
                    let _ = values.put(position, &[]);
                    return Ok(position);
                }
                Err(Failed::NotStored(e)) => e.to_string(),
                Err(Failed::Unknown(e)) => {
                    self.writing.not_known(e.to_string());
                    return Err(AddError::Unknown(e.to_string()));
                }
                Err(Failed::Broken(b)) => broken.insert(of_these(b)).to_string(),
            },
        };
        if let Some(b) = &broken {
            self.writing.broken(b);
        }
        if let Err(e) = values.forget_after(follows) {
            self.writing.not_known(e.to_string());
        }
        Err(match broken {
            Some(b) => AddError::WritingClosed(Closed::Chain(b)),
            None => AddError::Disk(failed),
        })
    }

    /// The action of `actor` with this request key that was rejected, as it
    /// is kept. `None` does not say that the key is unused: the action may be
    /// recorded, or, with writing closed, not known.
    pub fn rejected_by_key(&self, actor: &Id, key: &str) -> Result<Option<(u64, Rejected)>, Error> {
        let kept = self.rejections.values.position_of(&request(actor, key))?;
        let last = self.rejections.journal.last();
        // Past the last: whether it is stored is not known.
        let Some(position) = kept.filter(|p| *p <= last) else {
            return Ok(None);
        };
        let read = self.rejections.at(position).inspect_err(|e| {
            if let Error::Broken(b) = e {
                self.writing.broken(b);
            }
        });
        Ok(Some((position, read?)))
    }
}
