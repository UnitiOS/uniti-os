//! **A constraint that needs an operation not built is never skipped**
//! (CALC-39): what cannot be computed is not met, so that the write gate
//! records nothing — also where the operation stands far from what the
//! action touches.

use std::path::PathBuf;

use kernel::door_9::{self, Kind};
use kernel::{FactKind, Id, Kernel, Time, Value, door_13};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::{door_36, door_44, start};
use reactions_and_clock::door_1 as the_clock;
use write_gate::door_1::{After, By, Content, Given, Sent, Starting, identifier, submit};
use write_gate::{Answer, Source, door_1};

struct Always(SetFingerprint);

impl SetResolver<Kernel> for Always {
    type Error = std::convert::Infallible;

    fn set(&self, _: &Kernel, _: At) -> Result<Option<SetFingerprint>, Self::Error> {
        Ok(Some(self.0.clone()))
    }
}

fn folder(name: &str) -> PathBuf {
    let at = std::env::temp_dir().join(format!("uniti-not-built-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    at
}

const TEAM: &str = r#"{"module":"u/team","version":"v1",
    "forms":{"module":"1","concept":"1","property":"1","applies_to":"1","formula":"1","constraint":"1",
      "computed":"1","change_rule":"1","helper":"1","contribution":"1","clauses":"1","text_operations":"1","order_and_filter":"1"},
    "content":{
      "Team":{"form":"concept"},
      "limit":{"form":"property","personal":false,"type":{"type":"number","direction":"increase"}},
      "nick":{"form":"property","personal":false,"type":{"type":"text"}},
      RULES},
    "applies_to":{"Team":{"limit":{},"nick":{}}}}"#;

fn get(from: &str, name: &str) -> String {
    format!(r#"{{"op":"get","from":{from},"name":"{name}"}}"#)
}

fn of_this(name: &str) -> String {
    get(r#"{"op":"this"}"#, name)
}

/// The limits of every team, written one after another: 1 and 2 are 12, or
/// 21 in descending order.
fn fold(descending: &str) -> String {
    let limit = get(r#"{"op":"name","name":"x"}"#, "limit");
    format!(
        r#"{{"op":"call","name":"fold","args":[{{"op":"call","name":"all","args":[{{"op":"name","name":"Team"}}]}}],
          "named":{{{descending}"order_by":{{"bind":["x"],"body":{limit}}},"initial":{{"op":"value","value":{{"number":"0"}}}},
          "step":{{"bind":["s","x"],"body":{{"op":"add","b":{limit},"a":{{"op":"multiply",
            "a":{{"op":"name","name":"s"}},"b":{{"op":"value","value":{{"number":"10"}}}}}}}}}}}}}}"#
    )
}

fn at_most(a: &str, most: u8) -> String {
    format!(r#"{{"op":"at_most","a":{a},"b":{{"op":"value","value":{{"number":"{most}"}}}}}}"#)
}

fn constraint(formula: &str) -> String {
    format!(
        r#""c":{{"form":"constraint","concept":"Team","message":{{"en":"x"}},"formula":{formula}}}"#
    )
}

const DOWN: &str = r#""descending":{"op":"value","value":{"yes_no":true}},"#;

/// Two teams, of the limits 1 and 2; the first is given 3 instead, or a nick
/// of nine characters. Gives the answer, and whether anything was recorded.
fn changed(name: &str, rules: &str, property: &str) -> (Answer, bool) {
    let at = folder(name);
    let graph = start::open(&at.join("models")).expect("a store");
    let text = TEAM.replace("RULES", rules);
    let compiled = door_44::compile(&graph, &[("u/team", "v1")], &[&text]).expect("compiled");
    assert!(compiled.findings.is_empty(), "{:?}", compiled.findings);
    let mut kernel = door_9::birth(&at.join("kernel"), Kind::Example, "+00:00").expect("born");
    let mut register = vec![door_9::Property {
        address: "standard/type".into(),
        many: true,
        searchable: false,
    }];
    let all = door_36::properties(&graph, &compiled.set).expect("the properties");
    register.extend(all.into_iter().map(|p| door_9::Property {
        address: p.address,
        many: p.many,
        searchable: p.searchable,
    }));
    door_9::register(&mut kernel, &register).expect("registered");

    let set = Always(compiled.set);
    let time = |t: &str| Time::parse(t).expect("a time");
    let number = |n: &str| Value::Number {
        number: n.into(),
        unit: None,
    };
    let (first, second) = (identifier().expect("one"), identifier().expect("another"));
    let given = |entity: &Id, property: &str, value: Value| Starting {
        entity: entity.clone(),
        property: property.into(),
        value: Some(value),
        valid: time("2026-01-01"),
        recorded: time("2026-01-01"),
        kind: FactKind::Statement,
        target: None,
    };
    let team = || Value::Choice("u/team/Team".into());
    let facts = [
        given(&first, "standard/type", team()),
        given(&first, "u/team/limit", number("1")),
        given(&second, "standard/type", team()),
        given(&second, "u/team/limit", number("2")),
    ];
    let ids = door_1::start(&mut kernel, &graph, &set, &facts).expect("started");
    let (value, kind, target) = match property {
        "limit" => (number("3"), FactKind::Replacement, Some(ids[1].clone())),
        _ => {
            let (text, lang) = ("ninechars".into(), None);
            (Value::Text { text, lang }, FactKind::Statement, None)
        }
    };
    let sent = Sent {
        actor: identifier().expect("someone"),
        task: None,
        approver: None,
        source: "example".into(),
        request_key: None,
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        attachments: Vec::new(),
        content: Content::Facts(vec![Given {
            entity: first,
            property: format!("u/team/{property}"),
            value: Some(value),
            valid: Some(time("2026-01-02")),
            kind,
            target,
        }]),
    };
    let by = By::Example {
        kind: None,
        on_behalf_of: None,
    };
    let before = door_13::state(&kernel).last;
    // 6 January 2026.
    let clock = the_clock::set(1_767_700_000);
    let mut told = submit(&mut kernel, &graph, &set, &clock, &by, &[sent], After::Stop);
    let recorded = door_13::state(&kernel).last != before;
    drop(kernel);
    let _ = std::fs::remove_dir_all(&at);
    (told.pop().expect("an answer"), recorded)
}

/// The same rule in the order that is built: 23 is more than 20, for each of
/// the two teams.
#[test]
fn one_that_is_built_rejects() {
    let (told, recorded) = changed("up", &constraint(&at_most(&fold(""), 20)), "limit");
    let Answer::Rejected(r) = &told else {
        panic!("{told:?}");
    };
    let by: Vec<_> = r.reasons.iter().map(|r| &r.by).collect();
    assert!(
        matches!(
            &by[..],
            [Source::Constraint { .. }, Source::Constraint { .. }]
        ),
        "{:?}",
        r.reasons
    );
    assert!(!recorded);
}

#[test]
fn one_that_is_not_built_lets_nothing_be_recorded() {
    let down = fold(DOWN);
    let length = format!(
        r#"{{"op":"call","name":"length","args":[{}]}}"#,
        of_this("nick")
    );
    let limit = get(r#"{"op":"name","name":"x"}"#, "limit");
    let filtered = format!(
        r#"{{"op":"call","name":"count","args":[{{"op":"call","name":"filter","args":[
          {{"op":"call","name":"all","args":[{{"op":"name","name":"Team"}}]}},{{"bind":["x"],
          "body":{{"op":"at_least","a":{limit},"b":{{"op":"value","value":{{"number":"3"}}}}}}}}]}}]}}"#
    );
    let through = format!(
        r#""together":{{"form":"computed","concept":"Team","personal":false,
          "result":{{"type":"number","direction":"increase"}},"formula":{down}}},{}"#,
        constraint(&at_most(&of_this("together"), 20))
    );
    for (name, rules, property) in [
        ("down", constraint(&at_most(&down, 20)), "limit"),
        ("through", through, "limit"),
        ("length", constraint(&at_most(&length, 3)), "nick"),
        ("filter", constraint(&at_most(&filtered, 0)), "limit"),
        // By a helper, and by what is contributed to a computed property.
        (
            "helper",
            format!(
                r#""all_of_them":{{"form":"helper","concept":"Team","formula":{down}}},{}"#,
                constraint(&at_most(&of_this("all_of_them"), 20))
            ),
            "limit",
        ),
        (
            "added",
            format!(
                r#""gathered":{{"form":"computed","concept":"Team","personal":false,"open":true,
                  "result":{{"type":"number","direction":"increase"}},"formula":{{"op":"call","name":"sum","args":[{{"op":"contributions"}}]}}}},
                "adds":{{"form":"contribution","to":{{"concept":"Team","property":"gathered"}},"formula":{down}}},{}"#,
                constraint(&at_most(&of_this("gathered"), 20))
            ),
            "limit",
        ),
    ] {
        let (told, recorded) = changed(name, &rules, property);
        assert!(
            matches!(told, Answer::Fault(_)) && !recorded,
            "{name}: {told:?}"
        );
    }
}

