//! C13 — Presentation: **composing a page** — door 1, as far as slice 2 of
//! stage 1 (B-6): the generated base's list, detail, and form, and the
//! views of the pattern list of a view module.
//!
//! Specification (v1.0.6): `specification/spec/3-components/c13-presentation/01-concept.md`,
//! "Its doors", door 1; the generated base, `04-generated-base.md`; the
//! form of a view, `02-form-of-a-view.md`. The page description is F-35; the
//! order of a form's fields, F-48.
//!
//! Composed as path 7 of §2 says, steps 3 – 5: **the time read once**, and
//! passed to every reading of the page (D-368); the structure from the
//! graph (door 48); **every content, the model's words included, asked of
//! the read gate as the reader** — what it closes is a locked signal, never
//! left out in silence and never empty.
//!
//! **Heuristics, no promise** (the generated base, point 8; D-267): which
//! columns a list shows, what goes in a detail's head, what a list and a
//! detail offer to do, which concepts the navigation lists. A part is named
//! by the address it points to, which is promised; its place is not.
//!
//! *Not yet:* a page at another time, the sort asked for, conditions for
//! showing, named readings, things to handle, the language of a person, and
//! "would be rejected now" (stage 3).

mod detail;
mod form;
mod list;

use std::collections::BTreeMap;
use std::fmt::Display;

use kernel::{Id, Kernel};
use model_store::ModelStore;
use model_store::door_48::{self as structure, Base, SetFingerprint, SetResolver, View};
use presentation_page as page;
use reactions_and_clock::{Clock, door_1 as clock};
use read_gate::Releases;
use read_gate::door_1::{self as release, CardWords};

pub use read_gate::Error as Unread;

/// The page asked for, by whom.
#[derive(Clone, Copy, Debug)]
pub struct Asked<'a> {
    /// Recognised by identity, carried by the doors in; never from the
    /// request.
    pub reader: &'a Id,
    /// None: where a person begins — the first page of their navigation.
    pub page: Option<&'a page::Link>,
    /// The page of a list: the last entity of the page before.
    pub after: Option<&'a Id>,
    /// The words a list is searched by.
    pub search: Option<&'a str>,
    /// The language the reader reads in (D-225).
    pub language: &'a str,
    /// The kinds of action the doors in have no door for: neither offered
    /// nor given a form, since what a form sends would reach nothing.
    pub no_door: &'a [&'a str],
    /// Those a person confirms on the system's own page (D-173).
    pub confirmed: &'a [&'a str],
    /// Of those, the parts that page states itself, each with its kind: a form
    /// does not ask for them.
    pub stated: &'a [(&'a str, &'a str)],
    /// Those with no door that a person makes on a page of identity's own,
    /// from its beginning: offered where they record, and led to that page.
    pub own: &'a [(&'a str, page::Own)],
}

