//! Documents that are not well formed are refused, each naming its check;
//! a half-done draft is read with no finding (principle 7). The cases of the
//! reference proof (`test/Q-15-module-format/tool/prove.py`), and more.

fn checks(text: &str) -> Vec<&'static str> {
    match model_store_read::read_text(text) {
        Ok((_, findings)) => findings.iter().map(|f| f.check).collect(),
        Err(e) => vec![e.check],
    }
}

const HEAD: &str = r#""module":"a/b","version":"v1","forms":{"module":"1","helper":"1","formula":"1","example":"1","concept":"1","choice_list":"1","property":"1","applies_to":"1"}"#;

fn doc(rest: &str) -> String {
    format!("{{{HEAD},{rest}}}")
}

fn helper(formula: &str) -> String {
    doc(&format!(
        r#""content":{{"r":{{"form":"helper","formula":{formula}}}}}"#
    ))
}

fn example(body: &str) -> String {
    doc(&format!(r#""content":{{"e":{{"form":"example",{body}}}}}"#))
}

#[test]
fn not_well_formed() {
    let cases: Vec<(&str, String, &str)> = vec![
        ("a JSON number", r#"{"module":"a/b","version":"v1","forms":{"module":1}}"#.into(), "module.2"),
        ("a key written twice", r#"{"module":"a/b","module":"a/c","version":"v1","forms":{"module":"1"}}"#.into(), "module.1"),
        ("null", r#"{"module":"a/b","version":"v1","forms":{"module":"1"},"uses":null}"#.into(), "module.2"),
        ("an unknown part", doc(r#""extra":{}"#), "module.8"),
        ("a thousands comma", helper(r#"{"op":"value","value":{"number":"1,500"}}"#), "module.8"),
        ("a zero to spare", helper(r#"{"op":"value","value":{"number":"1.50"}}"#), "module.8"),
        ("the sign × as an op", helper(r#"{"op":"×","a":{"op":"this"},"b":{"op":"this"}}"#), "module.8"),
        ("a negative number in a formula", helper(r#"{"op":"value","value":{"number":"-5"}}"#), "formula.4"),
        ("a unit with nothing above the line", helper(r#"{"op":"value","value":{"number":"5","unit":{"day":"-1"}}}"#), "formula.3"),
        ("two record parts of one name", helper(r#"{"op":"record","parts":[{"name":"a","value":{"op":"this"}},{"name":"a","value":{"op":"this"}}]}"#), "formula.2"),
        ("a keyword as a name", helper(r#"{"op":"name","name":"sum"}"#), "formula.1"),
        ("the action read outside a constraint", helper(r#"{"op":"get","from":{"op":"this_action"},"name":"actor"}"#), "CALC-40"),
        ("the state before the action read outside a constraint", helper(r#"{"op":"call","name":"before_action","args":[{"op":"this"}]}"#), "CALC-40"),
        ("reader outside a read rule", helper(r#"{"op":"reader"}"#), "formula.5"),
        ("a named argument not on the list", helper(r#"{"op":"call","name":"sum","args":[{"op":"this"}],"named":{"over":{"op":"this"}}}"#), "formula.6"),
        ("a call with an argument of the wrong kind", helper(r#"{"op":"call","name":"span","args":[{"op":"this"},{"op":"this"}]}"#), "NOTATION-15"),
        ("an extension not stated", helper(r#"{"op":"call","name":"length","args":[{"op":"this"}]}"#), "extension.1"),
        ("text not in NFC", doc(r#""content":{"C":{"form":"concept","label":{"en":"Café"}}}"#), "module.1"),
        ("a date written the notation's way", example(r#""questions":[{"entity":"x","property":"p","T":"6 Oct 2026"}]"#), "module.8"),
        ("an instant without its offset", example(r#""questions":[{"entity":"x","property":"p","R":"2026-10-06T12:00:00"}]"#), "module.8"),
        ("a fact with no label", example(r#""facts":{"rows":[{"entity":"x","property":"p","valid":"2026-10-06"}]}"#), "module.8"),
        ("a label twice in one example", example(r#""facts":{"rows":[{"label":"f1","entity":"x","property":"p"},{"label":"f1","entity":"y","property":"p"}]}"#), "example.1"),
        ("a part of another kind of example", example(r#""kind":"compute","steps":[]"#), "example.2"),
        ("`cites` in an example accept", example(r#""kind":"accept","questions":[{"cites":["c"]}]"#), "example.3"),
        ("'no' written out", doc(r#""applies_to":{"C":{"p":{"required":false}}}"#), "module.5"),
        ("a form used and not stated", r#"{"module":"a/b","version":"v1","forms":{"module":"1"},"content":{"C":{"form":"concept"}}}"#.into(), "module.3"),
        ("a form in a version not known", r#"{"module":"a/b","version":"v1","forms":{"module":"1","concept":"2"},"content":{"C":{"form":"concept"}}}"#.into(), "module.4"),
        ("a concept in small letters", doc(r#""content":{"item":{"form":"concept"}}"#), "ADDRESS-2"),
        ("a choice named as a card", doc(r#""content":{"Status":{"form":"choice_list","choices":["open"]},"open":{"form":"concept"}}"#), "ADDRESS-2"),
        ("a choice used twice", doc(r#""content":{"Status":{"form":"choice_list","choices":["open","open"]}}"#), "ADDRESS-3"),
        ("a module address with capitals", r#"{"module":"A/b","version":"v1","forms":{"module":"1"}}"#.into(), "NOTATION-16"),
        ("a number with no direction", doc(r#""content":{"price":{"form":"property","type":{"type":"number"}}}"#), "CONCEPT-5"),
        ("a reference with nothing it points to", doc(r#""content":{"item":{"form":"property","type":{"type":"reference"}}}"#), "CONCEPT-5"),
        ("a bridge to nowhere", doc(r#""content":{"C":{"form":"concept","bridges":[{"relation":"same_as","target":"Product"}]}}"#), "RELATION-8"),
        ("searchable on a number", r#"{"module":"a/b","version":"v1","forms":{"module":"1","property":"1"},"content":{"price":{"form":"property","type":{"type":"number","direction":"increase"},"searchable":true}}}"#.into(), "property.1"),
        ("ordered on an open list", r#"{"module":"a/b","version":"v1","forms":{"module":"1","choice_list":"1","ordered_choices":"1"},"content":{"S":{"form":"choice_list","kind":"open","choices":["a"],"ordered":true}}}"#.into(), "ordered_choices.1"),
        ("a title not stated", doc(r#""content":{"C":{"form":"concept","title":"name"}}"#), "module.3"),
        ("the time an action is recorded, not stated", r#"{"module":"a/b","version":"v1","forms":{"module":"1","constraint":"1","formula":"1"},"content":{"c":{"form":"constraint","formula":{"op":"get","from":{"op":"this_action"},"name":"recorded"}}}}"#.into(), "module.3"),
        ("the time an action is recorded, outside a constraint", helper(r#"{"op":"get","from":{"op":"this_action"},"name":"recorded"}"#), "CALC-40"),
        ("'no' written on a computed property opened when named", r#"{"module":"a/b","version":"v1","forms":{"module":"1","computed":"1"},"content":{"c":{"form":"computed","named_only":false}}}"#.into(), "module.5"),
        ("a setting not stated", doc(r#""content":{"limit":{"form":"property","type":{"type":"text"},"setting":true}}"#), "module.3"),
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

#[test]
fn a_half_done_draft_is_read() {
    let draft = r#"{"module":"a/b","version":"draft","forms":{"module":"1","computed":"1"},
                    "content":{"total":{"form":"computed","concept":"Order"}}}"#;
    assert_eq!(checks(draft), Vec::<&str>::new());
}

#[test]
fn reading_never_stops_at_the_first() {
    let text = helper(
        r#"{"op":"add","a":{"op":"value","value":{"number":"-1"}},"b":{"op":"name","name":"if"}}"#,
    );
    let found = checks(&text);
    assert!(
        found.contains(&"formula.4") && found.contains(&"formula.1"),
        "{found:?}"
    );
}
