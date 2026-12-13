//! **C1 — Kernel: reading at two times.** The one question the kernel
//! answers (D-45): *which facts hold for property P of entity S, at valid
//! time T, as known at R?* — by the standard's steps (`form/01` §2.5,
//! FACT-17), returning the facts in force with their provenance. It never
//! computes.
//!
//! Specification (v1.0.5): `specification/spec/3-components/c1-kernel/03-content.md`,
//! "Reading at two times".
//!
//! | Choice | Here |
//! |---|---|
//! | "The one recorded last" | By the **order number**, never the recorded time, which two actions may share |
//! | *R* | An instant, or an **order number** |
//! | *T* | A date or an instant; a date read at an instant starts its day in the kernel's default zone |
//! | One value or many | Given by the caller, from the kernel's register (D-46) |
//! | Redaction | A redacted value is marked redacted at **every** *R*, also one before the redaction (D-231) |

use std::collections::{HashMap, HashSet};

use kernel_form::{Fact, FactKind, Id, Time};

/// A fact held, with what reading needs of its action: its order number,
/// its recorded time in seconds, and its place in the action.
#[derive(Clone, Copy, Debug)]
pub struct Entry<'a> {
    pub fact: &'a Fact,
    pub position: u64,
    pub recorded: i64,
    pub index: usize,
}

/// *R*: as known at an instant, in seconds, or up to an order number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AsOf {
    Instant(i64),
    Position(u64),
}

/// One question about one property of one entity.
#[derive(Clone, Debug)]
pub struct Question<'q> {
    pub t: &'q Time,
    pub r: AsOf,
    /// Whether the property holds many values (D-46).
    pub many: bool,
    /// The kernel's default time zone, in seconds east of UTC.
    pub zone: i64,
}

/// A fact in force, and whether its value may be read (step 4).
#[derive(Clone, Copy, Debug)]
pub struct InForce<'a> {
    pub entry: Entry<'a>,
    pub redacted: bool,
}

/// The facts in force, ordered by valid time, then order number, then place
/// in the action. `entries` are every fact of the entity and property, in
/// any order. A property with one value gives at most one fact — more only
/// if one action recorded two at the same valid time, which the write gate
/// refuses (FACT-14).
pub fn holds<'a>(entries: &[Entry<'a>], q: &Question<'_>) -> Vec<InForce<'a>> {
    let valid = |e: &Entry<'_>| e.fact.valid.seconds(q.zone).unwrap_or(i64::MAX);
    let t = q.t.seconds(q.zone).unwrap_or(i64::MIN);

    // Step 1: the facts known at R.
    let known: Vec<Entry<'a>> = entries
        .iter()
        .copied()
        .filter(|e| match q.r {
            AsOf::Instant(r) => e.recorded <= r,
            AsOf::Position(r) => e.position <= r,
        })
        .collect();
    let by_id: HashMap<&'a Id, Entry<'a>> = known.iter().map(|e| (&e.fact.id, *e)).collect();

    // Step 2: discard every fact corrected or retracted by a known fact —
    // a retracted correction takes its target with it (D-76, reading A).
    let discarded: HashSet<&'a Id> = known
        .iter()
        .filter(|e| matches!(e.fact.kind, FactKind::Correction | FactKind::Retraction))
        .filter_map(|e| e.fact.target.as_ref())
        .collect();
    let remaining: Vec<Entry<'a>> = known
        .iter()
        .copied()
        .filter(|e| !discarded.contains(&e.fact.id) && valid(e) <= t)
        .collect();

    // Step 3.
    let mut result: Vec<Entry<'a>> = if q.many {
        // Per value: a correction stands in its target's place, so a
        // replacement or an ending of either ends both.
        let root = |mut e: Entry<'a>| -> &'a Id {
            while e.fact.kind == FactKind::Correction {
                match e.fact.target.as_ref().and_then(|t| by_id.get(t)) {
                    Some(target) => e = *target,
                    None => break,
                }
            }
            &e.fact.id
        };
        let ended: HashSet<&'a Id> = remaining
            .iter()
            .filter_map(|g| by_id.get(root(*g)))
            .filter(|origin| matches!(origin.fact.kind, FactKind::Replacement | FactKind::Ending))
            .filter_map(|origin| origin.fact.target.as_ref().and_then(|t| by_id.get(t)))
            .map(|target| root(*target))
            .collect();
        remaining
            .into_iter()
            .filter(|e| e.fact.kind.has_value() && !ended.contains(root(*e)))
            .collect()
    } else {
        // One timeline: the value or ending with the latest valid time, the
        // last in the order among equals.
        let timeline = remaining
            .iter()
            .filter(|e| e.fact.kind.has_value() || e.fact.kind == FactKind::Ending);
        let latest = timeline.clone().map(|e| (valid(e), e.position)).max();
        timeline
            .filter(|e| Some((valid(e), e.position)) == latest && e.fact.kind.has_value())
            .copied()
            .collect()
    };
    result.sort_by_key(|e| (valid(e), e.position, e.index));

    // Step 4: a redaction marks its target at every R (D-231).
    let redacted: HashSet<&Id> = entries
        .iter()
        .filter(|e| e.fact.kind == FactKind::Redaction)
        .filter_map(|e| e.fact.target.as_ref())
        .collect();
    result
        .into_iter()
        .map(|entry| InForce {
            entry,
            redacted: redacted.contains(&entry.fact.id),
        })
        .collect()
}

#[cfg(test)]
mod tests;