/// The nick of a team changes, and nothing read by the constraint does: its
/// result is the same before and after (`form/06` §2.12), whatever it is.
#[test]
fn one_built_later_that_reads_nothing_touched_is_no_hindrance() {
    let down = fold(DOWN);
    let through = format!(
        r#""together":{{"form":"computed","concept":"Team","personal":false,
          "result":{{"type":"number","direction":"increase"}},"formula":{down}}},{}"#,
        constraint(&at_most(&of_this("together"), 20))
    );
    for (name, rules) in [
        ("apart", constraint(&at_most(&down, 20))),
        ("apart-through", through),
    ] {
        let (told, recorded) = changed(name, &rules, "nick");
        assert!(
            matches!(told, Answer::Recorded(_)) && recorded,
            "{name}: {told:?}"
        );
    }
}

/// Of a draft: what a missing part would read is not known, so that nothing
/// is known to be the same — also where an operation built later lacks it.
#[test]
fn one_that_lacks_a_part_lets_nothing_be_recorded() {
    let teams = r#"{"op":"call","name":"all","args":[{"op":"name","name":"Team"}]}"#;
    let call =
        |name: &str, args: &str| format!(r#"{{"op":"call","name":"{name}","args":[{args}]}}"#);
    let unset = call("floor_multiple", &of_this("limit"));
    for (name, rules) in [
        (
            "empty",
            r#""c":{"form":"constraint","concept":"Team","message":{"en":"x"}}"#.to_owned(),
        ),
        ("unset", constraint(&at_most(&unset, 3))),
        (
            "unset-through",
            format!(
                r#""steps":{{"form":"computed","concept":"Team","personal":false,
                  "result":{{"type":"number","direction":"increase"}},"formula":{unset}}},{}"#,
                constraint(&at_most(&of_this("steps"), 3))
            ),
        ),
        // Of an operation built later, one of its arguments.
        (
            "filter",
            constraint(&at_most(&call("count", &call("filter", teams)), 3)),
        ),
        // Of one that is built.
        ("count", constraint(&at_most(&call("count", ""), 3))),
        ("exists", constraint(&call("exists", ""))),
        (
            "power",
            constraint(&at_most(&call("power", &of_this("limit")), 3)),
        ),
    ] {
        let (told, recorded) = changed(&format!("lacks-{name}"), &rules, "nick");
        assert!(
            matches!(told, Answer::Fault(_)) && !recorded,
            "{name}: {told:?}"
        );
    }
}
