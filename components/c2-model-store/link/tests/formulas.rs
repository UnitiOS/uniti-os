//! The checks of formulas before any is computed: each rule shown to refuse
//! what is wrong, to warn where the standard lets the author do it, and to
//! leave alone what is right or not known.

use model_store_ir::Module;
use model_store_link::Set;

fn module(text: &str) -> Module {
    let (m, findings) = model_store_read::read_text(text).expect(text);
    assert!(findings.is_empty(), "{findings:?} in {text}");
    m
}

const FORMS: &str = r#""forms":{"module":"1","concept":"1","property":"1","choice_list":"1",
    "choice":"1","applies_to":"1","computed":"1","helper":"1","constraint":"1","contribution":"1",
    "formula":"1","action_kind":"1","read_rule":"1","iterate":"1","text_operations":"1",
    "functions":"1","order_and_filter":"1","action_parts":"1","ordered_choices":"1"}"#;

/// A module another one uses: `twin` is in both, `day` is a choice.
fn other() -> Module {
    module(&format!(
        r#"{{"module":"o/other","version":"v1",{FORMS},"content":{{
        "Size":{{"form":"choice_list","kind":"closed","choices":["small","day"]}},
        "twin":{{"form":"property","type":{{"type":"text"}}}},
        "record_it":{{"form":"action_kind","entities":{{}}}}}}}}"#
    ))
}