#[derive(Debug)]
pub enum Error {
    /// No page at that address in the set, or no entity there for the
    /// reader: never said which.
    NotThere,
    /// There is no form for this kind of action: it has no door, or asks for
    /// what this build cannot show yet — never shown as if it were whole.
    NoForm,
    /// The request says something this page has no use for: never passed
    /// over in silence.
    NotAsked(&'static str),
    /// Nothing is installed yet: the kernel was not born.
    NotBorn,
    Read(read_gate::Error),
    Model(model_store::Error),
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NotThere => f.write_str("there is no such page"),
            Error::NoForm => f.write_str("there is no form for this kind of action"),
            Error::NotAsked(why) => f.write_str(why),
            Error::NotBorn => f.write_str("nothing is installed yet"),
            Error::Read(e) => write!(f, "{e}"),
            Error::Model(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<read_gate::Error> for Error {
    fn from(e: read_gate::Error) -> Error {
        Error::Read(e)
    }
}

impl From<model_store::Error> for Error {
    fn from(e: model_store::Error) -> Error {
        Error::Model(e)
    }
}

/// How many rows a page of a list holds.
const ROWS: usize = 25;
/// How many of those that refer to an entity its own page shows, of each
/// property.
const RELATED: usize = 10;

/// Composes the page asked for, for its reader, at one instant.
pub fn compose<S>(
    at: (&Kernel, &ModelStore),
    from: (&S, &Clock),
    releases: &mut Releases,
    asked: &Asked<'_>,
) -> Result<page::Page, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    // One instant per page (D-368).
    let now = clock::instant(from.1);
    let read = release::Asked {
        reader: asked.reader,
        on_behalf: release::OnBehalf::Themselves,
        now: Some(now),
        t: None,
        r: None,
    };
    let first = release::model(at, from, &read, &[])?;
    let (Some(set), Some(time)) = (first.set, first.at) else {
        return Err(Error::NotBorn);
    };
    let base = structure::base(at.1, &set)?;
    let views = structure::views(at.1, &set)?;
    let mut c = Composer {
        at,
        from,
        releases,
        read,
        set,
        base,
        views,
        words: BTreeMap::new(),
        language: asked.language,
        titles: BTreeMap::new(),
        no_door: asked.no_door,
        confirmed: asked.confirmed,
        stated: asked.stated,
        own: asked.own,
    };
    c.words = c.all_words()?;
    let navigation = c.navigation();
    let first_page = || navigation.first()?.items.first().map(|e| &e.link);
    let page = asked
        .page
        .or_else(first_page)
        .ok_or(Error::NotThere)?
        .clone();
    let (page::Address::Model(address) | page::Address::View(address)) = &page.to;
    if !c.told(address) {
        return Err(Error::NotThere);
    }
    // Before anything is read: what is refused releases nothing.
    let (on, property) = (page.on.is_some(), page.property.is_some());
    let (list, whole) = match &page.to {
        page::Address::Model(a) if c.base.concepts.contains_key(a) => (on == property, !on),
        page::Address::Model(_) => (false, false),
        page::Address::View(_) => (true, true),
    };
    if property && !(on && matches!(page.to, page::Address::Model(_))) {
        return Err(Error::NotAsked(
            "`property` is of an entity the page is `on`",
        ));
    }
    if asked.after.is_some() && !list {
        return Err(Error::NotAsked("`after` is of a list"));
    }
    if asked.search.is_some() && !whole {
        return Err(Error::NotAsked("`search` is of the list of a concept"));
    }
    // What is found is in the order of its match, and has no next page.
    if asked.after.is_some() && asked.search.is_some() {
        return Err(Error::NotAsked("`after` or `search`, not both"));
    }
    let part = (asked.after, asked.search);
    let (title, body) = match &page.to {
        page::Address::Model(address) => {
            if c.base.concepts.contains_key(address) {
                let entity = page.on.as_deref().map(Id::parse);
                match (entity, &page.property) {
                    (Some(None), _) => return Err(Error::NotThere),
                    (Some(Some(entity)), None) => detail::detail(&mut c, address, &entity)?,
                    (Some(Some(entity)), Some(by)) => {
                        detail::referring(&mut c, address, (&entity, by), asked.after)?
                    }
                    (None, _) => list::of_concept(&mut c, address, part)?,
                }
            } else if c.base.kinds.contains_key(address) {
                form::form(
                    &mut c,
                    address,
                    (page.on.as_deref(), page.property.as_deref()),
                )?
            } else {
                return Err(Error::NotThere);
            }
        }
        page::Address::View(address) => {
            if page.on.is_some() {
                return Err(Error::NotAsked("a view of a list is `on` nothing"));
            }
            let view = c.views.get(address).cloned().ok_or(Error::NotThere)?;
            list::of_view(&mut c, address, &view, part)?
        }
    };
    let reader = c.reference(asked.reader)?;
    let frame = page::Frame {
        page,
        reader,
        title,
        language: asked.language.to_owned(),
        times: page::Times {
            valid: time.clone(),
            known: time,
            now: true,
        },
        scope: match first.scope {
            release::Scope::AsFarAsYouMaySee => words("As far as you may see."),
        },
        navigation,
    };
    Ok(page::Page { frame, body })
}

/// What one page is composed with.
pub(crate) struct Composer<'a, 'r, S> {
    pub at: (&'a Kernel, &'a ModelStore),
    pub from: (&'a S, &'a Clock),
    pub releases: &'r mut Releases,
    pub read: release::Asked<'a>,
    #[allow(dead_code)]
    pub set: SetFingerprint,
    pub base: Base,
    pub views: BTreeMap<String, View>,
    /// The words of the model released to the reader, by address.
    pub words: BTreeMap<String, CardWords>,
    pub language: &'a str,
    /// Entities referred to, once each: the concept, its label, the title.
    pub titles: BTreeMap<Id, (Option<String>, page::Label, page::Title)>,
    pub no_door: &'a [&'a str],
    pub confirmed: &'a [&'a str],
    pub stated: &'a [(&'a str, &'a str)],
    pub own: &'a [(&'a str, page::Own)],
}

