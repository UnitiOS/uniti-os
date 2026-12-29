//! **What is rejected is kept, and is the first result of its request key**
//! (CALC-42, CALC-43; D-97, D-98; F-38, F-58): with every reason, apart from
//! the facts; sent again, the same; with other content, refused at the door.

#[allow(dead_code)]
mod nusantara;
mod package;

use std::collections::BTreeMap;

use kernel::door_8::{Ground, Rejected, by_request_key};
use kernel::{Id, Value, door_13};
use shared::json::Json;
use write_gate::door_1::{After, By, Call, Content, Given, One, Part, Sent, submit};
use write_gate::{Answer, Rejection, door_2 as results};

use nusantara::{EMAIL, NAME, Nusantara, since};
use package::text;

const RECORD: &str = "uniti-base/system/record_person";

const BROKEN: &str = r#"{"form":"computed","concept":"Person","label":{"en":"Broken"},
    "definition":{"en":"Never computable."},"open":true,"personal":false,"result":{"type":"number","direction":"no_direction"},
    "formula":{"op":"divide","a":{"op":"value","value":{"number":"1"}},
        "b":{"op":"value","value":{"number":"0"}}}}"#;
const LATER: &str = r#"{"op":"equal","b":{"op":"value","value":{"number":"1"}},
    "a":{"op":"call","name":"at","args":[
        {"op":"add","a":{"op":"get","name":"recorded","from":{"op":"this_action"}},
            "b":{"op":"value","value":{"number":"0.0001","unit":{"hour":"1"}}}},
        {"op":"get","name":"broken","from":{"op":"this"}}]}}"#;

fn part<'j>(x: &'j mut Json, name: &str) -> &'j mut Json {
    let Json::Object(parts) = x else {
        panic!("not an object")
    };
    let found = parts.iter_mut().find(|(k, _)| k == name);
    &mut found.unwrap_or_else(|| panic!("no {name}")).1
}

fn person(kind: &str, name: &str) -> Content {
    let one = One {
        given: BTreeMap::from([("name".into(), Part::Value(text(name)))]),
        ..One::default()
    };
    Content::Call(Call {
        kind: kind.into(),
        valid: None,
        entities: BTreeMap::from([("person".into(), vec![one])]),
    })
}

fn rejected(answer: Answer) -> Rejection {
    match answer {
        Answer::Rejected(r) => r,
        other => panic!("not rejected: {other:?}"),
    }
}

fn kept(n: &Nusantara, actor: &Id, key: &str) -> Rejected {
    let found = by_request_key(&n.kernel, actor, key).expect("read");
    found.expect("a record").1
}

/// Everything written of the rejections that stays for ever.
fn for_ever(n: &Nusantara) -> String {
    let folder = std::fs::read_dir(n.at.join("kernel/rejections")).expect("the folder");
    let read = |f: std::io::Result<std::fs::DirEntry>| std::fs::read_to_string(f?.path());
    folder.map(|f| read(f).expect("a segment")).collect()
}

fn last(n: &Nusantara) -> u64 {
    door_13::state(&n.kernel).last
}

