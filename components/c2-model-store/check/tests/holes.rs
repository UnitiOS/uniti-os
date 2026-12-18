//! A half-done draft: every hole reported at once, each with its rule.

#[test]
fn every_hole_at_once() {
    let draft = r#"{"module":"a/b","version":"draft",
        "forms":{"module":"1","concept":"1","computed":"1","formula":"1","choice_list":"1"},
        "content":{
          "Order":{"form":"concept","label":{"en":"Order"}},
          "total":{"form":"computed","concept":"Order",
                   "formula":{"op":"call","name":"sum","args":[]}},
          "Status":{"form":"choice_list","label":{"en":"Status"},"definition":{"en":"…"}}}}"#;
    let (module, findings) = model_store_read::read_text(draft).expect("a document");
    assert!(
        findings.is_empty(),
        "a half-done draft is well formed: {findings:?}"
    );
    let lacks = model_store_check::complete(&module);
    let found: Vec<(&str, &str)> = lacks
        .iter()
        .map(|f| (f.check, f.message.as_str()))
        .collect();
    for expected in [
        ("CONCEPT-1", "the definition is missing"),
        ("CONCEPT-1", "what it includes is missing"),
        ("CALC-4", "the label is missing"),
        ("CALC-4", "open or closed is missing"),
        ("CALC-4", "the value type of the result is missing"),
        (
            "NOTATION-15",
            "the call of \"sum\" lacks an argument its form requires",
        ),
        ("VALUE-12", "open, closed, or a code list is missing"),
    ] {
        assert!(found.contains(&expected), "{expected:?} not in {found:?}");
    }
}

fn lacks(content: &str) -> Vec<(&'static str, String)> {
    let text = format!(
        r#"{{"module":"a/b","version":"v1","forms":{{"module":"1","example":"1","concept":"1","reaction":"1"}},"content":{{{content}}}}}"#
    );
    let (module, findings) = model_store_read::read_text(&text).expect("a document");
    assert!(findings.is_empty(), "{findings:?}");
    let found = model_store_check::complete(&module);
    found.into_iter().map(|f| (f.check, f.message)).collect()
}

/// The parts of an example, by its kind (`form/08` §2.2).
#[test]
fn an_example_holds_the_parts_of_its_kind() {
    let sound = r#""e":{"form":"example","kind":"accept","title":"t","explanation":"x",
        "facts":{"recorded":"2026-10-01","rows":[{"label":"a","entity":"e","property":"p","value":{"text":"v"},"valid":"2026-10-01"}]},
        "action":{"recorded":"2026-10-02","facts":[],"result":{"accepted":true}}}"#;
    assert_eq!(lacks(sound), []);
    for (from, to, check, message) in [
        (r#""title":"t","#, "", "PROOF-2", "the title is missing"),
        (
            r#""result":{"accepted":true}"#,
            r#""result":{"rejected_by":"c"}"#,
            "PROOF-4",
            "the result of the action, `accepted`, is missing",
        ),
        (
            r#","valid":"2026-10-01"}"#,
            "}",
            "PROOF-10",
            "the valid time of a is missing",
        ),
        (
            r#""recorded":"2026-10-01","#,
            "",
            "PROOF-10",
            "the recorded time of a is missing",
        ),
        (
            r#""value":{"text":"v"}"#,
            r#""kind":"ending""#,
            "FACT-9",
            "the target of a is missing",
        ),
        (
            r#""title""#,
            r#""status":"replaced","title""#,
            "PROOF-20",
            "the reason it is replaced is missing",
        ),
    ] {
        let found = lacks(&sound.replace(from, to));
        assert_eq!(found, [(check, message.to_string())], "{from}");
    }
    let asks = r#""e":{"form":"example","kind":"compute","title":"t","explanation":"x","facts":{"as_in":"f"},
        "questions":[{"entity":"e","property":"p","T":"2026-10-01","R":"2026-10-01","result":{"empty":true}}]}"#;
    assert_eq!(lacks(asks), []);
    let found = lacks(&asks.replace(r#""R":"2026-10-01","#, ""));
    assert_eq!(found, [("PROOF-3", "R of question 1 is missing".into())]);
}

/// Nothing has read such a card yet: never said to be complete.
#[test]
fn a_card_of_a_later_stage_is_not_complete() {
    let found = lacks(r#""r":{"form":"reaction","anything":"at all"}"#);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0, "module.4");
}

/// A label in no language, and lists with no member, are none.
#[test]
fn an_empty_part_is_a_missing_one() {
    let found = lacks(
        r#""C":{"form":"concept","label":{},"definition":{"en":"d"},"includes":{"en":[]},"excludes":{"en":["x"]}}"#,
    );
    let of: Vec<&str> = found.iter().map(|(_, m)| m.as_str()).collect();
    assert_eq!(of, ["the label is missing", "what it includes is missing"]);
}
