//! The views of a set, linked — the form `view`
//! ([the module text format](../../../../specification/spec/3-components/c2-model-store/12-module-text-format.md#the-view),
//! D-287, D-370), **as far as slice 2 of stage 1**: the pattern *list* of
//! a concept, its columns properties (B-6). A view of another pattern, a
//! reading for a subject, or an item of another kind is refused as not
//! read by this build (`module.4`): never guessed, never passed over. The
//! rest of view modules comes in stage 7.
//!
//! A view card is kept as written in the module (its reader comes with
//! stage 7); its parts are read here, where the set is known, and checked
//! by the numbered checks of the form: `view.1`, `view.3`, `view.9`,
//! `view.12`, and `module.7`.

use crate::set::{Address, Kind, Linker, Set};
use model_store_ir::{Body, Json, Module};
use std::collections::BTreeMap;

/// Words by language.
pub type Words = BTreeMap<String, String>;

/// A view of a view module, linked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedView {
    pub module: String,
    pub label: Option<Words>,
    pub body: ViewBody,
}

/// The page's pattern, with its regions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViewBody {
    /// The entities of a concept, one row each.
    List {
        concept: Address,
        columns: Vec<Column>,
    },
}

/// A column of a list: a property of its concept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    /// Its name in the view: as written, or the property's address.
    pub name: String,
    /// Its words here, over the card's own (D-255).
    pub label: Option<Words>,
    pub property: Address,
}

/// The patterns of the closed list (`view.1`), each with its regions.
const PATTERNS: &[(&str, &[&str])] = &[
    ("list", &["columns", "row_actions", "many_actions"]),
    ("detail", &["head", "sections", "related", "actions"]),
    ("form", &["groups", "side"]),
    ("board", &["card", "move_action"]),
    ("calendar", &["event", "move_action", "slot_action"]),
    ("timeline", &["bar"]),
    ("composed", &["grid"]),
    ("flow", &["steps"]),
    ("document", &["sections"]),
];

/// The parts of the card `view`.
const PARTS: &[&str] = &[
    "label",
    "help",
    "pattern",
    "subject",
    "parameters",
    "first",
    "by",
    "date",
    "range",
    "lane",
    "regions",
];

/// The cards of logic a view module does not hold (`module.7`).
const LOGIC: &[&str] = &[
    "concept",
    "property",
    "choice_list",
    "choice",
    "computed",
    "helper",
    "constraint",
    "contribution",
    "action_kind",
    "reaction",
    "incoming_mapping",
    "outgoing_mapping",
    "read_rule",
    "change_rule",
    "reading",
    "agent_workflow",
    "hold",
    "clause",
];

fn form(body: &Body) -> &str {
    match body {
        Body::Concept { .. } => "concept",
        Body::Property(_) => "property",
        Body::ChoiceList { .. } => "choice_list",
        Body::Choice { .. } => "choice",
        Body::Computed(_) => "computed",
        Body::Helper(_) => "helper",
        Body::Constraint(_) => "constraint",
        Body::Contribution(_) => "contribution",
        Body::Example(_) => "example",
        Body::ActionKind(_) => "action_kind",
        Body::ReadRule(_) => "read_rule",
        Body::ChangeRule(_) => "change_rule",
        Body::NotYetRead { form, .. } => form,
    }
}

pub(crate) fn link(l: &mut Linker, set: &mut Set, members: &[&Module]) {
    for m in members {
        let module = m.address.clone().unwrap_or_default();
        let cards = m.cards.iter().flatten();
        let views: Vec<(&String, &[(String, Json)])> = cards
            .clone()
            .filter_map(|(name, card)| match &card.body {
                Body::NotYetRead { form, parts } if form == "view" => {
                    Some((name, parts.as_slice()))
                }
                _ => None,
            })
            .collect();
        if views.is_empty() {
            continue;
        }
        for (name, card) in cards {
            if LOGIC.contains(&form(&card.body)) {
                let why = "a module holding a view holds no card of logic".to_owned();
                l.bad(m, &format!("content.{name}"), "module.7", why);
            }
        }
        for (name, parts) in views {
            let path = format!("content.{name}");
            if let Some(view) = view(l, set, m, &path, parts) {
                set.views.insert(format!("{module}/{name}"), view);
            }
        }
    }
}

