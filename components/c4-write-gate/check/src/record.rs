//! **The record of an action rejected** (CALC-42; D-97, D-98; F-58): what is
//! given to the kernel to keep, and the same rejection read back for the
//! writer who sends its request key again.
//!
//! What stays for ever is labels, times, and identifiers. **Words are told
//! apart**, in what the kernel keeps as it keeps a value: the messages, the
//! parts at fault, the details of what was not computable — and any name the
//! writer gave that is not installed, of a kind of action or of a property,
//! for it may say anything.
//!
//! Warnings are never recorded (D-98, point 3).

use std::collections::BTreeMap;

use kernel::door_8::{Ground, Rejected, Why};
use kernel::{Action, Id};
use model_store::door_8;
use shared::json::Json;

use crate::answer::{Checked, Code, NotComputable, Place, Reason, Rejection, Source, fault};
use crate::state::{Frame, TYPE};

fn text(s: impl Into<String>) -> Json {
    Json::Text(s.into())
}

fn object(parts: Vec<(&str, Option<Json>)>) -> Json {
    let there = parts.into_iter();
    let there = there.filter_map(|(k, v)| Some((k.to_owned(), v?)));
    Json::Object(there.collect())
}

fn words(of: impl IntoIterator<Item = (String, String)>) -> Option<Json> {
    let all: Vec<_> = of.into_iter().map(|(k, v)| (k, text(v))).collect();
    (!all.is_empty()).then_some(Json::Object(all))
}

/// The action as it is kept: a name in it that is not installed is taken out,
/// and given beside it.
///
/// `called`: the kind of action it was sent as.
pub(crate) fn named(frame: &Frame<'_>, mut tried: Action, called: Option<&str>) -> Checked<Tried> {
    let mut properties = BTreeMap::new();
    let mut proposed = None;
    let mut its_facts = Default::default();
    if let Some(p) = &mut tried.proposed {
        if door_8::kind(frame.graph, &frame.set, &p.kind)?.is_none() {
            proposed = Some(std::mem::take(&mut p.kind));
        }
        its_facts = p.facts.iter_mut();
    }
    for f in tried.facts.iter_mut().chain(its_facts) {
        if f.property != TYPE && frame.property(&f.property)?.is_none() {
            let name = std::mem::take(&mut f.property);
            properties.insert(f.id.as_str().to_owned(), name);
        }
    }
    let kind = called.filter(|_| tried.kind.is_none()).map(str::to_owned);
    Ok(Tried {
        action: tried,
        kind,
        proposed,
        properties,
    })
}

pub(crate) struct Tried {
    action: Action,
    /// The kind called, where none of that name is installed.
    kind: Option<String>,
    /// The same of the one proposed.
    proposed: Option<String>,
    /// By fact, a property that is not installed.
    properties: BTreeMap<String, String>,
}

pub(crate) fn record(tried: Tried, of: &Rejection) -> Rejected {
    let why = |r: &Reason| Why {
        by: match &r.by {
            Source::Constraint { address, module } => Ground::Constraint {
                address: address.clone(),
                module: module.clone(),
            },
            Source::Rule(rule) => Ground::Rule(rule.clone()),
            Source::Code(code) => Ground::Code(code.word().to_owned()),
        },
        stage: r.stage,
        entity: r.entity.clone(),
        at: r.at.clone(),
        not_computable: r.not_computable.as_ref().map(|n| n.reason.clone()),
    };
    let told = |r: &Reason| {
        let not = r.not_computable.as_ref();
        let place = not.and_then(|n| n.at.as_ref()).map(|p| {
            object(vec![
                ("rule", Some(text(&p.rule))),
                ("entity", p.entity.as_ref().map(|e| text(e.as_str()))),
                ("at", Some(text(&p.t))),
            ])
        });
        object(vec![
            ("message", words(r.message.clone())),
            ("part", r.part.as_ref().map(text)),
            ("detail", not.map(|n| text(&n.detail))),
            ("arose", place),
        ])
    };
    let new = of.new.iter().map(|(name, id)| {
        object(vec![
            ("entity", Some(text(name))),
            ("id", Some(text(id.as_str()))),
        ])
    });
    let last = of.reasons.iter().map(|r| r.stage).max();
    Rejected {
        tried: tried.action,
        checked_at: of.checked_at,
        // Up to the fences each stage stops; from there on, all is gathered
        // (D-93).
        stopped: last.filter(|stage| *stage <= 3),
        reasons: of.reasons.iter().map(why).collect(),
        told: Some(object(vec![
            (
                "reasons",
                Some(Json::List(of.reasons.iter().map(told).collect())),
            ),
            (
                "new",
                (!of.new.is_empty()).then(|| Json::List(new.collect())),
            ),
            ("kind", tried.kind.map(text)),
            ("proposed_kind", tried.proposed.map(text)),
            ("properties", words(tried.properties)),
        ])),
    }
}

/// The rejection kept, as its writer is told it: the first result of its
/// request key. Without the words, where they were destroyed.
pub(crate) fn first(of: Rejected) -> Checked<Rejection> {
    let told = of.told.unwrap_or(Json::Object(Vec::new()));
    let list = |key: &str| match told.get(key) {
        Some(Json::List(all)) => all.clone(),
        _ => Vec::new(),
    };
    let new = list("new").iter().filter_map(entity).collect();
    let words = list("reasons");
    let reasons = of.reasons.into_iter().enumerate();
    let reasons = reasons.map(|(n, why)| reason(why, words.get(n)));
    Ok(Rejection {
        first: true,
        checked_at: of.checked_at,
        new,
        reasons: reasons.collect::<Checked<_>>()?,
        warnings: Vec::new(),
    })
}

fn string(of: &Json, key: &str) -> Option<String> {
    of.get(key).and_then(Json::as_text).map(str::to_owned)
}

fn entity(of: &Json) -> Option<(String, Id)> {
    Some((string(of, "entity")?, Id::parse(&string(of, "id")?)?))
}

fn place(of: &Json) -> Option<Place> {
    Some(Place {
        rule: string(of, "rule")?,
        entity: string(of, "entity").and_then(|e| Id::parse(&e)),
        t: string(of, "at")?,
    })
}

fn reason(why: Why, words: Option<&Json>) -> Checked<Reason> {
    let part = |key| words.and_then(|w| string(w, key));
    let message = match words.and_then(|w| w.get("message")) {
        Some(Json::Object(by)) => {
            let of = |(k, v): &(String, Json)| Some((k.clone(), v.as_text()?.to_owned()));
            by.iter().filter_map(of).collect()
        }
        _ => BTreeMap::new(),
    };
    let by = match why.by {
        Ground::Constraint { address, module } => Source::Constraint { address, module },
        Ground::Rule(rule) => Source::Rule(rule),
        Ground::Code(word) => {
            let code = Code::of(&word);
            Source::Code(code.ok_or_else(|| fault(format!("{word}: a code not known")))?)
        }
    };
    let arose = words.and_then(|w| w.get("arose")).and_then(place);
    Ok(Reason {
        by,
        stage: why.stage,
        entity: why.entity,
        at: why.at,
        part: part("part"),
        message,
        not_computable: why.not_computable.map(|reason| NotComputable {
            reason,
            detail: part("detail").unwrap_or_default(),
            at: arose,
        }),
    })
}
