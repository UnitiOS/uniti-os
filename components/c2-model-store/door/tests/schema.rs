//! Door 22: what there is to read of an entity of each concept, and with
//! what words.

use model_store::door_22::{Schema, TypeKind, schema};
use model_store::{door_44, start};

const DOCUMENT: &str = r#"{"module":"u/clinic","version":"v1",
    "forms":{"module":"1","concept":"1","property":"1","applies_to":"1","title":"1",
      "choice_list":"1","formula":"1","computed":"1"},
    "content":{
      "Party":{"form":"concept","label":{"en":"Party"},"definition":{"en":"Who takes part."}},
      "Patient":{"form":"concept","parent":"Party","title":"number"},
      "Visit":{"form":"concept"},
      "number":{"form":"property","personal":true,"searchable":true,"type":{"type":"text"}},
      "ward":{"form":"property","personal":false,"type":{"type":"choice","to":"Ward"}},
      "Ward":{"form":"choice_list","kind":"open","choices":["south","north"],"label":{"en":"Ward"}},
      "patient":{"form":"property","personal":false,"type":{"type":"reference","to":"Patient"}},
      "payers":{"form":"property","personal":false,"type":{"type":"reference","to":"Party","many":true}},
      "again":{"form":"computed","concept":"Party","personal":true,"result":{"type":"text"},
        "formula":{"op":"value","value":{"text":"x"}}},
      "beside":{"form":"computed","concept":"Visit","personal":false,"parameters":["other"],
        "result":{"type":"yes_no"},"formula":{"op":"value","value":{"yes_no":true}}}},
    "applies_to":{"Patient":{"number":{"required":true}},"Visit":{"patient":{},"payers":{},"ward":{}}}}"#;

/// Of another owner, it adds to what is there.
const MORE: &str = r#"{"module":"v/more","version":"v1","uses":{"u/clinic":"v1"},
    "forms":{"module":"1","choice":"1","property":"1","applies_to":"1"},
    "content":{
      "east":{"form":"choice","list":"Ward","label":{"en":"East"}},
      "bed":{"form":"property","personal":false,"type":{"type":"text"}}},
    "applies_to":{"Visit":{"bed":{}}}}"#;

fn of(name: &str, roots: &[(&str, &str)], drafts: &[&str]) -> Schema {
    let at = std::env::temp_dir().join(format!("uniti-schema-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let graph = start::open(&at).expect("a store");
    let compiled = door_44::compile(&graph, roots, drafts).expect("compiled");
    assert!(compiled.findings.is_empty(), "{:?}", compiled.findings);
    let found = schema(&graph, &compiled.set).expect("the schema");
    assert_eq!(found.set, compiled.set);
    let _ = std::fs::remove_dir_all(&at);
    found
}

#[test]
fn each_concept_with_what_it_is_read_with_and_what_refers_to_it() {
    let s = of("own", &[("v/more", "v1")], &[DOCUMENT, MORE]);
    let short = |a: &String| a.replace("u/clinic/", "");
    let read = |concept: &str| {
        let of = &s.concepts[&format!("u/clinic/{concept}")].properties;
        of.iter().map(|(p, r)| (short(p), *r)).collect::<Vec<_>>()
    };
    let is = |p: &str, required| (p.to_owned(), required);
    // Its parent's too; one with a parameter is no part of a reading.
    assert_eq!(read("Patient"), [is("again", false), is("number", true)]);
    assert_eq!(read("Party"), [is("again", false)]);
    let visit = [
        is("patient", false),
        is("payers", false),
        is("ward", false),
        is("v/more/bed", false),
    ];
    assert_eq!(read("Visit"), visit);
    assert!(!s.properties.contains_key("u/clinic/beside"));

    // What may point to a party may point to a patient, never the other way.
    let referring = |concept: &str| {
        let of = &s.concepts[&format!("u/clinic/{concept}")].referring;
        of.iter().map(short).collect::<Vec<_>>()
    };
    assert_eq!(referring("Patient"), ["patient", "payers"]);
    assert_eq!(referring("Party"), ["payers"]);
    assert!(referring("Visit").is_empty());

    let patient = &s.concepts["u/clinic/Patient"];
    assert_eq!(patient.above, ["u/clinic/Patient", "u/clinic/Party"]);
    assert_eq!(patient.title.as_deref(), Some("u/clinic/number"));

    let property = |p: &str| &s.properties[&format!("u/clinic/{p}")];
    let number = property("number");
    assert!(number.searchable && !number.computed && number.personal == Some(true));
    assert!(property("again").computed);
    let kind = |p: &str| property(p).of.as_ref().map(|t| (t.kind, t.many));
    assert_eq!(kind("payers"), Some((TypeKind::Reference, true)));
    let wards: Vec<_> = property("ward").choices.iter().map(short).collect();
    assert_eq!(wards, ["south", "north", "v/more/east"], "in their order");

    // A choice written in its list alone has no words of its own; its list has.
    let label = |a: &str| s.words.get(a)?.label.get("en").map(String::as_str);
    assert_eq!(label("u/clinic/Party"), Some("Party"));
    assert_eq!(label("u/clinic/Ward"), Some("Ward"));
    assert_eq!(label("v/more/east"), Some("East"));
    assert_eq!(label("u/clinic/north"), None);
}
