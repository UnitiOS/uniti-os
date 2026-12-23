//! **Who may change what is recorded is content, and nothing else** (F-56): a
//! change rule written otherwise in its module, the gate answers otherwise,
//! with no change of the code.

#[allow(dead_code)]
mod nusantara;
mod package;

use std::collections::BTreeMap;

use kernel::Id;
use shared::json::Json;
use write_gate::door_1::{Call, Content, One, Part};
use write_gate::{Answer, Source};

use nusantara::Nusantara;
use package::text;

const ANYONE: &str = r#"{"op":"value","value":{"yes_no":true}}"#;
const NOBODY: &str = r#"{"op":"value","value":{"yes_no":false}}"#;
/// Whoever is a member, when it is recorded.
const MEMBERS: &str = r#"{"op":"get","name":"is_member",
    "from":{"op":"get","name":"actor","from":{"op":"this_action"}}}"#;
/// It rests on what is not there: who has no e-mail has none to compare.
const CANNOT_TELL: &str = r#"{"op":"equal","a":{"op":"value","value":{"text":"x"}},
    "b":{"op":"get","name":"own_language","from":{"op":"this"}}}"#;

fn part<'j>(x: &'j mut Json, name: &str) -> &'j mut Json {
    let Json::Object(parts) = x else {
        panic!("not an object")
    };
    let found = parts.iter_mut().find(|(k, _)| k == name);
    &mut found.unwrap_or_else(|| panic!("no {name}")).1
}

/// The rule of a person's details, with another condition, words, and
/// concept.
fn written(condition: &str, concept: &str) -> impl Fn(&mut Vec<String>) {
    let (condition, concept) = (condition.to_owned(), concept.to_owned());
    move |package| {
        let it = |d: &&mut String| d.contains("\"module\": \"uniti-base/permissions\"");
        let document = package.iter_mut().find(it).expect("Permissions");
        let mut module = shared::json::read(document).expect("a document");
        let rule = part(part(&mut module, "content"), "who_changes_a_person");
        *part(rule, "condition") = shared::json::read(&condition).expect("a formula");
        *part(part(rule, "message"), "en") = Json::Text("As the module says.".into());
        *part(part(rule, "applies_to"), "concept") = Json::Text(concept.clone());
        *document = String::from_utf8(shared::canonical::canonical(&module)).expect("text");
    }
}

fn renames(n: &mut Nusantara, actor: &Id, person: &Id) -> Answer {
    let one = One {
        id: Some(person.clone()),
        given: BTreeMap::from([("name".into(), Part::Value(text("Another name")))]),
        ..One::default()
    };
    let call = Call {
        kind: "uniti-base/system/change_person".into(),
        valid: None,
        entities: BTreeMap::from([("person".into(), vec![one])]),
    };
    n.send(actor, None, Content::Call(call))
}

#[test]
fn the_module_alone_says_who() {
    // The rule; whether Budi, a member, may; whether Sari, an administrator,
    // may; whether Joko, a member of nothing, may.
    for (n, (condition, budi_may, sari_may, joko_may)) in [
        (ANYONE, true, true, true),
        (NOBODY, false, false, false),
        (MEMBERS, true, true, false),
        (CANNOT_TELL, false, false, false),
    ]
    .into_iter()
    .enumerate()
    {
        let of = written(condition, "Person");
        let Some(mut at) = Nusantara::born_with(&format!("says-{n}"), of) else {
            return;
        };
        let sari = at.born.founder.clone();
        let budi = at.person("Budi", "budi@example");
        let joko = at.person("Joko", "joko@example");
        at.role("add_member", &budi);
        for (who, of, may) in [
            (&budi, &sari, budi_may),
            (&sari, &budi, sari_may),
            (&joko, &budi, joko_may),
        ] {
            match renames(&mut at, who, of) {
                Answer::Recorded(_) => assert!(may, "{condition}: recorded"),
                Answer::Rejected(r) => {
                    assert!(!may, "{condition}: {:?}", r.reasons);
                    let [only] = r.reasons.as_slice() else {
                        panic!("{:?}", r.reasons)
                    };
                    let by = Source::Constraint {
                        address: "uniti-base/permissions/who_changes_a_person".into(),
                        module: "uniti-base/permissions@v1".into(),
                    };
                    assert_eq!((&only.by, only.stage), (&by, 3));
                    assert_eq!(only.message["en"], "As the module says.");
                }
                other => panic!("{other:?}"),
            }
        }
        let _ = std::fs::remove_dir_all(&at.at);
    }
}

/// A rule for a concept holds for those below it: every person is a party.
#[test]
fn a_rule_holds_for_the_concepts_below() {
    let Some(mut n) = Nusantara::born_with("below", written(NOBODY, "Party")) else {
        return;
    };
    let sari = n.born.founder.clone();
    let answer = renames(&mut n, &sari, &sari);
    assert!(matches!(answer, Answer::Rejected(_)), "{answer:?}");
    let _ = std::fs::remove_dir_all(&n.at);
}