impl<S> Composer<'_, '_, S>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    /// The words of every card the page may name, asked once.
    fn all_words(&self) -> Result<BTreeMap<String, CardWords>, Error> {
        let mut addresses: Vec<&str> = Vec::new();
        for (a, c) in &self.base.concepts {
            addresses.push(a);
            addresses.extend(c.properties.iter().map(|p| p.address.as_str()));
            for p in &c.properties {
                addresses.extend(p.choices.iter().map(String::as_str));
            }
        }
        addresses.extend(self.base.kinds.keys().map(String::as_str));
        addresses.extend(self.views.keys().map(String::as_str));
        addresses.sort_unstable();
        addresses.dedup();
        Ok(release::model(self.at, self.from, &self.read, &addresses)?.words)
    }

    /// Words in the reader's language, or in another, marked (D-281).
    fn pick(&self, by: &BTreeMap<String, String>) -> Option<page::Label> {
        if let Some(text) = by.get(self.language) {
            return Some(page::Label {
                text: text.clone(),
                language: None,
            });
        }
        // English is the main language (F-8).
        let (language, text) = by.get_key_value("en").or_else(|| by.iter().next())?;
        Some(page::Label {
            text: text.clone(),
            language: Some(language.clone()),
        })
    }

    /// Whether the read gate tells the reader of this card at all (D-82,
    /// point 7): of one it does not, there is no page and no entry.
    fn told(&self, address: &str) -> bool {
        self.words.contains_key(address)
    }

    /// The label of a card; where it has none, or is not told, its name.
    pub(crate) fn label(&self, address: &str) -> page::Label {
        let told = self.words.get(address).and_then(|w| self.pick(&w.label));
        // A choice inside its list has no words of its own (standard, 03 §2.6):
        // its name, as one reads it.
        told.unwrap_or_else(|| words(&name(address).replace('_', " ")))
    }

    pub(crate) fn card(&self, address: &str) -> page::Card {
        let definition = self
            .words
            .get(address)
            .and_then(|w| self.pick(&w.definition));
        page::Card {
            address: address.to_owned(),
            label: self.label(address),
            definition: definition.unwrap_or_else(|| page::Label {
                text: String::new(),
                language: None,
            }),
        }
    }

    /// A part named by the address it points to (D-267).
    pub(crate) fn part(&self, address: &str) -> page::Part {
        page::Part {
            name: address.to_owned(),
            label: self.label(address),
            card: Some(self.card(address)),
        }
    }

    /// A module as a group of a page: its last name, as words.
    pub(crate) fn module(&self, module: &str) -> page::Part {
        let last = name(module).replace(['-', '_'], " ");
        let mut chars = last.chars();
        let text = match chars.next() {
            Some(first) => first.to_uppercase().chain(chars).collect(),
            None => last,
        };
        page::Part {
            name: module.to_owned(),
            label: page::Label {
                text,
                language: None,
            },
            card: None,
        }
    }

    /// The navigation by default (the generated base, point 6): the lists
    /// of concepts grouped by module, then the views of the view modules,
    /// grouped by module. Which concepts, a heuristic: those a kind of
    /// action records one at a time. **The modules with a list a person may
    /// add to come first**, so that the first entry — the page opened first
    /// (D-375) — is none that only the system fills, nor one of
    /// acts to confirm.
    fn navigation(&self) -> Vec<page::Group<page::Entry>> {
        let mut groups: BTreeMap<&str, Vec<page::Entry>> = BTreeMap::new();
        for (address, c) in &self.base.concepts {
            if !self.told(address) || !list::recorded_alone(&self.base, address) {
                continue;
            }
            groups.entry(&c.module).or_default().push(page::Entry {
                label: self.label(address),
                link: page::Link {
                    to: page::Address::Model(address.clone()),
                    on: None,
                    property: None,
                },
            });
        }
        let mut views: BTreeMap<&str, Vec<page::Entry>> = BTreeMap::new();
        for (address, v) in &self.views {
            if !self.told(address) {
                continue;
            }
            views.entry(&v.module).or_default().push(page::Entry {
                label: self.label(address),
                link: page::Link {
                    to: page::Address::View(address.clone()),
                    on: None,
                    property: None,
                },
            });
        }
        let group = |(module, mut items): (&str, Vec<page::Entry>)| {
            items.sort_by(|a, b| a.label.text.cmp(&b.label.text));
            page::Group {
                part: self.module(module),
                items,
            }
        };
        let filled = |e: &page::Entry| match &e.link.to {
            page::Address::Model(concept) => {
                let mut kinds = self.base.kinds.keys();
                kinds.any(|k| {
                    let recorded = list::records_alone(&self.base, k, concept) && self.has_form(k);
                    recorded && !self.confirmed.contains(&k.as_str())
                })
            }
            page::Address::View(_) => false,
        };
        let mut out: Vec<page::Group<page::Entry>> = groups.into_iter().map(group).collect();
        out.sort_by_key(|g| !g.items.iter().any(filled));
        out.extend(views.into_iter().map(group));
        out
    }

    /// The signal of a part closed to the reader.
    pub(crate) fn closed() -> page::Signal {
        page::Signal {
            code: page::Code::Closed,
            text: words("Closed to you."),
        }
    }

    /// One place of a page that shows a property of an entity. **The name an
    /// agent, or a client, gave itself never stands alone** (F-74): where it
    /// comes from stands first, and the claim last, so that nothing in it can
    /// speak for the page.
    pub(crate) fn of(&mut self, e: &release::Entity, property: &str) -> Result<page::Cell, Error> {
        let cell = self.cell(e.properties.get(property))?;
        let claims = e.claims.as_ref().filter(|c| c.name == property);
        Ok(match (claims, cell) {
            (Some(claims), page::Cell::Values(page::Value::Text(name), more)) => {
                let text = match &claims.from {
                    Some(from) => format!("{from}, which calls itself {name}"),
                    None => format!("Calls itself {name}"),
                };
                page::Cell::Values(page::Value::Text(text), more)
            }
            (_, cell) => cell,
        })
    }

    /// One place of a page, from what the read gate released: never empty
    /// in silence (D-25, D-102).
    pub(crate) fn cell(&mut self, released: Option<&release::Cell>) -> Result<page::Cell, Error> {
        let not_computable = |why: String| {
            page::Cell::Signal(page::Signal {
                code: page::Code::NotComputable,
                text: words(&why),
            })
        };
        Ok(match released {
            // A property the read gate gave nothing of: none of its rules
            // opens it, or it is not of this entity.
            None | Some(release::Cell::Closed) => page::Cell::Signal(Self::closed()),
            Some(release::Cell::NotComputable(reason)) => {
                not_computable(format!("Cannot be computed: {}.", reason.written()))
            }
            Some(release::Cell::Failed) => {
                not_computable("Could not be computed: a fault of the system.".into())
            }
            Some(release::Cell::Shown(shown)) => {
                let mut values = Vec::new();
                self.values(shown, &mut values)?;
                let mut values = values.into_iter();
                match values.next() {
                    None => page::Cell::Empty,
                    Some(page::Value::Text(t)) if t.is_empty() && values.len() == 0 => {
                        page::Cell::Empty
                    }
                    Some(first) => page::Cell::Values(first, values.collect()),
                }
            }
        })
    }

    fn values(&mut self, shown: &release::Shown, out: &mut Vec<page::Value>) -> Result<(), Error> {
        match shown {
            release::Shown::Value(v) => {
                if let Some(v) = self.value(v)? {
                    out.push(v);
                }
            }
            release::Shown::Closed => out.push(page::Value::Reference(page::Reference {
                entity: String::new(),
                concept: words("Something"),
                title: page::Title::Signal(Self::closed()),
                link: None,
            })),
            release::Shown::List { of, .. } => {
                for v in of {
                    self.values(v, out)?;
                }
            }
            release::Shown::Record(parts) => {
                let mut text = Vec::new();
                for (name, v) in parts {
                    let mut inner = Vec::new();
                    self.values(v, &mut inner)?;
                    let inner: Vec<String> = inner.iter().map(plain).collect();
                    text.push(format!("{name}: {}", inner.join(", ")));
                }
                out.push(page::Value::Text(text.join("; ")));
            }
        }
        Ok(())
    }

    fn value(&mut self, v: &release::Value) -> Result<Option<page::Value>, Error> {
        Ok(Some(match v {
            release::Value::Empty | release::Value::Action => return Ok(None),
            release::Value::Text { text, .. } => page::Value::Text(text.to_string()),
            release::Value::YesNo(b) => page::Value::YesNo(*b),
            release::Value::Number(n) => {
                let unit = (!n.unit.is_none()).then(|| {
                    let written = n.unit.to_string();
                    page::Choice {
                        address: written.clone(),
                        label: words(&written),
                    }
                });
                page::Value::Number(n.value.to_string(), unit)
            }
            release::Value::Time(t) => match t {
                release::Time::Date(_) => page::Value::Date(t.to_string()),
                release::Time::Instant(_) => page::Value::Instant(t.to_string()),
            },
            release::Value::Choice(address) | release::Value::Kind(address) => {
                page::Value::Choice(page::Choice {
                    address: address.to_string(),
                    label: self.label(address),
                })
            }
            release::Value::Entity(id) => page::Value::Reference(self.reference(id)?),
            other => page::Value::Text(format!("{other:?}")),
        }))
    }

    /// Another entity, by its title (D-289), read as the reader.
    pub(crate) fn reference(&mut self, id: &Id) -> Result<page::Reference, Error> {
        if !self.titles.contains_key(id) {
            let found = release::one(self.at, self.from, self.releases, &self.read, id, Some(&[]))?;
            let (address, concept, title) = match found.of {
                None => (
                    None,
                    words("Something"),
                    page::Title::Signal(Self::closed()),
                ),
                Some(e) => {
                    let concept = self.most_specific(&e.concepts);
                    let title = concept.as_ref().and_then(|c| self.naming(c));
                    let label = match &concept {
                        Some(c) => self.label(c),
                        None => words("Something"),
                    };
                    let title = match title {
                        None => page::Title::None,
                        Some(p) => {
                            let read = release::one(
                                self.at,
                                self.from,
                                self.releases,
                                &self.read,
                                id,
                                Some(&[p.as_str()]),
                            )?;
                            match read.of {
                                Some(e) => title_of(self.of(&e, &p)?),
                                None => title_of(self.cell(None)?),
                            }
                        }
                    };
                    (concept, label, title)
                }
            };
            self.titles.insert(id.clone(), (address, concept, title));
        }
        let (address, concept, title) = self.titles[id].clone();
        // An entity there for the reader is opened, though its title is not
        // told; of one not there, nothing is known to open.
        let link = address.map(|address| page::Link {
            to: page::Address::Model(address),
            on: Some(id.as_str().to_owned()),
            property: None,
        });
        Ok(page::Reference {
            entity: id.as_str().to_owned(),
            concept,
            title,
            link,
        })
    }

    /// The concept an entity is of, below the others it is of.
    pub(crate) fn most_specific(&self, concepts: &[String]) -> Option<String> {
        let known = concepts
            .iter()
            .filter(|c| self.base.concepts.contains_key(*c));
        let depth = |c: &String| {
            let mut n = 0;
            let mut at = self.base.concepts.get(c).and_then(|c| c.parent.clone());
            while let Some(p) = at {
                n += 1;
                at = self.base.concepts.get(&p).and_then(|c| c.parent.clone());
            }
            n
        };
        known
            .max_by_key(|c| (depth(c), std::cmp::Reverse((*c).clone())))
            .cloned()
    }

    /// What names an entity of a concept: its title, its parent's where it
    /// has none, and nothing else (D-289). Without one, an entity is shown
    /// by its concept's label and its identifier.
    pub(crate) fn naming(&self, concept: &str) -> Option<String> {
        self.base.concepts.get(concept)?.title.clone()
    }

    /// Whether `a` is the concept `b`, or one below it.
    pub(crate) fn is_a(&self, a: &str, b: &str) -> bool {
        let mut at = Some(a.to_owned());
        for _ in 0..=self.base.concepts.len() {
            match at {
                Some(c) if c == b => return true,
                Some(c) => at = self.base.concepts.get(&c).and_then(|c| c.parent.clone()),
                None => return false,
            }
        }
        false
    }
}

