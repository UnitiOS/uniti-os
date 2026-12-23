//! The system's forms of stage 1, linked: a kind of action and a read rule
//! name what exists and applies; each fault is refused naming its check.

use model_store_ir::{FixedValue, Module, Value};

fn module(text: &str) -> Module {
    let (m, findings) = model_store_read::read_text(text).expect("a document");
    assert!(findings.is_empty(), "{findings:?}");
    m
}

const SALES: &str = r#"{"module":"u/sales","version":"v1",
        "forms":{"module":"1","concept":"1","property":"1","choice_list":"1","applies_to":"1","setting":"1","computed":"1","formula":"1"},
        "content":{
          "Order":{"form":"concept"},
          "Line":{"form":"concept"},
          "Party":{"form":"concept"},
          "Person":{"form":"concept","parent":"Party"},
          "Status":{"form":"choice_list","kind":"closed","choices":["draft","approved"]},
          "status":{"form":"property","type":{"type":"choice","to":"Status"}},
          "customer":{"form":"property","type":{"type":"reference","to":"Party"}},
          "approved_by":{"form":"property","type":{"type":"reference","to":"Person"}},
          "order":{"form":"property","type":{"type":"reference","to":"Order"}},
          "quantity":{"form":"property","type":{"type":"number","direction":"increase"}},
          "tags":{"form":"property","type":{"type":"text","many":true}},
          "note":{"form":"property","type":{"type":"text"}},
          "birth_date":{"form":"property","type":{"type":"date"}},
          "limit":{"form":"property","type":{"type":"number","quantity":{"money":"1"},"direction":"increase"},
                   "setting":true,"default":{"number":"5","unit":{"IDR":"1"}}},
          "moved":{"form":"property","type":{"type":"number","direction":"no_direction"}},
          "size":{"form":"computed","concept":"Order","open":false,"result":{"type":"number","direction":"position"},
                  "formula":{"op":"value","value":{"number":"5"}}},
          "salary":{"form":"property","type":{"type":"number","direction":"increase"}}},
        "applies_to":{"Order":{"status":{},"customer":{},"approved_by":{},"tags":{},"note":{}},
                      "Line":{"order":{},"quantity":{},"moved":{}},
                      "Person":{"birth_date":{},"salary":{}},
                      "Party":{"limit":{}}}}"#;

/// The vocabulary, owned by `u/sales`.
fn sales() -> Module {
    module(SALES)
}

fn kinds(kinds: &str) -> Module {
    module(&format!(
        r#"{{"module":"o/work","version":"v1","uses":{{"u/sales":"v1"}},
        "forms":{{"module":"1","action_kind":"1","read_rule":"1","change_rule":"1","formula":"1"}},
        "content":{{{kinds}}}}}"#
    ))
}

fn checks(m: &Module) -> Vec<&'static str> {
    let sales = sales();
    model_store_link::link(&[("o/work", "v1")], &[&sales, m])
        .findings
        .iter()
        .map(|f| f.check)
        .collect()
}

#[test]
fn a_sound_kind_and_rule_link() {
    let m = kinds(
        r#""record_order":{"form":"action_kind",
            "entities":{"order":{"concept":"Order","is":"new"},
                        "line":{"concept":"Line","is":"new","repeats":true,"within":"order"}},
            "given":{"customer":{"entity":"order","property":"customer","required":true},
                     "quantity":{"entity":"line","property":"quantity","required":true},
                     "tags":{"entity":"order","property":"tags","many":true},
                     "tag":{"entity":"order","property":"tags","mode":"add"}},
            "fixed":{"order":{"status":{"value":{"choice":"draft"}},"approved_by":{"value":{"call":"responsible"}}},
                     "line":{"order":{"value":{"entity":"order"}}}}},
          "register_party":{"form":"action_kind",
            "entities":{"party":{"concept":"Party","is":"new","narrower":true}},
            "given":{"birth_date":{"entity":"party","property":"birth_date"}}},
          "leads_see_salaries":{"form":"read_rule","applies_to":{"concept":"Person","properties":["salary"]},
            "condition":{"op":"equal","a":{"op":"this"},"b":{"op":"reader"}}}"#,
    );
    let sales = sales();
    let set = model_store_link::link(&[("o/work", "v1")], &[&sales, &m]);
    assert!(set.findings.is_empty(), "{:?}", set.findings);
    let k = &set.action_kinds["o/work/record_order"];
    assert_eq!(
        k.entities["order"].concept.as_deref(),
        Some("u/sales/Order")
    );
    assert_eq!(
        k.given["customer"].property.as_deref(),
        Some("u/sales/customer")
    );
    assert_eq!(
        k.fixed["order"]["u/sales/status"].value,
        Some(FixedValue::Value(Value::Choice("u/sales/draft".into())))
    );
    let r = &set.read_rules["o/work/leads_see_salaries"];
    assert_eq!(r.concept.as_deref(), Some("u/sales/Person"));
    assert_eq!(
        r.properties.as_deref(),
        Some(&["u/sales/salary".to_string()][..])
    );
}

