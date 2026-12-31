//! Door 23: what each kind of action is given.

use model_store::door_23::{EntityIs, Kinds, Which, kinds};
use model_store::{door_44, start};

const DOCUMENT: &str = r#"{"module":"u/clinic","version":"v1",
    "forms":{"module":"1","concept":"1","property":"1","applies_to":"1","action_kind":"1"},
    "content":{
      "Ward":{"form":"concept"},
      "Bed":{"form":"concept"},
      "label":{"form":"property","type":{"type":"text"}},
      "tags":{"form":"property","type":{"type":"text","many":true}},
      "ward":{"form":"property","type":{"type":"reference","to":"Ward"}},
      "open_wards":{"form":"action_kind","label":{"en":"Open wards"},
        "entities":{"ward":{"concept":"Ward","is":"new","repeats":true},
          "bed":{"concept":"Bed","is":"existing_or_new","within":"ward","repeats":true}},
        "given":{"label":{"entity":"ward","property":"label","required":true},
          "tags":{"entity":"bed","property":"tags","many":true,"when_new":true}}},
      "mend":{"form":"action_kind","reason_required":true,
        "entities":{"it":{"which_concept":"any","is":"existing"}},
        "given":{"value":{"entity":"it","which_property":"any","mode":"correct","required":true}}}},
    "applies_to":{"Ward":{"label":{}},"Bed":{"tags":{},"ward":{}}}}"#;

fn of(document: &str) -> Kinds {
    let at = std::env::temp_dir().join(format!("uniti-kinds-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let graph = start::open(&at).expect("a store");
    let compiled = door_44::compile(&graph, &[("u/clinic", "v1")], &[document]);
    let compiled = compiled.expect("compiled");
    assert!(compiled.findings.is_empty(), "{:?}", compiled.findings);
    let found = kinds(&graph, &compiled.set).expect("the kinds");
    let _ = std::fs::remove_dir_all(&at);
    found
}

#[test]
fn each_kind_with_the_entities_and_the_parts_of_its_call() {
    let all = of(DOCUMENT);
    let open = &all.kinds["u/clinic/open_wards"];
    let (ward, bed) = (&open.entities["ward"], &open.entities["bed"]);
    assert_eq!(ward.concept.as_deref(), Some("u/clinic/Ward"));
    assert_eq!((ward.is, ward.repeats), (Some(EntityIs::New), true));
    // Which ward a bed is within is asked, for there may be many.
    assert_eq!(bed.within.as_deref(), Some("ward"));
    assert_eq!(bed.is, Some(EntityIs::ExistingOrNew));
    let (label, tags) = (&open.given["label"], &open.given["tags"]);
    assert_eq!(label.property.as_deref(), Some("u/clinic/label"));
    assert!(label.required && !label.many && !label.when_new && !label.repairs);
    assert!(tags.many && tags.when_new && !tags.required);
    assert!(!open.reason_required);
    let words = &all.words["u/clinic/open_wards"];
    assert_eq!(
        words.label.get("en").map(String::as_str),
        Some("Open wards")
    );

    let mend = &all.kinds["u/clinic/mend"];
    assert_eq!(mend.entities["it"].concept, None, "of any");
    let value = &mend.given["value"];
    assert_eq!((&value.property, value.which), (&None, Some(Which::Any)));
    assert!(value.repairs && mend.reason_required);

    // Within one that does not repeat, there is nothing to ask.
    let one = DOCUMENT.replace(r#""is":"new","repeats":true"#, r#""is":"new""#);
    let one = of(&one);
    assert_eq!(
        one.kinds["u/clinic/open_wards"].entities["bed"].within,
        None
    );
}
