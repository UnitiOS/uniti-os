//! The pattern *detail* of the generated base: one entity, its title in the
//! head, its other properties in sections by the module that gives each
//! (D-366), a setting with the way to change it, and what refers to it.

use std::collections::BTreeMap;
use std::fmt::Display;

use kernel::{Id, Kernel};
use model_store::door_48::{SetResolver, TypeKind};
use presentation_page as page;
use read_gate::door_1 as release;

use crate::{Composer, Error, RELATED, ROWS, list};

pub(crate) fn detail<S>(
    c: &mut Composer<'_, '_, S>,
    concept: &str,
    entity: &Id,
) -> Result<(page::Label, page::Body), Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    // Every property some rule may open, the closed among them marked.
    let found = release::one(c.at, c.from, c.releases, &c.read, entity, None)?;
    let Some(e) = found.of else {
        return Err(Error::NotThere);
    };
    if !e.concepts.iter().any(|of| c.is_a(of, concept)) {
        return Err(Error::NotThere);
    }
    // The module that gives each property, known before the cells are made.
    let modules: BTreeMap<String, String> = c
        .base
        .concepts
        .values()
        .flat_map(|c| c.properties.iter())
        .map(|p| (p.address.clone(), p.module.clone()))
        .collect();
    let module_of = |p: &str| {
        modules
            .get(p)
            .cloned()
            .unwrap_or_else(|| p.rsplit_once('/').map_or("", |x| x.0).to_owned())
    };
    let mut head = Vec::new();
    let mut title = c.label(concept);
    let naming = c.naming(concept);
    if let Some(t) = &naming {
        let cell = c.cell(e.properties.get(t))?;
        if let page::Title::Text(text) = c.title(&e, t)? {
            title = crate::words(&text);
        }
        head.push(page::Field {
            part: c.part(t),
            cell,
            actions: Vec::new(),
        });
    }
    let mut sections: BTreeMap<String, Vec<page::Field>> = BTreeMap::new();
    for (p, released) in &e.properties {
        if Some(p) == naming.as_ref() {
            continue;
        }
        // One closed to them is not offered to be changed.
        let changes = match released {
            release::Cell::Closed => Vec::new(),
            _ => c.changes(p),
        };
        let field = page::Field {
            part: c.part(p),
            cell: c.cell(Some(released))?,
            actions: changes
                .iter()
                .map(|kind| page::Action {
                    part: c.part(kind),
                    at: page::At::Form(page::Link {
                        to: page::Address::Model(kind.clone()),
                        on: Some(entity.as_str().to_owned()),
                        property: Some(p.clone()),
                    }),
                })
                .collect(),
        };
        sections.entry(module_of(p)).or_default().push(field);
    }
    let sections = sections
        .into_iter()
        .map(|(module, items)| page::Group {
            part: c.module(&module),
            items,
        })
        .collect();
    // What may be done with it, a heuristic: the kinds of action it has one
    // place in — acted on, or named by what they record.
    let mut actions = Vec::new();
    for address in c.base.kinds.keys() {
        if !c.names(address) && c.place(address, &e.concepts).is_some() {
            actions.push(page::Action {
                part: c.part(address),
                at: page::At::Form(page::Link {
                    to: page::Address::Model(address.clone()),
                    on: Some(entity.as_str().to_owned()),
                    property: None,
                }),
            });
        }
    }
    let related = related(c, entity, &e.concepts)?;
    let body = page::Detail {
        entity: entity.as_str().to_owned(),
        head,
        sections,
        related,
        actions,
    };
    Ok((title, page::Body::Detail(body)))
}

/// The properties that may refer to an entity of these concepts, each with
/// the concepts it is of, but those that take it from one above them.
fn refers<S>(c: &Composer<'_, '_, S>, concepts: &[String]) -> BTreeMap<String, Vec<String>>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let mut by: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (address, concept) in &c.base.concepts {
        let above = concept.parent.as_ref();
        let above = above.and_then(|p| c.base.concepts.get(p));
        for p in &concept.properties {
            let refers = p.of.as_ref().filter(|t| t.kind == TypeKind::Reference);
            let to = refers.and_then(|t| t.to.as_ref());
            let here = to.is_some_and(|to| concepts.iter().any(|of| c.is_a(of, to)));
            let taken = above.is_some_and(|a| a.properties.iter().any(|q| q.address == p.address));
            if here && !p.computed && !taken {
                let of = by.entry(p.address.clone()).or_default();
                of.push(address.clone());
            }
        }
    }
    by
}

