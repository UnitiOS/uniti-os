//! Door 48 on a small example: a child is named by its parent's title,
//! unless its card names its own (D-289).

use model_store::{door_44, door_48, start};

const DOCUMENT: &str = r#"{"module":"u/clinic","version":"v1",
    "forms":{"module":"1","concept":"1","property":"1","applies_to":"1","title":"1"},
    "content":{
      "Patient":{"form":"concept","title":"number"},
      "Child":{"form":"concept","parent":"Patient"},
      "Newborn":{"form":"concept","parent":"Child","title":"band"},
      "Room":{"form":"concept"},
      "number":{"form":"property","type":{"type":"text"}},
      "band":{"form":"property","type":{"type":"text"}}},
    "applies_to":{"Patient":{"number":{}},"Newborn":{"band":{}}}}"#;

#[test]
fn a_child_takes_its_parents_title() {
    let at = std::env::temp_dir().join(format!("uniti-base-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let graph = start::open(&at).expect("a store");
    let compiled = door_44::compile(&graph, &[("u/clinic", "v1")], &[DOCUMENT]);
    let compiled = compiled.expect("compiled");
    assert!(compiled.findings.is_empty(), "{:?}", compiled.findings);
    let base = door_48::base(&graph, &compiled.set).expect("the structure");
    let title = |concept: &str| base.concepts[&format!("u/clinic/{concept}")].title.clone();
    assert_eq!(title("Patient").as_deref(), Some("u/clinic/number"));
    assert_eq!(title("Child").as_deref(), Some("u/clinic/number"));
    assert_eq!(title("Newborn").as_deref(), Some("u/clinic/band"));
    assert_eq!(title("Room"), None);
}
