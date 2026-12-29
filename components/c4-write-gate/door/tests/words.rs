//! **What a person is told by the write gate itself** (F-89), as they meet it
//! through the kinds of action of the base modules: whole sentences, naming
//! what they are about by its label.

#[allow(dead_code)]
#[path = "../../../c10-module-lifecycle/door/tests/nusantara/mod.rs"]
mod nusantara;
#[allow(dead_code)]
#[path = "../../../c10-module-lifecycle/door/tests/package/mod.rs"]
mod package;

use std::collections::BTreeMap;

use kernel::{Id, Time, Value};
use reactions_and_clock::door_1 as the_clock;
use write_gate::Answer;
use write_gate::door_1::{After, By, Call, Content, One, Part, Sent, submit};

use nusantara::{EMAIL, NINE, Nusantara};
use package::text;

const MEMBERS: &str = "uniti-base/permissions/members";
const LANGUAGE: &str = "uniti-base/system/language";

fn on(role: &str, id: &Id) -> (String, Vec<One>) {
    let one = One {
        id: Some(id.clone()),
        ..One::default()
    };
    (role.to_owned(), vec![one])
}

/// Of one entity, a part given; `of`: for a kind that asks which property.
fn with(role: &str, id: &Id, part: &str, of: Option<&str>, v: Option<Value>) -> (String, Vec<One>) {
    let (role, mut one) = on(role, id);
    let part_of = match (of, v) {
        (Some(property), v) => Part::Of(property.to_owned(), v),
        (None, v) => Part::Value(v.expect("a value")),
    };
    one[0].given = BTreeMap::from([(part.to_owned(), part_of)]);
    (role, one)
}

/// The words of what refuses it, but for the rules of the modules, whose own
/// they are.
fn told(
    n: &mut Nusantara,
    actor: &Id,
    kind: &str,
    entities: Vec<(String, Vec<One>)>,
    (reason, valid): (Option<&str>, Option<&str>),
) -> Vec<String> {
    n.now += 60;
    let sent = Sent {
        actor: actor.clone(),
        task: None,
        approver: None,
        source: "test".into(),
        request_key: None,
        name: None,
        reason: reason.map(str::to_owned),
        confidence: None,
        authority: None,
        attachments: Vec::new(),
        content: Content::Call(Call {
            kind: format!("uniti-base/{kind}"),
            valid: valid.map(|t| Time::parse(t).expect("a time")),
            entities: entities.into_iter().collect(),
        }),
    };
    let clock = the_clock::set(n.now);
    let (kernel, by) = (&mut n.kernel, &By::Doors);
    let answer = submit(kernel, n.graph, &n.sets, &clock, by, &[sent], After::Stop).pop();
    let Some(Answer::Rejected(r)) = answer else {
        panic!("{kind}: {answer:?}")
    };
    let own = |r: &&write_gate::Reason| !matches!(r.by, write_gate::Source::Constraint { .. });
    let own = r.reasons.iter().filter(own);
    own.map(|r| r.message["en"].clone()).collect()
}

