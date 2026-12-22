//! The pattern *list*: of a concept, in the generated base; of a view of a
//! view module (B-6).

use std::fmt::Display;

use kernel::{Id, Kernel};
use model_store::door_48::SetResolver;
use model_store::door_48::{Base, EntityIs, View, ViewBody};
use presentation_page as page;
use read_gate::door_1 as release;

use crate::{Composer, Error, ROWS};

/// How many columns the generated base shows, at most: a heuristic.
const COLUMNS: usize = 4;

/// Whether a kind of action records an entity of this concept alone — one
/// new entity in the action, and it of the concept: as "record a person".
pub(crate) fn records_alone(base: &Base, kind: &str, concept: &str) -> bool {
    let Some(k) = base.kinds.get(kind) else {
        return false;
    };
    let new: Vec<&Option<String>> = k
        .entities
        .values()
        .filter(|(_, is)| *is == Some(EntityIs::New))
        .map(|(c, _)| c)
        .collect();
    matches!(new.as_slice(), [Some(c)] if c == concept)
}

/// The concepts the navigation lists, a heuristic: those a kind of action
/// records one at a time.
pub(crate) fn recorded_alone(base: &Base, concept: &str) -> bool {
    base.kinds.keys().any(|k| records_alone(base, k, concept))
}

/// The generated base's list of a concept. **A personal property is never a
/// column but the title** (D-267, D-289); nor is one whose card does not say.
/// The rest of its columns, a heuristic: the title, then what has one value — the required first, or asked when one
/// is recorded, then the concept's own module's — up to four.
pub(crate) fn of_concept<S>(
    c: &mut Composer<'_, '_, S>,
    concept: &str,
    after: Option<&Id>,
) -> Result<(page::Label, page::Body), Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let shape = &c.base.concepts[concept];
    let mut chosen: Vec<String> = c.naming(concept).into_iter().collect();
    let mut rest: Vec<&model_store::door_48::Property> = shape
        .properties
        .iter()
        .filter(|p| {
            p.personal == Some(false)
                && !p.computed
                && !p.of.as_ref().is_some_and(|t| t.many)
                && !chosen.contains(&p.address)
        })
        .collect();
    // What is required first — of the concept, or when one is recorded —,
    // then the concept's own module's.
    let asked: Vec<&String> = c
        .base
        .kinds
        .iter()
        .filter(|(k, _)| records_alone(&c.base, k, concept))
        .flat_map(|(_, k)| k.given.values())
        .filter(|g| g.required)
        .filter_map(|g| g.property.as_ref())
        .collect();
    let first = |p: &model_store::door_48::Property| p.required || asked.contains(&&p.address);
    rest.sort_by_key(|p| (!first(p), p.module != shape.module, p.address.clone()));
    for p in rest {
        if chosen.len() == COLUMNS {
            break;
        }
        chosen.push(p.address.clone());
    }
    let columns: Vec<page::Part> = chosen.iter().map(|a| c.part(a)).collect();
    let actions = c
        .base
        .kinds
        .keys()
        .filter(|k| records_alone(&c.base, k, concept))
        .filter(|k| c.has_form(k, None))
        .map(|k| page::Action {
            part: c.part(k),
            link: page::Link {
                to: page::Address::Model(k.clone()),
                on: None,
            },
        })
        .collect();
    let mut list = rows(c, concept, &chosen, columns, after)?;
    list.actions = actions;
    Ok((c.label(concept), page::Body::List(list)))
}

/// A list of a view module: its columns, its words over the cards' own.
pub(crate) fn of_view<S>(
    c: &mut Composer<'_, '_, S>,
    address: &str,
    view: &View,
    after: Option<&Id>,
) -> Result<(page::Label, page::Body), Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let ViewBody::List { concept, columns } = &view.body;
    let parts: Vec<page::Part> = columns
        .iter()
        .map(|col| {
            let own = col.label.as_ref().and_then(|l| c.pick(l));
            page::Part {
                name: col.name.clone(),
                label: own.unwrap_or_else(|| c.label(&col.property)),
                card: Some(c.card(&col.property)),
            }
        })
        .collect();
    let properties: Vec<String> = columns.iter().map(|col| col.property.clone()).collect();
    let title = c.label(address);
    let list = rows(c, concept, &properties, parts, after)?;
    Ok((title, page::Body::List(list)))
}

/// The rows of a page of the list, as the read gate releases them.
fn rows<S>(
    c: &mut Composer<'_, '_, S>,
    concept: &str,
    properties: &[String],
    columns: Vec<page::Part>,
    after: Option<&Id>,
) -> Result<page::List, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let asked: Vec<&str> = properties.iter().map(String::as_str).collect();
    let found = release::list(
        c.at,
        c.from,
        c.releases,
        &c.read,
        (concept, Some(&asked)),
        release::Page { after, most: ROWS },
    )?;
    let mut rows = Vec::new();
    for e in &found.of {
        let mut cells = Vec::new();
        for p in properties {
            cells.push(c.cell(e.properties.get(p))?);
        }
        let shown = c
            .most_specific(&e.concepts)
            .unwrap_or_else(|| concept.to_owned());
        rows.push(page::Row {
            entity: e.id.as_str().to_owned(),
            concept: c.label(&shown),
            link: Some(page::Link {
                to: page::Address::Model(shown),
                on: Some(e.id.as_str().to_owned()),
            }),
            cells,
        });
    }
    let more = found
        .more
        .then(|| found.of.last().map(|e| e.id.as_str().to_owned()));
    Ok(page::List {
        columns,
        rows,
        more: more.flatten(),
        actions: Vec::new(),
    })
}