#[test]
fn a_key_rejected_gives_the_same_rejection_whatever_has_changed_since() {
    let Some(mut n) = Nusantara::born("first-rejection") else {
        return;
    };
    let budi = n.person("Budi", "budi@example");
    n.key = Some("k1".into());
    let first = rejected(n.send(&budi, None, person(RECORD, "Joko")));
    assert!(!first.first && !first.reasons.is_empty());
    // Now he may: he is an administrator. The key has its result all the same.
    n.key = None;
    let sari = n.born.founder.clone();
    let one = |id: &Id| {
        vec![One {
            id: Some(id.clone()),
            ..One::default()
        }]
    };
    for kind in ["add_member", "appoint_administrator"] {
        let call = Call {
            kind: format!("uniti-base/permissions/{kind}"),
            valid: None,
            entities: BTreeMap::from([
                ("organisation".into(), one(&n.born.organisation)),
                ("person".into(), one(&budi)),
            ]),
        };
        let answer = n.send(&sari, None, Content::Call(call));
        assert!(matches!(answer, Answer::Recorded(_)), "{kind}: {answer:?}");
    }
    let before = last(&n);
    let told_again = Rejection {
        first: true,
        ..first
    };
    n.key = Some("k1".into());
    let again = rejected(n.send(&budi, None, person(RECORD, "Joko")));
    assert_eq!(again, told_again);
    let asked = results::by_key(&n.kernel, &budi, None, "k1").expect("read");
    assert_eq!(asked, Some(Answer::Rejected(told_again)));
    assert_eq!(last(&n), before);
    // Tried again under a new key, it is judged anew; and his key is not hers.
    n.key = Some("k2".into());
    let answer = n.send(&budi, None, person(RECORD, "Joko"));
    assert!(matches!(answer, Answer::Recorded(_)), "{answer:?}");
    n.key = Some("k1".into());
    let answer = n.send(&sari, None, person(RECORD, "Wati"));
    assert!(matches!(answer, Answer::Recorded(_)), "{answer:?}");
    let _ = std::fs::remove_dir_all(&n.at);
}

/// Every part of what is sent counts, of a key recorded and of one rejected.
#[test]
fn a_key_with_other_content_is_refused_and_changes_nothing() {
    let Some(mut n) = Nusantara::born("key-reused") else {
        return;
    };
    let sari = n.born.founder.clone();
    let budi = n.person("Budi", "budi@example");
    for actor in [&sari, &budi] {
        let sent = Sent {
            actor: actor.clone(),
            task: None,
            approver: None,
            source: "test".into(),
            request_key: Some("k".into()),
            name: None,
            reason: Some("a test".into()),
            confidence: None,
            authority: None,
            attachments: Vec::new(),
            content: person(RECORD, "Joko"),
        };
        let clock = reactions_and_clock::door_1::set(n.now + 60);
        let mut send = |sent: &Sent| {
            let (kernel, sent) = (&mut n.kernel, std::slice::from_ref(sent));
            let mut all = submit(
                kernel,
                n.graph,
                &n.sets,
                &clock,
                &By::Doors,
                sent,
                After::Stop,
            );
            all.pop().expect("an answer")
        };
        let first = send(&sent);
        assert_eq!(matches!(first, Answer::Recorded(_)), actor == &sari);
        let part = |change: &dyn Fn(&mut Call)| {
            let Content::Call(mut call) = person(RECORD, "Joko") else {
                unreachable!()
            };
            change(&mut call);
            Sent {
                content: Content::Call(call),
                ..sent.clone()
            }
        };
        let one = |c: &mut Call| c.entities.get_mut("person").expect("one").remove(0);
        let others = [
            Sent {
                approver: Some(budi.clone()),
                ..sent.clone()
            },
            Sent {
                source: "other".into(),
                ..sent.clone()
            },
            Sent {
                name: Some("Joko comes".into()),
                ..sent.clone()
            },
            Sent {
                reason: None,
                ..sent.clone()
            },
            Sent {
                confidence: Some("sure".into()),
                ..sent.clone()
            },
            Sent {
                authority: Some("asked".into()),
                ..sent.clone()
            },
            Sent {
                content: person(RECORD, "Joko "),
                ..sent.clone()
            },
            Sent {
                content: person("uniti-base/system/invite", "Joko"),
                ..sent.clone()
            },
            Sent {
                content: Content::Facts(vec![Given::statement(&budi, NAME, text("Joko"))]),
                ..sent.clone()
            },
            part(&|c| {
                c.valid = since("2026-01-01", Given::statement(&budi, NAME, text("x"))).valid
            }),
            part(&|c| {
                let two = one(c);
                c.entities.insert("person".into(), vec![two.clone(), two]);
            }),
            part(&|c| {
                let named = One {
                    id: Some(budi.clone()),
                    ..one(c)
                };
                c.entities.insert("person".into(), vec![named]);
            }),
            part(&|c| {
                let new = One {
                    new: true,
                    ..one(c)
                };
                c.entities.insert("person".into(), vec![new]);
            }),
            part(&|c| {
                let list = Part::List(vec![text("Joko")]);
                let of = One {
                    given: [("name".to_owned(), list)].into(),
                    ..one(c)
                };
                c.entities.insert("person".into(), vec![of]);
            }),
        ];
        for other in &others {
            assert_eq!(send(other), Answer::KeyReused, "{other:?}");
        }
        assert_eq!(Answer::KeyReused.word(), Some("key_reused"));
        // The first result stands.
        match send(&sent) {
            Answer::First { .. } => assert_eq!(actor, &sari),
            Answer::Rejected(r) => assert!(r.first && actor == &budi),
            other => panic!("{other:?}"),
        }
    }
    let _ = std::fs::remove_dir_all(&n.at);
}

