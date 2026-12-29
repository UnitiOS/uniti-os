//! Door 33: which rules are made of a property, also where the part that
//! reads it is not built — what is closed to an agent hangs on it (F-66).

use std::collections::BTreeSet;

use model_store::{door_33, door_44, start};

const PAY: &str = r#"{"module":"u/pay","version":"v1",
    "forms":{"module":"1","concept":"1","property":"1","applies_to":"1","formula":"1","computed":"1",
      "clauses":"1","text_operations":"1","order_and_filter":"1"},
    "content":{
      "Team":{"form":"concept"},
      "size":{"form":"property","personal":false,"type":{"type":"number","direction":"increase"}},
      "pay":{"form":"property","personal":true,"type":{"type":"number","direction":"increase"}},
      "secret":{"form":"property","personal":true,"type":{"type":"text"}},
      "of_size":{"form":"computed","concept":"Team","personal":false,"result":{"type":"number","direction":"increase"},
        "formula":{"op":"get","from":{"op":"this"},"name":"size"}},
      "as_long":{"form":"computed","concept":"Team","personal":false,"result":{"type":"number","direction":"increase"},
        "formula":{"op":"call","name":"length","args":[{"op":"get","from":{"op":"this"},"name":"secret"}]}},
      "through":{"form":"computed","concept":"Team","personal":false,"result":{"type":"number","direction":"increase"},
        "formula":{"op":"get","from":{"op":"this"},"name":"as_long"}},
      "together":{"form":"computed","concept":"Team","personal":false,"result":{"type":"number","direction":"increase"},
        "formula":{"op":"call","name":"fold","args":[{"op":"call","name":"all","args":[{"op":"name","name":"Team"}]}],
          "named":{"descending":{"op":"value","value":{"yes_no":true}},
            "order_by":{"bind":["x"],"body":{"op":"get","from":{"op":"name","name":"x"},"name":"size"}},
            "initial":{"op":"value","value":{"number":"0"}},
            "step":{"bind":["s","x"],"body":{"op":"add","a":{"op":"name","name":"s"},
              "b":{"op":"get","from":{"op":"name","name":"x"},"name":"pay"}}}}}},
      "well_paid":{"form":"computed","concept":"Team","personal":false,"result":{"type":"number","direction":"increase"},
        "formula":{"op":"call","name":"count","args":[{"op":"call","name":"filter","args":[
          {"op":"call","name":"all","args":[{"op":"name","name":"Team"}]},
          {"bind":["x"],"body":{"op":"at_least","a":{"op":"get","from":{"op":"name","name":"x"},"name":"pay"},
            "b":{"op":"value","value":{"number":"3"}}}}]}]}}},
    "applies_to":{"Team":{"size":{},"pay":{},"secret":{}}}}"#;

#[test]
fn a_part_not_built_is_still_what_a_value_is_made_of() {
    let at = std::env::temp_dir().join(format!("uniti-using-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let graph = start::open(&at).expect("a store");
    let compiled = door_44::compile(&graph, &[("u/pay", "v1")], &[PAY]).expect("compiled");
    assert!(compiled.findings.is_empty(), "{:?}", compiled.findings);
    let using = |properties: &[&str]| {
        let of: BTreeSet<_> = properties.iter().map(|p| format!("u/pay/{p}")).collect();
        let found = door_33::using(&graph, &compiled.set, &of).expect("the rules");
        let names = found.iter().map(|a| a.replace("u/pay/", ""));
        names.collect::<Vec<_>>()
    };
    assert_eq!(using(&["secret"]), ["as_long", "through"]);
    assert_eq!(using(&["pay"]), ["together", "well_paid"]);
    assert_eq!(using(&["size"]), ["of_size", "together"]);
    let _ = std::fs::remove_dir_all(&at);
}

/// A draft whose operations each lack a part, one within another, is compiled
/// once through: not twice at every level, which here is a day's work.
#[test]
fn parts_lacking_within_one_another_are_gone_through_once() {
    let at = std::env::temp_dir().join(format!("uniti-nested-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let graph = start::open(&at).expect("a store");
    let size = r#"{"op":"get","from":{"op":"this"},"name":"size"}"#;
    let deep = (0..40).fold(size.to_owned(), |within, _| {
        format!(r#"{{"op":"call","name":"floor_multiple","args":[{within}]}}"#)
    });
    let text = PAY.replacen(size, &deep, 1);
    assert_ne!(text, PAY);
    let since = std::time::Instant::now();
    let compiled = door_44::compile(&graph, &[("u/pay", "v1")], &[&text]).expect("compiled");
    assert!(since.elapsed().as_secs() < 10, "{:?}", since.elapsed());
    let of = ["u/pay/size".to_owned()].into();
    let using = door_33::using(&graph, &compiled.set, &of).expect("the rules");
    assert!(using.contains("u/pay/of_size"), "{using:?}");
    let _ = std::fs::remove_dir_all(&at);
}
