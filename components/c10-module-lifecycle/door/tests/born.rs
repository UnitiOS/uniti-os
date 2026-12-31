//! **An organisation is born, and Budi is recorded** (slice 1 of stage 1):
//! through the doors alone, with the birth package as it is shipped.

mod package;

use std::collections::BTreeMap;

use kernel::{AsOf, Id, Kernel, Time, Value, door_2, door_9, door_13};
use model_store::ModelStore;
use model_store::door_1::{At, SetResolver};
use module_lifecycle::door_2::{Born, Founding, NotBorn, found};
use module_lifecycle::{Sets, start};
use reactions_and_clock::{Clock, door_1 as the_clock};
use write_gate::door_1::{After, By, Call, Content, One, Part, Sent, submit};
use write_gate::{Answer, Code, Source, door_2 as results};

use package::{folder, package, store, text};

/// 1 December 2026, 09:00 in Jakarta.
const NINE: i64 = 1_796_090_400;

fn nusantara() -> Founding {
    Founding {
        name: "PT Nusantara Sejahtera".into(),
        time_zone: "+07:00".into(),
        founder_name: "Sari Wulandari".into(),
        founder_email: Some("sari@nusantara.example".into()),
        shell: "https://shell.example".into(),
    }
}

/// "Record a person", as the doors in will send it.
fn person(actor: &Id, name: &str, key: &str) -> Sent {
    let one = One {
        given: BTreeMap::from([("name".into(), Part::Value(text(name)))]),
        ..One::default()
    };
    Sent {
        actor: actor.clone(),
        task: None,
        approver: None,
        source: "test".into(),
        request_key: Some(key.into()),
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
    }
}

fn send(
    kernel: &mut Kernel,
    graph: &ModelStore,
    sets: &Sets<'_>,
    clock: &Clock,
    sent: Sent,
) -> Answer {
    let mut answers = submit(kernel, graph, sets, clock, &By::Doors, &[sent], After::Stop);
    answers.pop().expect("one answer")
}

fn held(kernel: &Kernel, entity: &Id, property: &str) -> Vec<Value> {
    let ask = door_2::Ask {
        entity: entity.clone(),
        property: property.into(),
        t: Time::parse("2026-12-31").expect("a date"),
        r: AsOf::Position(door_13::state(kernel).last),
    };
    let found = door_2::holds(kernel, &[ask], None).expect("read");
    let values = found.into_iter().flatten().filter_map(|h| h.fact.value);
    values.collect()
}

