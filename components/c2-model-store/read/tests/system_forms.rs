//! The system's forms of stage 1 — the kind of action, the read rule, and
//! their examples `call` and `sees`: a sound card is read with no finding,
//! and each fault is refused naming its check (the module text format,
//! "The checks of the format").

fn checks(text: &str) -> Vec<&'static str> {
    match model_store_read::read_text(text) {
        Ok((_, findings)) => findings.iter().map(|f| f.check).collect(),
        Err(e) => vec![e.check],
    }
}

const FORMS: &str = r#""forms":{"module":"1","concept":"1","property":"1","action_kind":"1","read_rule":"1","change_rule":"1","example":"1","formula":"1","computed":"1"}"#;

fn card(name: &str, body: &str) -> String {
    format!(r#"{{"module":"a/b","version":"v1",{FORMS},"content":{{"{name}":{body}}}}}"#)
}

const KIND: &str = r#"{"form":"action_kind","label":{"en":"Record an order"},
  "entities":{"order":{"concept":"Order","is":"new"},
              "line":{"concept":"Line","is":"new","repeats":true,"within":"order"}},
  "given":{"customer":{"entity":"order","property":"customer","required":true},
           "items":{"entity":"line","property":"item","required":true}},
  "fixed":{"order":{"status":{"value":{"choice":"draft"}},"by":{"value":{"call":"responsible"}}},
           "line":{"order":{"value":{"entity":"order"}}}}}"#;

const RULE: &str = r#"{"form":"read_rule","label":{"en":"A lead sees the salaries"},
  "applies_to":{"concept":"Employee","properties":["salary"]},
  "condition":{"op":"equal","a":{"op":"get","name":"lead","from":{"op":"this"}},"b":{"op":"reader"}}}"#;

const CHANGE: &str = r#"{"form":"change_rule","label":{"en":"Who changes a salary"},"message":{"en":"Only a lead."},
  "applies_to":{"concept":"Employee","properties":["salary"]},
  "condition":{"op":"equal","a":{"op":"get","name":"lead","from":{"op":"this"}},
               "b":{"op":"get","name":"actor","from":{"op":"this_action"}}}}"#;

const SETTINGS: &str = r#"{"form":"change_rule","applies_to":{"concept":"Shop","which_property":"setting"},
  "condition":{"op":"value","value":{"yes_no":true}}}"#;

const CALL: &str = r#"{"form":"example","kind":"call","title":"t",
  "call":{"action_kind":"set_members","recorded":"2026-10-12T09:00:00+07:00","actor":"eva","valid":"2026-10-12",
    "entities":{"team":[{"id":"support","given":{"members":[{"entity":"budi"},{"entity":"citra"}]}}]},
    "result":{"recorded":[{"entity":"support","property":"members","value":{"entity":"ana"},"ended":true},
                          {"entity":"support","property":"members","value":{"entity":"citra"},"added":true}]}}}"#;

const SEES: &str = r#"{"form":"example","kind":"sees","title":"t","reader":"fina","read_at":"2026-11-16",
  "questions":[{"entity":"dewi","property":"salary","T":"2026-11-16","R":"2026-11-16","result":{"closed_by":"directors_are_closed"}},
               {"entity":"dewi","T":"2026-11-16","R":"2026-11-16","result":{"visible":true}},
               {"entity":"ani","property":"salary","T":"2026-11-16","R":"2026-11-16","result":{"closed":"no_opening"}}]}"#;

#[test]
fn sound_cards_read_clean_and_write_back() {
    for (name, body) in [
        ("record_order", KIND),
        ("leads_see", RULE),
        ("who_changes", CHANGE),
        ("who_sets", SETTINGS),
        ("a_call", CALL),
        ("fina_sees", SEES),
    ] {
        let text = card(name, body);
        let (module, findings) = model_store_read::read_text(&text).expect("a document");
        assert!(findings.is_empty(), "{name}: {findings:?}");
        let doc = model_store_text::read_document(&text).expect("a document");
        assert_eq!(
            module.document_fingerprint(),
            doc.fingerprint(),
            "{name}: there and back"
        );
    }
}

