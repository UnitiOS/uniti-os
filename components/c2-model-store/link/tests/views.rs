//! The views of a set, as far as slice 2 of stage 1 (B-6): a list of a
//! concept, its columns properties that apply; everything else refused,
//! naming its check — never guessed, never passed over.

use model_store_ir::Module;

fn module(text: &str) -> Module {
    let (m, findings) = model_store_read::read_text(text).expect("a document");
    assert!(findings.is_empty(), "{findings:?}");
    m
}

const SALES: &str = r#"{"module":"u/sales","version":"v1",
    "forms":{"module":"1","concept":"1","property":"1","applies_to":"1"},
    "content":{
      "Order":{"form":"concept"},
      "Line":{"form":"concept"},
      "note":{"form":"property","type":{"type":"text"}},
      "quantity":{"form":"property","type":{"type":"number","direction":"increase"}}},
    "applies_to":{"Order":{"note":{}},"Line":{"quantity":{}}}}"#;

fn views(content: &str) -> Module {
    module(&format!(
        r#"{{"module":"o/views","version":"v1","uses":{{"u/sales":"v1"}},
        "forms":{{"module":"1","view":"1"}},
        "content":{{{content}}}}}"#
    ))
}

fn linked(m: &Module) -> model_store_link::Set {
    let sales = module(SALES);
    model_store_link::link(&[("o/views", "v1")], &[&sales, m])
}

fn checks(m: &Module) -> Vec<&'static str> {
    linked(m).findings.iter().map(|f| f.check).collect()
}

#[test]
fn a_list_of_a_concept_links() {
    let m = views(
        r#""orders":{"form":"view","pattern":"list","label":{"en":"Orders"},
            "subject":{"concept":"Order"},
            "regions":{"columns":[{"property":"note","name":"remark","label":{"en":"Remark"}}]}}"#,
    );
    let set = linked(&m);
    assert!(set.findings.is_empty(), "{:?}", set.findings);
    let model_store_link::ViewBody::List { concept, columns } = &set.views["o/views/orders"].body;
    assert_eq!(concept, "u/sales/Order");
    assert_eq!(columns[0].name, "remark");
    assert_eq!(columns[0].property, "u/sales/note");
}

#[test]
fn what_a_view_may_not_say_is_refused() {
    let list = |regions: &str| {
        views(&format!(
            r#""v":{{"form":"view","pattern":"list","subject":{{"concept":"Order"}},"regions":{regions}}}"#
        ))
    };
    // A property that does not apply to the concept, or does not exist.
    assert_eq!(
        checks(&list(r#"{"columns":[{"property":"quantity"}]}"#)),
        ["view.3"]
    );
    assert_eq!(
        checks(&list(r#"{"columns":[{"property":"colour"}]}"#)),
        ["view.3"]
    );
    // A region of another pattern; two parts of one name.
    assert_eq!(checks(&list(r#"{"head":[]}"#)), ["view.1"]);
    assert_eq!(
        checks(&list(
            r#"{"columns":[{"property":"note"},{"property":"note"}]}"#
        )),
        ["view.9"]
    );
    // Words as one text, never by language.
    assert_eq!(
        checks(&list(r#"{"columns":[{"property":"note","label":"Note"}]}"#)),
        ["view.12"]
    );
    // What this build does not read: refused, never passed over.
    assert_eq!(
        checks(&list(r#"{"columns":[{"path":["note"]}]}"#)),
        ["module.4"]
    );
    assert_eq!(checks(&list(r#"{"row_actions":[]}"#)), ["module.4"]);
    let board = views(r#""b":{"form":"view","pattern":"board","subject":{"concept":"Order"}}"#);
    assert_eq!(checks(&board), ["module.4"]);
    let unknown = views(r#""b":{"form":"view","pattern":"gallery","subject":{"concept":"Order"}}"#);
    assert_eq!(checks(&unknown), ["view.1"]);
}

/// What a view says and this build cannot carry out is told to its author.
#[test]
fn nothing_written_in_a_view_is_passed_over() {
    let with = |subject: &str, more: &str| {
        checks(&views(&format!(
            r#""v":{{"form":"view","pattern":"list","subject":{subject}{more}}}"#
        )))
    };
    let order = r#"{"concept":"Order"}"#;
    for subject in [
        r#"{"concept":"Order","with":{"of":{"op":"reader"}}}"#,
        r#"{"concept":"Order","filter":"open"}"#,
    ] {
        assert_eq!(with(subject, ""), ["module.8"], "{subject}");
    }
    for (more, check) in [
        (r#","regions":[{"property":"note"}]"#, "module.8"),
        (r#","regions":"columns""#, "module.8"),
        (r#","definition":"Orders""#, "view.12"),
        (r#","note":"Orders""#, "module.8"),
        (r#","note":{"en":"Orders"}"#, "module.8"),
        (r#","label":{"en_GB":"Orders"}"#, "VALUE-11"),
        (r#","help":{"en":"Orders"}"#, "module.4"),
    ] {
        assert_eq!(with(order, more), [check], "{more}");
    }
    let whole = r#","definition":{"en":"Orders"},"note":{"en":["All of them"]}"#;
    assert!(with(order, whole).is_empty());
}

#[test]
fn a_view_module_holds_no_logic() {
    let m = module(
        r#"{"module":"o/views","version":"v1","uses":{"u/sales":"v1"},
        "forms":{"module":"1","view":"1","concept":"1"},
        "content":{"Extra":{"form":"concept"},
          "v":{"form":"view","pattern":"list","subject":{"concept":"Order"},"regions":{}}}}"#,
    );
    assert_eq!(checks(&m), ["module.7"]);
}