/// A title as it is shown: of any type a title may be (`title.1`); one
/// with no value is none, one not told says why.
pub(crate) fn title_of(cell: page::Cell) -> page::Title {
    match cell {
        page::Cell::Values(first, _) => page::Title::Text(plain(&first)),
        page::Cell::Empty => page::Title::None,
        page::Cell::Signal(signal) => page::Title::Signal(signal),
    }
}

/// The last name of an address.
pub(crate) fn name(address: &str) -> &str {
    address.rsplit_once('/').map_or(address, |x| x.1)
}

/// The system's own words: English (F-8).
pub(crate) fn words(text: &str) -> page::Label {
    page::Label {
        text: text.to_owned(),
        language: None,
    }
}

/// A value as plain text, inside a record.
fn plain(v: &page::Value) -> String {
    match v {
        page::Value::Text(t) | page::Value::Date(t) | page::Value::Instant(t) => t.clone(),
        page::Value::Number(n, unit) => match unit {
            Some(u) => format!("{n} {}", u.label.text),
            None => n.clone(),
        },
        page::Value::YesNo(b) => if *b { "yes" } else { "no" }.to_owned(),
        page::Value::Choice(c) => c.label.text.clone(),
        page::Value::Reference(r) => match &r.title {
            page::Title::Text(t) => t.clone(),
            _ => r.concept.text.clone(),
        },
    }
}
