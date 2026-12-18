//! The facts of an example taken from another (`as_in`), in this module or
//! one it uses: the other exists, the chain ends, and no label is written
//! twice along it (`example.1`, D-160). What an example computes, accepts,
//! or rejects is found by running it.

use crate::set::{Kind, Linker};
use model_store_ir::{Body, Example, Module};
use std::collections::BTreeSet;

pub(crate) fn check(l: &mut Linker, members: &[&Module]) {
    for m in members {
        for (name, card) in m.cards.iter().flatten() {
            if let Body::Example(e) = &card.body {
                chain(l, m, name, e);
            }
        }
    }
}

fn chain(l: &mut Linker, m: &Module, name: &str, e: &Example) {
    let path = format!("content.{name}.facts.as_in");
    let mut seen = BTreeSet::from([format!(
        "{}/{name}",
        m.address.as_deref().unwrap_or_default()
    )]);
    let mut labels: BTreeSet<&str> = labels(e).collect();
    let (mut at, mut example) = (m, e);
    while let Some(next) = example.facts.as_ref().and_then(|f| f.as_in.as_ref()) {
        let Some(address) = l.resolve_as(at, &path, next, Kind::Example, "example.1") else {
            return;
        };
        if !seen.insert(address.clone()) {
            let why = format!("the chain of examples comes back to {address}");
            return l.bad(m, &path, "example.1", why);
        }
        let (module, short) = address.rsplit_once('/').unwrap_or_default();
        let found = l.members.get(module).copied();
        let card = found.and_then(|m| m.cards.as_ref()?.get(short));
        let (Some(found), Some(Body::Example(e))) = (found, card.map(|c| &c.body)) else {
            // Of a form read in a later stage.
            return;
        };
        for label in facts(e) {
            if !labels.insert(label) {
                let why = format!("the label {label:?} is written again in {address}");
                l.bad(m, &path, "example.1", why);
            }
        }
        (at, example) = (found, e);
    }
}

/// The labels of the facts an example starts from.
fn facts(e: &Example) -> impl Iterator<Item = &str> {
    let rows = e.facts.as_ref().and_then(|f| f.rows.as_ref());
    rows.into_iter().flatten().map(|f| f.label.as_str())
}

/// Every label of an example: those it starts from, and its action's.
fn labels(e: &Example) -> impl Iterator<Item = &str> {
    let action = e.action.as_ref().and_then(|a| a.facts.as_ref());
    facts(e).chain(action.into_iter().flatten().map(|f| f.label.as_str()))
}
