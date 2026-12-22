//! The page description on a small example: four pages about people, each held
//! against its file in `samples/`, which the shell renders in its own tests.
//! A change of the form shows there, and is F-35's to change.

use std::collections::BTreeSet;

use presentation_page::*;
use shared::canonical::canonical;
use shared::json::{self, Json};

const PERSON: &str = "uniti/party/Person";
const NAME: &str = "uniti-base/system/person_name";
const EMAIL: &str = "uniti-base/system/email";
const RECORD: &str = "uniti-base/system/record_person";
/// A view module of the sample alone.
const PEOPLE: &str = "demo/people-views/people";
const BUDI: &str = "5f0c1f0e-3a52-4d0b-9a53-0b6f7c1d2e3f";
const SARI: &str = "2c7e4b19-0d3a-4e58-b6f1-7a8c9d0e1f2a";
const SITI: &str = "9b2d7a44-6c1e-4f7a-8d90-1e2f3a4b5c6d";

fn label(text: &str) -> Label {
    Label {
        text: text.into(),
        language: None,
    }
}

fn card(address: &str, name: &str, definition: &str) -> Card {
    Card {
        address: address.into(),
        label: label(name),
        definition: label(definition),
    }
}

/// A part that points to a card and takes its words from it.
fn from_card(c: Card) -> Part {
    Part {
        name: c.address.clone(),
        label: c.label.clone(),
        card: Some(c),
    }
}

fn person() -> Card {
    card(PERSON, "Person", "A human being.")
}

fn name() -> Part {
    from_card(card(NAME, "Name", "A person's name."))
}

fn email() -> Part {
    from_card(card(EMAIL, "E-mail", "A person's e-mail address."))
}

fn record(words: &str) -> Action {
    let card = card(
        RECORD,
        "Record a person",
        "Records a person, before they are invited.",
    );
    Action {
        part: Part {
            label: label(words),
            ..from_card(card)
        },
        link: Link {
            to: Address::Model(RECORD.into()),
            on: None,
        },
    }
}

fn text(t: &str) -> Cell {
    Cell::Values(Value::Text(t.into()), vec![])
}

fn closed() -> Cell {
    Cell::Signal(Signal {
        code: Code::Closed,
        text: label("Closed to you."),
    })
}

fn one(entity: &str) -> Link {
    Link {
        to: Address::Model(PERSON.into()),
        on: Some(entity.into()),
    }
}

fn page(page: Link, title: &str, body: Body) -> Page {
    let people = Entry {
        label: label("Person"),
        link: Link {
            to: Address::Model(PERSON.into()),
            on: None,
        },
    };
    let view = Entry {
        label: label("Colleagues"),
        link: Link {
            to: Address::View(PEOPLE.into()),
            on: None,
        },
    };
    let module = |address: &str, words: &str, items| Group {
        part: Part {
            name: address.into(),
            label: label(words),
            card: None,
        },
        items,
    };
    let at = "2026-12-20T09:00:00+07:00";
    Page {
        frame: Frame {
            page,
            reader: Reference {
                entity: SARI.into(),
                concept: label("Person"),
                title: Title::Text("Sari Wulandari".into()),
                link: Some(one(SARI)),
            },
            title: label(title),
            language: "en".into(),
            times: Times {
                valid: at.into(),
                known: at.into(),
                now: true,
            },
            scope: label("As far as you may see."),
            navigation: vec![
                module("uniti/party", "Party", vec![people]),
                module("demo/people-views", "People", vec![view]),
            ],
        },
        body,
    }
}

/// The list the system generates: the title's column only, a name being
/// personal (D-267, D-289).
fn generated_list() -> Page {
    let row = |entity: &str, name| Row {
        entity: entity.into(),
        concept: label("Person"),
        link: Some(one(entity)),
        cells: vec![name],
    };
    let list = List {
        columns: vec![name()],
        rows: vec![row(BUDI, text("Budi")), row(SITI, closed())],
        more: Some("2".into()),
        actions: vec![record("Record a person")],
    };
    page(
        Link {
            to: Address::Model(PERSON.into()),
            on: None,
        },
        "Person",
        Body::List(list),
    )
}