#[test]
fn an_organisation_is_born_and_a_person_recorded() {
    let Some(package) = package() else { return };
    let at = folder("main");
    let graph = store(&at, &package);
    let sets = start::sets(&graph);
    let mut kernel =
        door_9::birth(&at.join("kernel"), door_9::Kind::Main, "+00:00").expect("a kernel");
    let clock = the_clock::set(NINE);

    assert_eq!(sets.set(&kernel, At::Current).expect("read"), None);
    let nobody = send(
        &mut kernel,
        &graph,
        &sets,
        &clock,
        person(
            &Id::parse("00000000-0000-4000-8000-000000000001").expect("an identifier"),
            "X",
            "0",
        ),
    );
    assert!(matches!(nobody, Answer::Fault(_)), "{nobody:?}");

    let born: Born = found(&mut kernel, &graph, &sets, &clock, &nusantara()).expect("born");
    assert_eq!(door_13::state(&kernel).last, 1);
    assert_eq!(door_13::state(&kernel).zone, "+07:00");
    let of = |property: &str| held(&kernel, &born.organisation, property);
    assert_eq!(
        of("uniti-base/system/name"),
        [text("PT Nusantara Sejahtera")]
    );
    assert_eq!(of("uniti-base/system/time_zone"), [text("+07:00")]);
    assert_eq!(of("uniti-base/system/language"), [text("en")]);
    assert_eq!(
        of("uniti-base/system/installed_application"),
        [text("uniti-base/birth@v1")]
    );
    let founder = [Value::Reference(born.founder.clone())];
    assert_eq!(of("uniti-base/permissions/members"), founder);
    assert_eq!(of("uniti-base/permissions/administrators"), founder);
    let set = sets
        .set(&kernel, At::Current)
        .expect("read")
        .expect("a set");
    assert_eq!(of("uniti-base/system/installed_set"), [text(set.as_str())]);

    // Once only.
    let again = found(&mut kernel, &graph, &sets, &clock, &nusantara());
    assert!(matches!(again, Err(NotBorn::NotEmpty)), "{again:?}");

    // Sari records Budi; sent twice, he is recorded once.
    let sari = &born.founder;
    let first = send(
        &mut kernel,
        &graph,
        &sets,
        &clock,
        person(sari, "Budi", "1"),
    );
    let Answer::Recorded(first) = first else {
        panic!("{first:?}")
    };
    assert_eq!(first.position, 2);
    let [(role, budi)] = first.new.as_slice() else {
        panic!("{first:?}")
    };
    assert_eq!(role, "person");
    assert_eq!(
        held(&kernel, budi, "uniti-base/system/person_name"),
        [text("Budi")]
    );
    let second = send(
        &mut kernel,
        &graph,
        &sets,
        &clock,
        person(sari, "Budi", "1"),
    );
    let same = Answer::First {
        action: first.action.clone(),
        position: 2,
        recorded: first.recorded.clone(),
        made: None,
    };
    assert_eq!(second, same);
    assert_eq!(
        results::by_key(&kernel, sari, None, "1").expect("read"),
        Some(same)
    );
    assert_eq!(
        results::by_key(&kernel, budi, None, "1").expect("read"),
        None
    );

    // Budi is no administrator: he records nobody, and nothing is written.
    let refused = send(
        &mut kernel,
        &graph,
        &sets,
        &clock,
        person(budi, "Joko", "1"),
    );
    let Answer::Rejected(r) = &refused else {
        panic!("{refused:?}")
    };
    let by: Vec<&Source> = r.reasons.iter().map(|r| &r.by).collect();
    let who = |s: &&Source| matches!(s, Source::Constraint { address, .. } if address == "uniti-base/permissions/who_records_people");
    assert!(by.iter().all(who) && !by.is_empty(), "{by:?}");
    assert_eq!(door_13::state(&kernel).last, 2);

    // After a restart, the same set, from what is recorded and stored.
    drop(kernel);
    let graph = model_store::start::open(&at.join("models")).expect("the store again");
    let sets = start::sets(&graph);
    let mut kernel = kernel::start::open(&at.join("kernel")).expect("the kernel again");
    let before = sets.set(&kernel, At::Position(1)).expect("read");
    assert_eq!(before.as_ref(), Some(&set));
    assert_eq!(sets.set(&kernel, At::Known(NINE - 1)).expect("read"), None);
    let rina = send(
        &mut kernel,
        &graph,
        &sets,
        &clock,
        person(sari, "Rina", "2"),
    );
    assert!(matches!(rina, Answer::Recorded(_)), "{rina:?}");
    let _ = std::fs::remove_dir_all(&at);
}

/// Nothing is recorded of a birth that cannot be, and it may be tried again.
#[test]
fn a_birth_refused_leaves_the_kernel_empty() {
    let Some(package) = package() else { return };
    let at = folder("refused");
    let graph = store(&at, &package);
    let sets = start::sets(&graph);
    let mut kernel =
        door_9::birth(&at.join("kernel"), door_9::Kind::Main, "+00:00").expect("a kernel");
    let clock = the_clock::set(NINE);
    let no_zone = Founding {
        time_zone: "Jakarta".into(),
        ..nusantara()
    };
    let found_so = found(&mut kernel, &graph, &sets, &clock, &no_zone);
    assert!(matches!(found_so, Err(NotBorn::Error(_))), "{found_so:?}");
    assert_eq!(door_13::state(&kernel).last, 0);
    found(&mut kernel, &graph, &sets, &clock, &nusantara()).expect("born");

    // Founding is no kind of action anyone may call.
    let call = Call {
        kind: "uniti-base/permissions/found".into(),
        ..Call::default()
    };
    let sent = Sent {
        content: Content::Call(call),
        ..person(
            &Id::parse("00000000-0000-4000-8000-000000000001").expect("an identifier"),
            "X",
            "0",
        )
    };
    let answer = send(&mut kernel, &graph, &sets, &clock, sent);
    let Answer::Rejected(r) = &answer else {
        panic!("{answer:?}")
    };
    assert_eq!(r.reasons[0].by, Source::Code(Code::ActionNotFittingKind));
    let _ = std::fs::remove_dir_all(&at);
}
