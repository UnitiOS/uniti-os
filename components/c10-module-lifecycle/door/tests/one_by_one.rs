//! **Each example is told for itself** (F-70): one that is badly written, or
//! needs what is not built, neither passes nor keeps the others of its
//! module from being run.

use std::collections::BTreeMap;

use model_store::door_42::NotRun;
use model_store::{door_44, start};
use module_lifecycle::door_4::{Differs, Outcome, run};

const TEAM: &str = r#"{"module":"u/team","version":"v1",
    "forms":{"module":"1","concept":"1","property":"1","applies_to":"1","example":"1","formula":"1",
      "constraint":"1","computed":"1","action_kind":"1","action_parts":"1"CITES},
    "content":{
      "Team":{"form":"concept"},"Person":{"form":"concept"},
      "nick":{"form":"property","personal":false,"type":{"type":"text"}},
      "alike":{"form":"action_kind","entities":{"a":{"concept":"Person","is":"new","repeats":true},
          "b":{"concept":"Person","is":"new","repeats":true},"team":{"concept":"Team","is":"existing"}},
        "given":{"an":{"entity":"a","property":"nick"},"bn":{"entity":"b","property":"nick"},
          "limit":{"entity":"team","property":"limit"}}},
      "limit":{"form":"property","personal":false,"type":{"type":"number","direction":"increase"}},
      "other":{"form":"property","personal":false,"type":{"type":"number","direction":"increase"}},
      "few":{"form":"constraint","concept":"Team","message":{"en":"x"},"formula":{"op":"or",
        "a":{"op":"not","x":{"op":"call","name":"exists","args":[{"op":"get","from":{"op":"this"},"name":"other"}]}},
        "b":{"op":"at_most","a":{"op":"add","a":{"op":"get","from":{"op":"this"},"name":"limit"},
          "b":{"op":"get","from":{"op":"this"},"name":"other"}},"b":{"op":"value","value":{"number":"1000"}}}}},
      "double":{"form":"computed","concept":"Team","personal":false,"result":{"type":"number","direction":"increase"},
        "formula":{"op":"multiply","a":{"op":"get","from":{"op":"this"},"name":"limit"},"b":{"op":"value","value":{"number":"2"}}}},
      "times":{"form":"computed","concept":"Team","personal":false,"parameters":["by"],
        "result":{"type":"number","direction":"increase"},
        "formula":{"op":"multiply","a":{"op":"get","from":{"op":"this"},"name":"limit"},"b":{"op":"name","name":"by"}}},
      "early":{"form":"constraint","concept":"Team","message":{"en":"x"},"formula":{"op":"less",
        "a":{"op":"get","from":{"op":"this_action"},"name":"recorded"},"b":{"op":"value","value":{"date":"2026-01-08"}}}},
      EXAMPLES},
    "applies_to":{"Team":{"limit":{},"other":{}},"Person":{"nick":{}}}}"#;

/// Recorded on the 5th.
fn start_with(limit: &str) -> String {
    format!(
        r#""facts":{{"recorded":"2026-01-05","rows":[
          {{"label":"t","entity":"support","property":"type","value":{{"concept":"Team"}},"valid":"2026-01-01"}},
          {{"label":"l","entity":"support","property":"limit","value":{limit},"valid":"2026-01-01"}}]}}"#
    )
}

fn asked(property: &str, more: &str, result: &str) -> String {
    let start = start_with(r#"{"number":"5"}"#);
    format!(
        r#""kind":"compute",{start},"questions":[{{"entity":"support","property":"{property}",{more}
          "T":"2026-01-06","R":"2026-01-06","result":{result}}}]"#
    )
}

fn number(n: &str) -> String {
    format!(r#"{{"value":{{"op":"value","value":{{"number":"{n}"}}}}}}"#)
}

fn acted(kind: &str, recorded: &str, limit: &str, result: &str) -> String {
    let start = start_with(limit);
    format!(
        r#""kind":"{kind}",{start},"action":{{"recorded":"{recorded}","actor":"eva","facts":[
          {{"label":"n","entity":"support","property":"limit","value":{{"number":"6"}},"valid":"2026-01-02","kind":"replacement","target":"l"}}],"result":{result}}}"#
    )
}

