//! Door 42: every example of a module is there to be run, or told why not —
//! none is left out without a word (F-70).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use model_store::door_42::{
    Called, ClosedWhy, Example, ExampleKind, Given, Mark, NotRun, Outcome, RecordedFact, Value,
    examples,
};
use model_store::{Error, ModelStore, door_16, door_44, start};
use shared::json::{Json, read};

fn folder(name: &str) -> PathBuf {
    let at = std::env::temp_dir().join(format!("uniti-examples-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    at
}

const FORMS: &str = r#""forms":{"module":"1","concept":"1","property":"1","applies_to":"1","choice_list":"1",
    "computed":"1","constraint":"1","helper":"1","formula":"1","example":"1","action_kind":"1","read_rule":"1",
    "change_rule":"1","text_operations":"1","order_and_filter":"1","reaction":"1"}"#;

/// Orders, with one rule of each kind; and these examples.
fn orders(examples: &str) -> String {
    format!(
        r#"{{"module":"u/orders","version":"v1",{FORMS},
    "content":{{
      "Order":{{"form":"concept"}},
      "Status":{{"form":"choice_list","kind":"closed","choices":["draft","approved"]}},
      "status":{{"form":"property","type":{{"type":"choice","to":"Status"}}}},
      "note":{{"form":"property","type":{{"type":"text"}}}},
      "tags":{{"form":"property","type":{{"type":"text","many":true}}}},
      "is_approved":{{"form":"computed","concept":"Order","open":false,"result":{{"type":"yes_no"}},
        "formula":{{"op":"equal","a":{{"op":"get","from":{{"op":"this"}},"name":"status"}},"b":{{"op":"name","name":"approved"}}}}}},
      "long":{{"form":"computed","concept":"Order","open":false,"result":{{"type":"number","direction":"position"}},
        "formula":{{"op":"call","name":"length","args":[{{"op":"get","from":{{"op":"this"}},"name":"note"}}]}}}},
      "too_long":{{"form":"computed","concept":"Order","open":false,"result":{{"type":"yes_no"}},
        "formula":{{"op":"at_least","a":{{"op":"get","from":{{"op":"this"}},"name":"long"}},"b":{{"op":"value","value":{{"number":"5"}}}}}}}},
      "has_a_note":{{"form":"constraint","concept":"Order","message":{{"en":"x"}},
        "formula":{{"op":"call","name":"exists","args":[{{"op":"get","from":{{"op":"this"}},"name":"note"}}]}}}},
      "approve":{{"form":"action_kind","entities":{{"order":{{"concept":"Order","is":"existing"}}}},
        "given":{{"note":{{"entity":"order","property":"note"}},"tags":{{"entity":"order","property":"tags","many":true}}}},
        "fixed":{{"order":{{"status":{{"value":{{"choice":"approved"}}}}}}}}}},
      "merge":{{"form":"action_kind","as_written":true}},
      "all_see":{{"form":"read_rule","applies_to":{{"concept":"Order"}},"condition":{{"op":"value","value":{{"yes_no":true}}}}}},
      {examples}}},
    "applies_to":{{"Order":{{"status":{{}},"note":{{}},"tags":{{}}}}}}}}"#
    )
}

const START: &str = r#""facts":{"recorded":"2026-01-01","rows":[
    {"label":"t","entity":"o1","property":"type","value":{"concept":"Order"},"valid":"2026-01-01"},
    {"label":"s","entity":"o1","property":"status","value":{"choice":"draft"},"valid":"2026-01-01"}]}"#;

fn asked(property: &str) -> String {
    format!(
        r#""questions":[{{"entity":"o1","property":"{property}","T":"2026-01-02","R":"2026-01-02",
            "result":{{"value":{{"op":"value","value":{{"yes_no":false}}}}}}}}]"#
    )
}

