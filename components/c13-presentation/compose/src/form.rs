//! The pattern *form* of the generated base: one kind of action, its parts
//! `given` as fields (the generated base, point 4).
//!
//! **The order of its fields is a heuristic** (F-48): grouped by the entity
//! of the action each is about; a group with more required fields first,
//! ties by the entity's name; within a group the required fields first,
//! then by the part's name. A view of the pattern form sets its own.

use std::fmt::Display;

use kernel::{Id, Kernel};
use model_store::door_48::SetResolver;
use model_store::door_48::{EntityIs, Given, TypeKind};
use presentation_page as page;

use crate::{Composer, Error};

/// Whether this build's form asks everything the kind needs: an existing
/// entity is the one acted on, and there is one at most; none is one of
/// several; every part names its entity and its property. To choose another
/// entity, or a property, comes with the search (slice 3).
pub(crate) fn whole(kind: &model_store::door_48::Kind, on: Option<&str>) -> bool {
    let existing = |(_, is): &&(Option<String>, Option<EntityIs>)| *is == Some(EntityIs::Existing);
    kind.entities.values().filter(existing).count() == usize::from(on.is_some())
        && kind
            .entities
            .values()
            .all(|(of, is)| of.is_some() && is.is_some())
        && kind.repeats.is_empty()
        && kind
            .given
            .values()
            .all(|g| g.entity.is_some() && g.property.is_some())
}

pub(crate) fn form<S>(
    c: &mut Composer<'_, '_, S>,
    address: &str,
    on: Option<&str>,
) -> Result<(page::Label, page::Body), Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    if let Some(on) = on {
        Id::parse(on).ok_or(Error::NotThere)?;
    }
    let kind = c.base.kinds[address].clone();
    if !whole(&kind, on) {
        return Err(Error::NotBuilt);
    }
    let mut groups: Vec<(usize, String, page::Group<page::Input>)> = Vec::new();
    for (entity, (concept, is)) in &kind.entities {
        let created = matches!(is, Some(EntityIs::New | EntityIs::ExistingOrNew));
        let mut given: Vec<(&String, &Given)> = kind
            .given
            .iter()
            .filter(|(_, g)| g.entity.as_ref() == Some(entity))
            .filter(|(_, g)| created || !g.when_new)
            .collect();
        if given.is_empty() {
            continue;
        }
        given.sort_by_key(|(name, g)| (!g.required, (*name).clone()));
        let required = given.iter().filter(|(_, g)| g.required).count();
        let mut items = Vec::new();
        for (name, g) in given {
            items.push(input(c, entity, name, g));
        }
        let part = match concept {
            Some(concept) => c.part(concept),
            None => page::Part {
                name: entity.clone(),
                label: crate::words(entity),
                card: None,
            },
        };
        groups.push((required, entity.clone(), page::Group { part, items }));
    }
    groups.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let body = page::Form {
        action: address.to_owned(),
        entities: kind
            .entities
            .iter()
            .map(|(name, (_, is))| page::Entity {
                name: name.clone(),
                on: on
                    .filter(|_| *is == Some(EntityIs::Existing))
                    .map(str::to_owned),
            })
            .collect(),
        reason_required: kind.reason_required,
        groups: groups.into_iter().map(|(_, _, g)| g).collect(),
    };
    Ok((c.label(address), page::Body::Form(body)))
}

fn input<S>(c: &Composer<'_, '_, S>, entity: &str, name: &str, g: &Given) -> page::Input
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let property = g.property.as_deref();
    let shape = property.and_then(|p| {
        let all = c.base.concepts.values().flat_map(|c| c.properties.iter());
        all.into_iter().find(|q| q.address == p).cloned()
    });
    let kind = match shape.as_ref().and_then(|s| s.of.clone()) {
        None => page::Kind::Text,
        Some(t) => match t.kind {
            TypeKind::Number => page::Kind::Number(Vec::new()),
            TypeKind::YesNo => page::Kind::YesNo,
            TypeKind::Date => page::Kind::Date,
            TypeKind::Instant => page::Kind::Instant,
            TypeKind::Choice => {
                let choices = shape
                    .as_ref()
                    .map(|s| s.choices.clone())
                    .unwrap_or_default();
                page::Kind::Choice(
                    choices
                        .iter()
                        .map(|a| page::Choice {
                            address: a.clone(),
                            label: c.label(a),
                        })
                        .collect(),
                )
            }
            TypeKind::Reference => match &t.to {
                Some(to) => page::Kind::Reference(c.card(to)),
                None => page::Kind::Text,
            },
            _ => page::Kind::Text,
        },
    };
    let part = match property {
        Some(p) => c.part(p),
        None => page::Part {
            name: name.to_owned(),
            label: crate::words(name),
            card: None,
        },
    };
    page::Input {
        part,
        entity: entity.to_owned(),
        given: name.to_owned(),
        kind,
        required: g.required,
        many: g.many,
        first: Vec::new(),
    }
}