fn get<'a>(parts: &'a [(String, Json)], key: &str) -> Option<&'a Json> {
    parts.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

/// Words by language (`view.12`): an object of texts, never one text.
fn words(l: &mut Linker, m: &Module, path: &str, x: Option<&Json>) -> Option<Words> {
    let x = x?;
    let Some(parts) = x.as_object() else {
        let why = "words are written by language, never as one text".to_owned();
        l.bad(m, path, "view.12", why);
        return None;
    };
    let mut out = Words::new();
    for (language, text) in parts {
        if !shared::written::language(language) {
            let why = format!("not a language code of BCP 47: {language:?}");
            l.bad(m, path, "VALUE-11", why);
        }
        match text.as_text() {
            Some(t) => {
                out.insert(language.clone(), t.to_owned());
            }
            None => l.bad(m, path, "module.8", format!("{language}: a text")),
        }
    }
    Some(out)
}

/// The parts every card may have, on a view: words by language are checked
/// here, since the card is kept as written until stage 7.
fn common_parts(l: &mut Linker, m: &Module, path: &str, parts: &[(String, Json)]) {
    for (k, x) in parts {
        let at = format!("{path}.{k}");
        match k.as_str() {
            "definition" => {
                words(l, m, &at, Some(x));
            }
            "includes" | "excludes" | "note" => {
                let texts = |x: &Json| matches!(x, Json::List(of) if of.iter().all(|t| t.as_text().is_some()));
                let good = x.as_object().is_some_and(|by| {
                    by.iter()
                        .all(|(language, of)| shared::written::language(language) && texts(of))
                });
                if !good {
                    let why = format!("{k}: lists of texts by language");
                    l.bad(m, &at, "module.8", why);
                }
            }
            "bridges" | "clauses" => not_built(l, m, &at, &format!("{k:?} of a view")),
            _ => {}
        }
    }
}

fn not_built(l: &mut Linker, m: &Module, path: &str, what: &str) {
    let why = format!("{what}: not read by this build of the system (stage 7)");
    l.bad(m, path, "module.4", why);
}

fn view(
    l: &mut Linker,
    set: &Set,
    m: &Module,
    path: &str,
    parts: &[(String, Json)],
) -> Option<LinkedView> {
    for (k, _) in parts {
        if !PARTS.contains(&k.as_str()) && !common(k) {
            l.bad(
                m,
                &format!("{path}.{k}"),
                "module.8",
                format!("{k:?} is no part of a view"),
            );
        }
    }
    let label = words(l, m, &format!("{path}.label"), get(parts, "label"));
    common_parts(l, m, path, parts);
    if get(parts, "help").is_some() {
        not_built(l, m, &format!("{path}.help"), "the help of a view");
    }
    let Some(pattern) = get(parts, "pattern").and_then(Json::as_text) else {
        l.bad(m, path, "view.1", "a view names its pattern".to_owned());
        return None;
    };
    let Some((_, regions)) = PATTERNS.iter().find(|(p, _)| *p == pattern) else {
        let why = format!("{pattern:?} is no pattern of the closed list");
        l.bad(m, &format!("{path}.pattern"), "view.1", why);
        return None;
    };
    let given = match get(parts, "regions").map(Json::as_object) {
        Some(Some(regions)) => regions,
        Some(None) => {
            let why = "the regions are an object, each by its name".to_owned();
            l.bad(m, &format!("{path}.regions"), "module.8", why);
            return None;
        }
        None => &[],
    };
    for (region, _) in given {
        if !regions.contains(&region.as_str()) {
            let why = format!("{region:?} is no region of the pattern {pattern}");
            l.bad(m, &format!("{path}.regions.{region}"), "view.1", why);
        }
    }
    if pattern != "list" {
        not_built(
            l,
            m,
            &format!("{path}.pattern"),
            &format!("the pattern {pattern}"),
        );
        return None;
    }
    for key in ["parameters", "first", "by", "date", "range", "lane"] {
        if get(parts, key).is_some() {
            not_built(
                l,
                m,
                &format!("{path}.{key}"),
                &format!("{key:?} of a list"),
            );
        }
    }
    let at = format!("{path}.subject");
    let concept = match get(parts, "subject") {
        Some(s) if s.get("reading").is_some() => {
            not_built(l, m, &at, "a reading for a subject");
            return None;
        }
        Some(s) => match s.get("concept").and_then(Json::as_text) {
            Some(_) if s.as_object().is_some_and(|of| of.len() > 1) => {
                let why = "a subject by its concept says nothing more".to_owned();
                l.bad(m, &at, "module.8", why);
                return None;
            }
            Some(c) => l.resolve_as(m, &at, c, Kind::Concept, "view.3")?,
            None => {
                l.bad(
                    m,
                    &at,
                    "view.1",
                    "a list is of a concept or a reading".to_owned(),
                );
                return None;
            }
        },
        None => {
            l.bad(m, path, "view.1", "a list names its subject".to_owned());
            return None;
        }
    };
    for (region, _) in given {
        if region != "columns" && regions.contains(&region.as_str()) {
            not_built(
                l,
                m,
                &format!("{path}.regions.{region}"),
                &format!("the region {region}"),
            );
        }
    }
    let mut columns: Vec<Column> = Vec::new();
    let written = given.iter().find(|(k, _)| k == "columns").map(|(_, v)| v);
    let items = match written {
        Some(Json::List(items)) => items.as_slice(),
        Some(_) => {
            let why = "the columns are a list".to_owned();
            l.bad(m, &format!("{path}.regions.columns"), "module.8", why);
            &[]
        }
        None => &[],
    };
    for (n, item) in items.iter().enumerate() {
        let at = format!("{path}.regions.columns.{n}");
        if let Some(c) = column(l, set, m, &at, &concept, item) {
            if columns.iter().any(|o| o.name == c.name) {
                let why = format!("{:?} names two parts of the view", c.name);
                l.bad(m, &at, "view.9", why);
            }
            columns.push(c);
        }
    }
    Some(LinkedView {
        module: m.address.clone().unwrap_or_default(),
        label,
        body: ViewBody::List { concept, columns },
    })
}

