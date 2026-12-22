//! The pattern *detail* of the generated base: one entity, its title in the
//! head, its other properties in sections by the module that gives each
//! (D-366).

use std::collections::BTreeMap;
use std::fmt::Display;

use kernel::{Id, Kernel};
use model_store::door_48::EntityIs;
use model_store::door_48::SetResolver;
use presentation_page as page;
use read_gate::door_1 as release;

use crate::{Composer, Error};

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
        if let page::Title::Text(text) = c.title(e.properties.get(t))? {
            title = crate::words(&text);
        }
        head.push(page::Field {
            part: c.part(t),
            cell,
        });
    }
    let mut sections: BTreeMap<String, Vec<page::Field>> = BTreeMap::new();
    for (p, released) in &e.properties {
        if Some(p) == naming.as_ref() {
            continue;
        }
        let field = page::Field {
            part: c.part(p),
            cell: c.cell(Some(released))?,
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
    // What may be done to it, a heuristic: the kinds of action that change
    // one existing entity of its concept, and create none.
    let mut actions = Vec::new();
    for (address, k) in &c.base.kinds {
        let fits = k.entities.values().all(|(of, is)| match is {
            Some(EntityIs::Existing) => of.as_ref().is_some_and(|of| c.is_a(concept, of)),
            _ => false,
        });
        if fits && k.entities.len() == 1 && crate::form::whole(k, Some(entity.as_str())) {
            actions.push(page::Action {
                part: c.part(address),
                link: page::Link {
                    to: page::Address::Model(address.clone()),
                    on: Some(entity.as_str().to_owned()),
                },
            });
        }
    }
    let body = page::Detail {
        entity: entity.as_str().to_owned(),
        head,
        sections,
        related: Vec::new(),
        actions,
    };
    Ok((title, page::Body::Detail(body)))
}
