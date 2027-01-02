//! **The document a draft becomes**: every card of its module, written from
//! its things and their values.
//!
//! For each thing: its concept; a property of each value, and a list for one
//! of several choices; the kinds of action "New …" and "Change …"; and its
//! rules, as the built-in modules have them: members record it, members
//! change it, members see it. *Not yet:* other rules, and who else may.
//!
//! **Every name is written as its whole address** (NOTATION-9): a module this
//! one uses may have one of the same name, and a person who calls a thing
//! "Person" knows nothing of that.

use std::collections::BTreeMap;

use shared::canonical::canonical;
use shared::json::{Json, read};

use crate::draft::{Draft, Is, Thing, Value};
use crate::steps::{plain, snake};

/// Who owns the modules an organisation makes for itself, until it has a
/// registered name of its own (D-312; F-98).
pub const OWNER: &str = "local";

/// What every one of them uses: who is a member, and who they are.
const USES: [&str; 3] = ["uniti-base/permissions", "uniti-base/system", "uniti/party"];

const FORMS: [&str; 14] = [
    "action_kind",
    "action_parts",
    "applies_to",
    "change_rule",
    "choice",
    "choice_list",
    "concept",
    "constraint",
    "formula",
    "helper",
    "module",
    "property",
    "read_rule",
    "title",
];

/// The one who acts, or whom an agent acts for, is a member when it is
/// recorded.
///
/// `OWN`: this module's address.
const BY_A_MEMBER: &str = r#"{"op":"helper","name":"OWN/member_at","args":[
 {"op":"helper","name":"uniti-base/permissions/responsible_party","args":[
  {"op":"get","name":"actor","from":{"op":"this_action"}},
  {"op":"get","name":"approver","from":{"op":"this_action"}}]},
 {"op":"get","name":"recorded","from":{"op":"this_action"}}]}"#;

const MEMBER_AT: &str = r#"{"form":"helper","label":{"en":"Is a member at a time"},
"definition":{"en":"The party is a member at the time given."},
"parameters":["who","when"],"result":{"type":"yes_no"},
"formula":{"op":"call","name":"at","args":[{"op":"name","name":"when"},
 {"op":"and",
  "a":{"op":"call","name":"exists","args":[{"op":"get","name":"uniti-base/permissions/is_member","from":{"op":"name","name":"who"}}]},
  "b":{"op":"get","name":"uniti-base/permissions/is_member","from":{"op":"name","name":"who"}}}]}}"#;

const READER_IS_MEMBER: &str = r#"{"op":"and",
"a":{"op":"call","name":"exists","args":[{"op":"get","name":"uniti-base/permissions/is_member","from":{"op":"reader"}}]},
"b":{"op":"get","name":"uniti-base/permissions/is_member","from":{"op":"reader"}}}"#;

fn text(of: &str) -> Json {
    Json::Text(of.to_owned())
}

fn object<const N: usize>(parts: [(&str, Json); N]) -> Json {
    Json::Object(parts.map(|(k, v)| (k.to_owned(), v)).into())
}

/// Words of a card. *For now as English*, the main language, whatever
/// language they are in: a draft asks for one only.
fn en(of: &str) -> Json {
    object([("en", text(of))])
}

fn yes() -> Json {
    Json::YesNo(true)
}

/// One written here, and read by every test of this crate.
fn fixed(of: &str) -> Json {
    read(of).unwrap_or_else(|_| Json::Object(Vec::new()))
}

/// The module `owner/name` of an address of one of its cards.
fn module_of(address: &str) -> Option<&str> {
    address.rsplit_once('/').map(|(module, _)| module)
}

/// `IdeaStatus` of `idea_status`, for the list of a value's choices.
fn list_of(value: &Value) -> String {
    let parts = value.name.split('_').filter(|p| !p.is_empty());
    let grand = parts.map(|p| {
        let (first, rest) = p.split_at(1);
        format!("{}{rest}", first.to_ascii_uppercase())
    });
    grand.chain(["Choices".to_owned()]).collect()
}

/// `idea_status_02_in_discussion`: the choices of a list stand in the order
/// of their names.
fn choice_of(value: &Value, n: usize, choice: &str) -> String {
    let name = format!("{}_{:02}", value.name, n + 1);
    match plain(choice, '_') {
        Some(words) => format!("{name}_{words}"),
        None => name,
    }
}

/// The module's own address.
fn address(draft: &Draft) -> String {
    format!("{OWNER}/{}", draft.module)
}

/// The address of one of its names.
fn own(draft: &Draft, name: &str) -> String {
    format!("{}/{name}", address(draft))
}

/// Every name the module holds, or will once a value of a thing is private:
/// no two may be one (ADDRESS-3).
pub(crate) fn names(draft: &Draft) -> Vec<String> {
    let mut all = vec!["member_at".to_owned()];
    for thing in &draft.things {
        let name = snake(&thing.name);
        all.push(thing.name.clone());
        let with = [
            "record",
            "change",
            "who_records",
            "who_changes",
            "who_sees",
            "who_sees_private",
        ];
        all.extend(with.map(|w| format!("{w}_{name}")));
        for value in &thing.values {
            all.push(value.name.clone());
            if let Is::Choice(choices) = &value.is {
                all.push(list_of(value));
                let each = choices.iter().enumerate();
                all.extend(each.map(|(n, c)| choice_of(value, n, c)));
            }
        }
    }
    all
}

