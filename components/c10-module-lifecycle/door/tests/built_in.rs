//! **The built-in modules** (B-38) — people, items, payments, tasks —,
//! installed one by one in an organisation that already runs, and used as
//! the system's owner approved them, 2 January 2027.

mod package;

use std::collections::BTreeMap;
use std::path::Path;

use kernel::{Id, Kernel, Value, door_9};
use model_store::ModelStore;
use module_lifecycle::door_2::{Founding, found};
use module_lifecycle::door_9::{Installing, install};
use module_lifecycle::{Sets, start};
use reactions_and_clock::{Clock, door_1 as the_clock};
use write_gate::Answer;
use write_gate::door_1::{After, By, Call, Content, One, Part, Sent, submit};

use package::{folder, package, store, text};

/// 1 December 2026, 09:00 in Jakarta.
const NINE: i64 = 1_796_090_400;

struct World<'a> {
    kernel: Kernel,
    graph: &'a ModelStore,
    sets: Sets<'a>,
    seconds: i64,
}

type Parts<'a> = &'a [(&'a str, Value)];

impl World<'_> {
    fn clock(&mut self) -> Clock {
        self.seconds += 1;
        the_clock::set(NINE + self.seconds)
    }

    fn sends(&mut self, who: &Id, kind: &str, entities: BTreeMap<String, Vec<One>>) -> Answer {
        let sent = Sent {
            actor: who.clone(),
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
                kind: format!("uniti-base/{kind}"),
                valid: None,
                entities,
            }),
        };
        let clock = self.clock();
        let (kernel, graph) = (&mut self.kernel, self.graph);
        let by = &By::Doors;
        let mut all = submit(kernel, graph, &self.sets, &clock, by, &[sent], After::Stop);
        all.pop().expect("one answer")
    }

    /// An act on one entity: a new one, or `on`.
    fn does(&mut self, who: &Id, kind: &str, on: (&str, Option<&Id>), parts: Parts<'_>) -> Answer {
        let given = parts
            .iter()
            .map(|(k, v)| ((*k).to_owned(), Part::Value(v.clone())));
        let one = One {
            id: on.1.cloned(),
            given: given.collect(),
            ..One::default()
        };
        self.sends(who, kind, BTreeMap::from([(on.0.to_owned(), vec![one])]))
    }

    fn made(&mut self, who: &Id, kind: &str, role: &str, parts: Parts<'_>) -> Id {
        match self.does(who, kind, (role, None), parts) {
            Answer::Recorded(r) => r.new.first().expect("a new entity").1.clone(),
            other => panic!("{kind}: {other:?}"),
        }
    }

    fn refused(&mut self, who: &Id, kind: &str, on: (&str, Option<&Id>), parts: Parts<'_>) {
        let answer = self.does(who, kind, on, parts);
        assert!(matches!(answer, Answer::Rejected(_)), "{kind}: {answer:?}");
    }
}

fn to(id: &Id) -> Value {
    Value::Reference(id.clone())
}

fn day(s: &str) -> Value {
    Value::Date(s.into())
}

fn rupiah(n: &str) -> Value {
    Value::Number {
        number: n.into(),
        unit: Some("IDR".into()),
    }
}

fn documents(at: &Path) -> Vec<String> {
    let files = std::fs::read_dir(at).expect("a folder");
    let files = files.map(|f| f.expect("a file").path());
    let json = files.filter(|p| p.extension().is_some_and(|x| x == "json"));
    json.map(|p| std::fs::read_to_string(p).expect("a document"))
        .collect()
}

