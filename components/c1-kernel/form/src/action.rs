//! An action and its facts (D-43): the parts of each and who fills them in.
//! The writer states only *what* is claimed; when it was recorded, by whom,
//! and at which place in the order are the system's.

use shared::written;

use crate::id::{Fingerprint, Id};
use crate::value::Value;

/// A valid time, or a time a question is asked at: a date or an instant
/// (VALUE-9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Time {
    Date(String),
    Instant(String),
}

impl Time {
    /// A date or an instant as written; `None` if it is neither.
    pub fn parse(s: &str) -> Option<Time> {
        if written::date(s) {
            Some(Time::Date(s.to_owned()))
        } else if written::instant(s) {
            Some(Time::Instant(s.to_owned()))
        } else {
            None
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Time::Date(s) | Time::Instant(s) => s,
        }
    }

    /// Seconds since 1970 in UTC. A date is read as the start of its day in
    /// the default time zone, given as seconds east of UTC (VALUE-10, D-45).
    pub fn seconds(&self, zone: i64) -> Option<i64> {
        match self {
            Time::Date(d) => Some(written::date_days(d)? * 86_400 - zone),
            Time::Instant(i) => written::instant_seconds(i),
        }
    }
}

/// The six fact kinds (FACT-8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FactKind {
    Statement,
    Replacement,
    Ending,
    Correction,
    Retraction,
    /// Minimal in v1 (D-55).
    Redaction,
}

impl FactKind {
    /// Whether a fact of this kind states a value (FACT-2).
    pub fn has_value(self) -> bool {
        matches!(
            self,
            FactKind::Statement | FactKind::Replacement | FactKind::Correction
        )
    }

    /// Its name as written: `statement`, `replacement`, …
    pub fn name(self) -> &'static str {
        match self {
            FactKind::Statement => "statement",
            FactKind::Replacement => "replacement",
            FactKind::Ending => "ending",
            FactKind::Correction => "correction",
            FactKind::Retraction => "retraction",
            FactKind::Redaction => "redaction",
        }
    }

    /// The kind written so.
    pub fn named(name: &str) -> Option<FactKind> {
        [
            FactKind::Statement,
            FactKind::Replacement,
            FactKind::Ending,
            FactKind::Correction,
            FactKind::Retraction,
            FactKind::Redaction,
        ]
        .into_iter()
        .find(|k| k.name() == name)
    }
}

/// A fact, as the kernel holds it (D-43). Its value is kept apart from its
/// frame (D-42): only the frame is ever fingerprinted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    /// Given by the write gate.
    pub id: Id,
    pub entity: Id,
    /// The address of the property.
    pub property: String,
    /// Present exactly when the kind states one (FACT-2).
    pub value: Option<Value>,
    pub valid: Time,
    pub kind: FactKind,
    /// The old fact it touches, for every kind but a statement (FACT-9).
    pub target: Option<Id>,
    /// The version used, filled in by the write gate from the installation
    /// in force at the action's place in the order (D-46).
    pub version: String,
}

/// An action: the facts recorded together, with their provenance (D-43).
/// Its order number is not a part it carries: the kernel gives it when the
/// action takes its place (door 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    /// Given by the write gate.
    pub id: Id,
    /// An instant, given by the write gate — never earlier than the action
    /// before it (FACT-15).
    pub recorded: String,
    /// From the login (I-S3).
    pub actor: Id,
    pub on_behalf_of: Option<Id>,
    /// Required when the actor is not responsible alone (FACT-20); checked by
    /// the write gate.
    pub approver: Option<Id>,
    /// The reference to the proof of approval (D-21).
    pub approval: Option<String>,
    /// Where the facts come from (FACT-19).
    pub source: String,
    /// In human words (FACT-22).
    pub name: Option<String>,
    /// Required to correct, retract, or redact (FACT-21).
    pub reason: Option<String>,
    pub confidence: Option<String>,
    /// The basis of the actor's authority.
    pub authority: Option<String>,
    /// The agent's task (D-26).
    pub task: Option<Id>,
    /// Unique per actor (D-28, D-97).
    pub request_key: Option<String>,
    /// The fingerprint of what the writer sent under it, so that the same key
    /// with other content is told (D-97; F-38).
    pub sent: Option<String>,
    /// The address of its kind of action in the graph (D-71).
    pub kind: Option<String>,
    /// Files named as evidence (D-34).
    pub attachments: Vec<Fingerprint>,
    pub facts: Vec<Fact>,
    /// What it proposes for a person to approve, where it proposes (F-11).
    pub proposed: Option<Box<Proposed>>,
}