struct Writing<'a> {
    draft: &'a Draft,
    cards: Vec<(String, Json)>,
}

impl Writing<'_> {
    fn card<const N: usize>(&mut self, name: String, form: &str, parts: [(&str, Json); N]) {
        let Json::Object(mut all) = object(parts) else {
            return;
        };
        all.push(("form".to_owned(), text(form)));
        self.cards.push((name, Json::Object(all)));
    }

    /// A thing of this module, or a concept of another, by its address.
    fn concept(&self, of: &str) -> Json {
        if of.contains('/') {
            return text(of);
        }
        text(&self.own(of))
    }

    fn own(&self, name: &str) -> String {
        own(self.draft, name)
    }

    fn by_a_member(&self) -> Json {
        fixed(&BY_A_MEMBER.replace("OWN", &address(self.draft)))
    }

    fn property(&mut self, value: &Value) {
        let of_type = |t: &str| object([("type", text(t))]);
        let number = |of: Option<Json>| {
            let mut all = vec![
                ("type".to_owned(), text("number")),
                // A count, a price, a balance: how much there is, and never a
                // change (VALUE-17).
                ("direction".to_owned(), text("position")),
            ];
            all.extend(of.map(|q| ("quantity".to_owned(), q)));
            Json::Object(all)
        };
        let is = match &value.is {
            Is::Text => of_type("text"),
            Is::Number => number(None),
            Is::Money => number(Some(object([("money", text("1"))]))),
            Is::Date => of_type("date"),
            Is::YesNo => of_type("yes_no"),
            Is::Reference(to) => object([("type", text("reference")), ("to", self.concept(to))]),
            Is::Choice(all) => {
                let list = list_of(value);
                let said = format!("What “{}” may be.", value.label);
                // Each has a card of its own, in the list's own module: so it
                // keeps its author's words, and two lists may hold the same.
                for (n, choice) in all.iter().enumerate() {
                    let parts = [("list", text(&self.own(&list))), ("label", en(choice))];
                    self.card(choice_of(value, n, choice), "choice", parts);
                }
                let parts = [
                    ("kind", text("closed")),
                    ("choices", Json::List(Vec::new())),
                    ("label", en(&value.label)),
                    ("definition", en(&said)),
                ];
                self.card(list.clone(), "choice_list", parts);
                object([("type", text("choice")), ("to", text(&self.own(&list)))])
            }
        };
        let means = value.means.as_deref().unwrap_or(&value.label);
        let mut card = vec![
            ("form".to_owned(), text("property")),
            ("type".to_owned(), is),
            ("personal".to_owned(), Json::YesNo(value.personal)),
            ("label".to_owned(), en(&value.label)),
            ("definition".to_owned(), en(means)),
        ];
        if value.is == Is::Text {
            card.push(("searchable".to_owned(), yes()));
        }
        self.cards.push((value.name.clone(), Json::Object(card)));
    }

    /// "New …", and "Change …". The names of its parts begin with their
    /// place, since a form without a view of its own asks in the order of
    /// their names (F-48).
    fn kinds(&mut self, thing: &Thing) {
        let (draft, name) = (self.draft, snake(&thing.name));
        let title = thing.title().map(|v| &v.name);
        let given = |new: bool| {
            let one = |(n, v): (usize, &Value)| {
                let mut part = vec![
                    ("entity".to_owned(), text(&name)),
                    ("property".to_owned(), text(&own(draft, &v.name))),
                ];
                if new && (v.required || Some(&v.name) == title) {
                    part.push(("required".to_owned(), yes()));
                }
                (format!("p{:02}_{}", n + 1, v.name), Json::Object(part))
            };
            Json::Object(thing.values.iter().enumerate().map(one).collect())
        };
        for (kind, is, says, means) in [
            ("record", "new", "New", "Records one."),
            (
                "change",
                "existing",
                "Change",
                "Changes one recorded already.",
            ),
        ] {
            let entity = object([("concept", self.concept(&thing.name)), ("is", text(is))]);
            let parts = [
                ("label", en(&format!("{says} {}", thing.label))),
                ("definition", en(&format!("{}: {means}", thing.label))),
                ("entities", Json::Object(vec![(name.clone(), entity)])),
                ("given", given(is == "new")),
            ];
            self.card(format!("{kind}_{name}"), "action_kind", parts);
        }
    }

    fn rules(&mut self, thing: &Thing) {
        let (draft, name) = (self.draft, snake(&thing.name));
        let concept = self.concept(&thing.name);
        let of = |values: &mut dyn Iterator<Item = &Value>| {
            Json::List(values.map(|v| text(&own(draft, &v.name))).collect())
        };
        let message = || en("Only a member may do this.");
        let recorded = format!(
            r#"{{"op":"if",
"condition":{{"op":"and",
 "a":{{"op":"call","name":"exists","args":[{{"op":"get","name":"kind","from":{{"op":"this_action"}}}}]}},
 "b":{{"op":"equal","a":{{"op":"get","name":"kind","from":{{"op":"this_action"}}}},"b":{{"op":"name","name":"OWN/record_{name}"}}}}}},
"then":{{"op":"call","name":"before_action","args":[{BY_A_MEMBER}]}},
"else":{{"op":"value","value":{{"yes_no":true}}}}}}"#
        );
        let parts = [
            ("concept", concept.clone()),
            (
                "formula",
                fixed(&recorded.replace("OWN", &address(self.draft))),
            ),
            ("label", en(&format!("Who records: {}", thing.label))),
            ("definition", en("It is recorded only by a member.")),
            ("message", message()),
        ];
        self.card(format!("who_records_{name}"), "constraint", parts);
        if !thing.values.is_empty() {
            let all = of(&mut thing.values.iter());
            let parts = [
                (
                    "applies_to",
                    object([("concept", concept.clone()), ("properties", all)]),
                ),
                ("condition", self.by_a_member()),
                ("label", en(&format!("Who changes: {}", thing.label))),
                (
                    "definition",
                    en("One recorded already is changed only by a member."),
                ),
                ("message", message()),
            ];
            self.card(format!("who_changes_{name}"), "change_rule", parts);
        }
        let parts = [
            ("applies_to", object([("concept", concept.clone())])),
            ("condition", fixed(READER_IS_MEMBER)),
            ("label", en(&format!("Who sees: {}", thing.label))),
            ("definition", en("Members see it.")),
        ];
        self.card(format!("who_sees_{name}"), "read_rule", parts);
        // What is personal is opened only by being named.
        if thing.values.iter().any(|v| v.personal) {
            let private = of(&mut thing.values.iter().filter(|v| v.personal));
            let parts = [
                (
                    "applies_to",
                    object([("concept", concept), ("properties", private)]),
                ),
                ("condition", fixed(READER_IS_MEMBER)),
                (
                    "label",
                    en(&format!("Who sees what is private: {}", thing.label)),
                ),
                ("definition", en("Members see it, each on its own page.")),
            ];
            self.card(format!("who_sees_private_{name}"), "read_rule", parts);
        }
    }

    fn thing(&mut self, thing: &Thing) {
        let means = thing.means.as_deref().unwrap_or(&thing.label);
        let mut card = vec![
            ("form".to_owned(), text("concept")),
            ("label".to_owned(), en(&thing.label)),
            ("definition".to_owned(), en(means)),
        ];
        // What a concept must say of its edges (CONCEPT-1): a draft does not
        // ask for it yet.
        for (part, says) in [
            (
                "includes",
                format!("What is recorded as “{}”.", thing.label),
            ),
            ("excludes", "Everything else.".to_owned()),
        ] {
            let says = object([("en", Json::List(vec![text(&says)]))]);
            card.push((part.to_owned(), says));
        }
        let title = thing.title().map(|v| text(&self.own(&v.name)));
        card.extend(title.map(|v| ("title".to_owned(), v)));
        self.cards.push((thing.name.clone(), Json::Object(card)));
        for value in &thing.values {
            self.property(value);
        }
        self.kinds(thing);
        self.rules(thing);
    }
}