/// What was sent as facts is kept as facts, also of one without the right to
/// add any; an action refused before it became facts keeps its frame alone.
#[test]
fn a_record_holds_what_was_tried_as_far_as_it_became_facts() {
    let Some(mut n) = Nusantara::born("kept") else {
        return;
    };
    let sari = n.born.founder.clone();
    let budi = n.person("Budi", "budi@example");
    let at = last(&n);

    // Without the right: his facts, as he gave them.
    n.key = Some("facts".into());
    let facts = vec![
        Given::statement(&sari, EMAIL, text("other@example")),
        Given::statement(&sari, NAME, Value::Date("no date".into())),
    ];
    let told = rejected(n.facts(&budi, facts));
    let of = kept(&n, &budi, "facts");
    let tried: Vec<_> = of
        .tried
        .facts
        .iter()
        .map(|f| (&f.property, &f.value))
        .collect();
    let (email, name) = (EMAIL.to_owned(), NAME.to_owned());
    let (gave, odd) = (
        Some(text("other@example")),
        Some(Value::Date("no date".into())),
    );
    assert_eq!(tried, [(&email, &gave), (&name, &odd)]);
    assert_eq!((of.checked_at, of.stopped), (at, Some(3)));
    assert_eq!(
        (&of.tried.actor, of.tried.reason.as_deref()),
        (&budi, Some("a test"))
    );
    assert_eq!(of.reasons.len(), told.reasons.len());
    assert_eq!(of.reasons[0].by, Ground::Code("no_right_add_facts".into()));

    // A call that never became facts: its kind, and nothing of what it gave.
    n.key = Some("frame".into());
    let one = One {
        id: Some(sari.clone()),
        given: BTreeMap::from([("name".into(), Part::Value(text("Not Sari")))]),
        ..One::default()
    };
    let call = Call {
        kind: "uniti-base/system/change_person".into(),
        valid: None,
        entities: BTreeMap::from([("person".into(), vec![one])]),
    };
    rejected(n.send(&budi, None, Content::Call(call)));
    let of = kept(&n, &budi, "frame");
    assert_eq!(
        of.tried.kind.as_deref(),
        Some("uniti-base/system/change_person")
    );
    assert!(of.tried.facts.is_empty() && !format!("{of:?}").contains("Not Sari"));

    // Refused by a rule, after all of it became facts: with their versions.
    n.key = Some("rule".into());
    rejected(n.send(&budi, None, person(RECORD, "Joko")));
    let of = kept(&n, &budi, "rule");
    assert_eq!((of.stopped, of.reasons[0].stage), (None, 5));
    let Ground::Constraint { address, module } = &of.reasons[0].by else {
        panic!("{of:?}")
    };
    assert_eq!(address, "uniti-base/permissions/who_records_people");
    assert!(module.starts_with("uniti-base/permissions@v"));
    let named = |f: &&kernel::Fact| f.value == Some(text("Joko")) && !f.version.is_empty();
    assert_eq!(of.tried.facts.iter().filter(named).count(), 1);

    // No fact, nothing used: he is still free to be anyone (CALC-43).
    assert_eq!(last(&n), at);
    for f in &of.tried.facts {
        for id in [&f.id, &f.entity, &of.tried.id] {
            assert_eq!(kernel::door_2::used(&n.kernel, id).expect("read"), None);
        }
    }
    let text = for_ever(&n);
    for personal in ["Joko", "Sari", "other@example", "no date", "a test"] {
        assert!(!text.contains(personal), "{personal}");
    }
    let _ = std::fs::remove_dir_all(&n.at);
}

