//! Door 4: every example of the standard's corpus and of the system's own
//! samples, run by the module lifecycle as at freezing (PROOF-6, D-108,
//! D-365) — and none told as passed that was not run (F-70).

#[allow(dead_code)]
mod package;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use model_store::door_42::NotRun;
use model_store::{ModelStore, door_44, start};
use module_lifecycle::door_4::{Differs, Outcome, run};
use shared::json::{Json, read};
use write_gate::{Code, Source};

fn folder(name: &str) -> PathBuf {
    let at = std::env::temp_dir().join(format!("uniti-runner-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    at
}

/// The standard's content, which its cases use.
const LIBRARY: [&str; 6] = [
    "calc",
    "card-templates",
    "code-lists",
    "item",
    "party",
    "payment",
];

/// How many of a group and a kind passed, or were not run.
type Counted = BTreeMap<String, usize>;

fn count(
    graph: &ModelStore,
    group: &str,
    (text, others): (&str, &[&str]),
    folder: &Path,
    into: &mut Counted,
) -> Vec<String> {
    let json = read(text).expect("a document");
    let part = |name: &str| json.get(name).and_then(Json::as_text).unwrap_or_default();
    let (module, version) = (part("module"), part("version"));
    let mut drafts = others.to_vec();
    drafts.push(text);
    let compiled = door_44::compile(graph, &[(module, version)], &drafts).expect("compiled");
    assert!(
        compiled.findings.is_empty(),
        "{module}: {:?}",
        compiled.findings
    );
    let found = run(graph, &compiled.set, module, folder).expect("run");
    let mut failed = Vec::new();
    let cards = json.get("content").and_then(Json::as_object);
    for (name, card) in cards.unwrap_or_default() {
        if card.get("form").and_then(Json::as_text) != Some("example") {
            continue;
        }
        let kind = card.get("kind").and_then(Json::as_text).unwrap_or("?");
        let how = match &found[&format!("{module}/{name}")] {
            Outcome::Passed { not_computable } if not_computable.is_empty() => "passed",
            Outcome::Passed { .. } => {
                println!("not computable: {module}/{name}");
                "passed, its constraint not computable"
            }
            Outcome::NotRun(NotRun::Replaced) => "replaced",
            Outcome::NotRun(_) => "not run",
            Outcome::Failed { differs, .. } => match waits(&format!("{module}/{name}"), differs) {
                true => "waits for the folding (F-78)",
                false => {
                    failed.push(format!("{module}/{name}: {differs:?}"));
                    "failed"
                }
            },
        };
        *into.entry(format!("{group} {kind}: {how}")).or_default() += 1;
    }
    failed
}

const TEAM: &str = r#"{"module":"u/team","version":"v1",
    "forms":{"module":"1","concept":"1","property":"1","applies_to":"1","example":"1","formula":"1","action_kind":"1",
      "constraint":"1","read_rule":"1"},
    "content":{
      "Team":{"form":"concept"},"Person":{"form":"concept"},
      "limit":{"form":"property","personal":false,"type":{"type":"number","direction":"increase"}},
      "members":{"form":"property","personal":false,"type":{"type":"reference","to":"Person","many":true}},
      "has_a_limit":{"form":"constraint","concept":"Team","message":{"en":"x"},
        "formula":{"op":"call","name":"exists","args":[{"op":"get","from":{"op":"this"},"name":"limit"}]}},
      "is_small":{"form":"constraint","concept":"Team","message":{"en":"x"},
        "formula":{"op":"or","a":{"op":"not","x":{"op":"call","name":"exists","args":[{"op":"get","from":{"op":"this"},"name":"limit"}]}},
          "b":{"op":"at_most","a":{"op":"get","from":{"op":"this"},"name":"limit"},"b":{"op":"value","value":{"number":"9"}}}}},
      "seen":{"form":"read_rule","applies_to":{"concept":"Team"},"condition":{"op":"value","value":{"yes_no":true}}},
      "who_is_in_it":{"form":"read_rule","closes":true,"applies_to":{"concept":"Team","properties":["members"]},
        "condition":{"op":"value","value":{"yes_no":true}}},
      "join":{"form":"action_kind","entities":{"team":{"concept":"Team","is":"existing"},"person":{"concept":"Person","is":"new"}},
        "fixed":{"team":{"members":{"value":{"entity":"person"},"mode":"add"}}}},
      "e":EXAMPLE},
    "applies_to":{"Team":{"limit":{},"members":{}}}}"#;

const START: &str = r#""facts":{"recorded":"2026-01-01","rows":[
    {"label":"t","entity":"support","property":"type","value":{"concept":"Team"},"valid":"2026-01-01"},
    {"label":"l","entity":"support","property":"limit","value":{"number":"5"},"valid":"2026-01-01"}]}"#;