/// What refers to an entity, by each of these properties, a page of each.
fn lists<S>(
    c: &mut Composer<'_, '_, S>,
    entity: &Id,
    by: &BTreeMap<String, Vec<String>>,
    page: release::Page<'_>,
) -> Result<Vec<(String, Option<String>, page::List)>, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let mut asked: Vec<(&String, Option<&String>, Vec<String>)> = Vec::new();
    for (p, of) in by {
        let (one, mut columns) = match &of[..] {
            [one] => (Some(one), list::columns(c, one)),
            // Of several concepts: each named by its own title.
            _ => (None, Vec::new()),
        };
        columns.retain(|a| a != p);
        asked.push((p, one, columns));
    }
    let names: Vec<Vec<&str>> = asked
        .iter()
        .map(|(_, _, columns)| columns.iter().map(String::as_str).collect())
        .collect();
    let of: Vec<(&str, &[&str])> = asked
        .iter()
        .zip(&names)
        .map(|((p, _, _), columns)| (p.as_str(), &columns[..]))
        .collect();
    let found = release::referring(c.at, c.from, c.releases, &c.read, (entity, &of), page)?;
    let mut out = Vec::new();
    for ((p, one, columns), found) in asked.into_iter().zip(found) {
        let rows = list::released(c, (one.map(String::as_str), true), &columns, &found.of)?;
        let columns = columns.iter().map(|a| c.part(a)).collect();
        let (columns, rows) = match one {
            Some(one) => list::titled_first(c, one, (columns, rows), &found.of),
            None => (columns, rows),
        };
        let last = found.of.last().map(|e| e.id.as_str().to_owned());
        let of = page::List {
            columns,
            rows,
            more: last.filter(|_| found.more),
            search: None,
            actions: Vec::new(),
        };
        out.push((p.clone(), one.cloned(), of));
    }
    Ok(out)
}

/// A small list for each property that refers to it (the generated base,
/// point 3), of those there are: a property by which nothing refers, as far
/// as the reader may see, has none, and the page says that nothing else does.
fn related<S>(
    c: &mut Composer<'_, '_, S>,
    entity: &Id,
    concepts: &[String],
) -> Result<Vec<page::Related>, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let page = release::Page {
        after: None,
        most: RELATED,
    };
    let by = refers(c, concepts);
    let mut out = Vec::new();
    for (p, one, list) in lists(c, entity, &by, page)? {
        if !list.rows.is_empty() {
            out.push(page::Related {
                part: c.part(&p),
                of: one.map(|a| c.label(&a)),
                list: Ok(list),
            });
        }
    }
    Ok(out)
}

/// All that refer to an entity by one property, page by page (C6, "Reading
/// out", point 5).
pub(crate) fn referring<S>(
    c: &mut Composer<'_, '_, S>,
    concept: &str,
    (entity, by): (&Id, &str),
    after: Option<&Id>,
) -> Result<(page::Label, page::Body), Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let found = release::one(c.at, c.from, c.releases, &c.read, entity, Some(&[]))?;
    let concepts = found.of.ok_or(Error::NotThere)?.concepts;
    let mut refers = refers(c, &concepts);
    refers.retain(|p, _| p == by);
    if refers.is_empty() || !concepts.iter().any(|of| c.is_a(of, concept)) {
        return Err(Error::NotThere);
    }
    let page = release::Page { after, most: ROWS };
    let mut lists = lists(c, entity, &refers, page)?;
    let (_, _, list) = lists.pop().ok_or(Error::NotThere)?;
    let mut title = c.label(by);
    if let page::Title::Text(of) = c.reference(entity)?.title {
        title.text = format!("{}: {of}", title.text);
    }
    Ok((title, page::Body::List(list)))
}
