//! **The schema of the doors, for one reader** (D-110, D-183, D-186): of
//! what there is to read, what some rule *may* open **to them** (F-91). A
//! rule that asks only of the reader is worked out, as for a reading, and so
//! is a closing; one that asks of the entity counts as *may*, of whatever is
//! recorded: so the schema says nothing of any entity but the reader.
//!
//! **What is cut leaves no sign**: nothing kept names it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;

use kernel::Kernel;
use model_store::ModelStore;
use model_store::door_1::SetResolver;
use model_store::door_33::Schema;
use reactions_and_clock::Clock;

use crate::Error;
use crate::reading::{Asked, Request};

/// Of the set installed now alone: another's rules would be judged by other
/// modules than it is of.
pub fn schema<S>(
    at: (&Kernel, &ModelStore),
    from: (&S, &Clock),
    asked: &Asked<'_>,
    whole: &Schema,
) -> Result<Schema, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    if asked.r.is_some() {
        return Err(Error::Wrong("the schema is of what is known now".into()));
    }
    let request = Request::new(at, from, asked)?;
    let now = |r: &Request<'_>| r.then.as_ref().is_some_and(|(set, _)| *set == whole.set);
    let Some(request) = request.filter(now) else {
        return Err(Error::Wrong("not the schema of what is installed".into()));
    };

    let mut concepts = BTreeMap::new();
    for (address, c) in &whole.concepts {
        if request.judge.may_be_there(address)? {
            concepts.insert(address.clone(), c.clone());
        }
    }
    let mut told = BTreeSet::new();
    for (address, c) in &mut concepts {
        let mut cut = BTreeSet::new();
        for p in c.properties.keys() {
            if !request.may_tell(address, p)? {
                cut.insert(p.clone());
            }
        }
        c.properties.retain(|p, _| !cut.contains(p));
        told.extend(c.properties.keys().cloned());
        c.title = c.title.take().filter(|t| c.properties.contains_key(t));
    }
    let there: BTreeSet<String> = concepts.keys().cloned().collect();
    for c in concepts.values_mut() {
        c.above.retain(|a| there.contains(a));
        c.referring.retain(|p| told.contains(p));
    }

    let mut properties = whole.properties.clone();
    properties.retain(|p, _| told.contains(p));
    let mut named: BTreeSet<String> = there.union(&told).cloned().collect();
    for p in properties.values_mut() {
        named.extend(p.choices.iter().cloned());
        if let Some(of) = &mut p.of {
            // Open, it still says that it refers to something, as a reading
            // of it does; not to what.
            let is_cut = |a: &String| whole.concepts.contains_key(a) && !there.contains(a);
            of.to = of.to.take().filter(|a| !is_cut(a));
            named.extend(of.to.clone());
        }
    }
    let mut words = whole.words.clone();
    words.retain(|a, _| named.contains(a));
    Ok(Schema {
        set: whole.set.clone(),
        concepts,
        properties,
        words,
    })
}