fn of(text: &str, name: &str) -> BTreeMap<String, Result<Example, NotRun>> {
    let at = folder(name);
    let graph = start::open(&at).expect("a store");
    let compiled = door_44::compile(&graph, &[("u/orders", "v1")], &[text]).expect("compiled");
    assert!(compiled.findings.is_empty(), "{:?}", compiled.findings);
    let found = examples(&graph, &compiled.set, "u/orders").expect("the examples");
    let _ = std::fs::remove_dir_all(&at);
    found
}

fn one(example: &str, name: &str) -> Result<Example, NotRun> {
    let mut found = of(&orders(&format!(r#""e":{example}"#)), name);
    assert_eq!(found.len(), 1);
    found.remove("u/orders/e").expect("the example, told")
}

#[test]
fn one_that_cannot_be_run_says_why() {
    let approved = asked("is_approved");
    let tried = |result: &str, more: &str| {
        format!(
            r#""action":{{"recorded":"2026-01-03","actor":"eva",{more}
                "facts":[{{"label":"a","entity":"o1","property":"note","value":{{"text":"x"}},"valid":"2026-01-03"}}]{result}}}"#
        )
    };
    let accepted = r#","result":{"accepted":true}"#;
    let later = |what: &str| NotRun::Later(what.into());
    let cases = [
        (
            "replaced",
            format!(
                r#"{{"form":"example","kind":"compute","status":"replaced","reason":"x",{START},{approved}}}"#
            ),
            NotRun::Replaced,
        ),
        (
            "a kind of a later stage",
            r#"{"form":"example","kind":"react","title":"x"}"#.into(),
            later("an example of the kind `react`"),
        ),
        (
            "a kind of action given as written",
            format!(
                r#"{{"form":"example","kind":"accept",{START},{}}}"#,
                tried(accepted, r#""action_kind":"merge","#)
            ),
            later("a kind of action whose facts are given as written, `u/orders/merge`"),
        ),
        (
            "a reader under a workflow",
            format!(
                r#"{{"form":"example","kind":"sees",{START},"reader":"bot","on_behalf_of":"eva","workflow":"helper","read_at":"2026-01-02",
                    "questions":[{{"entity":"o1","T":"2026-01-02","R":"2026-01-02","result":{{"visible":true}}}}]}}"#
            ),
            later("a reader under a workflow"),
        ),
        (
            "an operation not built, two rules away",
            format!(
                r#"{{"form":"example","kind":"compute",{START},{}}}"#,
                asked("too_long")
            ),
            later("the operation `length`, in `u/orders/long`"),
        ),
        (
            "an operation not built, in what it expects",
            format!(
                r#"{{"form":"example","kind":"compute",{START},{}}}"#,
                approved.replace(
                    r#"{"op":"value","value":{"yes_no":false}}"#,
                    r#"{"op":"call","name":"length","args":[{"op":"value","value":{"text":"x"}}]}"#
                )
            ),
            later("the operation `length`"),
        ),
        (
            "an order not built, of an operation that is: never the other order",
            format!(
                r#"{{"form":"example","kind":"compute",{START},{}}}"#,
                approved.replace(
                    r#"{"op":"value","value":{"yes_no":false}}"#,
                    r#"{"op":"call","name":"fold","args":[{"op":"list","members":[{"op":"value","value":{"number":"1"}}]}],
                        "named":{"descending":{"op":"value","value":{"yes_no":true}},"initial":{"op":"value","value":{"number":"0"}},
                          "step":{"bind":["s","x"],"body":{"op":"name","name":"x"}}}}"#
                )
            ),
            later("`descending` of the operation `fold`"),
        ),
        (
            "a name that is nothing, in what it expects",
            format!(
                r#"{{"form":"example","kind":"compute",{START},{}}}"#,
                approved.replace(
                    r#"{"op":"value","value":{"yes_no":false}}"#,
                    r#"{"op":"name","name":"aproved"}"#
                )
            ),
            NotRun::NotFound("aproved".into()),
        ),
        (
            "a question about an entity named nowhere",
            format!(
                r#"{{"form":"example","kind":"compute",{START},{}}}"#,
                approved.replace("o1", "o2")
            ),
            NotRun::NotFound("o2".into()),
        ),
        (
            "the same, of who sees it",
            format!(
                r#"{{"form":"example","kind":"sees",{START},"reader":"eva","read_at":"2026-01-02",
                    "questions":[{{"entity":"o2","T":"2026-01-02","R":"2026-01-02","result":{{"visible":true}}}}]}}"#
            ),
            NotRun::NotFound("o2".into()),
        ),
        (
            "no property of this name",
            format!(
                r#"{{"form":"example","kind":"compute",{START},{}}}"#,
                asked("is_aproved")
            ),
            NotRun::NotFound("is_aproved".into()),
        ),
        (
            "no kind of action of this name",
            format!(
                r#"{{"form":"example","kind":"accept",{START},{}}}"#,
                tried(accepted, r#""action_kind":"aprove","#)
            ),
            NotRun::NotFound("aprove".into()),
        ),
        (
            "a starting fact with a choice that is none",
            format!(
                r#"{{"form":"example","kind":"compute",{},{approved}}}"#,
                START.replace("draft", "drafft")
            ),
            NotRun::NotFound("drafft".into()),
        ),
        (
            "nothing asked: it would pass, and show nothing",
            format!(r#"{{"form":"example","kind":"compute",{START}}}"#),
            NotRun::Lacks("a question".into()),
        ),
        (
            "nothing tried",
            format!(r#"{{"form":"example","kind":"accept",{START}}}"#),
            NotRun::Lacks("the action tried".into()),
        ),
        (
            "tried, and not said what should come of it",
            format!(
                r#"{{"form":"example","kind":"accept",{START},{}}}"#,
                tried("", "")
            ),
            NotRun::Lacks("the result of the action".into()),
        ),
        (
            "a refusal expected of an example `accept`",
            format!(
                r#"{{"form":"example","kind":"accept",{START},{}}}"#,
                tried(r#","result":{"rejected_by":"x"}"#, "")
            ),
            NotRun::Lacks("the result of the action".into()),
        ),
        (
            "rejected by a constraint that is none",
            format!(
                r#"{{"form":"example","kind":"reject",{START},{}}}"#,
                tried(r#","result":{"rejected_by":"has_note"}"#, "")
            ),
            NotRun::NotFound("has_note".into()),
        ),
        (
            "nothing called",
            r#"{"form":"example","kind":"call"}"#.into(),
            NotRun::Lacks("the call".into()),
        ),
    ];
    for (n, (what, example, why)) in cases.into_iter().enumerate() {
        let found = one(&example, &format!("not-{n}"));
        assert_eq!(found.expect_err(what), why, "{what}");
    }
}

/// A draft: a rule without its formula, or whose concept is nothing, counts
/// for nothing, so that what may need it would pass for a wrong reason.
#[test]
fn a_rule_not_whole_is_told_by_every_example_that_may_need_it() {
    let formula = r#""formula":{"op":"value","value":{"yes_no":true}}"#;
    let condition = r#""condition":{"op":"value","value":{"yes_no":true}}"#;
    let tried = |kind: &str, result: &str| {
        format!(
            r#"{{"form":"example","kind":"{kind}",{START},"action":{{"recorded":"2026-01-03","actor":"eva","facts":[],"result":{result}}}}}"#
        )
    };
    let accept = tried("accept", r#"{"accepted":true}"#);
    let reject = tried("reject", r#"{"rejected_by":"has_a_note"}"#);
    let sees = format!(
        r#"{{"form":"example","kind":"sees",{START},"reader":"eva","read_at":"2026-01-02",
            "questions":[{{"entity":"o1","T":"2026-01-02","R":"2026-01-02","result":{{"visible":true}}}}]}}"#
    );
    let compute = |property: &str| {
        format!(
            r#"{{"form":"example","kind":"compute",{START},{}}}"#,
            asked(property)
        )
    };
    let lacks = |what: &str| NotRun::Lacks(what.into());
    let applies = r#""applies_to":{"concept":"Order"}"#;
    let changes = r#""applies_to":{"concept":"Order","properties":["note"]}"#;
    let cases = [
        (
            r#"{"form":"constraint","concept":"Order"}"#.to_owned(),
            &accept,
            lacks("the formula of `u/orders/x`, which it may need"),
        ),
        (
            r#"{"form":"constraint","concept":"Order"}"#.to_owned(),
            &reject,
            lacks("the formula of `u/orders/x`, which it may need"),
        ),
        (
            format!(r#"{{"form":"constraint",{formula}}}"#),
            &accept,
            lacks("the concept of `u/orders/x`, which it may need"),
        ),
        (
            format!(r#"{{"form":"change_rule",{changes}}}"#),
            &accept,
            lacks("the formula of `u/orders/x`, which it may need"),
        ),
        (
            format!(r#"{{"form":"change_rule","applies_to":{{"concept":"Order"}},{condition}}}"#),
            &accept,
            lacks("the properties of `u/orders/x`, which it may need"),
        ),
        (
            format!(r#"{{"form":"read_rule",{applies}}}"#),
            &sees,
            lacks("the formula of `u/orders/x`, which it may need"),
        ),
        (
            format!(r#"{{"form":"read_rule",{condition}}}"#),
            &sees,
            lacks("the concept of `u/orders/x`, which it may need"),
        ),
        (
            r#"{"form":"computed","concept":"Order","open":false,"result":{"type":"yes_no"}}"#
                .to_owned(),
            &compute("x"),
            lacks("the formula of `u/orders/x`"),
        ),
        // Needed by another's formula, two rules away.
        (
            r#"{"form":"helper","concept":"Order","parameters":[],"result":{"type":"yes_no"}}"#
                .to_owned(),
            &compute("through"),
            lacks("the formula of `u/orders/x`"),
        ),
    ];
    let through = r#""through":{"form":"computed","concept":"Order","open":false,"result":{"type":"yes_no"},
        "formula":{"op":"get","from":{"op":"this"},"name":"x"}}"#;
    for (n, (rule, example, why)) in cases.into_iter().enumerate() {
        let through = if example.contains("through") {
            through
        } else {
            r#""Y":{"form":"concept"}"#
        };
        let text = orders(&format!(r#""x":{rule},{through},"e":{example}"#));
        let found = of(&text, &format!("draft-{n}")).remove("u/orders/e");
        let found = found.expect("told").map(|e| e.kind);
        assert_eq!(found, Err(why), "{rule}");
    }
}

/// What the write gate checks by itself is no name of the model.
#[test]
fn a_code_of_the_write_gate_is_no_name_not_found() {
    let example = format!(
        r#"{{"form":"example","kind":"reject",{START},"action":{{"recorded":"2026-01-03","actor":"eva","facts":[],
            "result":{{"rejected_by":"action_not_fitting_kind"}}}}}}"#
    );
    let e = one(&example, "code").expect("to run");
    let by = e
        .action
        .expect("an action")
        .rejected_by
        .expect("what rejects it");
    assert_eq!(by.0, "action_not_fitting_kind");
}

/// The constraint by its address, a rule of the standard as it is written.
#[test]
fn what_rejects_is_one_and_no_other_of_its_name() {
    for (n, (written, address)) in [
        ("has_a_note", "u/orders/has_a_note"),
        ("FACT-10", "FACT-10"),
    ]
    .into_iter()
    .enumerate()
    {
        let example = format!(
            r#"{{"form":"example","kind":"reject",{START},"action":{{"recorded":"2026-01-03","actor":"eva","facts":[],
                "result":{{"rejected_by":"{written}","entity":"o1","at":"2026-01-03"}}}}}}"#
        );
        let e = one(&example, &format!("rejects-{n}")).expect("to run");
        let by = e
            .action
            .expect("an action")
            .rejected_by
            .expect("what rejects it");
        assert_eq!(
            by,
            (address.into(), Some("o1".into()), Some("2026-01-03".into()))
        );
    }
}

#[test]
fn a_call_is_given_whole() {
    let example = format!(
        r#"{{"form":"example","kind":"call","zone":"+07:00",{START},
          "call":{{"action_kind":"approve","recorded":"2026-01-03T09:00:00+07:00","actor":"bot","approver":"sari",
            "reason":"asked","task":"chat","on_behalf_of":"sari","valid":"2026-01-03",
            "entities":{{"order":[{{"id":"o1","given":{{"note":{{"text":"ok"}},"tags":[{{"text":"a"}},{{"text":"b"}}]}}}}]}},
            "result":{{"recorded":[
              {{"entity":"o1","property":"status","value":{{"choice":"approved"}}}},
              {{"entity":"o1","property":"tags","value":{{"text":"a"}},"added":true}}]}}}}}}"#
    );
    let text = |s: &str| Value::Text {
        text: s.into(),
        lang: None,
    };
    let e = one(&example, "call").expect("to run");
    assert_eq!((e.kind, e.zone.as_str()), (ExampleKind::Call, "+07:00"));
    let call = e.call.expect("the call");
    let who = [
        &call.actor,
        &call.approver,
        &call.reason,
        &call.task,
        &call.on_behalf_of,
    ];
    let who: Vec<&str> = who.into_iter().flatten().map(String::as_str).collect();
    assert_eq!(who, ["bot", "sari", "asked", "chat", "sari"]);
    assert_eq!(call.kind, "u/orders/approve");
    assert_eq!(call.valid.as_deref(), Some("2026-01-03"));
    let given = BTreeMap::from([
        ("note".to_owned(), Given::One(text("ok"))),
        ("tags".to_owned(), Given::Many(vec![text("a"), text("b")])),
    ]);
    let order = Called {
        id: Some("o1".into()),
        given,
        within: None,
        new: false,
        concept: None,
    };
    assert_eq!(
        call.entities,
        BTreeMap::from([("order".to_owned(), vec![order])])
    );
    let recorded = |property: &str, value, mark| RecordedFact {
        entity: "o1".into(),
        property: format!("u/orders/{property}"),
        value: Some(value),
        mark,
    };
    assert_eq!(
        call.result,
        Outcome::Recorded(vec![
            recorded("status", Value::Choice("u/orders/approved".into()), None),
            recorded("tags", text("a"), Some(Mark::Added)),
        ])
    );
}

