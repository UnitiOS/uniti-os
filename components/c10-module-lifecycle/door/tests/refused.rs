//! **What the separate check of the write gate got past it**, each tried
//! again: a type ended, or another of its own line added; a value of someone
//! guessed by one who may not repair; an approver named who never approved;
//! a writer's mistake told as a fault of the system.

#[allow(dead_code)]
mod nusantara;
mod package;

use std::collections::BTreeMap;

use kernel::{FactKind, Id};
use write_gate::door_1::{Call, Content, Given, One, Part};
use write_gate::{Again, Answer, Code, Source};

use nusantara::{EMAIL, NAME, Nusantara, PERSON, concept, touching};
use package::text;

const TYPE: &str = "standard/type";

/// What refused it, in the words of its sources.
const LANGUAGE: &str = "uniti-base/system/language";
const ZONE: &str = "uniti-base/system/time_zone";
const CLIENT_KIND: &str = "uniti-base/system/client_kind";

fn refused(answer: &Answer) -> Vec<String> {
    let Answer::Rejected(r) = answer else {
        panic!("not rejected: {answer:?}")
    };
    let word = |by: &Source| match by {
        Source::Rule(rule) => (*rule).to_owned(),
        Source::Code(code) => code.word().to_owned(),
        Source::Constraint { address, .. } => address.clone(),
    };
    r.reasons.iter().map(|r| word(&r.by)).collect()
}

fn repair(kind: &str, of: &Id, property: &str, given: Option<&str>) -> Content {
    let part = Part::Of(property.into(), given.map(text));
    let one = One {
        id: Some(of.clone()),
        given: BTreeMap::from([("value".into(), part)]),
        ..One::default()
    };
    Content::Call(Call {
        kind: format!("uniti-base/system/{kind}"),
        valid: None,
        entities: BTreeMap::from([("subject".into(), vec![one])]),
    })
}

fn call<const N: usize>(kind: &str, of: [(&str, &Id, BTreeMap<String, Part>); N]) -> Content {
    let one = |(role, id, given): (&str, &Id, _)| {
        let id = Some(id.clone());
        let one = One {
            id,
            given,
            ..One::default()
        };
        (role.to_owned(), vec![one])
    };
    Content::Call(Call {
        kind: kind.into(),
        valid: None,
        entities: of.map(one).into(),
    })
}

/// What a rule of Permissions says when it refuses.
fn message(rule: &str) -> BTreeMap<String, String> {
    let module = include_str!("../../../../content/uniti-base/permissions@v1.json");
    let module = shared::json::read(module).expect("a document");
    let rule = module.get("content").and_then(|c| c.get(rule));
    let words = rule.and_then(|r| r.get("message")?.as_object());
    let words = words.expect("its message").iter();
    let word = |(l, w): &(String, shared::json::Json)| Some((l.clone(), w.as_text()?.to_owned()));
    words.filter_map(word).collect()
}

