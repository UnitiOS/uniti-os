//! **Shown** (slice 2 of stage 1, B-6): a trial organisation is born with a
//! small view module; Sari records Budi; the pages of the generated base and
//! of the view are composed for her, and for one who is no one there.

use std::collections::BTreeMap;
use std::path::Path;

use kernel::{Id, Kernel, Value, door_9};
use model_store::ModelStore;
use module_lifecycle::door_2::{Born, Founding, trial};
use module_lifecycle::{Sets, start};
use presentation::door_1::{
    Address, Asked, Body, Cell, Error, Kind, Link, Page, Stands, Title, Value as Shown, compose,
};
use reactions_and_clock::door_1 as the_clock;
use read_gate::Releases;
use write_gate::Answer;
use write_gate::door_1::{After, By, Call, Content, One, Part, Sent, submit};

/// 1 December 2026, 09:00 in Jakarta.
const NINE: i64 = 1_796_090_400;
const PERSON: &str = "uniti/party/Person";

fn text(s: &str) -> Value {
    Value::Text {
        text: s.into(),
        lang: None,
    }
}

/// The documents a trial is made of: the birth package, the trial's own,
/// and the standard's `uniti/party` from the corpus; `None` outside CI
/// where the corpus is not there.
fn documents() -> Option<Vec<String>> {
    let Some(corpus) = std::env::var_os("UNITI_CORPUS") else {
        assert!(std::env::var_os("CI").is_none(), "UNITI_CORPUS is not set");
        eprintln!("trial: UNITI_CORPUS not set; skipped (run scripts/ci/check.sh)");
        return None;
    };
    let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../content");
    let read = |folder: &Path| -> Vec<String> {
        let files = std::fs::read_dir(folder).expect("a folder");
        let files = files.map(|f| f.expect("a file").path());
        let json = files.filter(|p| p.extension().is_some_and(|x| x == "json"));
        json.map(|p| std::fs::read_to_string(p).expect("a document"))
            .collect()
    };
    let mut out = read(&content.join("uniti-base"));
    out.extend(read(&content.join("demo")));
    out.extend(read(&Path::new(&corpus).join("standard/party")));
    Some(out)
}

struct Trial {
    kernel: Kernel,
    graph: &'static ModelStore,
    sets: Sets<'static>,
    releases: Releases,
    born: Born,
}

