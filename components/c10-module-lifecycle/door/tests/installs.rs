//! **A module installed in an organisation that already runs** (B-38):
//! through the doors alone, with the birth package as it is shipped.

mod package;

use std::collections::BTreeMap;

use kernel::{AsOf, Id, Kernel, Time, Value, door_2, door_9, door_13};
use model_store::ModelStore;
use module_lifecycle::door_2::{Born, Founding, found};
use module_lifecycle::door_9::{Installed, Installing, NotInstalled, install};
use module_lifecycle::{Sets, start};
use reactions_and_clock::{Clock, door_1 as the_clock};
use write_gate::Answer;
use write_gate::door_1::{After, By, Call, Content, Given, One, Part, Sent, submit};

use package::{folder, package, store, text};

/// 1 December 2026, 09:00 in Jakarta.
const NINE: i64 = 1_796_090_400;
const APPLICATION: &str = "uniti-base/system/installed_application";

/// A list of things to buy; `more`: cards of a later version.
fn shopping(version: &str, more: &str, name: &str) -> String {
    format!(
        r#"{{"module":"test/shopping","version":"{version}",
"forms":{{"module":"1","concept":"1","property":"1","applies_to":"1","action_kind":"1","title":"1"}},
"applies_to":{{"Thing":{{"{name}":{{"required":true}}}}}},
"content":{{{more}
"Thing":{{"form":"concept","title":"{name}","label":{{"en":"Thing"}},"definition":{{"en":"Something to buy."}},
 "includes":{{"en":["A tent"]}},"excludes":{{"en":["A person"]}}}},
"{name}":{{"form":"property","type":{{"type":"text"}},"personal":false,"label":{{"en":"Name"}},"definition":{{"en":"What it is called."}}}},
"record_thing":{{"form":"action_kind","label":{{"en":"Record a thing"}},"definition":{{"en":"Puts a thing on the list."}},
 "entities":{{"thing":{{"concept":"Thing","is":"new"}}}},
 "given":{{"name":{{"entity":"thing","property":"{name}","required":true}}}}}}
}}}}"#
    )
}

/// What version 2 adds: how many.
const COUNT: &str = r#""how_many":{"form":"property","type":{"type":"number","direction":"no_direction"},"personal":false,"label":{"en":"How many"},"definition":{"en":"How many to buy."}},"#;

fn with_count() -> String {
    let all = shopping("v2", COUNT, "thing_name");
    all.replace(
        r#""thing_name":{"required":true}}"#,
        r#""thing_name":{"required":true},"how_many":{}}"#,
    )
}

fn sent(actor: &Id, content: Content) -> Sent {
    Sent {
        actor: actor.clone(),
        task: None,
        approver: None,
        source: "test".into(),
        request_key: None,
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        attachments: Vec::new(),
        content,
    }
}

fn call(kind: &str, role: &str, one: One) -> Content {
    Content::Call(Call {
        kind: kind.into(),
        valid: None,
        entities: BTreeMap::from([(role.into(), vec![one])]),
    })
}

fn named(name: &str) -> One {
    One {
        given: BTreeMap::from([("name".into(), Part::Value(text(name)))]),
        ..One::default()
    }
}

struct World<'a> {
    kernel: Kernel,
    graph: &'a ModelStore,
    sets: Sets<'a>,
    born: Born,
    /// Each thing is done a second after the last.
    seconds: i64,
}