#[test]
fn the_four_are_installed_and_used() {
    let Some(mut documents_of) = package() else {
        return;
    };
    let corpus = std::env::var_os("UNITI_CORPUS").expect("the corpus");
    for standard in ["item", "payment"] {
        documents_of.extend(documents(
            &Path::new(&corpus).join("standard").join(standard),
        ));
    }
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../content/built-in");
    documents_of.extend(documents(&here));
    let at = folder("built-in");
    let graph = store(&at, &documents_of);
    let sets = start::sets(&graph);
    let kernel = door_9::birth(&at.join("kernel"), door_9::Kind::Main, "+00:00");
    let mut kernel = kernel.expect("a kernel");
    let founding = Founding {
        name: "Warung Sari".into(),
        time_zone: "+07:00".into(),
        founder_name: "Sari".into(),
        founder_email: None,
        shell: "https://shell.example".into(),
    };
    let born = found(&mut kernel, &graph, &sets, &the_clock::set(NINE), &founding);
    let born = born.expect("born");
    let sari = born.founder;
    let mut w = World {
        kernel,
        graph: &graph,
        sets,
        seconds: 0,
    };
    for module in ["people", "items", "payments", "tasks"] {
        let clock = w.clock();
        let asks = Installing {
            person: sari.clone(),
            module: format!("uniti-base/{module}"),
            version: "v1".into(),
            request_key: None,
        };
        let done = install(&mut w.kernel, &graph, &w.sets, &clock, &asks);
        assert!(done.is_ok(), "{module}: {done:?}");
    }

    // People: by administrators. Budi is a member, and no administrator.
    let budi = w.made(
        &sari,
        "system/record_person",
        "person",
        &[("name", text("Budi"))],
    );
    let who = |id: &Id| {
        vec![One {
            id: Some(id.clone()),
            ..One::default()
        }]
    };
    let joins = BTreeMap::from([
        ("organisation".into(), who(&born.organisation)),
        ("person".into(), who(&budi)),
    ]);
    let joined = w.sends(&sari, "permissions/add_member", joins);
    assert!(matches!(joined, Answer::Recorded(_)), "{joined:?}");
    let shop: Parts<'_> = &[("name", text("Toko Jaya")), ("phone", text("021 555"))];
    w.refused(
        &budi,
        "people/record_organization",
        ("organization", None),
        shop,
    );
    let shop = w.made(&sari, "people/record_organization", "organization", shop);
    let phone: Parts<'_> = &[("phone", text("0812 3456"))];
    let note: Parts<'_> = &[("note", text("Comes on Mondays"))];
    let contact = "people/change_contact";
    for (who, whom, parts, may) in [
        (&sari, &budi, note, true),
        (&budi, &budi, phone, true),
        (&budi, &sari, phone, false),
        (&budi, &budi, note, false),
    ] {
        let answer = w.does(who, contact, ("person", Some(whom)), parts);
        let recorded = matches!(answer, Answer::Recorded(_));
        assert_eq!(recorded, may, "{answer:?}");
    }

    // Items.
    let paint: Parts<'_> = &[("name", text("Paint")), ("unit", text("tin"))];
    let paint = w.made(&budi, "items/record_item", "item", paint);
    let changed: Parts<'_> = &[("note", text("White only"))];
    let answer = w.does(&budi, "items/change_item", ("item", Some(&paint)), changed);
    assert!(matches!(answer, Answer::Recorded(_)), "{answer:?}");

    // "Budi paid Rp500,000 to Toko Jaya, in cash, for paint."
    let paid = |amount: &str, named: &[(&'static str, Value)]| {
        let mut parts = vec![
            ("what_for", text("Paint")),
            ("amount", rupiah(amount)),
            ("date", day("2026-12-01")),
            ("method", Value::Choice("uniti/payment/cash".into())),
        ];
        parts.extend(named.iter().cloned());
        parts
    };
    let payment = "payments/record_payment";
    let of = [("from", to(&budi)), ("to", to(&shop))];
    w.made(&budi, payment, "payment", &paid("500000", &of));
    // Left empty, it is this organisation; both empty says nothing.
    w.made(&budi, payment, "payment", &paid("500000", &of[1..]));
    w.refused(&budi, payment, ("payment", None), &paid("500000", &[]));
    w.refused(&budi, payment, ("payment", None), &paid("-500000", &of));

    // Tasks: one waits for the other, and none for itself.
    let buy: Parts<'_> = &[("what", text("Buy paint")), ("due", day("2026-12-04"))];
    let buy = w.made(&budi, "tasks/record_task", "task", buy);
    let front: Parts<'_> = &[
        ("what", text("Paint the front")),
        ("who", to(&budi)),
        ("waits_for", to(&buy)),
    ];
    w.made(&budi, "tasks/record_task", "task", front);
    let itself: Parts<'_> = &[("waits_for", to(&buy))];
    w.refused(&budi, "tasks/change_task", ("task", Some(&buy)), itself);
    let done: Parts<'_> = &[("state", Value::Choice("uniti-base/tasks/done".into()))];
    let answer = w.does(&budi, "tasks/change_task_state", ("task", Some(&buy)), done);
    assert!(matches!(answer, Answer::Recorded(_)), "{answer:?}");

    // One who is no member records nothing.
    let joko = w.made(
        &sari,
        "system/record_person",
        "person",
        &[("name", text("Joko"))],
    );
    w.refused(
        &joko,
        "items/record_item",
        ("item", None),
        &[("name", text("X"))],
    );
    let _ = std::fs::remove_dir_all(&at);
}