impl Trial {
    fn new() -> Option<Trial> {
        let documents = documents()?;
        let at = std::env::temp_dir().join(format!("uniti-trial-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        let graph = model_store::start::open(&at.join("models")).expect("a store");
        let graph: &'static ModelStore = Box::leak(Box::new(graph));
        let all: Vec<&str> = documents.iter().map(String::as_str).collect();
        start::bring_in(graph, &all).expect("stored");
        let sets = start::sets(graph);
        let mut kernel =
            door_9::birth(&at.join("kernel"), door_9::Kind::Test, "+00:00").expect("a kernel");
        let founding = Founding {
            name: "PT Nusantara Sejahtera".into(),
            time_zone: "+07:00".into(),
            founder_name: "Sari Wulandari".into(),
            founder_email: Some("sari@nusantara.example".into()),
            shell: "https://shell.example".into(),
        };
        let clock = the_clock::set(NINE);
        let born = trial(
            &mut kernel,
            graph,
            &sets,
            &clock,
            &founding,
            "demo/trial@v1",
        )
        .expect("born");
        let releases = read_gate::start::releases(&kernel).expect("the record of releases");
        Some(Trial {
            kernel,
            graph,
            sets,
            releases,
            born,
        })
    }

    fn person(&mut self, name: &str, email: &str) -> Id {
        let one = One {
            given: BTreeMap::from([
                ("name".into(), Part::Value(text(name))),
                ("email".into(), Part::Value(text(email))),
            ]),
            ..One::default()
        };
        let sent = Sent {
            actor: self.born.founder.clone(),
            approver: None,
            source: "test".into(),
            request_key: None,
            name: None,
            reason: None,
            confidence: None,
            authority: None,
            attachments: Vec::new(),
            content: Content::Call(Call {
                kind: "uniti-base/system/record_person".into(),
                valid: None,
                entities: BTreeMap::from([("person".into(), vec![one])]),
            }),
        };
        let clock = the_clock::set(NINE + 60);
        let (kernel, graph, sets) = (&mut self.kernel, self.graph, &self.sets);
        let mut answers = submit(
            kernel,
            graph,
            sets,
            &clock,
            &By::Doors,
            &[sent],
            After::Stop,
        );
        match answers.pop() {
            Some(Answer::Recorded(r)) => r.new[0].1.clone(),
            other => panic!("{other:?}"),
        }
    }

    fn page(&mut self, reader: &Id, to: Address, on: Option<&Id>) -> Page {
        let page = self.asked(reader, to, on).expect("a page");
        // Every page is written as the shell is sent it.
        let _ = page.to_json();
        page
    }

    fn asked(&mut self, reader: &Id, to: Address, on: Option<&Id>) -> Result<Page, Error> {
        let link = Link {
            to,
            on: on.map(|id| id.as_str().to_owned()),
        };
        let asked = Asked {
            reader,
            page: Some(&link),
            after: None,
            language: "en",
            no_door: &["uniti-base/system/revoke_passkey"],
            confirmed: &["uniti-base/system/invite"],
        };
        let clock = the_clock::set(NINE + 120);
        compose(
            (&self.kernel, self.graph),
            (&self.sets, &clock),
            &mut self.releases,
            &asked,
        )
    }
}

fn texts(cell: &Cell) -> String {
    match cell {
        Cell::Values(Shown::Text(t), _) => t.clone(),
        Cell::Empty => "(empty)".into(),
        Cell::Signal(_) => "(closed)".into(),
        other => format!("{other:?}"),
    }
}

#[test]
fn a_page_is_composed_from_what_the_modules_say() {
    let Some(mut t) = Trial::new() else { return };
    let budi = t.person("Budi", "budi@nusantara.example");
    let sari = t.born.founder.clone();

    // The generated base's list of persons, for Sari.
    let page = t.page(&sari, Address::Model(PERSON.into()), None);
    let Body::List(list) = &page.body else {
        panic!("{page:?}")
    };
    assert_eq!(page.frame.title.text, "Person");
    // A person is named by their title; nothing else personal is a column
    // nobody asked for (D-267, F-49).
    let columns: Vec<&str> = list.columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(columns, ["uniti-base/system/person_name"]);
    let row = list.rows.iter().find(|r| r.entity == budi.as_str());
    assert_eq!(texts(&row.expect("Budi").cells[0]), "Budi");
    assert_eq!(page.frame.scope.text, "As far as you may see.");
    let actions: Vec<&str> = list.actions.iter().map(|a| a.part.name.as_str()).collect();
    assert_eq!(actions, ["uniti-base/system/record_person"]);
    let navigation: Vec<&str> = page
        .frame
        .navigation
        .iter()
        .map(|g| g.part.name.as_str())
        .collect();
    assert!(navigation.contains(&"demo/people-views"), "{navigation:?}");

    // The view of the view module: its own columns, its own words.
    let view = Address::View("demo/people-views/people".into());
    let page = t.page(&sari, view, None);
    let Body::List(list) = &page.body else {
        panic!("{page:?}")
    };
    assert_eq!(page.frame.title.text, "Colleagues");
    let columns: Vec<(&str, &str)> = list
        .columns
        .iter()
        .map(|c| (c.name.as_str(), c.label.text.as_str()))
        .collect();
    assert_eq!(
        columns,
        [
            ("colleague", "Colleague"),
            ("uniti-base/system/email", "E-mail")
        ]
    );
    let row = list
        .rows
        .iter()
        .find(|r| r.entity == budi.as_str())
        .expect("Budi");
    assert_eq!(texts(&row.cells[0]), "Budi");
    assert_eq!(texts(&row.cells[1]), "budi@nusantara.example");

    // Budi's detail: every property, his name and e-mail among them.
    let page = t.page(&sari, Address::Model(PERSON.into()), Some(&budi));
    let Body::Detail(detail) = &page.body else {
        panic!("{page:?}")
    };
    assert_eq!(page.frame.title.text, "Budi");
    assert_eq!(texts(&detail.head[0].cell), "Budi");
    let fields = detail.sections.iter().flat_map(|s| s.items.iter());
    let shown: Vec<String> = fields.map(|f| texts(&f.cell)).collect();
    assert!(
        shown.contains(&"budi@nusantara.example".to_owned()),
        "{shown:?}"
    );
    // What is offered is a form this build shows whole, and it opens, for
    // him: acted on, or named by what it records.
    let offered: Vec<Address> = detail.actions.iter().map(|a| a.link.to.clone()).collect();
    assert!(!offered.is_empty());
    for kind in offered {
        let page = t.page(&sari, kind, Some(&budi));
        let Body::Form(form) = &page.body else {
            panic!("{page:?}")
        };
        let acted = form.entities.iter().filter_map(|e| match &e.is {
            Stands::On(r) => Some(r),
            _ => None,
        });
        let inputs = form.groups.iter().flat_map(|g| &g.items);
        let named = inputs.filter_map(|i| match &i.kind {
            Kind::Reference(_, among) => among.of.first().filter(|_| !among.more),
            _ => None,
        });
        let on: Vec<_> = acted.chain(named).collect();
        let [on] = on[..] else { panic!("{form:?}") };
        assert_eq!(on.entity, budi.as_str());
        assert!(matches!(&on.title, Title::Text(t) if t == "Budi"), "{on:?}");
    }

    // To make him a member: of the organisation, chosen among those there.
    let kind = Address::Model("uniti-base/permissions/add_member".into());
    let page = t.page(&sari, kind, Some(&budi));
    let Body::Form(form) = &page.body else {
        panic!("{page:?}")
    };
    let [organisation, person] = &form.entities[..] else {
        panic!("{form:?}")
    };
    assert!(matches!(person.is, Stands::On(_)) && !form.confirm);
    let Stands::Chosen(_, among, first) = &organisation.is else {
        panic!("{organisation:?}")
    };
    assert_eq!(first.as_ref(), among.of.first(), "the only one is proposed");
    let of: Vec<&str> = among.of.iter().map(|r| r.entity.as_str()).collect();
    assert_eq!(
        (of, among.more),
        (vec![t.born.organisation.as_str()], false)
    );

    // To invite him is confirmed on another page; opened for nobody, he and
    // Sari are there to choose, by name.
    let kind = Address::Model("uniti-base/system/invite".into());
    let page = t.page(&sari, kind, None);
    let Body::Form(form) = &page.body else {
        panic!("{page:?}")
    };
    let Kind::Reference(_, among) = &form.groups[0].items[0].kind else {
        panic!("{form:?}")
    };
    let of: Vec<&Title> = among.of.iter().map(|r| &r.title).collect();
    let is = |t: &str| Title::Text(t.into());
    assert!(form.confirm);
    assert!(
        of.contains(&&is("Budi")) && of.contains(&&is("Sari Wulandari")),
        "{of:?}"
    );

    // An organisation is named by its title.
    let organisation = t.born.organisation.clone();
    let its = Address::Model("uniti-base/system/Organisation".into());
    let page = t.page(&sari, its, Some(&organisation));
    assert_eq!(page.frame.title.text, "PT Nusantara Sejahtera");

    // The form of "record a person": the name first, required.
    let kind = Address::Model("uniti-base/system/record_person".into());
    let page = t.page(&sari, kind, None);
    let Body::Form(form) = &page.body else {
        panic!("{page:?}")
    };
    let inputs: Vec<(&str, bool)> = form.groups[0]
        .items
        .iter()
        .map(|i| (i.given.as_str(), i.required))
        .collect();
    assert_eq!(inputs, [("name", true), ("email", false)]);
    assert!(matches!(form.groups[0].items[0].kind, Kind::Text));

    // A form that would leave out what the kind needs is refused: opened for
    // nobody, whom to make a member; which setting to change.
    for kind in ["permissions/add_member", "system/change_setting"] {
        let to = Address::Model(format!("uniti-base/{kind}"));
        assert!(
            matches!(t.asked(&sari, to, None), Err(Error::NoForm)),
            "{kind}"
        );
    }

    // Nor is there one for a kind with no door, nor for a person who is not
    // there, or is no person.
    let to = |kind: &str| Address::Model(format!("uniti-base/system/{kind}"));
    let revoke = t.asked(&sari, to("revoke_passkey"), None);
    assert!(matches!(revoke, Err(Error::NoForm)), "{revoke:?}");
    let change = t.asked(&sari, to("change_person"), Some(&budi));
    assert!(change.is_ok(), "{change:?}");
    let none = Id::parse("00000000-0000-4000-8000-000000000002").expect("an identifier");
    for on in [&none, &organisation] {
        let change = t.asked(&sari, to("change_person"), Some(on));
        assert!(matches!(change, Err(Error::NotThere)), "{change:?}");
    }

    // One who is no one there sees nobody.
    let nobody = Id::parse("00000000-0000-4000-8000-000000000001").expect("an identifier");
    let page = t.page(&nobody, Address::Model(PERSON.into()), None);
    let Body::List(list) = &page.body else {
        panic!("{page:?}")
    };
    assert!(list.rows.is_empty(), "{:?}", list.rows);
}