#[test]
fn one_who_may_not_try_learns_nothing() {
    let Some(mut n) = Nusantara::born("learns") else {
        return;
    };
    let sari = n.born.founder.clone();
    let budi = n.person("Budi", "budi@example");
    let dewi = n.person("Dewi", "dewi@example");
    for who in [&budi, &dewi] {
        n.role("add_member", who);
    }
    for who in [&dewi, &sari] {
        n.role("allow_direct_writing", who);
    }

    // By the kinds that repair, Sari's e-mail is not found out by guessing
    // it, nor whether she has another detail.
    for (kind, property, guess) in [
        ("retract_value", EMAIL, Some("wrong@example")),
        ("retract_value", EMAIL, Some("sari@nusantara.example")),
        ("retract_value", EMAIL, None),
        ("correct_value", EMAIL, Some("x@example")),
        (
            "correct_value",
            "uniti-base/system/own_language",
            Some("en"),
        ),
    ] {
        let answer = n.send(&budi, None, repair(kind, &sari, property, guess));
        assert_eq!(
            refused(&answer),
            ["no_right_repair"],
            "{kind} {property} {guess:?}"
        );
    }
    // Nor by stating a second one.
    let second = || vec![Given::statement(&sari, EMAIL, text("x@example"))];
    let answer = n.facts(&budi, second());
    assert_eq!(refused(&answer), ["no_right_add_facts"]);

    // Nor by "change a person", nor by the general door, nor who may add
    // facts directly by ending or giving it: a wrong guess and a right one
    // have one answer, in the words of the rule (F-44).
    let organisation = n.born.organisation.clone();
    let change = |part: &str, guess: &str| {
        let part = (part.to_owned(), Part::Value(text(guess)));
        let given = BTreeMap::from([part]);
        call(
            "uniti-base/system/change_person",
            [("person", &sari, given)],
        )
    };
    let role = |kind: &str, of: &Id| {
        let kind = format!("uniti-base/permissions/{kind}");
        let none = BTreeMap::new;
        let of = [
            ("organisation", &organisation, none()),
            ("person", of, none()),
        ];
        call(&kind, of)
    };
    // The organisation's language, its time zone, a client's kind (F-47).
    let setting = |guess: &str| {
        let part = Part::Of(LANGUAGE.into(), Some(text(guess)));
        let given = BTreeMap::from([("setting".to_owned(), part)]);
        call(
            "uniti-base/system/change_setting",
            [("subject", &organisation, given)],
        )
    };
    let zone = |guess: &str| {
        let given = BTreeMap::from([("time_zone".to_owned(), Part::Value(text(guess)))]);
        call(
            "uniti-base/system/correct_time_zone",
            [("organisation", &organisation, given)],
        )
    };
    let shell = n.born.shell.clone();
    let kind = |guess: &str| {
        let given = BTreeMap::from([("kind".to_owned(), Part::Value(concept(guess)))]);
        call(
            "uniti-base/system/mark_client_kind",
            [("client", &shell, given)],
        )
    };
    let ones = [
        (
            "who_changes_a_person",
            vec![
                change("email", "wrong@example"),
                change("email", "sari@nusantara.example"),
                change("name", "Sari Wulandari"),
                change("own_language", "id"),
            ],
        ),
        (
            "who_changes_the_organisation",
            vec![
                role("end_direct_writing", &budi),
                role("end_direct_writing", &dewi),
                role("allow_direct_writing", &budi),
                role("allow_direct_writing", &dewi),
                role("withdraw_direct_writing", &dewi),
                zone("+07:00"),
                zone("+09:00"),
            ],
        ),
        ("who_changes_settings", vec![setting("en"), setting("id")]),
    ];
    for (rule, tried) in ones {
        for content in tried {
            let asked = format!("{content:?}");
            let Answer::Rejected(r) = n.send(&budi, None, content) else {
                panic!("not rejected: {asked}")
            };
            let [only] = r.reasons.as_slice() else {
                panic!("{asked}: {:?}", r.reasons)
            };
            let by = Source::Constraint {
                address: format!("uniti-base/permissions/{rule}"),
                module: "uniti-base/permissions@v1".into(),
            };
            assert_eq!((&only.by, &only.message), (&by, &message(rule)), "{asked}");
        }
    }
    // A client's kind is marked on the system's own page alone.
    for guess in ["own_application", "agent_platform"] {
        let answer = n.send(&budi, None, kind(guess));
        assert_eq!(refused(&answer), ["not_confirmed"]);
    }
    let directly = [
        (&sari, EMAIL, text("wrong@example"), "who_changes_a_person"),
        (
            &sari,
            EMAIL,
            text("sari@nusantara.example"),
            "who_changes_a_person",
        ),
        (&organisation, LANGUAGE, text("en"), "who_changes_settings"),
        (&organisation, LANGUAGE, text("id"), "who_changes_settings"),
        (
            &organisation,
            ZONE,
            text("+07:00"),
            "who_changes_the_organisation",
        ),
        (
            &organisation,
            ZONE,
            text("+09:00"),
            "who_changes_the_organisation",
        ),
        (
            &shell,
            CLIENT_KIND,
            concept("own_application"),
            "client_kind_by_administrators",
        ),
        (
            &shell,
            CLIENT_KIND,
            concept("agent_platform"),
            "client_kind_by_administrators",
        ),
    ];
    for (of, property, guess, rule) in directly {
        // A setting by "change a setting" alone, whoever adds it (F-47, 3).
        let setting = property == LANGUAGE;
        for who in [&dewi, &sari].into_iter().take(1 + usize::from(setting)) {
            let answer = n.facts(who, vec![Given::statement(of, property, guess.clone())]);
            let rule = match setting {
                true => "action_not_fitting_kind".to_owned(),
                false => format!("uniti-base/permissions/{rule}"),
            };
            assert_eq!(refused(&answer), [rule], "{property}");
        }
    }
    // Sent as a new one, with an identifier that is used: told that alone,
    // and not that she has a name and an e-mail.
    let parts = [("name", "x"), ("email", "x@example")];
    let parts = parts.map(|(part, v)| (part.to_owned(), Part::Value(text(v))));
    let one = [("person", &sari, BTreeMap::from(parts))];
    let answer = n.send(&budi, None, call("uniti-base/system/record_person", one));
    assert_eq!(refused(&answer), ["FACT-5"]);
    // They themselves, and an administrator, may.
    let own = BTreeMap::from([("own_language".to_owned(), Part::Value(text("en")))]);
    for who in [&budi, &sari] {
        let one = [("person", &budi, own.clone())];
        let answer = n.send(who, None, call("uniti-base/system/change_person", one));
        assert!(matches!(answer, Answer::Recorded(_)), "{answer:?}");
    }

    // One who has the right, named and never asked, opens nothing.
    let answer = n.send(&budi, Some(&dewi), Content::Facts(second()));
    assert_eq!(refused(&answer), ["approval_missing"]);
    assert_eq!(answer.again(), Some(Again::PersonNeeded));
    let answer = n.send(
        &budi,
        Some(&sari),
        repair("retract_value", &sari, EMAIL, None),
    );
    assert_eq!(refused(&answer), ["approval_missing"]);
    let _ = std::fs::remove_dir_all(&n.at);
}

