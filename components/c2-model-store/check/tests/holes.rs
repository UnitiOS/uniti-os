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