/// **An action proposed, waiting in the action that proposes it** (F-11, form
/// A; F-61): apart from that action's own facts, and **never read as one**.
/// Who would act, for whom, and under which task are the proposing action's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposed {
    /// The address of its kind of action.
    pub kind: String,
    pub name: Option<String>,
    pub reason: Option<String>,
    pub attachments: Vec<Fingerprint>,
    /// In the ordinary form of a fact, each with an identifier of its own.
    /// The approved action records them anew, under others.
    pub facts: Vec<Fact>,
}

/// The parts of a proposed action kept apart from the journal, as [`WORDS`].
pub const PROPOSED_WORDS: [&str; 2] = ["name", "reason"];

impl Proposed {
    /// These, each in its place in [`PROPOSED_WORDS`].
    pub fn words(&self) -> [&Option<String>; PROPOSED_WORDS.len()] {
        [&self.name, &self.reason]
    }

    /// The same, to be put back or taken out.
    pub fn words_mut(&mut self) -> [&mut Option<String>; PROPOSED_WORDS.len()] {
        [&mut self.name, &mut self.reason]
    }
}

/// The parts of an action that are kept apart from the journal, by their
/// names in the form (D-43): those its writer fills in with words of their
/// own, which may name a person (F-2, 3; F-31), and the fingerprint of what
/// they sent, from which short content could be guessed (F-38).
pub const WORDS: [&str; 5] = ["name", "reason", "confidence", "authority", "sent"];

impl Action {
    /// These, each in its place in [`WORDS`].
    pub fn words(&self) -> [&Option<String>; WORDS.len()] {
        [
            &self.name,
            &self.reason,
            &self.confidence,
            &self.authority,
            &self.sent,
        ]
    }

    /// The same, to be put back or taken out.
    pub fn words_mut(&mut self) -> [&mut Option<String>; WORDS.len()] {
        [
            &mut self.name,
            &mut self.reason,
            &mut self.confidence,
            &mut self.authority,
            &mut self.sent,
        ]
    }
}

impl Action {
    /// The facts it proposes, if it proposes: never its own.
    pub fn proposed_facts(&self) -> &[Fact] {
        self.proposed.as_ref().map_or(&[], |p| &p.facts)
    }

    /// Every file it names, as evidence of its own or of what it proposes.
    pub fn files(&self) -> impl Iterator<Item = &Fingerprint> {
        let proposed = self.proposed.iter().flat_map(|p| &p.attachments);
        self.attachments.iter().chain(proposed)
    }

    /// The entities the action itself names: who acts, for whom, who
    /// approved, and the task.
    pub fn named(&self) -> impl Iterator<Item = &Id> {
        let others = [&self.on_behalf_of, &self.approver, &self.task];
        std::iter::once(&self.actor).chain(others.into_iter().flatten())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_starts_its_day_in_the_zone() {
        let wib = 7 * 3600;
        let day = Time::parse("2026-10-06").unwrap();
        let midnight = Time::parse("2026-10-06T00:00:00+07:00").unwrap();
        assert_eq!(day.seconds(wib), midnight.seconds(wib));
        assert!(Time::parse("6 Oct 2026").is_none());
    }
}