#[test]
fn a_type_stays_and_is_one_line_once() {
    let Some(mut n) = Nusantara::born("types") else {
        return;
    };
    let dewi = n.person("Dewi", "dewi@example");
    n.role("add_member", &dewi);
    n.role("allow_direct_writing", &dewi);

    // A person is a party already.
    let sari = n.born.founder.clone();
    let party = Given::statement(&sari, TYPE, concept("uniti/party/Party"));
    let answer = n.facts(&dewi, vec![party]);
    assert_eq!(refused(&answer), ["CONCEPT-15"]);
    // And from a day long before.
    let party = Given::statement(&sari, TYPE, concept("uniti/party/Party"));
    let answer = n.facts(&dewi, vec![nusantara::since("2020-01-01", party)]);
    assert_eq!(refused(&answer), ["before_its_concept"]);

    // What she is, is not ended, and not replaced, by anyone.
    let target = n.last(&sari, TYPE);
    let ends = touching(FactKind::Ending, &sari, TYPE, target.clone(), None);
    let answer = n.facts(&dewi, vec![ends]);
    assert_eq!(refused(&answer), ["CONCEPT-14"]);
    let other = Some(concept("uniti/party/Organization"));
    let replaces = touching(FactKind::Replacement, &sari, TYPE, target.clone(), other);
    let answer = n.facts(&dewi, vec![replaces]);
    assert_eq!(refused(&answer), ["CONCEPT-14"]);
    // Nor are the settings changed so: the language taken away. A setting
    // changes by "change a setting" alone (F-47, 3).
    let (organisation, language) = (n.born.organisation.clone(), LANGUAGE);
    let stated = n.last(&organisation, language);
    let ends = touching(FactKind::Ending, &organisation, language, stated, None);
    let answer = n.facts(&dewi, vec![ends]);
    assert_eq!(refused(&answer), ["action_not_fitting_kind"]);
    // A type is a concept, also where it is corrected.
    for wrong in [text("Person"), kernel::Value::YesNo(true)] {
        let corrects = touching(
            FactKind::Correction,
            &sari,
            TYPE,
            target.clone(),
            Some(wrong),
        );
        let answer = n.facts(&dewi, vec![corrects]);
        assert!(refused(&answer).contains(&"FACT-7".to_owned()));
    }
    let _ = std::fs::remove_dir_all(&n.at);
}

/// Told as rejections: sent again as it is, it would never be recorded.
#[test]
fn a_mistake_of_the_writer_is_no_fault_of_the_system() {
    let Some(mut n) = Nusantara::born("mistakes") else {
        return;
    };
    let dewi = n.person("Dewi", "dewi@example");
    n.role("add_member", &dewi);
    n.role("allow_direct_writing", &dewi);
    let fact = n.last(&dewi, NAME);
    let action = match n.facts(
        &dewi,
        vec![Given::statement(&dewi, EMAIL, text("second@example"))],
    ) {
        // She has one; this is only for an answer of the gate.
        Answer::Rejected(r) => {
            assert_eq!(r.reasons[0].by, Source::Rule("FACT-14".into()));
            let all = kernel::door_6::changes(&n.kernel, 1, 1).expect("the founding");
            all[0].1.id.clone()
        }
        other => panic!("{other:?}"),
    };
    for id in [fact, action] {
        let facts = vec![
            Given::statement(&id, TYPE, concept(PERSON)),
            Given::statement(&id, NAME, text("X")),
        ];
        let answer = n.facts(&dewi, facts);
        assert_eq!(refused(&answer), ["FACT-5"]);
        assert_eq!(answer.again(), Some(Again::AfterChange));
    }
    // One of whom nothing is known acts for nobody.
    let nobody = Id::parse("00000000-0000-4000-8000-000000000001").expect("an identifier");
    let answer = n.facts(
        &nobody,
        vec![Given::statement(&dewi, TYPE, concept(PERSON))],
    );
    assert_eq!(refused(&answer), [Code::NoRightAddFacts.word()]);
    let _ = std::fs::remove_dir_all(&n.at);
}