/// A reader for whom an agent asks, with no workflow, is told whole; it is
/// for the runner to say as whom it reads.
#[test]
fn who_reads_and_for_whom() {
    let example = format!(
        r#"{{"form":"example","kind":"sees",{START},"reader":"bot","on_behalf_of":"eva","read_at":"2026-01-02",
            "questions":[{{"entity":"o1","T":"2026-01-02","R":"2026-01-02","result":{{"closed":"no_opening"}}}}]}}"#
    );
    let e = one(&example, "sees").expect("to run");
    let sees = e.sees.expect("who sees");
    assert_eq!(
        (sees.reader.as_str(), sees.on_behalf_of.as_deref()),
        ("bot", Some("eva"))
    );
    let closed = door_16::Closed::Why(ClosedWhy::NoOpening);
    assert_eq!(sees.questions[0].closed, Some(closed));
}

#[test]
fn a_module_not_of_the_set_is_no_empty_list() {
    let at = folder("other");
    let graph = start::open(&at).expect("a store");
    let text = orders(r#""Other":{"form":"concept"}"#);
    let compiled = door_44::compile(&graph, &[("u/orders", "v1")], &[&text]).expect("compiled");
    assert!(
        examples(&graph, &compiled.set, "u/orders")
            .expect("none")
            .is_empty()
    );
    let found = examples(&graph, &compiled.set, "u/order");
    assert!(matches!(found, Err(Error::NotOfTheSet(m)) if m == "u/order"));
    let _ = std::fs::remove_dir_all(&at);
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

/// How many of a group and a kind are to run, or not and why.
type Counted = BTreeMap<String, usize>;

fn count(graph: &ModelStore, group: &str, text: &str, others: &[&str], into: &mut Counted) {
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
    let found = examples(graph, &compiled.set, module).expect("the examples");
    let cards = json.get("content").and_then(Json::as_object);
    let mut written = 0;
    for (name, card) in cards.unwrap_or_default() {
        if card.get("form").and_then(Json::as_text) != Some("example") {
            continue;
        }
        written += 1;
        let kind = card.get("kind").and_then(Json::as_text).unwrap_or("?");
        let of = found.get(&format!("{module}/{name}"));
        let of = of.unwrap_or_else(|| panic!("{module}/{name} is left out without a word"));
        let how = match of {
            Ok(_) => "to run".to_owned(),
            // Which rule needs an operation is shown on the small examples.
            Err(why) => {
                let why = why.to_string();
                let short = why.split_once(", in `").map(|x| x.0.to_owned());
                short.unwrap_or(why)
            }
        };
        *into.entry(format!("{group} {kind}: {how}")).or_default() += 1;
    }
    assert_eq!(found.len(), written, "{module}");
}

#[test]
fn every_example_of_the_corpus_is_to_run_or_told_why_not() {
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
    let at = folder("corpus");
    let graph = start::open(&at).expect("a store");
    let mut found = Counted::new();
    for (case, texts) in &cases {
        let standard = case.starts_with("standard/");
        let group = if standard { "standard" } else { case.as_str() };
        for text in texts {
            // The document asked of is the last, and so the one taken.
            let beside = texts.iter().map(String::as_str).filter(|t| t != text);
            let library = library.iter().copied().filter(|_| standard);
            let others: Vec<&str> = library.chain(beside).collect();
            count(&graph, group, text, &others, &mut found);
        }
    }
    let _ = std::fs::remove_dir_all(&at);
    let table: Vec<String> = found
        .iter()
        .map(|(what, n)| format!("{n:4} {what}"))
        .collect();
    eprintln!("examples:\n{}", table.join("\n"));
    assert_eq!(table, EXPECTED);
}

/// By the group of documents and the kind; it changes with the locked
/// versions of the standard and the specification, and with what is built.
const EXPECTED: [&str; 31] = [
    "  26 standard accept: to run",
    "   1 standard compute: it is replaced",
    " 135 standard compute: to run",
    "  33 standard reject: to run",
    "   1 system compute: to run",
    "   1 system/mappings answer: built in a later stage: an example of the kind `answer`",
    "  21 system/mappings message_in: built in a later stage: an example of the kind `message_in`",
    "  11 system/mappings message_out: built in a later stage: an example of the kind `message_out`",
    "  16 system/reactions react: built in a later stage: an example of the kind `react`",
    "   5 system/read message_out: built in a later stage: an example of the kind `message_out`",
    "  28 system/read sees: to run",
    "   1 system/rules accept: built in a later stage: what it may need, the operation `length`",
    "   2 system/rules accept: to run",
    "   1 system/rules compute: built in a later stage: `descending` of the operation `fold`",
    "   1 system/rules compute: built in a later stage: the operation `atan`",
    "   1 system/rules compute: built in a later stage: the operation `contains`",
    "   1 system/rules compute: built in a later stage: the operation `cut`",
    "   1 system/rules compute: built in a later stage: the operation `exp`",
    "   2 system/rules compute: built in a later stage: the operation `filter`",
    "   4 system/rules compute: built in a later stage: the operation `iterate`",
    "   1 system/rules compute: built in a later stage: the operation `join`",
    "   1 system/rules compute: built in a later stage: the operation `length`",
    "   2 system/rules compute: built in a later stage: the operation `ln`",
    "   4 system/rules compute: built in a later stage: the operation `root`",
    "   2 system/rules compute: to run",
    "   1 system/rules reject: built in a later stage: what it may need, the operation `length`",
    "   2 system/rules reject: to run",
    "   1 system/system accept: built in a later stage: a kind of action whose facts are given as written, `demo/registry/merge_entities`",
    "  35 system/system call: to run",
    "  14 system/workflows agent: built in a later stage: an example of the kind `agent`",
    "   1 system/workflows sees: to run",
];