/// The rental of a shop, and the cards tried.
fn rental(cards: &str) -> Set {
    let number = |quantity: &str, direction: &str| {
        let quantity = match quantity {
            "" => String::new(),
            q => format!(r#""quantity":{{{q}}},"#),
        };
        format!(
            r#"{{"form":"property","type":{{"type":"number",{quantity}"direction":"{direction}"}}}}"#
        )
    };
    let m = module(&format!(
        r#"{{"module":"a/rental","version":"v1",{FORMS},"uses":{{"o/other":"v1"}},"content":{{
        "Rental":{{"form":"concept"}},"Item":{{"form":"concept"}},"Tent":{{"form":"concept","parent":"Item"}},
        "Person":{{"form":"concept"}},
        "State":{{"form":"choice_list","kind":"closed","choices":["open","closed"]}},
        "Grade":{{"form":"choice_list","kind":"closed","ordered":true,"choices":["low","high"]}},
        "item":{{"form":"property","type":{{"type":"reference","to":"Item"}}}},
        "items":{{"form":"property","type":{{"type":"reference","to":"Item","many":true}}}},
        "previous":{{"form":"property","type":{{"type":"reference","to":"Rental"}}}},
        "price":{money},"weight":{mass},"rate":{rate},"days":{duration},"units":{plain},"moved":{moved},"paid":{paid},
        "start":{{"form":"property","type":{{"type":"date"}}}},
        "made_at":{{"form":"property","type":{{"type":"instant"}}}},
        "note":{{"form":"property","type":{{"type":"text"}}}},
        "phone":{{"form":"property","personal":true,"type":{{"type":"text"}}}},
        "pay":{{"form":"property","named_only":true,"type":{{"type":"text"}}}},
        "twin":{{"form":"property","type":{{"type":"text"}}}},
        "late":{{"form":"property","type":{{"type":"yes_no"}}}},
        "state":{{"form":"property","type":{{"type":"choice","to":"State"}}}},
        "grade":{{"form":"property","type":{{"type":"choice","to":"Grade"}}}},
        "colour":{{"form":"property","type":{{"type":"text"}}}},
        "total":{{"form":"computed","concept":"Rental","open":true,
            "result":{{"type":"number","quantity":{{"money":"1"}},"direction":"increase"}},
            "formula":{{"op":"add","a":{{"op":"value","value":{{"number":"0","unit":{{"IDR":"1"}}}}}},
                "b":{{"op":"call","name":"sum","args":[{{"op":"contributions"}}]}}}}}},
        "half":{{"form":"helper","parameters":["x"],"formula":{{"op":"divide","a":{{"op":"name","name":"x"}},"b":{{"op":"value","value":{{"number":"2"}}}}}}}},
        "pass_on":{{"form":"helper","parameters":["x"],"formula":{{"op":"name","name":"x"}}}},
        "half_price":{{"form":"helper","concept":"Rental","formula":{{"op":"divide","a":{{"op":"get","from":{{"op":"this"}},"name":"price"}},"b":{{"op":"value","value":{{"number":"2"}}}}}}}}
        {comma}{cards}}},
        "applies_to":{{"Rental":{{"item":{{}},"items":{{}},"previous":{{}},"price":{{}},"rate":{{}},"days":{{}},"units":{{}},"moved":{{}},"paid":{{}},"start":{{}},
            "made_at":{{}},"note":{{}},"late":{{}},"state":{{}},"grade":{{}},"phone":{{}},"pay":{{}}}},
            "Item":{{"weight":{{}}}},"Tent":{{"colour":{{}}}}}}}}"#,
        money = number(r#""money":"1""#, "increase"),
        paid = number(r#""money":"1""#, "decrease"),
        moved = number(r#""money":"1""#, "no_direction"),
        mass = number(r#""mass":"1""#, "position"),
        rate = number(r#""money":"1","duration":"-1""#, "increase"),
        duration = number(r#""duration":"1""#, "increase"),
        plain = number("", "increase"),
        comma = if cards.is_empty() { "" } else { "," },
    ));
    model_store_link::link(&[("a/rental", "v1")], &[&m, &other()])
}

/// A formula written briefly: `(op a b …)`; `x.s` a name after a dot; `5`,
/// `5:IDR/day` a number; `'text`; `@2026-10-06` a date; `#t` yes; a name
/// otherwise. `[x body]` is a binding.
fn formula(text: &str) -> String {
    let mut tokens = Vec::new();
    for part in text.split_whitespace() {
        let mut word = String::new();
        for ch in part.chars() {
            if "()[]".contains(ch) {
                if !word.is_empty() {
                    tokens.push(std::mem::take(&mut word));
                }
                tokens.push(ch.to_string());
            } else {
                word.push(ch);
            }
        }
        if !word.is_empty() {
            tokens.push(word);
        }
    }
    let mut tokens = tokens.into_iter().peekable();
    let out = parse(&mut tokens);
    assert!(tokens.next().is_none(), "{text}");
    out
}

type Tokens = std::iter::Peekable<std::vec::IntoIter<String>>;

fn unit(code: &str) -> String {
    let (above, below) = code.split_once('/').unwrap_or((code, ""));
    let mut parts = vec![format!(r#""{above}":"1""#)];
    if !below.is_empty() {
        parts.push(format!(r#""{below}":"-1""#));
    }
    format!("{{{}}}", parts.join(","))
}

fn atom(t: &str) -> String {
    let value = |v: String| format!(r#"{{"op":"value","value":{{{v}}}}}"#);
    if let Some(text) = t.strip_prefix('\'') {
        return value(format!(r#""text":"{text}""#));
    }
    if let Some(date) = t.strip_prefix('@') {
        return value(format!(r#""date":"{date}""#));
    }
    if t == "#t" {
        return value(r#""yes_no":true"#.into());
    }
    if t.starts_with(|c: char| c.is_ascii_digit()) {
        return match t.split_once(':') {
            Some((n, u)) => value(format!(r#""number":"{n}","unit":{}"#, unit(u))),
            None => value(format!(r#""number":"{t}""#)),
        };
    }
    if let Some((from, name)) = t.rsplit_once('.') {
        return format!(r#"{{"op":"get","from":{},"name":"{name}"}}"#, atom(from));
    }
    match t {
        "this" | "T" | "this_action" | "contributions" | "reader" => format!(r#"{{"op":"{t}"}}"#),
        name => format!(r#"{{"op":"name","name":"{name}"}}"#),
    }
}

fn parse(t: &mut Tokens) -> String {
    let first = t.next().expect("a formula");
    if first != "(" {
        return atom(&first);
    }
    let op = t.next().expect("an operation");
    let (mut args, mut named) = (Vec::new(), Vec::new());
    while let Some(next) = t.peek().cloned() {
        match next.as_str() {
            ")" => {
                t.next();
                break;
            }
            "[" => args.push(binding(t)),
            n if n.ends_with('=') => {
                t.next();
                let key = n.trim_end_matches('=').to_string();
                let value = match t.peek().map(String::as_str) {
                    Some("[") => binding(t),
                    Some(u) if u.starts_with(':') => {
                        let u = format!(r#"{{"unit":{}}}"#, unit(&u[1..]));
                        t.next();
                        u
                    }
                    _ => parse(t),
                };
                named.push(format!(r#""{key}":{value}"#));
            }
            u if u.starts_with(':') => {
                args.push(format!(r#"{{"unit":{}}}"#, unit(&u[1..])));
                t.next();
            }
            _ => args.push(parse(t)),
        }
    }
    match op.as_str() {
        "+" | "-" | "*" | "/" | "=" | "<" | "and" | "in" => {
            let word = match op.as_str() {
                "+" => "add",
                "-" => "subtract",
                "*" => "multiply",
                "/" => "divide",
                "=" => "equal",
                "<" => "less",
                o => o,
            };
            format!(r#"{{"op":"{word}","a":{},"b":{}}}"#, args[0], args[1])
        }
        "negate" | "not" => format!(r#"{{"op":"{op}","x":{}}}"#, args[0]),
        "if" => format!(
            r#"{{"op":"if","condition":{},"then":{},"else":{}}}"#,
            args[0], args[1], args[2]
        ),
        "list" => format!(r#"{{"op":"list","members":[{}]}}"#, args.join(",")),
        "record" => {
            let parts: Vec<String> = named
                .iter()
                .map(|n| {
                    let (k, v) = n.split_once(':').expect("a part");
                    format!(r#"{{"name":{k},"value":{v}}}"#)
                })
                .collect();
            format!(r#"{{"op":"record","parts":[{}]}}"#, parts.join(","))
        }
        // `(let [x body] value)`
        "let" => {
            let (name, body) = args[0]
                .strip_prefix(r#"{"bind":[""#)
                .and_then(|s| s.split_once(r#""],"body":"#))
                .expect("a binding");
            let body = body.strip_suffix('}').expect("a body");
            format!(
                r#"{{"op":"let","name":"{name}","value":{},"body":{body}}}"#,
                args[1]
            )
        }
        // `(helper name …)`, `(x.s! …)` a name after a dot with parameters.
        "helper" => {
            let name = args[0].split('"').nth(7).expect("a name").to_string();
            format!(
                r#"{{"op":"helper","name":"{name}","args":[{}]}}"#,
                args[1..].join(",")
            )
        }
        get if get.contains('.') => {
            let (from, name) = get.rsplit_once('.').expect("a dot");
            format!(
                r#"{{"op":"get","from":{},"name":"{name}","args":[{}]}}"#,
                atom(from),
                args.join(",")
            )
        }
        name => {
            let named = if named.is_empty() {
                String::new()
            } else {
                format!(r#","named":{{{}}}"#, named.join(","))
            };
            format!(
                r#"{{"op":"call","name":"{name}","args":[{}]{named}}}"#,
                args.join(",")
            )
        }
    }
}

fn binding(t: &mut Tokens) -> String {
    assert_eq!(t.next().as_deref(), Some("["));
    let names = t.next().expect("a name").replace(',', r#"",""#);
    let body = parse(t);
    assert_eq!(t.next().as_deref(), Some("]"));
    format!(r#"{{"bind":["{names}"],"body":{body}}}"#)
}

/// The value types results are tried against.
fn result(name: &str) -> String {
    let number =
        |q: &str| format!(r#"{{"type":"number","quantity":{{{q}}},"direction":"increase"}}"#);
    match name {
        "money" => number(r#""money":"1""#),
        "duration" => number(r#""duration":"1""#),
        "length" => number(r#""length":"1""#),
        "number" => r#"{"type":"number","direction":"position"}"#.into(),
        "state" => r#"{"type":"choice","to":"State"}"#.into(),
        "person" => r#"{"type":"reference","to":"Person"}"#.into(),
        "texts" => r#"{"type":"text","many":true}"#.into(),
        kind => format!(r#"{{"type":"{kind}"}}"#),
    }
}

/// What is found of a computed property of a rental, its formula tried.
fn tried(kind: &str, text: &str) -> (Vec<&'static str>, Vec<&'static str>) {
    let card = format!(
        r#""tried":{{"form":"computed","concept":"Rental","open":false,"result":{},"formula":{}}}"#,
        result(kind),
        formula(text)
    );
    let set = rental(&card);
    let checks = |f: &[model_store_text::Finding]| f.iter().map(|f| f.check).collect::<Vec<_>>();
    (checks(&set.findings), checks(&set.warnings))
}

#[test]
fn the_vocabulary_itself_is_sound() {
    let set = rental("");
    assert!(set.findings.is_empty(), "{:?}", set.findings);
    assert!(set.warnings.is_empty(), "{:?}", set.warnings);
}

#[test]
fn what_is_right_or_not_known_is_left_alone() {
    for (kind, text) in [
        ("money", "this.price"),
        ("money", "(+ this.price 0)"),
        ("money", "(* this.rate this.days)"),
        ("number", "(/ this.price 5:IDR)"),
        ("money", "(* this.price (+ 1 5))"),
        ("money", "(+ this.price 5:IDR)"),
        ("money", "this.half_price"),
        ("money", "(helper pass_on this.price)"),
        ("text", "(helper pass_on this.note)"),
        ("duration", "(difference this.start T :day)"),
        ("duration", "(difference this.start T :month)"),
        ("date", "(+ this.start 1:month)"),
        ("instant", "(- this.made_at 2:hour)"),
        ("number", "(count this.items)"),
        ("number", "(count (all Rental [x (= x.state open)]))"),
        (
            "number",
            "(count (filter this.items [x (exists x.weight)]))",
        ),
        ("money", "(+ 0:IDR (sum (all Rental) [x x.price]))"),
        ("state", "(if this.late open this.state)"),
        ("state", "(if this.late (not_computable 'unknown) closed)"),
        ("yes_no", "(< low this.grade)"),
        ("yes_no", "(in this.start (range this.start T))"),
        ("yes_no", "(in this.state (list open closed))"),
        ("yes_no", "(= this.state empty_state)"),
        ("text", "(join (each (all Rental) [x x.note]) with= ',)"),
        ("texts", "(each (all Rental) [x x.note])"),
        ("number", "(count (group (all Rental) by= [x x.state]))"),
        (
            "yes_no",
            "(any_match (group (all Rental) by= [x x.state]) [g (= g.key open)])",
        ),
        (
            "money",
            "(fold (all Rental) order_by= [x x.start] initial= 0:IDR step= [s,x (+ s x.price)])",
        ),
        (
            "money",
            "(fold (history this.price in= (range this.start T)) initial= 0:IDR step= [s,h (+ s h.value)])",
        ),
        (
            "number",
            "(let [r (+ r.a (if r.b 1 2))] (record a= 1 b= this.late))",
        ),
        ("money", "(at this.start this.price)"),
        ("text", "this.item.colour"),
        ("text", "(text (unit_of this.price))"),
        ("number", "(pi to= 0.01)"),
        ("money", "this.total"),
    ] {
        let text = &text.replace("empty_state", "this.state");
        let (findings, warnings) = tried(kind, text);
        assert!(findings.is_empty(), "{text}: {findings:?}");
        assert!(warnings.is_empty(), "{text}: warned {warnings:?}");
    }
}

#[test]
fn what_is_certainly_wrong_is_refused() {
    for (what, kind, text, check) in [
        ("a name of nothing", "state", "nothing", "CALC-17"),
        ("a property of nothing", "money", "this.prise", "CALC-17"),
        ("a concept as a value", "person", "Person", "CALC-17"),
        ("a name of two modules", "text", "this.twin", "NOTATION-9"),
        (
            "a choice that is a unit",
            "yes_no",
            "(= this.state day)",
            "NOTATION-9",
        ),
        (
            "a local name of a choice",
            "number",
            "(let [open open] 5)",
            "NOTATION-11",
        ),
        (
            "a local name of another's choice",
            "number",
            "(let [small small] 5)",
            "NOTATION-11",
        ),
        ("a unit not of the list", "money", "5:rupiah", "NOTATION-8"),
        ("a text for money", "money", "this.note", "CALC-8"),
        (
            "many for one",
            "text",
            "(each (all Rental) [x x.note])",
            "CALC-8",
        ),
        ("one for many", "texts", "this.note", "CALC-8"),
        ("an instant for a date", "date", "this.made_at", "CALC-8"),
        ("a choice of another list", "state", "this.grade", "CALC-8"),
        (
            "a wrong branch beside a right one",
            "money",
            "(if this.late this.price this.note)",
            "CALC-8",
        ),
        ("money for a duration", "duration", "this.price", "CALC-24"),
        ("no unit for money", "money", "(* this.units 5)", "CALC-24"),
        ("money by day for money", "money", "this.rate", "CALC-24"),
        (
            "units that do not cancel",
            "money",
            "(/ (* 5:IDR 2:hour) 1:day)",
            "CALC-24",
        ),
        (
            "money added to a mass",
            "money",
            "(+ this.price this.item.weight)",
            "CALC-24",
        ),
        (
            "two currencies added",
            "money",
            "(+ 5:IDR 5:USD)",
            "CALC-24",
        ),
        (
            "two quantities compared",
            "yes_no",
            "(< this.price this.days)",
            "CALC-24",
        ),
        (
            "one currency converted to another",
            "money",
            "(convert 5:IDR to= :USD)",
            "CALC-24",
        ),
        (
            "the wrong part of a helper's value",
            "duration",
            "this.half_price",
            "CALC-24",
        ),
        (
            "a text added",
            "money",
            "(+ this.price this.note)",
            "CALC-9",
        ),
        (
            "a text as a condition",
            "money",
            "(if this.note this.price this.price)",
            "CALC-9",
        ),
        (
            "a text compared with a number",
            "yes_no",
            "(= this.note 5)",
            "CALC-9",
        ),
        (
            "texts put in order",
            "yes_no",
            "(< this.note this.note)",
            "CALC-9",
        ),
        (
            "choices with no order",
            "yes_no",
            "(< this.state closed)",
            "CALC-9",
        ),
        (
            "a sum of texts",
            "money",
            "(sum (all Rental) [x x.note])",
            "CALC-9",
        ),
        (
            "a count of one value",
            "number",
            "(count this.note)",
            "CALC-9",
        ),
        (
            "a date less a date",
            "duration",
            "(- T this.start)",
            "CALC-9",
        ),
        (
            "a part the record does not have",
            "number",
            "(let [r r.c] (record a= 1))",
            "CALC-9",
        ),
        ("a part of a text", "text", "this.note.start", "CALC-9"),
        (
            "too many parameters",
            "money",
            "(this.half_price 5)",
            "CALC-9",
        ),
        (
            "a recorded property given one",
            "money",
            "(this.price 5)",
            "CALC-9",
        ),
        ("too few for a helper", "number", "(helper half)", "CALC-9"),
        (
            "a helper of a concept called",
            "money",
            "(helper half_price)",
            "CALC-9",
        ),
        (
            "a helper without one read",
            "money",
            "(this.half 5)",
            "CALC-9",
        ),
        (
            "history of what is computed",
            "number",
            "(count (history this.total in= (range this.start T)))",
            "CALC-9",
        ),
        (
            "a date shifted by money",
            "date",
            "(+ this.start 5:IDR)",
            "CALC-53",
        ),
        (
            "an instant shifted by a month",
            "instant",
            "(+ this.made_at 1:month)",
            "CALC-53",
        ),
        (
            "a length in months of instants",
            "duration",
            "(difference this.made_at this.made_at :month)",
            "CALC-53",
        ),
        (
            "a fold with no order",
            "money",
            "(fold (all Rental) initial= 0:IDR step= [s,x (+ s x.price)])",
            "CALC-18",
        ),
        (
            "contributions outside an open rule",
            "number",
            "(count contributions)",
            "CALC-49",
        ),
        (
            "a rule of itself",
            "money",
            "(+ this.tried 5:IDR)",
            "CALC-12",
        ),
        (
            "a rule of itself at another time",
            "money",
            "(at this.start this.previous.tried)",
            "CALC-12",
        ),
    ] {
        let (findings, _) = tried(kind, text);
        assert_eq!(findings, [check], "{what}: {text}");
    }
}

#[test]
fn what_an_author_may_do_with_a_reason_is_a_warning() {
    for (what, kind, text, check) in [
        (
            "divided and not rounded",
            "money",
            "(/ this.price 3)",
            "CALC-21",
        ),
        (
            "an increase added to a decrease",
            "money",
            "(+ this.price this.paid)",
            "CALC-31",
        ),
        (
            "a sum with no direction",
            "money",
            "(+ 0:IDR (sum (all Rental) [x x.moved]))",
            "CALC-31",
        ),
        (
            "a zero with no unit",
            "money",
            "(sum (all Rental) [x x.price])",
            "CALC-55",
        ),
        (
            "what the concept has not",
            "text",
            "this.colour",
            "CONCEPT-6",
        ),
        (
            "choices of two lists compared",
            "yes_no",
            "(= this.state low)",
            "VALUE-14",
        ),
        (
            "a unit past the power 3",
            "money",
            "(* 5:IDR (power this.price 3))",
            "CALC-24",
        ),
    ] {
        let (findings, warnings) = tried(kind, text);
        assert!(findings.is_empty(), "{what}: {findings:?}");
        assert_eq!(warnings, [check], "{what}: {text}");
    }
    for text in [
        "(/ this.price 8)",
        "(floor_multiple (/ this.price 3) of= 1:IDR)",
    ] {
        assert_eq!(tried("money", text), (vec![], vec![]), "{text}");
    }
}

/// The findings of any card, or the ones the cards tried are given.
fn found(cards: &str) -> Vec<&'static str> {
    rental(cards).findings.iter().map(|f| f.check).collect()
}

#[test]
fn each_kind_of_rule_gives_what_it_is_for() {
    let constraint = |f: &str| {
        format!(
            r#""c":{{"form":"constraint","concept":"Rental","formula":{}}}"#,
            formula(f)
        )
    };
    assert!(found(&constraint("(< 0:IDR this.price)")).is_empty());
    assert!(found(&constraint("(= this_action.kind o/other/record_it)")).is_empty());
    assert!(found(&constraint("(= this.price (before_action this.price))")).is_empty());
    assert!(found(&constraint("(= this_action.actor this.previous.item)")).is_empty());
    assert_eq!(found(&constraint("this.price")), ["CALC-37"]);
    assert_eq!(
        found(&constraint(
            "(= 5:IDR (before_action (before_action this.price)))"
        )),
        ["CALC-40"]
    );
    assert_eq!(found(&constraint("(exists this_action.name)")), ["CALC-9"]);

    let rule = |f: &str| {
        format!(
            r#""r":{{"form":"read_rule","applies_to":{{"concept":"Rental"}},"condition":{}}}"#,
            formula(f)
        )
    };
    assert!(found(&rule("(= reader this.item)")).is_empty());
    assert_eq!(found(&rule("this.note")), ["read_rule.2"]);

    let helper = |result: &str, f: &str| {
        format!(
            r#""h":{{"form":"helper","parameters":["x"],"result":{result},"formula":{}}}"#,
            formula(f)
        )
    };
    assert!(found(&helper(r#"{"type":"number"}"#, "(+ x 5)")).is_empty());
    assert_eq!(found(&helper(r#"{"type":"text"}"#, "(* x 5)")), ["CALC-4"]);
    assert_eq!(
        found(&helper(r#"{"type":"text"}"#, "this.note")),
        ["CALC-9"]
    );
    assert_eq!(
        found(&helper(r#"{"type":"number"}"#, "(if #t 1 (helper h x))")),
        ["CALC-12"]
    );

    let adds = |concept: &str, f: &str| {
        format!(
            r#""more":{{"form":"contribution","to":{{"concept":"{concept}","property":"total"}},"formula":{}}}"#,
            formula(f)
        )
    };
    assert!(found(&adds("Rental", "this.price")).is_empty());
    assert_eq!(found(&adds("Rental", "this.note")), ["CALC-33"]);
    assert_eq!(found(&adds("Rental", "this.days")), ["CALC-33"]);
    assert_eq!(found(&adds("Rental", "this.paid")), ["CALC-33"]);
    assert_eq!(
        found(&adds("Rental", "(* this.total 2)")),
        ["CALC-12", "CALC-12"]
    );
    assert_eq!(found(&adds("Item", "5:IDR")), ["CALC-32"]);

    let open = |f: &str| {
        format!(
            r#""o":{{"form":"computed","concept":"Rental","open":true,"result":{{"type":"number","direction":"increase"}},"formula":{}}}"#,
            formula(f)
        )
    };
    assert!(found(&open("(sum contributions [x x])")).is_empty());
    assert!(found(&open("(min contributions)")).is_empty());
    assert_eq!(found(&open("(count contributions)")), ["CALC-34"]);
    assert_eq!(
        found(&open("(sum (filter contributions [x (< x 5)]))")),
        ["CALC-34"]
    );
}

/// `computed.1` and `computed.2`, also through a helper, a branch, and a
/// text; a value worked out of many passes none of them on.
#[test]
fn what_is_passed_on_stays_as_closed() {
    let card = |marks: &str, kind: &str, f: &str| {
        found(&format!(
            r#""p":{{"form":"computed","concept":"Rental","open":false,"result":{},{marks}"formula":{}}}"#,
            result(kind),
            formula(f)
        ))
    };
    let open = r#""personal":false,"#;
    for f in [
        "this.phone",
        "this.previous.phone",
        "(helper pass_on this.phone)",
        "(if this.late this.phone this.note)",
        "(let [x x] this.phone)",
        "(single (each (all Rental) [x x.phone]))",
        "(join (each (all Rental) [x x.phone]) with= ',)",
        "(let [r r.a] (record a= this.phone))",
    ] {
        assert_eq!(card(open, "text", f), ["computed.1"], "{f}");
        assert!(card(r#""personal":true,"#, "text", f).is_empty(), "{f}");
        let f = f.replace("phone", "pay");
        assert_eq!(card(open, "text", &f), ["computed.2"], "{f}");
        let named = r#""personal":false,"named_only":true,"#;
        assert!(card(named, "text", &f).is_empty(), "{f}");
    }
    for (kind, f) in [
        ("number", "(count (each (all Rental) [x x.phone]))"),
        ("yes_no", "(= this.phone 'none)"),
        ("number", "(length this.phone)"),
        ("yes_no", "(exists this.pay)"),
    ] {
        assert!(card(open, kind, f).is_empty(), "{f}");
    }
}

/// Two rules that use each other, in two modules or one.
#[test]
fn a_loop_of_rules_is_followed_through_every_rule() {
    let two = |a: &str, b: &str| {
        let money = result("money");
        found(&format!(
            r#""a":{{"form":"computed","concept":"Rental","open":false,"result":{money},"formula":{}}},
               "b":{{"form":"computed","concept":"Rental","open":false,"result":{money},"formula":{}}}"#,
            formula(a),
            formula(b)
        ))
    };
    assert!(two("this.b", "this.price").is_empty());
    assert_eq!(two("this.b", "this.a"), ["CALC-12", "CALC-12"]);
    assert!(two("(+ this.price this.previous.b)", "this.previous.a").is_empty());
    assert_eq!(
        two("(at this.start this.b)", "this.previous.a"),
        ["CALC-12"]
    );
}

/// Folds one within another cost their number, not two to that power.
#[test]
fn folds_within_folds_are_checked_in_time() {
    let mut f = "this.price".to_string();
    for n in 0..40 {
        f = format!(
            "(fold (all Rental) order_by= [x{n} x{n}.start] initial= 0:IDR step= [s{n},y{n} {f}])"
        );
    }
    let start = std::time::Instant::now();
    assert_eq!(tried("money", &f).0, Vec::<&str>::new());
    assert!(start.elapsed().as_secs() < 5);
}

fn helper(name: &str, f: &str) -> String {
    let formula = formula(f);
    format!(r#""{name}":{{"form":"helper","concept":"Rental","formula":{formula}}}"#)
}

/// Two helpers that use each other for another rental: what one passes on,
/// the other does too, whichever is worked out first.
#[test]
fn what_is_passed_on_is_followed_around_a_loop() {
    for (a, b) in [("ha", "hb"), ("hb", "ha")] {
        let first = helper(a, &format!("(if this.late this.previous.{b} 'none)"));
        let second = helper(b, &format!("(if this.late this.phone this.previous.{a})"));
        for read in ["ha", "hb"] {
            let f = formula(&format!("this.{read}"));
            let card = format!(
                r#""p":{{"form":"computed","concept":"Rental","open":false,"result":{{"type":"text"}},"personal":false,"formula":{f}}}"#
            );
            assert_eq!(found(&format!("{first},{second},{card}")), ["computed.1"]);
        }
    }
}

/// A module made to cost more than it says: a chain longer than the stack,
/// a record of two of the last sixty times over, concepts in a long line.
#[test]
fn no_module_costs_more_than_its_size() {
    let start = std::time::Instant::now();
    let chain: Vec<String> = (0..3000)
        .map(|n| match n {
            0 => helper("h0", "this.price"),
            n => helper(&format!("h{n}"), &format!("this.h{}", n - 1)),
        })
        .collect();
    assert!(found(&chain.join(",")).is_empty());
    let doubled: Vec<String> = (0..60)
        .map(|n| match n {
            0 => helper("h0", "this.price"),
            n => {
                let last = n - 1;
                helper(
                    &format!("h{n}"),
                    &format!("(record a= this.h{last} b= this.h{last})"),
                )
            }
        })
        .collect();
    assert!(found(&doubled.join(",")).is_empty());
    let line: Vec<String> = (0..3000)
        .map(|n| {
            let parent = if n == 0 { "Item".into() } else { format!("K{}", n - 1) };
            let five = formula("5");
            format!(
                r#""K{n}":{{"form":"concept","parent":"{parent}"}},"c{n}":{{"form":"computed","concept":"K{n}","open":false,"result":{{"type":"number","direction":"increase"}},"formula":{five}}}"#
            )
        })
        .collect();
    assert!(found(&line.join(",")).is_empty());
    assert!(start.elapsed().as_secs() < 20);
}