/// The parts every card may have.
pub(crate) fn common(key: &str) -> bool {
    matches!(
        key,
        "label" | "definition" | "includes" | "excludes" | "note" | "bridges" | "clauses"
    )
}

fn column(
    l: &mut Linker,
    set: &Set,
    m: &Module,
    path: &str,
    concept: &str,
    item: &Json,
) -> Option<Column> {
    let Some(parts) = item.as_object() else {
        l.bad(m, path, "module.8", "an item is an object".to_owned());
        return None;
    };
    for (k, _) in parts {
        match k.as_str() {
            "property" | "name" | "label" => {}
            "path" | "column" | "computed" | "args" | "reading" | "with" | "action" | "on"
            | "first" | "link" | "text" | "group" | "tab" | "items" | "section" | "cite"
            | "prose" | "chart" | "when" | "help" | "published" => {
                not_built(l, m, &format!("{path}.{k}"), &format!("{k:?} in a column"));
                return None;
            }
            _ => {
                let why = format!("{k:?} is no part of an item");
                l.bad(m, &format!("{path}.{k}"), "module.8", why);
                return None;
            }
        }
    }
    let Some(written) = get(parts, "property").and_then(Json::as_text) else {
        l.bad(
            m,
            path,
            "module.8",
            "a column names its property".to_owned(),
        );
        return None;
    };
    let at = format!("{path}.property");
    let property = l.resolve_as(m, &at, written, Kind::AnyProperty, "view.3")?;
    let stated = set.applies_to(concept).contains_key(&property);
    let computed = set.concept_of.get(&property);
    if !stated && !computed.is_some_and(|of| set.is_a(concept, of)) {
        let why = format!("{property} does not apply to {concept}");
        l.bad(m, &at, "view.3", why);
        return None;
    }
    let name = match get(parts, "name") {
        Some(n) => match n.as_text() {
            Some(n) if local(n) => n.to_owned(),
            _ => {
                let why = "the name of a part is a local name".to_owned();
                l.bad(m, &format!("{path}.name"), "view.9", why);
                return None;
            }
        },
        None => property.clone(),
    };
    let label = words(l, m, &format!("{path}.label"), get(parts, "label"));
    Some(Column {
        name,
        label,
        property,
    })
}

/// A local name: small letters, digits, and underscores, from a letter
/// (`formula.1`).
fn local(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}
