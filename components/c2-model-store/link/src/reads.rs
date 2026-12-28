//! **Who may read what**, of a set: for every read rule, what it opens or
//! closes, and of which concepts (D-82, D-181; the module text format, "The
//! read rule", rules 1, 2, 5, and 9) — ready for the read gate to judge.

use std::collections::{BTreeMap, BTreeSet};

use model_store_ir::Module;

use crate::set::{Address, Set};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadRule {
    pub address: Address,
    pub closes: bool,
    /// The concept it is written for, and those below it.
    pub concepts: BTreeSet<Address>,
    /// For the entity itself: whether it is there for the reader.
    pub whole: bool,
    /// The properties it opens, or closes. Of a rule for the entity itself:
    /// those its module knows — its own, and those of the modules it uses —,
    /// but none that is opened only when named.
    pub properties: BTreeSet<Address>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Readable {
    /// By address.
    pub rules: Vec<ReadRule>,
    /// Every concept, with itself and those above it.
    pub above: BTreeMap<Address, Vec<Address>>,
    /// The properties of an entity of each concept: recorded, and computed
    /// with no parameter.
    pub of: BTreeMap<Address, BTreeSet<Address>>,
    /// Personal (CONCEPT-20): recorded ones, and computed ones that say so.
    pub personal: BTreeSet<Address>,
    /// Those whose card does not say whether they are: of a draft alone. A
    /// computed one is held to nothing it passes on, and what passes a
    /// recorded one on is not held to say so.
    pub unsaid: BTreeSet<Address>,
    /// Those whose text is searched (D-198).
    pub searchable: BTreeSet<Address>,
    /// What names an entity of each concept that has a title (D-289).
    pub titles: BTreeMap<Address, Address>,
}

/// `store`: the modules of the set, with what each uses.
pub fn readable(set: &Set, store: &[&Module]) -> Readable {
    // A recorded property whose card does not say is taken as personal, and
    // never opened unnamed; a computed one as not. Where that one passes a
    // personal value on, the compiler refuses a card that says it is not,
    // and a version is frozen only if it says: a draft alone may be silent.
    let personal = |p: &crate::set::Property| p.personal.unwrap_or(!p.computed);
    let mut out = Readable::default();
    for (address, p) in &set.properties {
        if personal(p) {
            out.personal.insert(address.clone());
        }
        if p.personal.is_none() {
            out.unsaid.insert(address.clone());
        }
        if p.searchable {
            out.searchable.insert(address.clone());
        }
    }
    for concept in set.concepts.keys() {
        let above = set.ancestors(concept);
        let mut of: BTreeSet<Address> = set.applies_to(concept).into_keys().collect();
        let computed = set.concept_of.iter().filter(|(_, c)| above.contains(c));
        of.extend(computed.map(|(p, _)| p.clone()));
        of.retain(|p| set.properties.get(p).is_some_and(|p| p.parameters == 0));
        out.of.insert(concept.clone(), of);
        out.above.insert(concept.clone(), above);
        if let Some(title) = set.title_of(concept) {
            out.titles.insert(concept.clone(), title);
        }
    }
    for (address, r) in &set.read_rules {
        let Some(concept) = &r.concept else {
            continue;
        };
        let known = |module: &str| {
            let m = store.iter().find(|m| m.address.as_ref() == Some(&r.module));
            let uses = m.and_then(|m| m.uses.as_ref());
            module == r.module || uses.is_some_and(|u| u.contains_key(module))
        };
        let properties = match &r.properties {
            Some(named) => named.iter().cloned().collect(),
            None => {
                let opens =
                    |p: &crate::set::Property| !p.named_only && !personal(p) && known(&p.module);
                let of = set.properties.iter().filter(|(_, p)| opens(p));
                of.map(|(a, _)| a.clone()).collect()
            }
        };
        let below = set.concepts.keys().filter(|c| set.is_a(c, concept));
        out.rules.push(ReadRule {
            address: address.clone(),
            closes: r.closes,
            concepts: below.cloned().collect(),
            whole: r.properties.is_none(),
            properties,
        });
    }
    out
}
