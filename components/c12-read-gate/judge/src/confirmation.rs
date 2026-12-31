//! **What a person is shown before they confirm an act** (D-173, D-178): the
//! act, the organisation, who they are, and each entity the act is about —
//! released whole, with that person as reader, or not at all.

use std::fmt::Display;

use evaluator::door_4::Answer;
use evaluator::{Value, door_1 as ask};
use kernel::{Id, Kernel};
use model_store::ModelStore;
use model_store::door_1::SetResolver;
use model_store::door_2::{self as cards, CardWords};
use reactions_and_clock::Clock;

use crate::reading::{Cell, Claims, Request, Shown, of_a_person};
use crate::{Asked, Error, Releases};

const ORGANISATION: &str = "uniti-base/system/Organisation";
/// Held by the organisation the kernel is of, and by no other one recorded
/// in it.
const INSTALLED: &str = "uniti-base/system/installed_application";

/// An entity as the page names it.
#[derive(Clone, Debug, PartialEq)]
pub struct Named {
    pub id: Id,
    pub concept: CardWords,
    /// `None` where it has no title, or none is recorded.
    pub title: Option<String>,
    /// Where the title is only what it calls itself.
    pub claims: Option<Claims>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Confirmation {
    pub act: CardWords,
    pub organisation: Named,
    pub person: Named,
    /// In the order asked: the words of the property, and what stands there.
    pub parts: Vec<(CardWords, Named)>,
    /// Whether the person may see each property asked about, and there is one.
    pub also: Vec<bool>,
}

impl Request<'_> {
    /// `None`: closed to the reader, itself or its title.
    pub(crate) fn named(&self, id: &Id) -> Result<Option<Named>, Error> {
        let Some((set, readable)) = &self.then else {
            return Ok(None);
        };
        let concepts = self.concepts(id)?;
        let Some(there) = self.entity(id, &concepts, Some(&[]))? else {
            return Ok(None);
        };
        // The lowest of those it is: the one with the most above it.
        let above = |c: &&String| readable.above.get(*c).map_or(0, Vec::len);
        let Some(concept) = there.concepts.iter().max_by_key(above) else {
            return Ok(None);
        };
        let Some(words) = cards::words(self.judge.graph, set, concept)? else {
            return Ok(None);
        };
        let (mut title, mut claims) = (None, None);
        if let Some(p) = readable.titles.get(concept) {
            let read = self.entity(id, &concepts, Some(&[p.as_str()]))?;
            title = match read.and_then(|mut e| {
                claims = e.claims.take();
                e.properties.remove(p)
            }) {
                Some(Cell::Shown(Shown::Value(Value::Text { text, .. }))) => Some(text.to_string()),
                Some(Cell::Shown(Shown::Value(Value::Empty))) => None,
                // Closed, or not told why: not confirmed on a guess.
                _ => return Ok(None),
            };
        }
        Ok(Some(Named {
            id: id.clone(),
            concept: words,
            title,
            claims,
        }))
    }

    /// The organisation the kernel is of. Which it is, a mechanism finds;
    /// its name is released as any.
    pub(crate) fn organisation(&self) -> Result<Option<Id>, Error> {
        let Some((set, _)) = &self.then else {
            return Ok(None);
        };
        let (kernel, graph) = (self.judge.kernel, self.judge.graph);
        for (id, concepts) in
            ask::entities(kernel, &self.judge.t, self.r, &[ORGANISATION.to_owned()])?
        {
            if !concepts.iter().any(|c| c == ORGANISATION) {
                continue;
            }
            let at = (&self.judge.t, self.r);
            let is = ask::values(kernel, graph, set, &id, &[INSTALLED], at)?;
            if matches!(&is[..], [Answer::Value(Value::Text { .. })]) {
                return Ok(Some(id));
            }
        }
        Ok(None)
    }
}

/// `act`: the address of its kind; `parts`: the properties it gives, each
/// with the entity that stands there. `None`: a part is closed to the person,
/// who then cannot confirm it. `also`: properties the page would tell of an
/// entity; that one is closed closes nothing else.
pub fn confirmation<S>(
    at: (&Kernel, &ModelStore),
    from: (&S, &Clock),
    releases: &mut Releases,
    asked: &Asked<'_>,
    act: &str,
    parts: &[(&str, &Id)],
    also: &[(&Id, &str)],
) -> Result<Option<Confirmation>, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    of_a_person(asked)?;
    let Some(request) = Request::new(at, from, asked)? else {
        return Ok(None);
    };
    let found = whole(&request, asked.reader, act, parts, also)?;
    request.release(releases)?;
    Ok(found)
}

fn whole(
    request: &Request<'_>,
    reader: &Id,
    act: &str,
    parts: &[(&str, &Id)],
    also: &[(&Id, &str)],
) -> Result<Option<Confirmation>, Error> {
    let Some((set, _)) = &request.then else {
        return Ok(None);
    };
    let words = |address: &str| cards::words(request.judge.graph, set, address);
    let (Some(act), Some(organisation)) = (words(act)?, request.organisation()?) else {
        return Ok(None);
    };
    let organisation = request.named(&organisation)?;
    let (Some(organisation), Some(person)) = (organisation, request.named(reader)?) else {
        return Ok(None);
    };
    let mut out = Vec::new();
    for (property, entity) in parts {
        let (Some(label), Some(named)) = (words(property)?, request.named(entity)?) else {
            return Ok(None);
        };
        out.push((label, named));
    }
    let mut open = Vec::new();
    for (of, property) in also {
        let concepts = request.concepts(of)?;
        let read = request.entity(of, &concepts, Some(&[property]))?;
        let cell = read.and_then(|mut e| e.properties.remove(*property));
        open.push(matches!(cell, Some(Cell::Shown(_))));
    }
    Ok(Some(Confirmation {
        act,
        organisation,
        person,
        parts: out,
        also: open,
    }))
}