/// What names nothing installed may say anything: kept, but not for ever.
#[test]
fn a_name_that_is_not_installed_is_told_apart() {
    let Some(mut n) = Nusantara::born("not-installed") else {
        return;
    };
    let sari = n.born.founder.clone();
    n.key = Some("kind".into());
    let told = rejected(n.send(&sari, None, person("zaki/owes/much", "Joko")));
    let of = kept(&n, &sari, "kind");
    assert_eq!(of.tried.kind, None);
    let words = of.told.expect("its words");
    assert_eq!(
        words.get("kind").and_then(Json::as_text),
        Some("zaki/owes/much")
    );
    // Told again whole, the part at fault too.
    let again = rejected(n.send(&sari, None, person("zaki/owes/much", "Joko")));
    assert_eq!(again.reasons, told.reasons);
    assert_eq!(again.reasons[0].part.as_deref(), Some("zaki/owes/much"));

    n.key = None;
    n.role("allow_direct_writing", &sari);
    n.key = Some("property".into());
    let fact = Given::statement(&sari, "zaki/owes/money", text("much"));
    rejected(n.facts(&sari, vec![fact]));
    let of = kept(&n, &sari, "property");
    let [fact] = of.tried.facts.as_slice() else {
        panic!("{of:?}")
    };
    assert_eq!(
        (fact.property.as_str(), &fact.value),
        ("", &Some(text("much")))
    );
    let words = of.told.expect("its words");
    let property = words
        .get("properties")
        .and_then(|p| p.get(fact.id.as_str()));
    assert_eq!(property.and_then(Json::as_text), Some("zaki/owes/money"));
    assert!(!for_ever(&n).contains("zaki"));
    let _ = std::fs::remove_dir_all(&n.at);
}

/// Recording a person rests on what cannot be computed a third of a second
/// later: a time of no fact, and a rejection like any other (F-37).
#[test]
fn a_reason_between_two_seconds_is_kept() {
    let change = |package: &mut Vec<String>| {
        let it = |d: &&mut String| d.contains("\"module\": \"uniti-base/permissions\"");
        let document = package.iter_mut().find(it).expect("Permissions");
        let mut module = shared::json::read(document).expect("a document");
        let content = part(&mut module, "content");
        let rule = part(part(content, "who_records_people"), "formula");
        *part(rule, "then") = shared::json::read(LATER).expect("a formula");
        let Json::Object(cards) = content else {
            panic!("no cards")
        };
        cards.push(("broken".into(), shared::json::read(BROKEN).expect("a card")));
        *document = String::from_utf8(shared::canonical::canonical(&module)).expect("text");
    };
    let Some(mut n) = Nusantara::born_with("between-seconds", change) else {
        return;
    };
    let sari = n.born.founder.clone();
    n.key = Some("k".into());
    let first = rejected(n.send(&sari, None, person(RECORD, "Joko")));
    let why = first.reasons[0].not_computable.clone().expect("a reason");
    let at = why.at.expect("a place");
    assert_eq!(at.rule, "uniti-base/permissions/broken");
    assert!(at.t.contains(".36+"), "{at:?}");
    let again = rejected(n.send(&sari, None, person(RECORD, "Joko")));
    assert_eq!(again.reasons, first.reasons);
    let _ = std::fs::remove_dir_all(&n.at);
}

/// What is no attempt leaves no record, nor does what the system could not
/// judge (D-92, D-102).
#[test]
fn only_an_action_judged_is_kept() {
    let Some(mut n) = Nusantara::born("no-attempt") else {
        return;
    };
    let sari = n.born.founder.clone();
    n.key = Some("nothing".into());
    let answer = n.facts(&sari, Vec::new());
    assert!(matches!(answer, Answer::Door(_)), "{answer:?}");
    let none = results::by_key(&n.kernel, &sari, None, "nothing").expect("read");
    assert_eq!(none, None);
    assert_eq!(for_ever(&n), "");
    let _ = std::fs::remove_dir_all(&n.at);
}