/// The other number is given, which the constraint reads with this limit.
fn other_given(limit: &str) -> String {
    acted("accept", "2026-01-06", limit, r#"{"accepted":true}"#)
        .replace(
            r#""property":"limit","value":{"number":"6"}"#,
            r#""property":"other","value":{"number":"6"}"#,
        )
        .replace(r#","kind":"replacement","target":"l""#, "")
}

/// What becomes of each of these examples, run as one module.
fn all(name: &str, examples: &[(&str, String)]) -> BTreeMap<String, Outcome> {
    with(name, "", examples)
}

/// The same, with these cards beside them.
fn with(name: &str, more: &str, examples: &[(&str, String)]) -> BTreeMap<String, Outcome> {
    let at = std::env::temp_dir().join(format!("uniti-one-by-one-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let graph = start::open(&at.join("models")).expect("a store");
    let cards: Vec<String> = examples
        .iter()
        .map(|(name, rest)| format!(r#""{name}":{{"form":"example",{rest}}}"#))
        .collect();
    let clauses = if name == "cites" {
        r#","clauses":"1""#
    } else {
        ""
    };
    let text = TEAM
        .replace("CITES", clauses)
        .replace("EXAMPLES", &format!("{more}{}", cards.join(",")));
    let compiled = door_44::compile(&graph, &[("u/team", "v1")], &[&text]).expect("compiled");
    assert!(
        compiled.findings.is_empty(),
        "{name}: {:?}",
        compiled.findings
    );
    let kernels = at.join("kernels");
    let found = run(&graph, &compiled.set, "u/team", &kernels);
    let found = found.unwrap_or_else(|e| panic!("{name}: the whole module stopped: {e}"));
    let left = std::fs::read_dir(&kernels).map_or(0, Iterator::count);
    assert_eq!(left, 0, "{name}: a kernel left behind");
    let _ = std::fs::remove_dir_all(&at);
    let short = |a: String| a.replace("u/team/", "");
    found.into_iter().map(|(a, o)| (short(a), o)).collect()
}

fn good() -> (&'static str, String) {
    ("good", asked("double", "", &number("10")))
}

#[test]
fn one_badly_written_fails_alone() {
    let three = r#""args":[{"op":"value","value":{"number":"3"}}],"#;
    let text = r#""args":[{"op":"value","value":{"text":"x"}}],"#;
    let one_and = |op: &str, b: &str| {
        format!(
            r#"{{"value":{{"op":"{op}","a":{{"op":"value","value":{{"number":"1"}}}},"b":{{"op":"value","value":{b}}}}}}}"#
        )
    };
    let bad = [
        ("missing", asked("times", "", &number("15"))),
        ("too-many", asked("double", three, &number("10"))),
        ("wrong-type", asked("times", text, &number("15"))),
        // A recorded property takes none (CALC-9).
        ("of-a-fact", asked("limit", three, &number("5"))),
        (
            "adds-text",
            asked("double", "", &one_and("add", r#"{"text":"x"}"#)),
        ),
        (
            "by-zero",
            asked("double", "", &one_and("divide", r#"{"number":"0"}"#)),
        ),
        ("acts-on-text", other_given(r#"{"text":"five"}"#)),
        // Two values of one day, which no rule of the standard's was asked of.
        (
            "acts-on-two",
            other_given(r#"{"number":"5"}"#).replace(
                "]}",
                r#",{"label":"l2","entity":"support","property":"limit","value":{"number":"7"},"valid":"2026-01-01"}]}"#,
            ),
        ),
        (
            "starts-with-text",
            asked("double", "", &number("10")).replace(r#"{"number":"5"}"#, r#"{"text":"five"}"#),
        ),
    ];
    for (name, bad) in bad {
        let mut found = all(name, &[("bad", bad), good()]);
        let good = found.remove("good");
        assert!(
            matches!(good, Some(Outcome::Passed { .. })),
            "{name}: {good:?}"
        );
        let bad = found.remove("bad");
        let Some(Outcome::Failed { differs, .. }) = &bad else {
            panic!("{name}: {bad:?}");
        };
        let told = match (name, &differs[..]) {
            ("acts-on-text", [Differs::Values { starting, .. }]) => starting.keys().eq(["l"]),
            ("acts-on-two", [Differs::Values { why, starting }]) => {
                why.contains("FACT-14") && starting.is_empty()
            }
            (_, [Differs::NotAsked { which: 0, .. }]) => true,
            _ => false,
        };
        assert!(told, "{name}: {differs:?}");
    }
    // With its arguments right, it passes.
    let right = all("right", &[("e", asked("times", three, &number("15")))]);
    assert!(matches!(right["e"], Outcome::Passed { .. }), "{right:?}");
}

/// Of a draft: a computed property or a constraint whose operation lacks an
/// argument keeps no example from being run that does not need it.
#[test]
fn an_operation_that_lacks_an_argument_stops_no_other_example() {
    let limit = r#"{"op":"get","from":{"op":"this"},"name":"limit"}"#;
    for (op, args) in [("power", limit), ("count", ""), ("single", "")] {
        let half = format!(
            r#""half":{{"form":"computed","concept":"Team","personal":false,"result":{{"type":"number","direction":"increase"}},
              "formula":{{"op":"call","name":"{op}","args":[{args}]}}}},"#
        );
        let examples = [("e", asked("half", "", &number("1"))), good()];
        let found = with(&format!("lacks-{op}"), &half, &examples);
        assert!(
            matches!(&found["e"], Outcome::NotRun(NotRun::Lacks(what)) if what.contains(op)),
            "{op}: {:?}",
            found["e"]
        );
        assert!(
            matches!(found["good"], Outcome::Passed { .. }),
            "{op}: {:?}",
            found["good"]
        );
    }
}

/// What a source gave cannot be held against anything yet.
#[test]
fn a_question_that_names_its_sources_is_not_run() {
    let e = asked("double", r#""cites":["support"],"#, &number("10"));
    let found = all("cites", &[("e", e), good()]);
    assert!(
        matches!(&found["e"], Outcome::NotRun(NotRun::Later(what)) if what.contains("cites")),
        "{found:?}"
    );
}

/// The write gate records nothing before what is recorded (FACT-15): it would
/// be of the 5th, and not of the day the example says.
#[test]
fn an_action_before_its_starting_facts_is_told() {
    let five = r#"{"number":"5"}"#;
    let accepted = r#"{"accepted":true}"#;
    let rejected = r#"{"rejected_by":"early"}"#;
    let found = all(
        "early",
        &[
            ("a", acted("accept", "2026-01-02", five, accepted)),
            ("b", acted("reject", "2026-01-02", five, rejected)),
            ("c", acted("accept", "2026-01-05", five, accepted)),
            ("d", acted("reject", "2026-01-09", five, rejected)),
        ],
    );
    for early in ["a", "b"] {
        let Outcome::Failed { differs, .. } = &found[early] else {
            panic!("{early}: {:?}", found[early]);
        };
        assert!(
            format!("{differs:?}").contains("Earlier"),
            "{early}: {differs:?}"
        );
    }
    for right in ["c", "d"] {
        assert!(
            matches!(found[right], Outcome::Passed { .. }),
            "{:?}",
            found[right]
        );
    }
}

/// Whether its facts are what one call of its kind records is not known, when
/// there are too many ways to take them as one (F-69): that is no failure.
#[test]
fn facts_that_could_be_of_their_kind_in_too_many_ways_are_not_run() {
    let kind = |people: usize| {
        // What it replaces is replaced already, so that no way fits.
        let start = start_with(r#"{"number":"5"}"#).replace(
            "]}",
            r#",{"label":"l2","entity":"support","property":"limit","value":{"number":"6"},
                "valid":"2026-01-03","kind":"replacement","target":"l"}]}"#,
        );
        let new = (0..people).map(|n| {
            format!(
                r#"{{"label":"t{n}","entity":"p{n}","property":"type","value":{{"concept":"Person"}},"valid":"2026-01-04"}},
                   {{"label":"n{n}","entity":"p{n}","property":"nick","value":{{"text":"x"}},"valid":"2026-01-04"}},"#
            )
        });
        let new: String = new.collect();
        format!(
            r#""kind":"accept",{start},"action":{{"recorded":"2026-01-06","actor":"eva","action_kind":"alike",
              "facts":[{new}{{"label":"stale","entity":"support","property":"limit","value":{{"number":"7"}},
                "valid":"2026-01-04","kind":"replacement","target":"l"}}],"result":{{"accepted":true}}}}"#
        )
    };
    let found = all("ways", &[("fewer", kind(2)), ("many", kind(20)), good()]);
    assert!(
        matches!(&found["fewer"], Outcome::Failed { differs, .. }
            if matches!(&differs[..], [Differs::Rejected(_)])),
        "{:?}",
        found["fewer"]
    );
    assert!(
        matches!(&found["many"], Outcome::NotRun(NotRun::TooManyWays(kind)) if kind == "u/team/alike"),
        "{:?}",
        found["many"]
    );
    assert!(matches!(found["good"], Outcome::Passed { .. }));
}

/// How deep an answer may go, and how large a number may be, are limits of
/// the system (F-39; F-19, point 5): past them there is no result, right or
/// wrong. An example that is right is never told as failed for them.
#[test]
fn a_limit_of_the_system_is_no_failure_of_an_example() {
    let at = std::env::temp_dir().join(format!("uniti-limits-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let graph = start::open(&at.join("models")).expect("a store");
    let get = |name: &str| format!(r#"{{"op":"get","from":{{"op":"this"}},"name":"{name}"}}"#);
    let large = format!(
        r#"{{"op":"value","value":{{"number":"{}"}}}}"#,
        "9".repeat(39_000)
    );
    let rules = format!(
        r#""next":{{"form":"property","personal":false,"type":{{"type":"reference","to":"Team"}}}},
        "steps":{{"form":"computed","concept":"Team","personal":false,"result":{{"type":"number","direction":"increase"}},
          "formula":{{"op":"if","condition":{{"op":"call","name":"exists","args":[{next}]}},
            "then":{{"op":"add","a":{{"op":"value","value":{{"number":"1"}}}},"b":{{"op":"get","from":{next},"name":"steps"}}}},
            "else":{{"op":"value","value":{{"number":"1"}}}}}}}},
        "huge":{{"form":"computed","concept":"Team","personal":false,"result":{{"type":"number","direction":"increase"}},
          "formula":{{"op":"multiply","a":{large},"b":{large}}}}},
        "bound":{{"form":"constraint","concept":"Team","message":{{"en":"x"}},"formula":{{"op":"or",
          "a":{{"op":"not","x":{{"op":"call","name":"exists","args":[{other}]}}}},
          "b":{{"op":"at_most","a":{huge},"b":{{"op":"value","value":{{"number":"1"}}}}}}}}}},"#,
        other = get("other"),
        huge = get("huge"),
        next = get("next")
    );
    let teams = 400;
    let rows = (0..teams).map(|n| {
        let next = format!(
            r#",{{"label":"n{n}","entity":"e{n}","property":"next","value":{{"entity":"e{}"}},"valid":"2026-01-01"}}"#,
            n + 1
        );
        format!(
            r#"{{"label":"t{n}","entity":"e{n}","property":"type","value":{{"concept":"Team"}},"valid":"2026-01-01"}}{}"#,
            if n + 1 < teams { next } else { String::new() }
        )
    });
    let chain = asked("steps", "", &number(&teams.to_string())).replace("support", "e0");
    let (_, questions) = chain.split_once(r#""questions""#).expect("its questions");
    let chain = format!(
        r#""kind":"compute","facts":{{"recorded":"2026-01-05","rows":[{}]}},"questions"{questions}"#,
        rows.collect::<Vec<_>>().join(",")
    );
    let told = |example: String| {
        let text = TEAM
            .replace("CITES", "")
            .replace(
                "EXAMPLES",
                &format!(r#"{rules}"e":{{"form":"example",{example}}}"#),
            )
            .replace(r#""Team":{"limit":{},"#, r#""Team":{"limit":{},"next":{},"#);
        let compiled = door_44::compile(&graph, &[("u/team", "v1")], &[&text]).expect("compiled");
        assert!(compiled.findings.is_empty(), "{:?}", compiled.findings);
        // In words: what a formula gives does not leave its thread.
        match run(&graph, &compiled.set, "u/team", &at.join("kernels")) {
            Ok(all) => Ok(format!("{:?}", all["u/team/e"])),
            Err(e) => Err(e.to_string()),
        }
    };
    let huge = told(asked("huge", "", &number("1")));
    let why = huge.expect_err("a number too large");
    assert!(
        why.contains("u/team/e") && why.contains("too large"),
        "{why}"
    );
    // By a constraint too; and no starting fact is blamed for it, though one
    // is not of its card.
    let acted = told(other_given(r#"{"text":"five"}"#));
    let why = acted.expect_err("a number too large");
    assert!(
        why.contains("u/team/e") && why.contains("too large"),
        "{why}"
    );
    // On a thread with the least room the evaluator is promised, two
    // megabytes, it goes no deeper; with room, it passes.
    let small = std::thread::scope(|s| {
        let thread = std::thread::Builder::new().stack_size(2 << 20);
        let ran = thread
            .spawn_scoped(s, || told(chain.clone()))
            .expect("a thread");
        ran.join().expect("it ends")
    });
    let why = small.expect_err("no room");
    assert!(
        why.contains("u/team/e") && why.contains("too deep"),
        "{why}"
    );
    let ran = evaluator::start::with_room(|| told(chain)).expect("a thread");
    let ran = ran.expect("run");
    assert!(ran.starts_with("Passed"), "{ran}");
    let _ = std::fs::remove_dir_all(&at);
}
