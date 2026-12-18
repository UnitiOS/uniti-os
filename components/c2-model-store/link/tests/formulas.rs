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
        "price":{money},"weight":{mass},"rate":{rate},"days":{duration},"len":{length},"units":{plain},"moved":{moved},"paid":{paid},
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
        "applies_to":{{"Rental":{{"item":{{}},"items":{{}},"previous":{{}},"price":{{}},"rate":{{}},"days":{{}},"len":{{}},"units":{{}},"moved":{{}},"paid":{{}},"start":{{}},
            "made_at":{{}},"note":{{}},"late":{{}},"state":{{}},"grade":{{}},"phone":{{}},"pay":{{}}}},
            "Item":{{"weight":{{}}}},"Tent":{{"colour":{{}}}}}}}}"#,
        money = number(r#""money":"1""#, "increase"),
        paid = number(r#""money":"1""#, "decrease"),
        moved = number(r#""money":"1""#, "no_direction"),
        mass = number(r#""mass":"1""#, "position"),
        rate = number(r#""money":"1","duration":"-1""#, "increase"),
        duration = number(r#""duration":"1""#, "increase"),
        length = number(r#""length":"1""#, "position"),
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
        "with" => {
            let name = args[1].split('"').nth(7).expect("a name");
            format!(
                r#"{{"op":"with","record":{},"name":"{name}","value":{}}}"#,
                args[0], args[2]
            )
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
        // What a branch gives may hang on the same condition as what it is
        // used with.
        (
            "money",
            "(let [cap (if this.late (+ cap 5:USD) this.price)] (if this.late this.price 0:IDR))",
        ),
        (
            "money",
            "(let [cap (if this.late (+ cap 5:USD) this.price)] (if this.late 0 5:IDR))",
        ),
        ("length", "(+ (if this.late 5:m this.len) 50:cm)"),
        ("length", "(+ (single (list 5:m this.len)) 50:cm)"),
        (
            "instant",
            "(+ this.made_at (if this.late this.days 0:month))",
        ),
        ("number", "(power this.units 0)"),
        // A range that ends in an instant starts in one.
        ("instant", "(let [r r.end] (range T @2026-01-31))"),
        (
            "number",
            "(let [r r.b] (if this.late (record a= 1 b= 2) (record b= 3)))",
        ),
        ("number", "(let [r r.a] (with (record a= 1 b= 2) a 5))"),
        ("money", "(+ (at T this.price) 5:IDR)"),
        // Recursion on another entity, the same time and parameters by any
        // name.
        ("money", "(let [p (+ 0:IDR p.tried)] this.previous)"),
        ("money", "(at T this.previous.tried)"),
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
            "a rule of itself by another name",
            "money",
            "(let [me (+ me.tried 5:IDR)] this)",
            "CALC-12",
        ),
        (
            "a power that is not whole",
            "number",
            "(power this.units 0.5)",
            "CALC-9",
        ),
        (
            "a root of one",
            "number",
            "(root this.units 1 to= 0.01)",
            "CALC-9",
        ),
        (
            "a multiple of zero",
            "money",
            "(floor_multiple this.price of= 0:IDR)",
            "CALC-56",
        ),
        (
            "a multiple below zero",
            "money",
            "(floor_multiple this.price of= (negate 1:IDR))",
            "CALC-56",
        ),
        (
            "a range split by nothing",
            "number",
            "(count (split (range this.start T) step= 0:day))",
            "CALC-9",
        ),
        (
            "a wrong member beside a right one",
            "texts",
            "(list this.item this.note)",
            "CALC-8",
        ),
        (
            "a part the record does not have, replaced",
            "number",
            "(let [r r.a] (with (record a= 1) b 5))",
            "CALC-9",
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
            "a zero with no unit, taken twice",
            "money",
            "(* (sum (all Rental) [x x.price]) 2)",
            "CALC-55",
        ),
        ("divided by zero", "money", "(/ this.price 0)", "CALC-28"),
        (
            "a date moved by hours",
            "date",
            "(+ this.start 12:hour)",
            "CALC-53",
        ),
        (
            "days taken for months",
            "duration",
            "(convert 5:day to= :month)",
            "CALC-53",
        ),
        (
            "the unit of a rate",
            "yes_no",
            "(exists (unit_of this.rate))",
            "CALC-24",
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
/// text; a number worked out of many passes none of them on.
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
    // Each helper passes on one personal property more than the last; and a
    // large record handed on many times.
    let property = |n: usize| {
        format!(r#""t{n}":{{"form":"property","personal":true,"type":{{"type":"text"}}}}"#)
    };
    let growing: Vec<String> = (0..2000)
        .flat_map(|n| {
            let last = if n == 0 {
                "'z".into()
            } else {
                format!("this.h{}", n - 1)
            };
            [
                property(n),
                helper(
                    &format!("h{n}"),
                    &format!("(if this.late {last} this.t{n})"),
                ),
            ]
        })
        .collect();
    assert!(found(&growing.join(",")).is_empty());
    let parts = |of: &str| -> String { (0..100).map(|n| format!(" a{n}= {of}")).collect() };
    let calls = "(helper pass_on r) ".repeat(2000);
    let large = helper(
        "h",
        &format!("(let [r (list {calls})] (record{}))", parts("this.price")),
    );
    assert!(found(&large).is_empty());
    // A helper that reads many parts of both its parameters, given what it
    // gives itself, over and over.
    let many = |x: &str| -> String { (0..64).map(|n| format!(" {x}.k{n}")).collect() };
    let hh = formula(&format!("(join (list{}{}) with= ',)", many("x"), many("y")));
    let mut f = "v60".to_string();
    for n in (1..=60).rev() {
        let last = if n == 1 {
            "p".into()
        } else {
            format!("v{}", n - 1)
        };
        f = format!("(let [v{n} {f}] ({last}.hh ({last}.hh {last} q) {last}.a))");
    }
    let f = formula(&f);
    let mut cards = vec![format!(
        r#""hh":{{"form":"helper","concept":"Rental","parameters":["x","y"],"formula":{hh}}}"#
    )];
    cards.extend(
        (0..5).map(|n| {
            format!(r#""top{n}":{{"form":"helper","parameters":["p","q"],"formula":{f}}}"#)
        }),
    );
    assert!(found(&cards.join(",")).is_empty());
    assert!(start.elapsed().as_secs() < 20);
}

/// Helpers without a concept, each of one parameter `x`, and a computed
/// property `tried` marked as given.
fn with_helpers(helpers: &[(&str, &str, &str)], marks: &str, kind: &str, f: &str) -> Set {
    let mut cards: Vec<String> = helpers
        .iter()
        .map(|(name, result, f)| {
            let (parameters, f) = f.split_once(": ").expect("parameters");
            let parameters = parameters.replace(',', r#"",""#);
            let result = match *result {
                "" => String::new(),
                kind => format!(r#""result":{},"#, result_of_helper(kind)),
            };
            format!(
                r#""{name}":{{"form":"helper","parameters":["{parameters}"],{result}"formula":{}}}"#,
                formula(f)
            )
        })
        .collect();
    cards.push(format!(
        r#""tried":{{"form":"computed","concept":"Rental","open":false,"result":{},{marks}"formula":{}}}"#,
        result(kind),
        formula(f)
    ));
    rental(&cards.join(","))
}

fn result_of_helper(kind: &str) -> String {
    format!(r#"{{"type":"{kind}"}}"#)
}

/// `computed.1` through helpers: the part a helper reads, and no other.
#[test]
fn only_the_part_read_of_a_parameter_is_passed_on() {
    let open = r#""personal":false,"#;
    let helpers = [
        ("where_of", "", "x: x.where"),
        ("note_of", "", "x: x.note"),
        ("phone_of", "", "x: x.phone"),
        ("last_of", "", "x: (helper phone_of x.previous)"),
        ("same", "collection", "x: x"),
        ("set_a", "record", "x,y: (with x a y)"),
        ("start_of", "", "x: x.start"),
    ];
    let checks = |kind: &str, f: &str| -> Vec<&'static str> {
        let set = with_helpers(&helpers, open, kind, f);
        set.findings.iter().map(|f| f.check).collect()
    };
    for f in [
        "(helper where_of (record who= this.phone where= this.note))",
        "(helper note_of this.previous)",
        "(helper phone_of (record phone= this.note))",
        "(let [r r.b] (helper set_a (record a= 'none b= this.note) this.phone))",
        "(let [m m.note] (single (helper same (list (record note= this.note phone= this.phone)))))",
        "(let [r r.where] (if this.late (record who= this.phone where= 'x) (record where= 'y)))",
        "(text (let [r r.start] (range this.start T)))",
        "(text (helper start_of (range this.start T)))",
    ] {
        assert_eq!(checks("text", f), Vec::<&str>::new(), "{f}");
    }
    for f in [
        "(helper where_of (record who= this.note where= this.phone))",
        "(helper phone_of this.previous)",
        "(helper last_of this)",
        "(helper phone_of (record phone= this.phone))",
        "(let [r r.a] (helper set_a (record a= 'none b= this.note) this.phone))",
        "(let [r r.b] (helper set_a (record a= 'none b= this.phone) this.note))",
        "(single (helper same (list this.phone)))",
        "(iterate initial= this.phone step= [x x] until= [x #t] limit= 1)",
        "(fold (all Rental) order_by= [x x.start] initial= 'none step= [s,x x.phone])",
        "(max (list T))",
    ] {
        let expected: &[&str] = if f == "(max (list T))" {
            &["CALC-8"]
        } else {
            &["computed.1"]
        };
        assert_eq!(checks("text", f), expected, "{f}");
    }
}

/// CALC-12 through what a helper is given: the entity of the rule itself.
#[test]
fn a_rule_that_comes_back_through_a_helper_is_found() {
    let checks = |f: &str, g: &str| -> Vec<&'static str> {
        let set = with_helpers(&[("of", "", f)], "", "money", g);
        set.findings.iter().map(|f| f.check).collect()
    };
    // The helper uses itself, for whatever entity.
    assert_eq!(
        checks("x: (+ x.tried 5:IDR)", "(helper of this)"),
        ["CALC-12"]
    );
    assert_eq!(
        checks("x: (+ x.tried 5:IDR)", "(helper of this.previous)"),
        ["CALC-12"]
    );
    // A record with a part of that name is no entity.
    assert_eq!(
        checks("x: x.tried", "(helper of (record tried= this.price))"),
        Vec::<&str>::new()
    );
    // What a helper is given is no use of the helper.
    assert_eq!(
        checks("x: (* x 2)", "(helper of this.previous.tried)"),
        Vec::<&str>::new()
    );
}

/// CALC-12: the parameters come back as they were, through every rule.
#[test]
fn parameters_come_back_in_their_places() {
    let two = |p: &str, a: &str, q: &str, b: &str| {
        let card = |name: &str, p: &str, f: &str| {
            let p = p.replace(',', r#"",""#);
            format!(
                r#""{name}":{{"form":"computed","concept":"Rental","open":false,"parameters":["{p}"],"result":{},"formula":{}}}"#,
                result("number"),
                formula(f)
            )
        };
        found(&format!("{},{}", card("ca", p, a), card("cb", q, b)))
    };
    let none = Vec::<&str>::new();
    let cb = "(this.previous.ca q)";
    assert_eq!(two("p", "(this.previous.cb p)", "q", cb), none);
    assert_eq!(two("p", "(let [r (this.previous.cb r)] p)", "q", cb), none);
    assert_eq!(two("p", "(this.previous.cb (+ p 1))", "q", cb), ["CALC-12"]);
    let cb = "(this.previous.ca r q)";
    assert_eq!(two("p,o", "(this.previous.cb o p)", "q,r", cb), none);
    assert_eq!(two("p,o", "(this.previous.cb p o)", "q,r", cb), ["CALC-12"]);
    // Read with parameters, a part of what it is given is an entity.
    assert_eq!(two("p", "(p.who.ca (+ 1 1))", "q", "1"), ["CALC-12"]);
    assert_eq!(two("p", "(p.who.ca p)", "q", "1"), none);
    // A name given to another value is not the parameter.
    assert_eq!(
        two(
            "p",
            "(single (each (list (+ p 1)) [p (this.previous.ca p)]))",
            "q",
            "q"
        ),
        ["CALC-12"]
    );
}

/// Helpers that each read their neighbours, on another entity: allowed, and
/// what any of them passes on reaches every one.
#[test]
fn a_loop_of_many_helpers_is_followed_to_its_end() {
    let name = |n: usize| format!("h{n:02}");
    let mut cards: Vec<String> = (0..40)
        .map(|n| {
            let up = if n < 39 {
                format!("this.previous.{}", name(n + 1))
            } else {
                "'z".into()
            };
            let down = if n > 0 {
                format!("this.previous.{}", name(n - 1))
            } else {
                "this.phone".into()
            };
            helper(&name(n), &format!("(if this.late {up} {down})"))
        })
        .collect();
    assert!(found(&cards.join(",")).is_empty());
    for n in [0, 20, 39] {
        let f = formula(&format!("this.{}", name(n)));
        cards.push(format!(
            r#""p{n}":{{"form":"computed","concept":"Rental","open":false,"result":{{"type":"text"}},"personal":false,"formula":{f}}}"#
        ));
    }
    assert_eq!(found(&cards.join(",")), ["computed.1"; 3]);
}

/// CALC-34: contributions may be given a name.
#[test]
fn contributions_are_combined_by_any_name() {
    let open = |f: &str| {
        found(&format!(
            r#""o":{{"form":"computed","concept":"Rental","open":true,"result":{},"formula":{}}}"#,
            result("money"),
            formula(f)
        ))
    };
    assert!(open("(let [k (max (sum k) 0:IDR)] contributions)").is_empty());
    assert_eq!(open("(let [k (single k)] contributions)"), ["CALC-34"]);
}

/// CALC-11.
#[test]
fn the_level_of_a_rule_is_of_all_it_uses() {
    let fold = "(fold (all Rental) order_by= [x x.start] initial= 0:IDR step= [s,x (+ s x.price)])";
    let again = "(iterate initial= 0:IDR step= [x x] until= [x #t] limit= 3)";
    let cards = [
        helper("one", "this.price"),
        helper("two", fold),
        helper("uses_two", "(+ this.two this.one)"),
        helper("three", "(+ this.previous.three this.two)"),
        helper("four", again),
        helper("uses_four", "(+ this.three this.four)"),
    ];
    let set = rental(&cards.join(","));
    let level = |name: &str| set.levels[&format!("a/rental/{name}")];
    let all = ["one", "two", "uses_two", "three", "four", "uses_four"].map(level);
    assert_eq!(all, [1, 2, 2, 3, 4, 4]);
}

/// `computed.1` and `computed.2` of a contribution: it has no mark of its
/// own, so where the greatest of them is given as it is, the marks of what it
/// adds to hold.
#[test]
fn a_contribution_handed_on_is_held_to_the_marks_of_what_it_adds_to() {
    let checks = |marks: &str, rule: &str, adds: &str| {
        found(&format!(
            r#""born":{{"form":"property","personal":true,"type":{{"type":"date"}}}},
               "signed":{{"form":"property","named_only":true,"type":{{"type":"date"}}}},
               "last":{{"form":"computed","concept":"Rental","open":true,{marks}"result":{{"type":"date"}},"formula":{}}},
               "mine":{{"form":"contribution","to":{{"concept":"Rental","property":"last"}},"formula":{}}}"#,
            formula(rule),
            formula(adds)
        ))
    };
    let none = Vec::<&str>::new();
    let open = r#""personal":false,"#;
    for rule in [
        "(max contributions)",
        "(min contributions)",
        "(let [k (max k)] contributions)",
        "(if this.late this.start (max contributions))",
    ] {
        assert_eq!(checks(open, rule, "this.born"), ["computed.1"], "{rule}");
        assert_eq!(checks(open, rule, "this.signed"), ["computed.2"], "{rule}");
        assert_eq!(checks(open, rule, "this.start"), none, "{rule}");
        let closed = r#""personal":true,"#;
        assert_eq!(checks(closed, rule, "this.born"), none, "{rule}");
    }
    // What is worked out of them hands none on.
    let rule = "(if (any_match contributions [x (= x T)]) this.start T)";
    assert_eq!(checks(open, rule, "this.born"), none);
}

/// More parts read of one parameter than are followed one by one: none is
/// lost.
#[test]
fn a_part_read_after_many_others_is_passed_on_too() {
    let open = r#""personal":false,"#;
    for count in [5, 17, 63, 64, 65, 100] {
        let many: String = (0..count).map(|n| format!(" x.q{n}")).collect();
        let helpers = [(
            "block",
            "",
            &*format!("x: (join (list{many} x.phone) with= ',)"),
        )];
        let checks = |f: &str| -> Vec<&'static str> {
            let set = with_helpers(&helpers, open, "text", f);
            set.findings.iter().map(|f| f.check).collect()
        };
        let parts = |of: &str, phone: &str| -> String {
            let all: String = (0..count).map(|n| format!(" q{n}= {of}")).collect();
            format!("(helper block (record{all} phone= {phone}))")
        };
        assert_eq!(checks("(helper block this)"), ["computed.1"], "{count}");
        let personal = parts("this.note", "this.phone");
        assert_eq!(checks(&personal), ["computed.1"], "{count}");
        // Deeper in a part read after many others.
        let deep = [(
            "block",
            "",
            &*format!("x: (join (list{many} x.who.phone) with= ',)"),
        )];
        let set = with_helpers(&deep, open, "text", "(helper block (record who= this))");
        let found: Vec<_> = set.findings.iter().map(|f| f.check).collect();
        assert_eq!(found, ["computed.1"], "{count}");
        // By a name that is no property's, the last of them.
        let named = parts("this.note", "this.note");
        let last = format!(" q{}= this.note", count - 1);
        let hidden = named.replace(&last, &last.replace("note", "phone"));
        assert_eq!(checks(&hidden), ["computed.1"], "{count}");
        // Past what is followed one by one, a part read by the name of a
        // personal property is taken for it.
        let expected: &[&str] = if count < 64 { &[] } else { &["computed.1"] };
        assert_eq!(checks(&named), expected, "{count}");
    }
}

/// However deep: past what is followed, nothing is lost.
#[test]
fn a_part_read_deep_in_records_is_passed_on_too() {
    for deep in 1..14 {
        let path = ".zz".repeat(deep);
        let reads = |last: &str| format!("x: x{path}.{last}");
        let mut given = "this".to_string();
        for _ in 0..deep {
            given = format!("(record zz= {given})");
        }
        let checks = |last: &str| -> Vec<&'static str> {
            let helpers = [("inside", "", &*reads(last))];
            let f = format!("(helper inside {given})");
            let set = with_helpers(&helpers, r#""personal":false,"#, "text", &f);
            set.findings.iter().map(|f| f.check).collect()
        };
        assert_eq!(checks("phone"), ["computed.1"], "{deep}");
        assert_eq!(checks("note"), Vec::<&str>::new(), "{deep}");
    }
}

/// CALC-11 and CALC-12 through a record or a list a helper is given.
#[test]
fn a_rule_read_in_a_record_or_a_list_is_used() {
    let set = |f: &str, g: &str| with_helpers(&[("of", "", f)], "", "money", g);
    let checks = |f: &str, g: &str| -> Vec<&'static str> {
        set(f, g).findings.iter().map(|f| f.check).collect()
    };
    let none = Vec::<&str>::new();
    let who = "r: (+ r.who.tried 5:IDR)";
    assert_eq!(checks(who, "(helper of (record who= this))"), ["CALC-12"]);
    assert_eq!(
        checks(
            "k: (+ 5:IDR (sum k [x x.tried]))",
            "(helper of (list this))"
        ),
        ["CALC-12"]
    );
    // Also where the part has the name of a property.
    let item = "r: (+ r.item.tried 5:IDR)";
    assert_eq!(checks(item, "(helper of (record item= this))"), ["CALC-12"]);
    let items = "k: (+ 5:IDR (sum k [x x.item.tried]))";
    let given = "(helper of (list (record item= this)))";
    assert_eq!(checks(items, given), ["CALC-12"]);
    // Or may be an entity.
    let either =
        "(helper of (if this.late (record who= this) (record who= (record tried= 0:IDR))))";
    assert_eq!(checks(who, either), ["CALC-12"]);
    // A part that is no entity uses nothing.
    let inner = "(helper of (record who= (record tried= this.price)))";
    assert_eq!(checks(who, inner), none);
    // After many others.
    let many: String = (0..40).map(|n| format!("(+ r.who.c{n} ")).collect();
    let last = format!("r: {many}r.who.tried{}", ")".repeat(40));
    let others: Vec<String> = (0..40)
        .map(|n| {
            format!(
                r#""c{n}":{{"form":"computed","concept":"Rental","open":false,"result":{},"formula":{}}}"#,
                result("money"),
                formula("5:IDR")
            )
        })
        .collect();
    let of = format!(
        r#""of":{{"form":"helper","parameters":["r"],"formula":{}}}"#,
        formula(last.strip_prefix("r: ").unwrap())
    );
    let tried = format!(
        r#""tried":{{"form":"computed","concept":"Rental","open":false,"result":{},"formula":{}}}"#,
        result("money"),
        formula("(helper of (record who= this))")
    );
    assert_eq!(
        found(&format!("{},{of},{tried}", others.join(","))),
        ["CALC-12"]
    );
    // By a computed property that is given the record.
    let takes = |f: &str| {
        format!(
            r#""takes":{{"form":"computed","concept":"Rental","open":false,"parameters":["r"],"result":{},"formula":{}}},
               "gives":{{"form":"computed","concept":"Rental","open":false,"result":{},"formula":{}}}"#,
            result("money"),
            formula(f),
            result("money"),
            formula("(this.takes (record who= this))")
        )
    };
    assert_eq!(found(&takes("r.who.gives")), ["CALC-12", "CALC-12"]);
    assert!(found(&takes("r.who.price")).is_empty());

    let again = "(iterate initial= 0:IDR step= [x x] until= [x #t] limit= 3)";
    let cards = [
        helper("again", again),
        format!(
            r#""of":{{"form":"helper","parameters":["r"],"formula":{}}}"#,
            formula("r.who.again")
        ),
        // It only hands on what it is given, as a part of another record.
        format!(
            r#""hands":{{"form":"helper","parameters":["r"],"formula":{}}}"#,
            formula("(helper reads (record you= r))")
        ),
        format!(
            r#""reads":{{"form":"helper","parameters":["r"],"formula":{}}}"#,
            formula("r.you.who.again")
        ),
        helper("calls", "(helper of (record who= this))"),
        helper("calls_too", "(helper hands (record who= this))"),
    ];
    let linked = rental(&cards.join(","));
    assert!(linked.findings.is_empty(), "{:?}", linked.findings);
    for name in ["calls", "of", "calls_too", "hands", "reads"] {
        assert_eq!(linked.levels[&format!("a/rental/{name}")], 4, "{name}");
    }
}

/// The same where one helper puts what it is given in a record, or takes it
/// out of one, for another.
#[test]
fn a_rule_read_through_two_helpers_is_used() {
    let set = |first: &str, second: &str, rule: &str, f: &str| {
        let second = second.replace("RULE", rule);
        let again = "(iterate initial= 0:IDR step= [x x] until= [x #t] limit= 3)";
        let helpers = [("first", "", first), ("second", "", &*second)];
        let cards: Vec<String> = helpers
            .iter()
            .map(|(name, _, f)| {
                let f = formula(f.strip_prefix("r: ").unwrap());
                format!(r#""{name}":{{"form":"helper","parameters":["r"],"formula":{f}}}"#)
            })
            .chain([helper("again", again)])
            .chain([format!(
                r#""tried":{{"form":"computed","concept":"Rental","open":false,"result":{},"formula":{}}}"#,
                result("money"),
                formula(f)
            )])
            .collect();
        rental(&cards.join(","))
    };
    for (first, second, f) in [
        (
            "r: (helper second (record you= r))",
            "r: r.you.RULE",
            "(helper first this)",
        ),
        (
            "r: (helper second (list r))",
            "r: (sum r [x x.RULE])",
            "(helper first this)",
        ),
        (
            "r: (let [k (helper second k)] (record you= r))",
            "r: r.you.RULE",
            "(helper first this)",
        ),
        (
            "r: (helper second r.who)",
            "r: r.RULE",
            "(helper first (record who= this))",
        ),
        (
            "r: (sum r [x (helper second x.who)])",
            "r: r.RULE",
            "(helper first (list (record who= this)))",
        ),
    ] {
        let used = set(first, second, "tried", f);
        assert!(
            used.findings.iter().any(|f| f.check == "CALC-12"),
            "{first}"
        );
        let used = set(first, second, "again", f);
        assert!(used.findings.is_empty(), "{first}: {:?}", used.findings);
        for name in ["first", "second", "tried"] {
            let level = used.levels[&format!("a/rental/{name}")];
            assert_eq!(level, 4, "{first}: {name}");
        }
    }
}

/// Sound: one part read of a large record a helper gives; and a helper used
/// again through a computed property with parameters.
#[test]
fn what_is_not_read_is_not_passed_on() {
    let open = r#""personal":false,"#;
    let lines: String = (0..60)
        .map(|n| format!(" k{n}= (record v= this.note)"))
        .collect();
    let cards = [
        helper("every", &format!("(record{lines} tel= this.phone)")),
        format!(
            r#""line":{{"form":"helper","parameters":["p"],"formula":{}}}"#,
            formula("p.every.k0.v")
        ),
        helper(
            "two",
            "(record a= this.note b= this.phone c= (this.previous.back 1))",
        ),
        helper("one", "this.two.a"),
        format!(
            r#""back":{{"form":"computed","concept":"Rental","open":false,"parameters":["n"],"result":{},"formula":{}}}"#,
            result("number"),
            formula("(+ (length this.one) n)")
        ),
    ];
    let tried = |f: &str| {
        let card = format!(
            r#""tried":{{"form":"computed","concept":"Rental","open":false,"result":{},{open}"formula":{}}}"#,
            result("text"),
            formula(f)
        );
        let set = rental(&format!("{},{card}", cards.join(",")));
        let of_it = set.findings.iter().filter(|f| f.path.contains("tried"));
        of_it.map(|f| f.check).collect::<Vec<_>>()
    };
    assert_eq!(tried("(helper line this)"), Vec::<&str>::new());
    assert_eq!(tried("this.one"), Vec::<&str>::new());
    assert_eq!(tried("this.two.b"), ["computed.1"]);
}

/// CALC-12: a parameter read through a helper that gives `this` is still the
/// parameter.
#[test]
fn a_parameter_through_a_helper_that_gives_this_is_itself() {
    let cards = |given: &str| {
        let f = formula(&format!(
            "(if this.late p.late (this.previous.again {given}))"
        ));
        found(&format!(
            r#"{},"again":{{"form":"helper","concept":"Rental","parameters":["p"],"formula":{f}}}"#,
            helper("me", "this")
        ))
    };
    assert!(cards("p").is_empty());
    assert!(cards("p.me").is_empty());
    assert_eq!(cards("p.previous"), ["CALC-12"]);
}

/// CALC-53: a date moved by what is not whole days is never computable,
/// however long; by whole days in hours it is.
#[test]
fn a_date_is_moved_by_whole_days_only() {
    for (by, warned) in [
        ("36:hour", true),
        ("1.5:day", true),
        ("0.5:week", true),
        ("90:minute", true),
        ("2:day", false),
        ("1:week", false),
        ("48:hour", false),
        // Six whole months.
        ("0.5:year", false),
        ("0.5:month", true),
    ] {
        let (findings, warnings) = tried("date", &format!("(+ this.start {by})"));
        assert!(findings.is_empty(), "{by}: {findings:?}");
        assert_eq!(!warnings.is_empty(), warned, "{by}: {warnings:?}");
    }
}

/// A formula as deep as a document may be, asked for by a thread with the
/// smallest stack in use.
#[test]
fn the_deepest_formula_does_not_hang_on_the_stack_of_who_asks() {
    let mut f = "this.price".to_string();
    for _ in 0..235 {
        f = format!("(+ {f} 5:IDR)");
    }
    let card = format!(
        r#""deep":{{"form":"computed","concept":"Rental","open":false,"result":{},"formula":{}}}"#,
        result("money"),
        formula(&f)
    );
    assert!(found(&card).is_empty());
}
