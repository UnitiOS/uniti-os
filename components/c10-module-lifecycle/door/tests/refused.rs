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
    n.role("allow_direct_writing", &dewi);

    // By the kinds that repair, Sari's e-mail is not found out by guessing
    // it, nor whether she has another detail. By "change a person" it still
    // is (F-44).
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
    // Nor are the settings changed so: the language taken away (what the
    // stories cannot try, their founding stating none).
    let (organisation, language) = (n.born.organisation.clone(), "uniti-base/system/language");
    let stated = n.last(&organisation, language);
    let ends = touching(FactKind::Ending, &organisation, language, stated, None);
    let answer = n.facts(&dewi, vec![ends]);
    let by = "uniti-base/permissions/who_changes_settings".to_owned();
    assert!(refused(&answer).contains(&by), "{answer:?}");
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
            assert_eq!(r.reasons[0].by, Source::Rule("FACT-14"));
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