/// The module's document as this version. `of`: the version in use of every
/// module there is; one that is used and not among them is left out, for
/// the compiler to tell.
pub fn document(draft: &Draft, version: &str, of: &BTreeMap<String, String>) -> String {
    let mut w = Writing {
        draft,
        cards: vec![("member_at".to_owned(), fixed(MEMBER_AT))],
    };
    for thing in &draft.things {
        w.thing(thing);
    }
    let applies = draft.things.iter().map(|thing| {
        let title = thing.title().map(|v| &v.name);
        let values = thing.values.iter().map(|v| {
            let required = v.required || Some(&v.name) == title;
            let required = required.then(|| ("required".to_owned(), yes()));
            let at = own(draft, &v.name);
            (at, Json::Object(required.into_iter().collect()))
        });
        let at = own(draft, &thing.name);
        (at, Json::Object(values.collect()))
    });
    let values = draft.things.iter().flat_map(|t| &t.values);
    let others = values.filter_map(|v| match &v.is {
        Is::Reference(to) => module_of(to),
        _ => None,
    });
    let uses: BTreeMap<&str, &String> = USES
        .into_iter()
        .chain(others)
        .filter_map(|m| Some((m, of.get(m)?)))
        .collect();
    let uses = uses.into_iter().map(|(m, v)| (m.to_owned(), text(v)));
    let forms = FORMS.map(|f| (f.to_owned(), text("1")));
    let all = object([
        ("module", text(&address(draft))),
        ("version", text(version)),
        ("forms", Json::Object(forms.into())),
        ("uses", Json::Object(uses.collect())),
        ("applies_to", Json::Object(applies.collect())),
        ("content", Json::Object(w.cards)),
    ]);
    String::from_utf8(canonical(&all)).unwrap_or_default()
}
