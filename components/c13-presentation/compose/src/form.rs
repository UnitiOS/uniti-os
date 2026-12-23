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
use model_store::door_48::{EntityIs, Given, Kind, Property, TypeKind};
use presentation_page as page;
use read_gate::door_1 as release;

use crate::{Composer, Error};

/// How many entities one is chosen from: a page of a list. More come with
/// the search.
const CHOICES: usize = 25;

/// Whether this build's form asks everything the kind needs: none of its
/// entities is one of several; every part names its entity and its property.
/// To name a property comes later.
fn whole(kind: &Kind) -> bool {
    !kind.entities.is_empty()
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

/// Where an entity there already stands in a kind of action: as one acted
/// on, or as what a part refers to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    Entity(String),
    Given(String),
}

impl<S> Composer<'_, '_, S>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    /// Whether the kind can be offered with nothing chosen yet: it has a
    /// door, a whole form, and acts on nothing that is there already.
    pub(crate) fn has_form(&self, address: &str) -> bool {
        self.kind(address).is_some_and(|k| {
            let mut is = k.entities.values().map(|(_, is)| *is);
            !is.any(|is| is == Some(EntityIs::Existing))
        })
    }

    fn kind(&self, address: &str) -> Option<&Kind> {
        let kind = self.base.kinds.get(address)?;
        (!self.no_door.contains(&address) && whole(kind)).then_some(kind)
    }

    /// The one place of the kind an entity of these concepts stands in:
    /// `None` where it fits none, or several, and it is not known which is
    /// meant.
    pub(crate) fn place(&self, address: &str, concepts: &[String]) -> Option<Place> {
        let kind = self.kind(address)?;
        let fits = |of: &str| concepts.iter().any(|c| self.is_a(c, of));
        let acted = kind.entities.iter().filter(|(_, (of, is))| {
            *is == Some(EntityIs::Existing) && of.as_deref().is_some_and(fits)
        });
        let named = kind.given.iter().filter(|(_, g)| {
            let to = self.refers(g);
            g.required && !g.many && to.as_deref().is_some_and(fits)
        });
        let acted = acted.map(|(name, _)| Place::Entity(name.clone()));
        let mut all = acted.chain(named.map(|(name, _)| Place::Given(name.clone())));
        all.next().filter(|_| all.next().is_none())
    }

    fn shape(&self, g: &Given) -> Option<&Property> {
        let mut all = self.base.concepts.values().flat_map(|c| &c.properties);
        all.find(|p| Some(&p.address) == g.property.as_ref())
    }

    /// The concept a part refers to, where it is another entity.
    fn refers(&self, g: &Given) -> Option<String> {
        let of = self.shape(g)?.of.as_ref()?;
        of.to.clone().filter(|_| of.kind == TypeKind::Reference)
    }

    /// The entities of a concept there for the reader, by their names.
    fn among(&mut self, concept: &str) -> Result<page::Among, Error> {
        let page = release::Page {
            after: None,
            most: CHOICES,
        };
        let of = (concept, Some(&[][..]));
        let found = release::list(self.at, self.from, self.releases, &self.read, of, page)?;
        let mut of = Vec::new();
        for e in &found.of {
            of.push(self.reference(&e.id)?);
        }
        let name = |r: &page::Reference| match &r.title {
            page::Title::Text(t) => (false, t.to_lowercase()),
            _ => (true, r.entity.clone()),
        };
        of.sort_by_key(name);
        Ok(page::Among {
            of,
            more: found.more,
        })
    }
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
    let kind = c.kind(address).cloned().ok_or(Error::NoForm)?;
    // The entity it is opened for is there for the reader, and has a place
    // in the kind; one that is not is as one closed (D-186).
    let mut stands = None;
    if let Some(on) = on {
        let on = Id::parse(on).ok_or(Error::NotThere)?;
        let found = release::one(c.at, c.from, c.releases, &c.read, &on, Some(&[]))?;
        let of = found.of.ok_or(Error::NotThere)?.concepts;
        let place = c.place(address, &of).ok_or(Error::NotThere)?;
        stands = Some((place, c.reference(&on)?));
    } else if !c.has_form(address) {
        return Err(Error::NoForm);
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
            let at = Place::Given(name.clone());
            let of = stands.iter().find(|(place, _)| *place == at);
            let of = of.map(|(_, r)| page::Among {
                of: vec![r.clone()],
                more: false,
            });
            items.push(input(c, (entity, name), g, of)?);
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
    let mut entities = Vec::new();
    for (name, (concept, is)) in &kind.entities {
        let at = Place::Entity(name.clone());
        let on = stands.iter().find(|(place, _)| *place == at);
        let is = match (on, concept) {
            (Some((_, r)), _) => page::Stands::On(r.clone()),
            (None, Some(concept)) if *is == Some(EntityIs::Existing) => {
                let among = c.among(concept)?;
                let first = only(&among).cloned();
                page::Stands::Chosen(c.card(concept), among, first)
            }
            _ => page::Stands::New,
        };
        entities.push(page::Entity {
            name: name.clone(),
            is,
        });
    }
    let body = page::Form {
        action: address.to_owned(),
        entities,
        confirm: c.confirmed.contains(&address),
        reason_required: kind.reason_required,
        groups: groups.into_iter().map(|(_, _, g)| g).collect(),
    };
    Ok((c.label(address), page::Body::Form(body)))
}

/// The one proposed where one must be chosen: the only one there.
fn only(among: &page::Among) -> Option<&page::Reference> {
    match &among.of[..] {
        [one] if !among.more => Some(one),
        _ => None,
    }
}

/// `among`: what it is, where the form was opened for it.
fn input<S>(
    c: &mut Composer<'_, '_, S>,
    (entity, name): (&str, &str),
    g: &Given,
    among: Option<page::Among>,
) -> Result<page::Input, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let property = g.property.as_deref();
    let shape = c.shape(g).cloned();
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
                Some(to) => {
                    let among = match among {
                        Some(among) => among,
                        None => c.among(to)?,
                    };
                    page::Kind::Reference(c.card(to), among)
                }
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
    let first = match &kind {
        page::Kind::Reference(_, among) if g.required => only(among),
        _ => None,
    };
    let first = first.cloned().map(page::Value::Reference);
    Ok(page::Input {
        part,
        entity: entity.to_owned(),
        given: name.to_owned(),
        required: g.required,
        many: g.many,
        first: first.into_iter().collect(),
        kind,
    })
}