/// The same people as a view module shows them: words of its own, and a
/// column the generated list leaves out.
fn list_of_a_view_module() -> Page {
    let row = |entity: &str, name, email| Row {
        entity: entity.into(),
        concept: label("Person"),
        link: Some(one(entity)),
        cells: vec![name, email],
    };
    let colleague = Part {
        name: "colleague".into(),
        label: label("Colleague"),
        ..name()
    };
    let list = List {
        columns: vec![colleague, email()],
        rows: vec![
            row(BUDI, text("Budi"), text("budi@example.com")),
            row(SITI, closed(), closed()),
        ],
        more: Some("2".into()),
        actions: vec![record("Add a colleague")],
    };
    page(
        Link {
            to: Address::View(PEOPLE.into()),
            on: None,
        },
        "Colleagues",
        Body::List(list),
    )
}

fn generated_detail() -> Page {
    let section = |address: &str, words: &str, items| Group {
        part: Part {
            name: address.into(),
            label: label(words),
            card: None,
        },
        items,
    };
    let invitations = card(
        "uniti-base/system/invited",
        "Invited",
        "The person an invitation is for.",
    );
    let detail = Detail {
        entity: BUDI.into(),
        head: vec![Field {
            part: name(),
            cell: text("Budi"),
        }],
        sections: vec![section(
            "uniti-base/system",
            "System",
            vec![Field {
                part: email(),
                cell: Cell::Empty,
            }],
        )],
        related: vec![Related {
            part: from_card(invitations),
            list: Err(Signal {
                code: Code::Closed,
                text: label("Closed to you."),
            }),
        }],
        actions: vec![],
    };
    page(one(BUDI), "Budi", Body::Detail(detail))
}

fn generated_form() -> Page {
    let input = |part, given: &str, required| Input {
        part,
        entity: "person".into(),
        given: given.into(),
        kind: Kind::Text,
        required,
        many: false,
        first: vec![],
    };
    let form = Form {
        action: RECORD.into(),
        entities: vec![Entity {
            name: "person".into(),
            on: None,
        }],
        reason_required: false,
        groups: vec![Group {
            part: from_card(person()),
            items: vec![input(name(), "name", true), input(email(), "email", false)],
        }],
    };
    page(
        Link {
            to: Address::Model(RECORD.into()),
            on: None,
        },
        "Record a person",
        Body::Form(form),
    )
}