#[test]
fn faults_are_refused() {
    let cases: Vec<(&str, String, &str)> = vec![
        ("given as written, with entities",
         card("merge", r#"{"form":"action_kind","as_written":true,"entities":{"a":{"concept":"A","is":"existing"}}}"#), "action_kind.5"),
        ("a part about an entity not declared",
         card("k", r#"{"form":"action_kind","entities":{"a":{"concept":"A","is":"new"}},"given":{"x":{"entity":"b","property":"x"}}}"#), "module.8"),
        ("an entity of a kind not on the list",
         card("k", r#"{"form":"action_kind","entities":{"a":{"concept":"A","is":"maybe"}}}"#), "module.8"),
        ("concept and which_concept together",
         card("k", r#"{"form":"action_kind","entities":{"a":{"concept":"A","which_concept":"any","is":"existing"}}}"#), "module.8"),
        ("a mode not on the list",
         card("k", r#"{"form":"action_kind","entities":{"a":{"concept":"A","is":"new"}},"given":{"x":{"entity":"a","property":"x","mode":"replace"}}}"#), "module.8"),
        ("a fixed fact that is a concept",
         card("k", r#"{"form":"action_kind","entities":{"a":{"concept":"A","is":"new"}},"fixed":{"a":{"x":{"value":{"concept":"A"}}}}}"#), "module.8"),
        ("reason_required written as false",
         card("k", r#"{"form":"action_kind","reason_required":false}"#), "module.5"),
        ("what a rule applies to as one text with a dot",
         card("r", r#"{"form":"read_rule","applies_to":"Employee.salary","condition":{"op":"value","value":{"yes_no":true}}}"#), "read_rule.1"),
        ("a concept written with a dot",
         card("r", r#"{"form":"read_rule","applies_to":{"concept":"Employee.salary"},"condition":{"op":"value","value":{"yes_no":true}}}"#), "read_rule.1"),
        ("a list of properties with no member",
         card("r", r#"{"form":"read_rule","applies_to":{"concept":"Employee","properties":[]},"condition":{"op":"value","value":{"yes_no":true}}}"#), "read_rule.1"),
        ("a property named twice",
         card("r", r#"{"form":"read_rule","applies_to":{"concept":"Employee","properties":["salary","salary"]},"condition":{"op":"value","value":{"yes_no":true}}}"#), "read_rule.1"),
        ("a condition written as text",
         card("r", r#"{"form":"read_rule","applies_to":{"concept":"Employee"},"condition":"this.lead = reader"}"#), "read_rule.2"),
        ("a list of readers on the card",
         card("r", r#"{"form":"read_rule","applies_to":{"concept":"Employee"},"readers":["fina"],"condition":{"op":"value","value":{"yes_no":true}}}"#), "read_rule.3"),
        ("closes written as false",
         card("r", r#"{"form":"read_rule","applies_to":{"concept":"Employee"},"closes":false,"condition":{"op":"value","value":{"yes_no":true}}}"#), "module.5"),
        ("a change rule for one text",
         card("r", r#"{"form":"change_rule","applies_to":"Employee.salary","condition":{"op":"value","value":{"yes_no":true}}}"#), "change_rule.1"),
        ("a change rule for no property",
         card("r", r#"{"form":"change_rule","applies_to":{"concept":"Employee","properties":[]}}"#), "change_rule.1"),
        ("a change rule that names properties, and every setting",
         card("r", r#"{"form":"change_rule","applies_to":{"concept":"Employee","properties":["salary"],"which_property":"setting"}}"#), "change_rule.1"),
        ("a change rule for any property",
         card("r", r#"{"form":"change_rule","applies_to":{"concept":"Employee","which_property":"any"}}"#), "module.8"),
        ("a condition of a change rule written as text",
         card("r", r#"{"form":"change_rule","condition":"this.lead = actor"}"#), "change_rule.2"),
        ("a change rule that reads before the action twice",
         card("r", r#"{"form":"change_rule","condition":{"op":"call","name":"before_action","args":[{"op":"value","value":{"yes_no":true}}]}}"#), "change_rule.3"),
        ("a reader in a change rule",
         card("r", r#"{"form":"change_rule","condition":{"op":"equal","a":{"op":"reader"},"b":{"op":"this"}}}"#), "formula.5"),
        ("the reader in a computed property",
         card("c", r#"{"form":"computed","concept":"Employee","formula":{"op":"reader"}}"#), "formula.5"),
        ("an example `sees` with an action",
         card("e", r#"{"form":"example","kind":"sees","reader":"fina","read_at":"2026-11-16","action":{"actor":"x"}}"#), "example.2"),
        ("a question of an example `sees` with arguments",
         card("e", r#"{"form":"example","kind":"sees","reader":"fina","read_at":"2026-11-16","questions":[{"entity":"x","args":[],"T":"2026-11-16","R":"2026-11-16","result":{"visible":true}}]}"#), "example.2"),
        ("a reader in an example `call`",
         card("e", r#"{"form":"example","kind":"call","reader":"fina","call":{"action_kind":"k"}}"#), "example.2"),
        ("an answer `visible` to a call",
         card("e", r#"{"form":"example","kind":"call","call":{"action_kind":"k","result":{"visible":true}}}"#), "example.2"),
        ("a closed answer with no reason",
         card("e", r#"{"form":"example","kind":"sees","reader":"fina","read_at":"2026-11-16","questions":[{"entity":"x","T":"2026-11-16","R":"2026-11-16","result":{"closed":true}}]}"#), "module.8"),
        ("a reason not on the list",
         card("e", r#"{"form":"example","kind":"sees","reader":"fina","read_at":"2026-11-16","questions":[{"entity":"x","T":"2026-11-16","R":"2026-11-16","result":{"closed":"secret"}}]}"#), "module.8"),
        ("visible and closed at once",
         card("e", r#"{"form":"example","kind":"sees","reader":"fina","read_at":"2026-11-16","questions":[{"entity":"x","T":"2026-11-16","R":"2026-11-16","result":{"visible":true,"closed":"no_opening"}}]}"#), "module.8"),
        ("a fact recorded with two marks",
         card("e", r#"{"form":"example","kind":"call","call":{"action_kind":"k","result":{"recorded":[{"entity":"x","property":"p","ended":true,"added":true}]}}}"#), "module.8"),
        ("a kind of action not stated",
         r#"{"module":"a/b","version":"v1","forms":{"module":"1"},"content":{"k":{"form":"action_kind"}}}"#.into(), "module.3"),
        ("an example `sees` with no read rule stated",
         r#"{"module":"a/b","version":"v1","forms":{"module":"1","example":"1"},"content":{"e":{"form":"example","kind":"sees"}}}"#.into(), "module.3"),
    ];
    let mut wrong = Vec::new();
    for (what, text, expected) in &cases {
        let found = checks(text);
        if !found.contains(expected) {
            wrong.push(format!("{what}: expected {expected}, found {found:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