#[test]
fn each_fault_is_refused() {
    let cases: Vec<(&str, &str, &str)> = vec![
        (
            "an entity of a concept that does not exist",
            r#""k":{"form":"action_kind","entities":{"a":{"concept":"Nothing","is":"new"}}}"#,
            "action_kind.1",
        ),
        (
            "a fixed fact of a property that does not apply",
            r#""k":{"form":"action_kind","entities":{"l":{"concept":"Line","is":"new"}},"fixed":{"l":{"status":{"value":{"choice":"draft"}}}}}"#,
            "action_kind.1",
        ),
        (
            "a choice not in the effective list",
            r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"existing"}},"fixed":{"o":{"customer":{"value":{"choice":"draft"}}}}}"#,
            "action_kind.2",
        ),
        (
            "an entity of another concept given to a reference",
            r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"new"},"l":{"concept":"Line","is":"new"}},"fixed":{"l":{"order":{"value":{"entity":"l"}}}}}"#,
            "action_kind.2",
        ),
        (
            "a text fixed on a number",
            r#""k":{"form":"action_kind","entities":{"l":{"concept":"Line","is":"new"}},"fixed":{"l":{"quantity":{"value":{"text":"five"}}}}}"#,
            "action_kind.2",
        ),
        (
            "a part given that does not apply",
            r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"new"}},"given":{"q":{"entity":"o","property":"quantity"}}}"#,
            "action_kind.3",
        ),
        (
            "a part of a property that does not exist",
            r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"new"}},"given":{"q":{"entity":"o","property":"colour"}}}"#,
            "action_kind.3",
        ),
        (
            "add on a property with one value",
            r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"existing"}},"given":{"n":{"entity":"o","property":"note","mode":"add"}}}"#,
            "action_kind.6",
        ),
        (
            "correct on a property with many values",
            r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"existing"}},"given":{"t":{"entity":"o","property":"tags","mode":"correct"}}}"#,
            "action_kind.6",
        ),
        (
            "set on many values without many",
            r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"existing"}},"given":{"t":{"entity":"o","property":"tags"}}}"#,
            "action_kind.6",
        ),
        (
            "a read rule for a concept that does not exist",
            r#""r":{"form":"read_rule","applies_to":{"concept":"Nothing"},"condition":{"op":"value","value":{"yes_no":true}}}"#,
            "read_rule.4",
        ),
        (
            "a read rule naming a property that does not exist",
            r#""r":{"form":"read_rule","applies_to":{"concept":"Person","properties":["wage"]},"condition":{"op":"value","value":{"yes_no":true}}}"#,
            "read_rule.4",
        ),
        (
            "a change rule for a concept that does not exist",
            r#""r":{"form":"change_rule","applies_to":{"concept":"Nothing","properties":["salary"]}}"#,
            "change_rule.4",
        ),
        (
            "a change rule naming a property that does not exist",
            r#""r":{"form":"change_rule","applies_to":{"concept":"Person","properties":["wage"]}}"#,
            "change_rule.4",
        ),
        (
            "a change rule for a property of another concept",
            r#""r":{"form":"change_rule","applies_to":{"concept":"Person","properties":["quantity"]}}"#,
            "change_rule.4",
        ),
        (
            "a change rule for what is computed",
            r#""r":{"form":"change_rule","applies_to":{"concept":"Order","properties":["size"]}}"#,
            "CALC-5",
        ),
        (
            "a change rule that gives no yes or no",
            r#""r":{"form":"change_rule","applies_to":{"concept":"Person","properties":["salary"]},"condition":{"op":"this"}}"#,
            "change_rule.2",
        ),
        (
            "a fact stated of what is computed",
            r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"existing"}},"given":{"t":{"entity":"o","property":"size"}}}"#,
            "CALC-5",
        ),
        (
            "a fact fixed of what is computed",
            r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"existing"}},"fixed":{"o":{"size":{"value":{"number":"5"}}}}}"#,
            "CALC-5",
        ),
        (
            "a number in a unit of another quantity",
            r#""k":{"form":"action_kind","entities":{"p":{"concept":"Person","is":"existing"}},"fixed":{"p":{"limit":{"value":{"number":"5","unit":{"day":"1"}}}}}}"#,
            "action_kind.2",
        ),
        (
            "a unit of no list",
            r#""k":{"form":"action_kind","entities":{"p":{"concept":"Person","is":"existing"}},"fixed":{"p":{"limit":{"value":{"number":"5","unit":{"rupiah":"1"}}}}}}"#,
            "action_kind.2",
        ),
        (
            "a percentage for a quantity",
            r#""k":{"form":"action_kind","entities":{"p":{"concept":"Person","is":"existing"}},"fixed":{"p":{"limit":{"value":{"percent":"5"}}}}}"#,
            "action_kind.2",
        ),
        (
            "a unit where there is none",
            r#""k":{"form":"action_kind","entities":{"l":{"concept":"Line","is":"new"}},"fixed":{"l":{"quantity":{"value":{"number":"5","unit":{"kg":"1"}}}}}}"#,
            "action_kind.2",
        ),
        (
            "a negative number with no direction",
            r#""k":{"form":"action_kind","entities":{"l":{"concept":"Line","is":"new"}},"fixed":{"l":{"moved":{"value":{"number":"-5"}}}}}"#,
            "action_kind.2",
        ),
        (
            "a value fixed and not written",
            r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"existing"}},"fixed":{"o":{"note":{}}}}"#,
            "action_kind.6",
        ),
        (
            "a correction with no value",
            r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"existing"}},"fixed":{"o":{"note":{"mode":"correct"}}}}"#,
            "action_kind.6",
        ),
        (
            "the one value ended, and written",
            r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"existing"}},"fixed":{"o":{"note":{"mode":"end","value":{"text":"x"}}}}}"#,
            "action_kind.6",
        ),
        (
            "the one value ended by the caller",
            r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"existing"}},"given":{"n":{"entity":"o","property":"note","mode":"end"}}}"#,
            "action_kind.6",
        ),
        (
            "a part of a narrower concept, of one that is new",
            r#""k":{"form":"action_kind","entities":{"p":{"concept":"Party","is":"new"}},"given":{"s":{"entity":"p","property":"salary"}}}"#,
            "action_kind.3",
        ),
        (
            "many given to one value",
            r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"existing"}},"given":{"n":{"entity":"o","property":"note","many":true}}}"#,
            "action_kind.6",
        ),
        (
            "a read rule naming what applies to none it speaks of",
            r#""r":{"form":"read_rule","applies_to":{"concept":"Person","properties":["quantity"]},"condition":{"op":"value","value":{"yes_no":true}}}"#,
            "read_rule.4",
        ),
    ];
    let mut wrong = Vec::new();
    for (what, card, expected) in cases {
        let found = checks(&kinds(card));
        if found != [expected] {
            wrong.push(format!("{what}: expected [{expected}], found {found:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What ends and retracts, each written as its property takes it, and a rule
/// on what only a narrower concept has.
#[test]
fn what_is_taken_away_is_written_as_its_property_takes_it() {
    for card in [
        r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"existing"}},"fixed":{"o":{"note":{"mode":"end"}}}}"#,
        // Every value in force.
        r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"existing"}},"fixed":{"o":{"tags":{"mode":"end"}}}}"#,
        r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"existing"}},"fixed":{"o":{"tags":{"mode":"retract"}}}}"#,
        // One that exists may be of a concept below.
        r#""k":{"form":"action_kind","entities":{"p":{"concept":"Party","is":"existing"}},"given":{"s":{"entity":"p","property":"salary"}}}"#,
        r#""k":{"form":"action_kind","entities":{"p":{"concept":"Party","is":"existing_or_new"}},"given":{"s":{"entity":"p","property":"salary"}}}"#,
        r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"existing"}},"given":{"t":{"entity":"o","property":"tags","mode":"end"}}}"#,
        r#""k":{"form":"action_kind","entities":{"o":{"concept":"Order","is":"existing"}},"given":{"t":{"entity":"o","property":"tags","mode":"add","many":true}}}"#,
        r#""r":{"form":"read_rule","applies_to":{"concept":"Party","properties":["salary"]},"condition":{"op":"value","value":{"yes_no":true}}}"#,
        r#""r":{"form":"read_rule","applies_to":{"concept":"Order","properties":["size"]},"condition":{"op":"value","value":{"yes_no":true}}}"#,
    ] {
        assert_eq!(checks(&kinds(card)), Vec::<&str>::new(), "{card}");
    }
}