fn samples() -> [(&'static str, Page); 4] {
    [
        ("list", generated_list()),
        ("list-of-a-view-module", list_of_a_view_module()),
        ("detail", generated_detail()),
        ("form", generated_form()),
    ]
}

#[test]
fn every_page_is_written_as_its_sample() {
    for (name, page) in samples() {
        let path = format!("{}/samples/{name}.json", env!("CARGO_MANIFEST_DIR"));
        let written = String::from_utf8(canonical(&page.to_json())).unwrap();
        let sample = std::fs::read_to_string(&path).unwrap_or_default();
        let sample = json::read(&sample)
            .map(|s| canonical(&s))
            .unwrap_or_default();
        assert_eq!(String::from_utf8(sample).unwrap(), written, "{path}");
    }
}

/// The places a value can stand in a page, by their keys.
fn places(value: &Json, at: &str, into: &mut BTreeSet<String>) {
    match value {
        Json::Object(parts) => {
            for (key, part) in parts {
                places(part, &format!("{at}.{key}"), into);
            }
        }
        Json::List(items) => items.iter().for_each(|i| places(i, at, into)),
        _ => {
            into.insert(at.to_owned());
        }
    }
}

/// The shell draws both by the same code: but for its own address, a page of
/// a view module has nothing a generated one has not, and lacks nothing.
#[test]
fn a_view_modules_page_is_made_of_the_same_parts_as_a_generated_one() {
    let of = |page: Page| {
        let mut found = BTreeSet::new();
        places(&page.to_json(), "", &mut found);
        found
    };
    let generated = of(generated_list());
    let view: BTreeSet<String> = of(list_of_a_view_module())
        .into_iter()
        .map(|p| p.replace(".frame.page.view", ".frame.page.model"))
        .collect();
    assert_eq!(generated, view);
}

/// Every type of value and of input, each under its own name.
#[test]
fn the_seven_types_of_value_are_told_apart() {
    let some = |address: &str| Choice {
        address: address.into(),
        label: label(address),
    };
    let budi = |title| {
        Value::Reference(Reference {
            entity: BUDI.into(),
            concept: label("Person"),
            title,
            link: None,
        })
    };
    let values = [
        (Value::Text("a".into()), Kind::Text, "text"),
        (
            Value::Number("1.50".into(), Some(some("kg"))),
            Kind::Number(vec![some("kg")]),
            "number",
        ),
        (Value::YesNo(false), Kind::YesNo, "yes_no"),
        (Value::Date("2026-12-20".into()), Kind::Date, "date"),
        (
            Value::Instant("2026-12-20T09:00:00+07:00".into()),
            Kind::Instant,
            "instant",
        ),
        (
            Value::Choice(some("a/b/c")),
            Kind::Choice(vec![some("a/b/c")]),
            "choice",
        ),
        (
            budi(Title::Text("Budi".into())),
            Kind::Reference(person()),
            "reference",
        ),
    ];
    for (value, kind, named) in values {
        let field = Field {
            part: name(),
            cell: Cell::Values(value.clone(), vec![]),
        };
        let detail = Detail {
            entity: BUDI.into(),
            head: vec![field],
            sections: vec![],
            related: vec![],
            actions: vec![],
        };
        let shown = page(one(BUDI), "Budi", Body::Detail(detail)).to_json();
        let head = shown.get("regions").and_then(|r| r.get("head"));
        let Some(Json::List(head)) = head else {
            panic!("no head")
        };
        let Some(Json::List(cell)) = head[0].get("cell").and_then(|c| c.get("values")) else {
            panic!("no values")
        };
        assert!(cell[0].get(named).is_some(), "{named}: {cell:?}");

        let input = Input {
            part: name(),
            entity: "person".into(),
            given: "x".into(),
            kind,
            required: false,
            many: false,
            first: vec![value],
        };
        let form = Form {
            action: RECORD.into(),
            entities: vec![],
            reason_required: false,
            groups: vec![Group {
                part: name(),
                items: vec![input],
            }],
        };
        let asked = page(one(BUDI), "x", Body::Form(form)).to_json();
        let mut found = BTreeSet::new();
        places(&asked, "", &mut found);
        assert!(
            found.iter().any(|p| p.contains(&format!(".first.{named}"))),
            "{named}: {found:?}"
        );
        assert!(
            String::from_utf8(canonical(&asked))
                .unwrap()
                .contains(&format!("\"type\":\"{named}\""))
        );
    }

    // A title closed to the reader: the concept's words and the signal.
    let closed = Signal {
        code: Code::Closed,
        text: label("Closed to you."),
    };
    let field = Field {
        part: name(),
        cell: Cell::Values(budi(Title::Signal(closed)), vec![]),
    };
    let detail = Detail {
        entity: BUDI.into(),
        head: vec![field],
        sections: vec![],
        related: vec![],
        actions: vec![],
    };
    let mut found = BTreeSet::new();
    places(
        &page(one(BUDI), "x", Body::Detail(detail)).to_json(),
        "",
        &mut found,
    );
    assert!(found.contains(".regions.head.cell.values.reference.signal.code"));
    assert!(!found.contains(".regions.head.cell.values.reference.title"));
}