impl World<'_> {
    fn clock(&mut self) -> Clock {
        self.seconds += 1;
        the_clock::set(NINE + self.seconds)
    }

    fn does(&mut self, who: &Id, content: Content) -> Answer {
        let clock = self.clock();
        let (all, by) = ([sent(who, content)], &By::Doors);
        let (kernel, graph) = (&mut self.kernel, self.graph);
        let mut answers = submit(kernel, graph, &self.sets, &clock, by, &all, After::Stop);
        answers.pop().expect("one answer")
    }

    fn installs(&mut self, who: &Id, version: &str) -> Result<Installed, NotInstalled> {
        let clock = self.clock();
        let asks = Installing {
            person: who.clone(),
            module: "test/shopping".into(),
            version: version.into(),
            request_key: None,
        };
        install(&mut self.kernel, self.graph, &self.sets, &clock, &asks)
    }

    fn held(&self, entity: &Id, property: &str) -> Vec<Value> {
        let ask = door_2::Ask {
            entity: entity.clone(),
            property: property.into(),
            t: Time::parse("2026-12-31").expect("a date"),
            r: AsOf::Position(self.last()),
        };
        let found = door_2::holds(&self.kernel, &[ask], None).expect("read");
        found
            .into_iter()
            .flatten()
            .filter_map(|h| h.fact.value)
            .collect()
    }

    fn application(&self) -> Vec<Value> {
        self.held(&self.born.organisation, APPLICATION)
    }

    fn last(&self) -> u64 {
        door_13::state(&self.kernel).last
    }
}

fn new_one(answer: &Answer) -> Id {
    let Answer::Recorded(r) = answer else {
        panic!("not recorded: {answer:?}");
    };
    r.new.first().expect("a new entity").1.clone()
}

/// The organisation, born with the birth package alone.
fn world<'a>(at: &std::path::Path, graph: &'a ModelStore) -> World<'a> {
    let sets = start::sets(graph);
    let kernel = door_9::birth(&at.join("kernel"), door_9::Kind::Main, "+00:00");
    let mut kernel = kernel.expect("a kernel");
    let founding = Founding {
        name: "PT Nusantara Sejahtera".into(),
        time_zone: "+07:00".into(),
        founder_name: "Sari Wulandari".into(),
        founder_email: None,
        shell: "https://shell.example".into(),
    };
    let born = found(&mut kernel, graph, &sets, &the_clock::set(NINE), &founding).expect("born");
    World {
        kernel,
        graph,
        sets,
        born,
        seconds: 0,
    }
}

const RECORD: &str = "test/shopping/record_thing";

#[test]
fn a_module_is_installed_used_and_moved_to_its_next_version() {
    let Some(package) = package() else { return };
    let at = folder("installs");
    let graph = store(&at, &package);
    let mut w = world(&at, &graph);
    let sari = w.born.founder.clone();

    // Before it is installed there is no such action.
    let tent = || call(RECORD, "thing", named("A tent"));
    assert!(matches!(w.does(&sari, tent()), Answer::Rejected(_)));
    // Nor is there a module that nobody brought in.
    let missing = w.installs(&sari, "v1");
    assert!(
        matches!(missing, Err(NotInstalled::NotThere(_))),
        "{missing:?}"
    );

    start::bring_in(&graph, &[&shopping("v1", "", "thing_name")]).expect("stored");
    let done = w.installs(&sari, "v1").expect("installed");
    let installed = w.seconds;
    assert_eq!(done.application, "local/application@v1");
    assert_eq!(w.application(), [text("local/application@v1")]);
    let tent = new_one(&w.does(&sari, tent()));
    let again = w.installs(&sari, "v1");
    assert!(matches!(again, Err(NotInstalled::Already)), "{again:?}");

    // Its next version: what was recorded is still there. In the second in
    // which one was installed already, another waits.
    start::bring_in(&graph, &[&with_count()]).expect("stored");
    let seconds = w.seconds;
    w.seconds = installed - 1;
    let soon = w.installs(&sari, "v2");
    assert!(matches!(soon, Err(NotInstalled::TooSoon)), "{soon:?}");
    w.seconds = seconds;
    assert_eq!(
        w.installs(&sari, "v2").expect("installed").application,
        "local/application@v2"
    );
    assert_eq!(w.held(&tent, "test/shopping/thing_name"), [text("A tent")]);
    new_one(&w.does(&sari, call(RECORD, "thing", named("A stove"))));

    // Opened again, as after a restart: the same set, and the same facts.
    let last = w.last();
    let World { kernel, .. } = w;
    drop(kernel);
    drop(graph);
    let graph = model_store::start::open(&at.join("models")).expect("the store");
    let sets = start::sets(&graph);
    let mut kernel = kernel::start::open(&at.join("kernel")).expect("the kernel");
    assert_eq!(door_13::state(&kernel).last, last);
    let all = [sent(&sari, call(RECORD, "thing", named("A lamp")))];
    let clock = the_clock::set(NINE + 1000);
    let answers = submit(
        &mut kernel,
        &graph,
        &sets,
        &clock,
        &By::Doors,
        &all,
        After::Stop,
    );
    assert!(matches!(&*answers, [Answer::Recorded(_)]), "{answers:?}");
}