#[test]
fn the_default_of_a_setting_fits() {
    let sales = sales();
    let set = model_store_link::link(&[("u/sales", "v1")], &[&sales]);
    assert!(set.findings.is_empty(), "{:?}", set.findings);
    // `limit` is a quantity, and its default a plain number.
    let sales = module(&SALES.replace(
        r#""default":{"number":"5","unit":{"IDR":"1"}}"#,
        r#""default":{"number":"5"}"#,
    ));
    let set = model_store_link::link(&[("u/sales", "v1")], &[&sales]);
    let found: Vec<_> = set.findings.iter().map(|f| f.check).collect();
    assert_eq!(found, ["setting.1"]);
}

/// Every setting of the set, of a concept apart too, since an entity may be of
/// two; and nothing else (F-56).
#[test]
fn a_change_rule_for_settings_guards_each() {
    let m = kinds(
        r#""r":{"form":"change_rule","applies_to":{"concept":"Order","which_property":"setting"},
            "condition":{"op":"value","value":{"yes_no":true}}},
          "s":{"form":"change_rule","applies_to":{"concept":"Person","properties":["salary","birth_date"]},
            "condition":{"op":"value","value":{"yes_no":true}}}"#,
    );
    let sales = sales();
    let set = model_store_link::link(&[("o/work", "v1")], &[&sales, &m]);
    assert!(set.findings.is_empty(), "{:?}", set.findings);
    let guards = |rule: &str| -> Vec<&str> {
        let of = &set.change_rules[&format!("o/work/{rule}")];
        of.iter().map(String::as_str).collect()
    };
    assert_eq!(guards("r"), ["u/sales/limit"]);
    assert_eq!(guards("s"), ["u/sales/birth_date", "u/sales/salary"]);
}
