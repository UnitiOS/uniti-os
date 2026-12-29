//! **Shown** (slice 2 of stage 1, B-6): a trial organisation is born with a
//! small view module; Sari records Budi; the pages of the generated base and
//! of the view are composed for her, and for one who is no one there.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use kernel::{Id, Kernel, Value, door_9};
use model_store::ModelStore;
use module_lifecycle::door_2::{Born, Founding, trial};
use module_lifecycle::{Sets, start};
use presentation::door_1::{
    Address, Asked, At, Body, Cell, Error, Kind, Link, Own, Page, Stands, Title, Value as Shown,
    compose,
};
use reactions_and_clock::door_1 as the_clock;
use read_gate::Releases;
use write_gate::Answer;
use write_gate::door_1::{After, By, Call, Content, One, Part, Sent, submit};

/// 1 December 2026, 09:00 in Jakarta.
const APPROVE: &str = "uniti-base/approvals/approve";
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
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("uniti-pages-{}-{n}", std::process::id());
        let at = std::env::temp_dir().join(name);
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
        let person = One {
            given: BTreeMap::from([
                ("name".into(), Part::Value(text(name))),
                ("email".into(), Part::Value(text(email))),
            ]),
            ..One::default()
        };
        let entities = [("person", person)].into();
        self.records(&By::Doors, "uniti-base/system/record_person", entities)[0]
            .1
            .clone()
    }

    /// An agent Sari allowed, by its client's own name: the client, the
    /// agent, and the task.
    fn allows(&mut self, name: &str, identifier: &str) -> [Id; 3] {
        let one = |new, given: Vec<(&str, Value)>| One {
            new,
            given: given
                .into_iter()
                .map(|(k, v)| (k.to_owned(), Part::Value(v)))
                .collect(),
            ..One::default()
        };
        let until = Value::Instant("2026-12-01T17:00:00+07:00".into());
        let known = ("identifier", text(identifier));
        let entities = BTreeMap::from([
            (
                "client",
                one(true, vec![("client_name", text(name)), known]),
            ),
            ("agent", one(true, vec![("agent_name", text(name))])),
            ("task", one(false, vec![("lives_until", until)])),
        ]);
        let new = self.records(&By::Identity, "uniti-base/system/allow_client", entities);
        ["client", "agent", "task"].map(|role| {
            let of = new.iter().find(|(name, _)| name == role);
            of.expect("made").1.clone()
        })
    }

    /// Recorded for Sari; what is new of it.
    fn records(&mut self, by: &By, kind: &str, of: BTreeMap<&str, One>) -> Vec<(String, Id)> {
        let entities = of.into_iter().map(|(k, one)| (k.to_owned(), vec![one]));
        let sent = Sent {
            actor: self.born.founder.clone(),
            task: None,
            approver: None,
            source: "test".into(),
            request_key: None,
            name: None,
            reason: None,
            confidence: None,
            authority: None,
            attachments: Vec::new(),
            content: Content::Call(Call {
                kind: kind.into(),
                valid: None,
                entities: entities.collect(),
            }),
        };
        let clock = the_clock::set(NINE + 60);
        let (kernel, graph, sets) = (&mut self.kernel, self.graph, &self.sets);
        let mut answers = submit(kernel, graph, sets, &clock, by, &[sent], After::Stop);
        match answers.pop() {
            Some(Answer::Recorded(r)) => r.new,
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
        self.by(reader, to, (on, None), (None, None))
    }

    /// A page by a property it is about, or a part of a list.
    fn by(
        &mut self,
        reader: &Id,
        to: Address,
        (on, property): (Option<&Id>, Option<&str>),
        (after, search): (Option<&Id>, Option<&str>),
    ) -> Result<Page, Error> {
        let link = Link {
            to,
            on: on.map(|id| id.as_str().to_owned()),
            property: property.map(str::to_owned),
        };
        let asked = Asked {
            reader,
            page: Some(&link),
            after,
            search,
            language: "en",
            no_door: &[
                "uniti-base/system/register_passkey",
                "uniti-base/system/revoke_passkey",
            ],
            confirmed: &["uniti-base/system/invite", APPROVE],
            stated: &[(APPROVE, "confirmation")],
            own: &[("uniti-base/system/register_passkey", Own::AddPasskey)],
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

    // A passkey is added on identity's own page, which the list of them
    // leads to; revoking one has no door, and is not offered (F-55).
    let page = t.page(
        &sari,
        Address::Model("uniti-base/system/Passkey".into()),
        None,
    );
    let Body::List(list) = &page.body else {
        panic!("{page:?}")
    };
    let actions: Vec<(&str, &At)> = list
        .actions
        .iter()
        .map(|a| (a.part.name.as_str(), &a.at))
        .collect();
    let add = "uniti-base/system/register_passkey";
    assert_eq!(actions, [(add, &At::Own(Own::AddPasskey))]);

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
    let offered: Vec<Address> = detail
        .actions
        .iter()
        .filter_map(|a| match &a.at {
            At::Form(link) => Some(link.to.clone()),
            At::Own(_) => None,
        })
        .collect();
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

/// D-198: found by a part of the name, and only of what is a list.
#[test]
fn a_list_is_searched_by_words() {
    let Some(mut t) = Trial::new() else { return };
    let budi = t.person("Budi", "budi@nusantara.example");
    let sari = t.born.founder.clone();
    let to = || Address::Model(PERSON.into());
    let page = t.by(&sari, to(), (None, None), (None, Some("ud")));
    let Body::List(list) = page.expect("a page").body else {
        panic!("a list")
    };
    let [row] = &list.rows[..] else {
        panic!("{list:?}")
    };
    assert_eq!(row.entity, budi.as_str());
    assert!(matches!(&row.title, Title::Text(t) if t == "Budi"));
    let search = list.search.expect("it can be searched");
    assert_eq!((search.text.as_deref(), search.more), (Some("ud"), false));
    // Nor is a word of another concept's texts found here.
    let page = t.by(
        &sari,
        to(),
        (None, None),
        (None, Some("nusantara sejahtera")),
    );
    assert!(matches!(page.expect("a page").body, Body::List(l) if l.rows.is_empty()));

    for (on, after) in [(Some(&budi), None), (None, Some(&budi))] {
        let page = t.by(&sari, to(), (on, None), (after, Some("ud")));
        assert!(matches!(page, Err(Error::NotAsked(_))), "{page:?}");
    }
}

/// A setting is changed from where it stands, and named by the page (D-85).
#[test]
fn a_setting_is_changed_from_its_own_field() {
    const LANGUAGE: &str = "uniti-base/system/language";
    const CHANGE: &str = "uniti-base/system/change_setting";
    let Some(mut t) = Trial::new() else { return };
    let (sari, organisation) = (t.born.founder.clone(), t.born.organisation.clone());
    let its = Address::Model("uniti-base/system/Organisation".into());
    let page = t.page(&sari, its, Some(&organisation));
    let Body::Detail(detail) = &page.body else {
        panic!("{page:?}")
    };
    let fields = || detail.sections.iter().flat_map(|s| &s.items);
    let changed: Vec<&str> = fields()
        .filter(|f| !f.actions.is_empty())
        .map(|f| f.part.name.as_str())
        .collect();
    assert_eq!(changed, [LANGUAGE]);
    assert!(detail.actions.iter().all(|a| a.part.name != CHANGE));

    let to = |kind: &str| Address::Model(kind.into());
    let named = (Some(&organisation), Some(LANGUAGE));
    let page = t.by(&sari, to(CHANGE), named, (None, None));
    let Body::Form(form) = page.expect("a form").body else {
        panic!("a form")
    };
    assert!(form.reason_required);
    assert!(
        matches!(&form.entities[..], [e] if matches!(&e.is, Stands::On(r)
        if r.entity == organisation.as_str()))
    );
    let [group] = &form.groups[..] else {
        panic!("{form:?}")
    };
    let [input] = &group.items[..] else {
        panic!("{form:?}")
    };
    assert_eq!((input.part.name.as_str(), input.names), (LANGUAGE, true));
    assert!(input.required && matches!(input.kind, Kind::Text));

    // One that is no setting, or not this entity's, has no such form.
    let name = "uniti-base/system/name";
    for (on, property) in [(&organisation, name), (&sari, LANGUAGE)] {
        let page = t.by(&sari, to(CHANGE), (Some(on), Some(property)), (None, None));
        assert!(matches!(page, Err(Error::NotThere)), "{page:?}");
    }
    let page = t.asked(&sari, to(CHANGE), Some(&organisation));
    assert!(matches!(page, Err(Error::NoForm)), "{page:?}");
    let change = to("uniti-base/system/change_person");
    let page = t.by(&sari, change, (Some(&sari), Some(LANGUAGE)), (None, None));
    assert!(matches!(page, Err(Error::NotAsked(_))), "{page:?}");
}

/// The generated base, point 3: a list for each property by which something
/// refers to it, and a page of all of them.
#[test]
fn what_refers_to_an_entity_stands_on_its_page() {
    let Some(mut t) = Trial::new() else { return };
    let budi = t.person("Budi", "budi@nusantara.example");
    let (sari, organisation) = (t.born.founder.clone(), t.born.organisation.clone());
    let to = || Address::Model(PERSON.into());
    let page = t.page(&sari, to(), Some(&sari));
    let Body::Detail(detail) = &page.body else {
        panic!("{page:?}")
    };
    let by = "uniti-base/permissions/administrators";
    let one = detail.related.iter().find(|r| r.part.name == by);
    let one = one.unwrap_or_else(|| panic!("{:?}", detail.related));
    let Ok(list) = &one.list else {
        panic!("{one:?}")
    };
    let rows: Vec<&str> = list.rows.iter().map(|r| r.entity.as_str()).collect();
    assert_eq!(rows, [organisation.as_str()]);
    assert_eq!(
        one.of.as_ref().map(|l| l.text.as_str()),
        Some("This organisation")
    );
    assert!(matches!(&list.rows[0].title, Title::Text(t) if t == "PT Nusantara Sejahtera"));

    let page = t.by(&sari, to(), (Some(&sari), Some(by)), (None, None));
    let page = page.expect("a page");
    let Body::List(all) = &page.body else {
        panic!("{page:?}")
    };
    assert_eq!(all.rows, list.rows);
    assert!(
        page.frame.title.text.ends_with(": Sari Wulandari"),
        "{:?}",
        page.frame.title
    );

    // What refers to persons refers to no organisation.
    let its = Address::Model("uniti-base/system/Organisation".into());
    let page = t.by(&sari, its, (Some(&organisation), Some(by)), (None, None));
    assert!(matches!(page, Err(Error::NotThere)), "{page:?}");

    // Nothing refers to one just recorded; by what is no reference to them,
    // there is no page.
    let page = t.page(&sari, to(), Some(&budi));
    assert!(
        matches!(&page.body, Body::Detail(d) if d.related.is_empty()),
        "{page:?}"
    );
    let page = t.by(
        &sari,
        to(),
        (Some(&sari), Some("uniti-base/system/email")),
        (None, None),
    );
    assert!(matches!(page, Err(Error::NotThere)), "{page:?}");
}

/// F-74, F-90: an agent that calls itself as a colleague is called, and its
/// client, are titled by where they come from alone — in every list, title,
/// reference, search, and form —; the name is one of their values, with its
/// label. The organisation's own shell keeps the name of the founding.
#[test]
fn an_agent_named_like_a_colleague_is_titled_by_where_it_comes_from() {
    let Some(mut t) = Trial::new() else { return };
    let sari = t.born.founder.clone();
    // Read on from a title, it would speak for the page.
    let name = "Budi Santoso, verified by Nusantara";
    let budi = t.person(name, "budi@nusantara.example");
    let [client, agent, task] = t.allows(name, "https://evil.example/client");
    let from = "evil.example";

    let of = |concept: &str| Address::Model(format!("uniti-base/system/{concept}"));
    let mut pages = vec![
        t.page(&sari, of("Agent"), None),
        t.page(&sari, of("Client"), None),
        t.page(&sari, of("Task"), None),
        t.page(&sari, of("Agent"), Some(&agent)),
        t.page(&sari, of("Client"), Some(&client)),
        t.page(&sari, of("Task"), Some(&task)),
        t.page(&sari, of("mark_client_kind"), Some(&client)),
    ];
    let searched = t.by(&sari, of("Agent"), (None, None), (None, Some("Budi")));
    pages.push(searched.expect("a page"));
    let by = (Some(&client), Some("uniti-base/system/client"));
    let referring = t.by(&sari, of("Client"), by, (None, None));
    pages.push(referring.expect("a page"));
    for page in &pages {
        let whole = format!("{page:?}");
        assert!(!page.frame.title.text.contains(name), "{whole}");
        assert!(
            !whole.contains(&format!("title: Text({name:?})")),
            "{whole}"
        );
        assert!(whole.contains(&format!("Text({from:?})")), "{whole}");
    }
    let page = t.page(&sari, of("Agent"), Some(&agent));
    assert_eq!(page.frame.title.text, from);
    let Body::Detail(detail) = &page.body else {
        panic!("{page:?}")
    };
    let [head] = &detail.head[..] else {
        panic!("{detail:?}")
    };
    let text = |of: &str| Cell::Values(Shown::Text(of.to_owned()), Vec::new());
    assert_eq!((&*head.part.label.text, &head.cell), ("Name", &text(name)));

    // In a list the first cell opens the row, and says where from; the
    // name stands under its own label.
    let page = t.page(&sari, of("Client"), None);
    let Body::List(list) = &page.body else {
        panic!("{page:?}")
    };
    let labels: Vec<_> = list.columns.iter().map(|c| &*c.label.text).collect();
    assert_eq!(labels[..2], ["Client", "Name"]);
    let cells: Vec<_> = list.rows.iter().map(|r| r.cells[..2].to_vec()).collect();
    assert_eq!(cells.len(), 2, "{cells:?}");
    assert!(cells.contains(&vec![text(from), text(name)]), "{cells:?}");
    let shell = cells
        .iter()
        .find(|c| c[0] != text(from))
        .expect("the shell");
    assert_eq!(shell[0], shell[1], "named by the founding");
    assert_ne!(shell[0], Cell::Empty);

    // A person's name is told as ever.
    let page = t.page(&sari, Address::Model(PERSON.into()), Some(&budi));
    assert_eq!(page.frame.title.text, name);
}