/// What came of one example, `rest` after its starting facts.
fn one(name: &str, kind: &str, rest: &str) -> Outcome {
    of(TEAM, name, kind, rest)
}

fn of(module: &str, name: &str, kind: &str, rest: &str) -> Outcome {
    let at = folder(name);
    let graph = start::open(&at.join("models")).expect("a store");
    let example = format!(r#"{{"form":"example","kind":"{kind}",{START},{rest}}}"#);
    let text = module.replace("EXAMPLE", &example);
    let compiled = door_44::compile(&graph, &[("u/team", "v1")], &[&text]).expect("compiled");
    assert!(compiled.findings.is_empty(), "{:?}", compiled.findings);
    let kernels = at.join("kernels");
    let mut found = run(&graph, &compiled.set, "u/team", &kernels).expect("run");
    let left = std::fs::read_dir(&kernels).map_or(0, Iterator::count);
    assert_eq!(left, 0, "{name}: a kernel left behind");
    let _ = std::fs::remove_dir_all(&at);
    found.remove("u/team/e").expect("told")
}

/// Its action: a new limit, and what should come of it.
fn limit(to: &str, result: &str) -> String {
    format!(
        r#""action":{{"recorded":"2026-01-02","actor":"eva","facts":[{{"label":"n","entity":"support","property":"limit",
            "value":{{"number":"{to}"}},"valid":"2026-01-02","kind":"replacement","target":"l"}}],"result":{result}}}"#
    )
}

fn called(recorded: &str) -> String {
    format!(
        r#""call":{{"action_kind":"join","recorded":"2026-01-02","actor":"eva","valid":"2026-01-02",
            "entities":{{"team":[{{"id":"support"}}],"person":[{{"id":"ana"}}]}},"result":{{"recorded":[{recorded}]}}}}"#
    )
}

const PERSON: &str = r#"{"entity":"ana","property":"type","value":{"concept":"Person"}}"#;
const ADDED: &str =
    r#"{"entity":"support","property":"members","value":{"entity":"ana"},"added":true}"#;

fn sees(property: &str, result: &str) -> String {
    format!(
        r#""reader":"eva","read_at":"2026-01-02","questions":[
            {{"entity":"support","property":"{property}","T":"2026-01-02","R":"2026-01-02","result":{result}}}]"#
    )
}

fn asked(number: &str, r: &str) -> String {
    format!(
        r#""questions":[{{"entity":"support","property":"limit","T":"2026-01-02","R":"{r}",
            "result":{{"value":{{"op":"value","value":{{"number":"{number}"}}}}}}}}]"#
    )
}

