//! An action rejected (D-40, D-98; F-58): what was tried, and every reason.
//! **Never a fact, and never read as one** (CALC-43).
//!
//! Who rejects, the write gate, is the one that reads it: to the kernel, a
//! constraint, a rule, and a code are labels, as every name of the model is
//! (D-46).

use shared::json::Json;
use shared::written;

use crate::action::{Action, Time};
use crate::guard::KernelError;
use crate::id::Id;
use crate::value::{address, label};

/// What refused: one of three sources (D-98, point 2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ground {
    /// A constraint, by its address, and its module with the exact version.
    Constraint { address: String, module: String },
    /// A rule of the standard, by its identifier.
    Rule(String),
    /// A check of the system, by its code in the catalogue.
    Code(String),
}

/// One reason, without its words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Why {
    pub by: Ground,
    /// The stage of checking that gave it.
    pub stage: u8,
    pub entity: Option<Id>,
    /// The valid time at which it fails.
    pub at: Option<Time>,
    /// Of a constraint that could not be computed: the standard's reason.
    pub not_computable: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rejected {
    /// The action as it was tried, `recorded` being when; its facts, as far
    /// as what was sent became facts, right in form or not. **A property not
    /// installed is left empty**, and told apart: its name may say anything;
    /// so is the kind of an action proposed.
    pub tried: Action,
    /// The position of the state it was checked against (D-97).
    pub checked_at: u64,
    /// The stage at which checking stopped; `None` where it went to the end.
    pub stopped: Option<u8>,
    pub reasons: Vec<Why>,
    /// What the reasons say in words, and whatever else its writer wrote that
    /// names nothing installed: kept apart, as a value is. `None` once
    /// destroyed. Opaque here.
    pub told: Option<Json>,
}

impl Rejected {
    /// The general shape: what stays for ever is labels, times, and
    /// identifiers. Of the values nothing is asked, wrong as they may be.
    pub fn check(&self) -> Result<(), KernelError> {
        let a = &self.tried;
        let labels = |of: &Ground| match of {
            Ground::Constraint { address: a, module } => address(a) && label(module),
            Ground::Rule(of) | Ground::Code(of) => label(of),
        };
        let why = if written::instant_seconds(&a.recorded).is_none() {
            "when it was tried is an instant"
        } else if !label(&a.source) || !a.request_key.as_deref().is_none_or(label) {
            "the source and the request key are labels"
        } else if !a.kind.as_deref().is_none_or(address)
            || !a
                .proposed
                .as_ref()
                .is_none_or(|p| p.kind.is_empty() || address(&p.kind))
            || !(a.facts.iter().chain(a.proposed_facts()))
                .all(|f| f.property.is_empty() || address(&f.property))
        {
            "a kind of action and a property are addresses"
        } else if self.reasons.is_empty() || !self.reasons.iter().all(|r| labels(&r.by)) {
            "it has a reason, each named by labels"
        } else {
            return Ok(());
        };
        Err(KernelError::Form {
            action: a.id.clone(),
            fact: None,
            rule: "form",
            why: why.to_owned(),
        })
    }
}