#[test]
fn a_person_reads_whole_sentences() {
    let Some(mut n) = Nusantara::born("words") else {
        return;
    };
    let sari = n.born.founder.clone();
    let here = n.born.organisation.clone();
    let budi = n.person("Budi", "budi@example");
    let rina = n.person("Rina", "rina@example");
    n.role("add_member", &rina);
    let nobody = Id::parse("00000000-0000-4000-8000-000000000001").expect("an identifier");
    let why = (Some("a test"), None);
    let roles = |who: &Id| vec![on("organisation", &here), on("person", who)];
    let value = |of: &str, v| vec![with("subject", &budi, "value", Some(of), v)];
    let some = |t: &str| Some(text(t));
    let email = || vec![with("person", &budi, "email", None, some("b@example"))];
    let role = |kind: &str| format!("permissions/{kind}");

    let mut met: Vec<(&str, Vec<String>, &str)> = Vec::new();
    let mut meets = |name, actor: &Id, kind: &str, of, how, says| {
        met.push((name, told(&mut n, actor, kind, of, how), says));
    };
    meets(
        "a member made one again",
        &sari,
        &role("add_member"),
        roles(&rina),
        why,
        "This is recorded already: Members. Nothing was changed.",
    );
    meets(
        "the membership ended of one who is none",
        &sari,
        &role("end_membership"),
        roles(&budi),
        why,
        "This is not recorded now: Members. Nothing was changed.",
    );
    meets(
        "nobody chosen",
        &sari,
        &role("add_member"),
        vec![on("organisation", &here)],
        why,
        "This is needed: Person.",
    );
    meets(
        "a person chosen as the organisation",
        &sari,
        &role("add_member"),
        vec![on("organisation", &rina), on("person", &budi)],
        why,
        "What was chosen is something else. This is needed: This organisation.",
    );
    meets(
        "one who is not there chosen",
        &sari,
        &role("add_member"),
        roles(&nobody),
        why,
        "What was chosen was not there at that time, or is something else: Members.",
    );
    meets(
        "a person with no name",
        &sari,
        "system/record_person",
        vec![],
        why,
        "This is needed: Name.",
    );
    meets(
        "a change with nothing filled in",
        &sari,
        "system/change_person",
        vec![on("person", &budi)],
        why,
        "Nothing was filled in, so there is nothing to record.",
    );
    meets(
        "a change from the very second what is there began",
        &sari,
        "system/change_person",
        email(),
        (None, Some("2026-12-01T09:01:00+07:00")),
        "This must begin later than what is recorded now: E-mail. Choose a later time.",
    );
    meets(
        "a first value from a day before they were recorded",
        &sari,
        "system/change_person",
        vec![with("person", &budi, "own_language", None, some("en"))],
        (None, Some("2026-01-01")),
        "This was not here yet at that time. Choose a later one.",
    );
    meets(
        "a value repaired by one who is no administrator",
        &rina,
        "system/correct_value",
        value(EMAIL, some("x@example")),
        why,
        "Only an administrator may repair this value.",
    );
    meets(
        "a value repaired with no reason",
        &sari,
        "system/correct_value",
        value(EMAIL, some("x@example")),
        (None, None),
        "Say why: a reason is needed for this.",
    );
    meets(
        "a value of another kind",
        &sari,
        "system/correct_value",
        value(EMAIL, Some(Value::YesNo(true))),
        why,
        "This is not the kind of value that is asked for: E-mail.",
    );
    meets(
        "a value corrected where there is none",
        &sari,
        "system/correct_value",
        value("uniti-base/system/own_language", some("en")),
        why,
        "There is nothing recorded here: Own language. Nothing was changed.",
    );
    meets(
        "another value taken back than the one there",
        &sari,
        "system/retract_value",
        value(EMAIL, some("x@example")),
        why,
        "This is not recorded now: E-mail. Nothing was changed.",
    );
    meets(
        "the name of the organisation taken back",
        &sari,
        "system/retract_value",
        vec![with(
            "subject",
            &here,
            "value",
            Some("uniti-base/system/name"),
            None,
        )],
        why,
        "This is needed, and would be left empty: Name.",
    );
    meets(
        "what the system works out corrected",
        &sari,
        "system/correct_value",
        value("uniti-base/permissions/is_member", Some(Value::YesNo(true))),
        why,
        "This is not filled in by hand: Is a member. The system works it out, or does not know it.",
    );
    meets(
        "that they are a person taken back",
        &sari,
        "system/retract_value",
        value("standard/type", None),
        why,
        "This is not filled in by hand: type. The system works it out, or does not know it.",
    );
    let subject = |part, of, v| vec![with("subject", &here, part, Some(of), v)];
    meets(
        "a setting corrected",
        &sari,
        "system/correct_value",
        subject("value", LANGUAGE, some("en")),
        why,
        "This is a setting. It is changed only with \"Change a setting\": Language.",
    );
    meets(
        "a setting changed that is none",
        &sari,
        "system/change_setting",
        subject("setting", MEMBERS, Some(Value::Reference(budi.clone()))),
        why,
        "This is not a setting: Members.",
    );
    let zone = with("organisation", &here, "time_zone", None, some("+08:00"));
    meets(
        "the time zone corrected",
        &sari,
        "system/correct_time_zone",
        vec![zone],
        why,
        "The time zone cannot be corrected yet. Nothing was changed.",
    );
    for kind in [
        "system/invite",
        "system/revoke_passkey",
        "approvals/approve",
    ] {
        meets(
            "an act of the system's own page",
            &sari,
            kind,
            vec![],
            why,
            "This is done only on the system's own page, where you confirm it with your passkey.",
        );
    }
    meets(
        "founded again",
        &sari,
        "permissions/found",
        vec![],
        why,
        "An organisation is founded once, when the system is set up.",
    );
    meets(
        "proposed by a person",
        &sari,
        "approvals/propose",
        vec![],
        why,
        "Only an agent proposes. You can do this yourself.",
    );
    meets(
        "a kind that is not there",
        &sari,
        "system/no_such",
        vec![],
        why,
        "There is no such action here. What is installed may have changed.",
    );
    let wrong: Vec<String> = met
        .iter()
        .filter(|(_, told, says)| *told != [says.to_string()])
        .map(|(name, told, says)| format!("{name}:\n  told {told:?}\n  not  {says}"))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(n.now > NINE);
    let _ = std::fs::remove_dir_all(&n.at);
}
