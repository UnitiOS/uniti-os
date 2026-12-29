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

/// The part of a list asked for: after which entity, or found by which words.
pub(crate) type Part<'a> = (Option<&'a Id>, Option<&'a str>);

/// The columns of the generated base's list of a concept. **A personal
/// property is never a column but the title** (D-267, D-289); nor is one
/// whose card does not say. The rest, a heuristic: the title, then what has
/// one value — the required first, or asked when one is recorded, then the
/// concept's own module's — up to four.
pub(crate) fn columns<S>(c: &Composer<'_, '_, S>, concept: &str) -> Vec<String>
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
    chosen
}

/// The generated base's list of a concept.
pub(crate) fn of_concept<S>(
    c: &mut Composer<'_, '_, S>,
    concept: &str,
    part: Part<'_>,
) -> Result<(page::Label, page::Body), Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let chosen = columns(c, concept);
    let columns: Vec<page::Part> = chosen.iter().map(|a| c.part(a)).collect();
    let actions = c
        .base
        .kinds
        .keys()
        .filter(|k| records_alone(&c.base, k, concept))
        .filter_map(|k| {
            let own = c.own.iter().find(|(kind, _)| kind == k);
            let at = match own {
                Some((_, own)) => page::At::Own(*own),
                None if c.has_form(k) => page::At::Form(page::Link {
                    to: page::Address::Model(k.clone()),
                    on: None,
                    property: None,
                }),
                None => return None,
            };
            Some(page::Action {
                part: c.part(k),
                at,
            })
        })
        .collect();
    let mut list = rows(c, (concept, true), &chosen, columns, part)?;
    list.actions = actions;
    Ok((c.label(concept), page::Body::List(list)))
}

/// A list of a view module: its columns, its words over the cards' own.
pub(crate) fn of_view<S>(
    c: &mut Composer<'_, '_, S>,
    address: &str,
    view: &View,
    part: Part<'_>,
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
    let list = rows(c, (concept, false), &properties, parts, part)?;
    Ok((title, page::Body::List(list)))
}

/// The rows of a page of the list, as the read gate releases them. `titled`:
/// of the generated base, whose rows say their titles.
fn rows<S>(
    c: &mut Composer<'_, '_, S>,
    (concept, titled): (&str, bool),
    properties: &[String],
    columns: Vec<page::Part>,
    (after, search): Part<'_>,
) -> Result<page::List, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let asked: Vec<&str> = properties.iter().map(String::as_str).collect();
    let found = match search {
        None => {
            let page = release::Page { after, most: ROWS };
            let of = (concept, Some(&asked[..]));
            release::list(c.at, c.from, c.releases, &c.read, of, page)?
        }
        Some(text) => {
            let of = (concept, &asked[..]);
            release::search(c.at, c.from, c.releases, &c.read, of, (text, ROWS))?
        }
    };
    let rows = released(c, (Some(concept), titled), properties, &found.of)?;
    let (columns, rows) = titled_first(c, concept, (columns, rows), &found.of);
    let last = found.of.last().map(|e| e.id.as_str().to_owned());
    Ok(page::List {
        columns,
        rows,
        more: last.filter(|_| found.more && search.is_none()),
        search: c.searched(concept).then(|| page::Search {
            text: search.map(str::to_owned),
            more: found.more && search.is_some(),
        }),
        actions: Vec::new(),
    })
}

/// Where a name shown is only what one calls itself, the title stands first,
/// in a column of its own: the first is what a row is known and opened by
/// (F-90, 2).
pub(crate) fn titled_first<S>(
    c: &Composer<'_, '_, S>,
    concept: &str,
    (mut columns, mut rows): (Vec<page::Part>, Vec<page::Row>),
    found: &[release::Entity],
) -> (Vec<page::Part>, Vec<page::Row>)
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    // A name not among what was asked for is not told, nor claimed.
    if found.iter().any(|e| e.claims.is_some()) {
        columns.insert(0, c.part(concept));
        for row in &mut rows {
            let title = match row.title.clone() {
                page::Title::Text(text) => page::Cell::Values(page::Value::Text(text), Vec::new()),
                page::Title::None => page::Cell::Empty,
                page::Title::Signal(signal) => page::Cell::Signal(signal),
            };
            row.cells.insert(0, title);
        }
    }
    (columns, rows)
}

/// What was released, as rows. `concept`: whose title is among the
/// properties, where it has one. `titled`: where it is not, each entity's own
/// is asked; a view that leaves the title out is told none, for nothing is
/// released that nobody sees.
pub(crate) fn released<S>(
    c: &mut Composer<'_, '_, S>,
    (concept, titled): (Option<&str>, bool),
    properties: &[String],
    found: &[release::Entity],
) -> Result<Vec<page::Row>, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let naming = concept.and_then(|of| c.naming(of));
    let naming = naming.filter(|t| properties.contains(t));
    let mut rows = Vec::new();
    for e in found {
        let mut cells = Vec::new();
        for p in properties {
            cells.push(c.cell(e.properties.get(p))?);
        }
        let title = match &naming {
            Some(t) => c.title(e, t)?,
            None if titled => c.reference(&e.id)?.title,
            None => page::Title::None,
        };
        let shown = c.most_specific(&e.concepts);
        rows.push(page::Row {
            entity: e.id.as_str().to_owned(),
            concept: match &shown {
                Some(shown) => c.label(shown),
                None => crate::words("Something"),
            },
            title,
            link: shown.map(|shown| page::Link {
                to: page::Address::Model(shown),
                on: Some(e.id.as_str().to_owned()),
                property: None,
            }),
            cells,
        });
    }
    Ok(rows)
}