#[test]
fn a_version_that_would_lose_what_is_recorded_is_refused_whole() {
    let Some(package) = package() else { return };
    let at = folder("loses");
    let graph = store(&at, &package);
    let mut w = world(&at, &graph);
    let sari = w.born.founder.clone();
    let of = [
        shopping("v1", "", "thing_name"),
        shopping("v2", "", "other_name"),
    ];
    start::bring_in(&graph, &[&of[0], &of[1]]).expect("stored");
    w.installs(&sari, "v1").expect("installed");
    let last = w.last();
    match w.installs(&sari, "v2") {
        Err(NotInstalled::WouldLose(what)) => assert_eq!(what, ["test/shopping/thing_name"]),
        other => panic!("{other:?}"),
    }
    assert_eq!(w.last(), last, "nothing is recorded");
    assert_eq!(w.application(), [text("local/application@v1")]);
}

#[test]
fn only_one_who_may_install_does_and_by_no_other_way() {
    let Some(package) = package() else { return };
    let at = folder("who-installs");
    let graph = store(&at, &package);
    start::bring_in(&graph, &[&shopping("v1", "", "thing_name")]).expect("stored");
    let mut w = world(&at, &graph);
    let sari = w.born.founder.clone();

    // Budi is a member, and no administrator.
    let recorded = w.does(
        &sari,
        call("uniti-base/system/record_person", "person", named("Budi")),
    );
    let budi = new_one(&recorded);
    let organisation = w.born.organisation.clone();
    let who = |id: &Id| {
        vec![One {
            id: Some(id.clone()),
            ..One::default()
        }]
    };
    let joins = Call {
        kind: "uniti-base/permissions/add_member".into(),
        valid: None,
        entities: BTreeMap::from([
            ("organisation".into(), who(&organisation)),
            ("person".into(), who(&budi)),
        ]),
    };
    let joined = w.does(&sari, Content::Call(joins));
    assert!(matches!(joined, Answer::Recorded(_)), "{joined:?}");

    let last = w.last();
    let refused = w.installs(&budi, "v1");
    assert!(
        matches!(refused, Err(NotInstalled::Refused(_))),
        "{refused:?}"
    );

    // Nor does an administrator state it as a fact, or anything beside it.
    let states = |property: &str, s: &str| Given::statement(&organisation, property, text(s));
    let other = Content::Facts(vec![states(APPLICATION, "local/application@v1")]);
    assert!(matches!(w.does(&sari, other), Answer::Rejected(_)));
    let beside = Content::Facts(vec![
        states(APPLICATION, "local/application@v1"),
        states("uniti-base/system/name", "Another name"),
    ]);
    let clock = w.clock();
    let (all, by) = ([sent(&sari, beside)], &By::Install);
    let answers = submit(
        &mut w.kernel,
        &graph,
        &w.sets,
        &clock,
        by,
        &all,
        After::Stop,
    );
    assert!(matches!(&*answers, [Answer::Rejected(_)]), "{answers:?}");

    assert_eq!(w.last(), last, "nothing is recorded");
    assert_eq!(w.application(), [text("uniti-base/birth@v1")]);
}