#[test]
fn one_that_is_right_passes() {
    let rejected =
        |by: &str| format!(r#"{{"rejected_by":"{by}","entity":"support","at":"2026-01-02"}}"#);
    let right = [
        ("compute", asked("5", "2026-01-02")),
        ("accept", limit("6", r#"{"accepted":true}"#)),
        // Its questions are asked after it.
        (
            "accept",
            limit("6", r#"{"accepted":true}"#) + "," + &asked("6", "2026-01-03"),
        ),
        ("reject", limit("10", &rejected("is_small"))),
        ("call", called(&format!("{ADDED},{PERSON}"))),
        ("sees", sees("limit", r#"{"visible":true}"#)),
        ("sees", sees("members", r#"{"closed_by":"who_is_in_it"}"#)),
    ];
    for (n, (kind, rest)) in right.iter().enumerate() {
        let got = one(&format!("right-{n}"), kind, rest);
        assert!(
            matches!(&got, Outcome::Passed { not_computable } if not_computable.is_empty()),
            "{n} {kind}: {got:?}"
        );
    }
}

/// It passes, and the rule itself said nothing: that is told (CALC-39).
#[test]
fn a_rejection_because_the_constraint_cannot_be_computed_is_told() {
    let divided = TEAM.replace(
        r#""is_small":{"form":"constraint""#,
        r#""share":{"form":"constraint","concept":"Team","message":{"en":"x"},
          "formula":{"op":"at_least","a":{"op":"value","value":{"number":"1"}},"b":{"op":"divide",
            "a":{"op":"value","value":{"number":"1"}},"b":{"op":"get","from":{"op":"this"},"name":"limit"}}}},
          "is_small":{"form":"constraint""#,
    );
    let got = of(
        &divided,
        "none",
        "reject",
        &limit("0", r#"{"rejected_by":"share"}"#),
    );
    let Outcome::Passed { not_computable } = &got else {
        panic!("{got:?}");
    };
    assert_eq!(not_computable.len(), 1);
}

#[test]
fn one_that_is_wrong_fails_and_says_how() {
    let accepted = r#"{"accepted":true}"#;
    let by = |by: &str| format!(r#"{{"rejected_by":"{by}"}}"#);
    let is_small = r#"{"rejected_by":"is_small","entity":"support","at":"2026-01-03"}"#;
    type Is = fn(&Differs) -> bool;
    let wrong: [(&str, String, Is); 11] = [
        ("compute", asked("4", "2026-01-02"), |d| {
            matches!(d, Differs::Question { which: 0, .. })
        }),
        (
            "accept",
            limit("10", accepted),
            |d| matches!(d, Differs::Rejected(why) if why.len() == 1),
        ),
        ("reject", limit("6", &by("is_small")), |d| {
            matches!(d, Differs::Recorded)
        }),
        // For another reason than the one named, or at another time.
        ("reject", limit("10", &by("has_a_limit")), |d| {
            matches!(d, Differs::Rejected(_))
        }),
        ("reject", limit("10", &by("FACT-10")), |d| {
            matches!(d, Differs::Rejected(_))
        }),
        ("reject", limit("10", is_small), |d| {
            matches!(d, Differs::Rejected(_))
        }),
        // A fact more than expected, one fewer, or by the wrong mark.
        (
            "call",
            called(PERSON),
            |d| matches!(d, Differs::Facts(f) if f.beyond.len() == 1 && f.missing.is_empty()),
        ),
        (
            "call",
            called(&format!("{ADDED},{PERSON},{ADDED}")),
            |d| matches!(d, Differs::Facts(f) if f.missing.len() == 1),
        ),
        (
            "call",
            called(&format!("{},{PERSON}", ADDED.replace("added", "ended"))),
            |d| matches!(d, Differs::Facts(_)),
        ),
        ("sees", sees("limit", r#"{"closed":"no_opening"}"#), |d| {
            matches!(d, Differs::Seen { given: None, .. })
        }),
        ("sees", sees("members", r#"{"visible":true}"#), |d| {
            matches!(d, Differs::Seen { given: Some(_), .. })
        }),
    ];
    for (n, (kind, rest, is)) in wrong.iter().enumerate() {
        let got = one(&format!("wrong-{n}"), kind, rest);
        let Outcome::Failed { differs, names } = got else {
            panic!("{n} {kind}: {got:?}");
        };
        assert!(
            differs.len() == 1 && is(&differs[0]),
            "{n} {kind}: {differs:?}"
        );
        assert!(names.contains_key("support"));
    }
}

/// An example that approves passes, or fails, by the approval alone. Nothing
/// was proposed in it, so nothing of the proposal is carried out: today the
/// write gate does not try to, of facts written out; if it did, the runner
/// does not read what became of it.
#[test]
fn what_becomes_of_an_approved_proposal_is_not_the_examples_result() {
    let Some(base) = package::package() else {
        return;
    };
    let fact = |label: &str, entity: &str, property: &str, value: &str| {
        format!(
            r#"{{"label":"{label}","entity":"{entity}","property":"{property}","value":{value},"valid":"2026-01-01"}}"#
        )
    };
    let concept = |c: &str| format!(r#"{{"concept":"{c}"}}"#);
    let start = [
        fact("o", "office", "type", &concept("Organisation")),
        fact("o1", "office", "name", r#"{"text":"Office"}"#),
        fact("o2", "office", "time_zone", r#"{"text":"+07:00"}"#),
        fact("o3", "office", "members", r#"{"entity":"sari"}"#),
        fact("s", "sari", "type", &concept("Person")),
        fact("p", "asked", "type", &concept("Proposal")),
        fact("p1", "asked", "approver", r#"{"entity":"sari"}"#),
    ];
    let approval = [
        fact("a", "yes", "type", &concept("Approval")),
        fact("a1", "yes", "approves", r#"{"entity":"asked"}"#),
        fact("a2", "yes", "confirmation", r#"{"text":"seen"}"#),
    ];
    let approval = approval.join(",").replace("2026-01-01", "2026-01-02");
    let module = |status: &str| {
        format!(
            r#"{{"module":"u/approving","version":"v1",
            "uses":{{"uniti-base/approvals":"v1","uniti-base/permissions":"v1","uniti-base/system":"v1","uniti/party":"v1"}},
            "forms":{{"module":"1","example":"1","formula":"1","action_kind":"1"}},
            "content":{{"e":{{"form":"example","kind":"accept",
              "facts":{{"recorded":"2026-01-01","rows":[{}]}},
              "action":{{"recorded":"2026-01-02","actor":"sari","action_kind":"approve","facts":[{approval}],
                "result":{{"accepted":true}}}},
              "questions":[{{"entity":"asked","property":"status","T":"2026-01-03","R":"2026-01-03",
                "result":{{"value":{{"op":"name","name":"{status}"}}}}}}]}}}}}}"#,
            start.join(",")
        )
    };
    let at = folder("approve");
    let graph = start::open(&at.join("models")).expect("a store");
    let told = |status: &str| {
        let mut drafts: Vec<&str> = base.iter().map(String::as_str).collect();
        let text = module(status);
        drafts.push(&text);
        let compiled =
            door_44::compile(&graph, &[("u/approving", "v1")], &drafts).expect("compiled");
        assert!(compiled.findings.is_empty(), "{:?}", compiled.findings);
        let found = run(&graph, &compiled.set, "u/approving", &at.join("kernels"));
        found.expect("run").remove("u/approving/e").expect("told")
    };
    let right = told("failed_to_record");
    assert!(matches!(right, Outcome::Passed { .. }), "{right:?}");
    let wrong = told("done");
    let Outcome::Failed { differs, .. } = &wrong else {
        panic!("{wrong:?}");
    };
    assert!(
        matches!(&differs[..], [Differs::Question { which: 0, .. }]),
        "{differs:?}"
    );
    let _ = std::fs::remove_dir_all(&at);
}

/// A starting fact the kernel itself refuses: the example's own mistake, told
/// by the label of the fact.
#[test]
fn a_start_that_cannot_be_recorded_is_told() {
    let ended = START.replace(
        r#"{"label":"l""#,
        r#"{"label":"twice","entity":"support","property":"limit","valid":"2026-01-01","kind":"ending","target":"t"},{"label":"l""#,
    );
    let rest = asked("5", "2026-01-02");
    let rest = format!("{ended},{rest}");
    let at = folder("start");
    let graph = start::open(&at.join("models")).expect("a store");
    let text = TEAM.replace(
        "EXAMPLE",
        &format!(r#"{{"form":"example","kind":"compute",{rest}}}"#),
    );
    let compiled = door_44::compile(&graph, &[("u/team", "v1")], &[&text]).expect("compiled");
    let found = run(&graph, &compiled.set, "u/team", &at.join("kernels")).expect("run");
    let Outcome::Failed { differs, .. } = &found["u/team/e"] else {
        panic!("{found:?}");
    };
    assert!(
        matches!(&differs[..], [Differs::Start { label, .. }] if label == "twice"),
        "{differs:?}"
    );
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn every_example_of_the_corpus_that_can_be_run_passes() {
    let Some(corpus) = std::env::var_os("UNITI_CORPUS") else {
        assert!(std::env::var_os("CI").is_none(), "UNITI_CORPUS is not set");
        eprintln!("corpus: UNITI_CORPUS not set; skipped (run scripts/ci/check.sh)");
        return;
    };
    let corpus = Path::new(&corpus);
    let list = std::fs::read_to_string(corpus.join("fingerprints.tsv")).expect("the corpus list");
    let mut cases: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in list.lines() {
        let path = line.split('\t').next().unwrap_or("");
        let text = std::fs::read_to_string(corpus.join(path)).expect("a document");
        let case = path.rsplit_once('/').map_or("", |x| x.0);
        cases.entry(case.to_owned()).or_default().push(text);
    }
    let library = LIBRARY
        .iter()
        .filter_map(|l| cases.get(&format!("standard/{l}")));
    let library: Vec<&str> = library.flatten().map(String::as_str).collect();
    let mut each: Vec<(&str, &str, Vec<&str>)> = Vec::new();
    for (case, texts) in &cases {
        let standard = case.starts_with("standard/");
        let group = if standard { "standard" } else { case.as_str() };
        for text in texts {
            // The document asked of is the last, and so the one taken.
            let beside = texts.iter().map(String::as_str).filter(|t| t != text);
            let library = library.iter().copied().filter(|_| standard);
            each.push((group, text, library.chain(beside).collect()));
        }
    }
    // Side by side, each part with a store of its own, and counted as one.
    let next = AtomicUsize::new(0);
    let part = &|n: usize| {
        let at = folder(&format!("corpus-{n}"));
        let kernels = at.join("kernels");
        let graph = start::open(&at.join("models")).expect("a store");
        let (mut found, mut failed) = (Counted::new(), Vec::new());
        while let Some((group, text, others)) = each.get(next.fetch_add(1, Ordering::Relaxed)) {
            failed.extend(count(&graph, group, (text, others), &kernels, &mut found));
        }
        // None is made where a part met no example to run.
        let left = std::fs::read_dir(&kernels).map_or(0, Iterator::count);
        assert_eq!(left, 0, "kernels left behind");
        let _ = std::fs::remove_dir_all(&at);
        (found, failed)
    };
    let (mut found, mut failed) = (Counted::new(), Vec::new());
    std::thread::scope(|s| {
        let parts: Vec<_> = (0..PARTS).map(|n| s.spawn(move || part(n))).collect();
        for part in parts {
            let (counted, otherwise) = part.join().expect("a part");
            for (what, n) in counted {
                *found.entry(what).or_default() += n;
            }
            failed.extend(otherwise);
        }
    });
    let table: Vec<String> = found
        .iter()
        .map(|(what, n)| format!("{n:4} {what}"))
        .collect();
    eprintln!("examples:\n{}", table.join("\n"));
    assert!(failed.is_empty(), "{}", failed.join("\n"));
    assert_eq!(table, EXPECTED);
}

/// How many parts of the corpus run side by side.
const PARTS: usize = 4;

/// What the standard's examples do not hold: a rate of exchange given by a
/// computed property, and reasons that hang on no order (CALC-52).
const REASONS: &str = include_str!("../../../c3-evaluator/door/tests/own/test.reasons@v1.json");
/// And answers that hang on no order of members that have none, nor on one
/// of them having no type yet; and what is no rate of exchange (F-40).
const ORDER: &str = include_str!("../../../c3-evaluator/door/tests/own/test.order@v1.json");
const UNITS: &str =
    r#"{"content":{},"forms":{"module":"1"},"module":"uniti/unit","uses":{},"version":"v1"}"#;

#[test]
fn the_examples_of_our_own() {
    let at = folder("own");
    let graph = start::open(&at.join("models")).expect("a store");
    let mut found = Counted::new();
    for text in [REASONS, ORDER] {
        let others = (text, &[UNITS][..]);
        let failed = count(&graph, "own", others, &at.join("kernels"), &mut found);
        assert!(failed.is_empty(), "{}", failed.join("\n"));
    }
    let _ = std::fs::remove_dir_all(&at);
    let all = Counted::from([("own compute: passed".to_owned(), 6)]);
    assert_eq!(found, all);
}

/// Two samples of the system's own expect what approved rules refuse, and
/// change at the folding (F-78). Until then each fails **in exactly this
/// way**; one that passes, or fails otherwise, fails the test.
fn waits(example: &str, differs: &[Differs]) -> bool {
    let refused = match example {
        // "`add` of a value already in force is refused" (from a call to
        // facts, 9; D-159).
        "demo/team/ana_added_twice" => (
            "members",
            "This is recorded already: Members. Nothing was changed.",
        ),
        // A setting has one way to change (D-79; F-13, 9).
        "demo/config/limit_restored" => (
            "value",
            "This is a setting. It is changed only with \"Change a setting\": Purchase approval limit.",
        ),
        _ => return false,
    };
    let [Differs::Rejected(reasons)] = differs else {
        return false;
    };
    let [reason] = &reasons[..] else {
        return false;
    };
    let told = reason.message.get("en").map(String::as_str);
    reason.by == Source::Code(Code::ActionNotFittingKind)
        && (reason.part.as_deref(), told) == (Some(refused.0), Some(refused.1))
}

/// Why each is not run is pinned where it is told, at the graph's door 42.
const EXPECTED: [&str; 23] = [
    "  26 standard accept: passed",
    " 135 standard compute: passed",
    "   1 standard compute: replaced",
    "  32 standard reject: passed",
    "   1 standard reject: passed, its constraint not computable",
    "   1 system compute: passed",
    "   1 system/mappings answer: not run",
    "  21 system/mappings message_in: not run",
    "  11 system/mappings message_out: not run",
    "  16 system/reactions react: not run",
    "   5 system/read message_out: not run",
    "  28 system/read sees: passed",
    "   1 system/rules accept: not run",
    "   2 system/rules accept: passed",
    "  19 system/rules compute: not run",
    "   2 system/rules compute: passed",
    "   1 system/rules reject: not run",
    "   2 system/rules reject: passed",
    "   1 system/system accept: not run",
    "  33 system/system call: passed",
    "   2 system/system call: waits for the folding (F-78)",
    "  14 system/workflows agent: not run",
    "   1 system/workflows sees: passed",
];
