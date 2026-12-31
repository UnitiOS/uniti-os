use std::collections::BTreeMap;

use read_gate::door_1::{Claims, Number, Reason};
use shared::canonical::canonical;

use super::*;

const ONE: &str = "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11";

fn id() -> Id {
    Id::parse(ONE).expect("an identifier")
}

fn json(of: &str) -> Json {
    shared::json::read(of).expect("our JSON")
}

fn written(of: &Json) -> String {
    String::from_utf8(canonical(of)).expect("text")
}

const HEAD: Head<'_> = Head {
    valid: "2026-12-01",
    known: "2026-12-30T09:00:00+07:00",
    now: false,
    request: 17,
};

fn cell(of: Cell) -> String {
    written(&HEAD.cell(&of))
}

fn shown(of: Value) -> Cell {
    Cell::Shown(Shown::Value(of))
}

fn text_of(of: &str) -> Value {
    Value::Text {
        text: of.into(),
        lang: None,
    }
}

#[test]
fn a_task_tells_its_end_though_the_rest_is_closed() {
    let told = HEAD.my_task(None, (1_798_600_000, 1_798_599_940));
    let of = |part: &str| written(told.get(part).expect("told"));
    assert_eq!(
        of("ends"),
        r#"{"at":"2026-12-30T03:06:40+00:00","seconds_left":"60"}"#
    );
    assert!(of("task").contains(r#""code":"closed""#));
    assert_eq!(of("limits"), "[]");
    // Nothing is sent, so that nobody thinks another could be asked for.
    assert!(nothing(&json("{}")).is_ok());
    assert!(nothing(&json(&format!(r#"{{"task": "{ONE}"}}"#))).is_err());
}

/// D-25, D-102: never empty, nor 0, in silence.
#[test]
fn every_kind_of_cell_says_what_it_is() {
    assert_eq!(
        cell(shown(text_of("Camar"))),
        r#"{"values":[{"text":"Camar"}]}"#
    );
    for none in [
        shown(Value::Empty),
        shown(text_of("")),
        Cell::Shown(Shown::List {
            of: Vec::new(),
            ordered: false,
        }),
    ] {
        assert_eq!(cell(none), r#"{"empty":true}"#);
    }
    let closed =
        r#"{"signal":{"again":"person_needed","code":"closed","text":{"text":"Closed to you."}}}"#;
    assert_eq!(cell(Cell::Closed), closed);
    let not = cell(Cell::NotComputable(Reason::DivisionByZero));
    let why = r#""code":"not_computable","reason":"division by zero""#;
    assert!(not.contains(why), "{not}");
    // A fault, with the number of the request (D-240).
    let fault = cell(Cell::Failed);
    assert!(
        fault.contains(r#""code":"system_error","request":"17""#),
        "{fault}"
    );
    // Of several, one that is closed is said beside the others.
    let several = Cell::Shown(Shown::List {
        of: vec![Shown::Value(Value::Entity(id())), Shown::Closed],
        ordered: false,
    });
    let several = cell(several);
    let is = format!(r#"{{"values":[{{"entity":"{ONE}"}},{closed}]}}"#);
    assert_eq!(several, is);
}

/// What is read can be sent back as it is.
#[test]
fn a_value_is_written_as_a_call_writes_it() {
    let number = Number::percent("150").expect("a number").expect("one");
    let is = r#"{"values":[{"number":"1.5"}]}"#;
    assert_eq!(cell(shown(Value::Number(number))), is);
    let rate = unit("IDR/day").expect("a unit");
    assert_eq!(written(&rate), r#"{"IDR":"1","day":"-1"}"#);
    let sent = format!(r#"{{"number":"50000","unit":{}}}"#, written(&rate));
    let is = kernel::Value::Number {
        number: "50000".into(),
        unit: Some("IDR/day".into()),
    };
    assert_eq!(crate::value::value(&json(&sent)), Ok(is));
    for (of, is) in [
        (Value::YesNo(false), r#"{"yes_no":false}"#),
        (Value::Choice("a/b/c".into()), r#"{"choice":"a/b/c"}"#),
        (
            Value::Entity(id()),
            r#"{"entity":"8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11"}"#,
        ),
    ] {
        assert_eq!(cell(shown(of)), format!(r#"{{"values":[{is}]}}"#));
        assert!(crate::value::value(&json(is)).is_ok(), "{is}");
    }
}

fn list(more: bool, closed: bool) -> List {
    let entity = Entity {
        id: id(),
        concepts: vec!["a/b/C".into()],
        properties: BTreeMap::new(),
        claims: None,
    };
    List {
        of: vec![entity],
        more,
        closed,
        scope: Scope::AsFarAsYouMaySee,
    }
}

/// F-74, F-90: any other could choose the same name.
#[test]
fn the_name_an_agent_gave_itself_is_told_as_its_claim() {
    let mut of = list(false, false);
    assert!(!written(&HEAD.list(&of, true)).contains("claims"));
    let mut told = |from: Option<&str>| {
        of.of[0].claims = Some(Claims {
            name: "a/b/name".into(),
            from: from.map(str::to_owned),
        });
        written(&HEAD.one(&of.of[0], of.scope))
    };
    let is = concat!(
        r#""claims":{"from":"claude.example","property":"a/b/name","#,
        r#""text":"This is what it calls itself."}"#
    );
    assert!(told(Some("claude.example")).contains(is));
    assert!(told(None).contains(r#"a/b/name","signal":{"again":"person_needed""#));
}

#[test]
fn a_list_says_whether_there_are_more_and_what_was_closed_of_what_it_was_asked_by() {
    let head = concat!(
        r#""scope":{"text":"As far as you may see."},"#,
        r#""times":{"known":"2026-12-30T09:00:00+07:00","now":false,"valid":"2026-12-01"}"#
    );
    let told = written(&HEAD.list(&list(true, false), true));
    assert!(
        told.starts_with(&format!(r#"{{"after":"{ONE}","#)),
        "{told}"
    );
    assert!(
        told.contains(r#""more":true"#) && told.ends_with(&format!("{head}}}")),
        "{told}"
    );
    // A search has no next page.
    let told = written(&HEAD.list(&list(true, false), false));
    assert!(
        told.contains(r#""more":true"#) && !told.contains("after"),
        "{told}"
    );
    let told = written(&HEAD.list(&list(false, true), true));
    assert!(
        told.contains(r#""more":false"#) && !told.contains("after"),
        "{told}"
    );
    assert!(told.contains(r#""signal":{"again":"person_needed","code":"closed""#));
}

#[test]
fn what_is_asked_is_read_strictly() {
    let read = reads(
        What::List,
        &json(r#"{"properties": ["a/b/c"], "most": "500"}"#),
    );
    let read = read.expect("read");
    let part = Part {
        after: None,
        most: Some(500),
    };
    assert_eq!(read.asks, Asks::List { part });
    assert_eq!(read.properties, Some(vec!["a/b/c".to_owned()]));
    let Asks::List { part } = reads(What::List, &json("{}")).expect("read").asks else {
        panic!("a list")
    };
    // Entities times names: as many as one answer holds, and no more.
    let page = |most, cells| Part { after: None, most }.page(cells).ok();
    assert_eq!((page(None, 0), page(None, 3)), (Some(50), Some(50)));
    assert_eq!((page(None, 100), page(None, 200)), (Some(50), Some(25)));
    assert_eq!((page(Some(50), 100), page(Some(51), 100)), (Some(50), None));
    assert_eq!((page(None, 5_000), page(None, 5_001)), (Some(1), None));
    assert_eq!(part.most, None);
    let names = |name: &str| {
        let given = format!(r#"{{"properties": ["{name}"]}}"#);
        reads(What::List, &json(&given)).is_ok()
    };
    assert!(names(&"a".repeat(200)) && !names(&"a".repeat(201)));
    assert!(!names("a/b/\\u0001") && !names("a/b/é"));

    let one = |more: &str| format!(r#"{{"entity": "{ONE}"{more}}}"#);
    let at = reads(
        What::Read,
        &json(&one(r#", "known": "1970-01-01T07:00:01+07:00""#)),
    );
    let at = at.expect("read").at;
    assert_eq!(at.known.map(|(_, seconds)| seconds), Some(1));

    let wrong = [
        (What::Read, "{}".to_owned()),
        (What::Read, r#"{"entity": "Camar"}"#.to_owned()),
        (What::Read, one(r#", "properties": "a/b/c""#)),
        (What::Read, one(r#", "properties": [true]"#)),
        (What::Read, one(r#", "valid": "yesterday""#)),
        // An instant alone: a day is not over at one moment.
        (What::Read, one(r#", "known": "2026-12-01""#)),
        (What::Read, one(r#", "most": "5""#)),
        (What::Read, one(r#", "position": "5""#)),
        (What::List, r#"{"most": "0"}"#.to_owned()),
        (What::List, r#"{"most": "501"}"#.to_owned()),
        (What::List, r#"{"most": "+5"}"#.to_owned()),
        (What::List, r#"{"after": "5"}"#.to_owned()),
        (What::List, one("")),
        // Of which property, where each has a page of its own?
        (What::Referring, one(&format!(r#", "after": "{ONE}""#))),
        (What::Referring, one(r#", "most": "500""#)),
        // More than an answer is to hold, or a line to wait for.
        (
            What::Read,
            one(&format!(
                r#", "properties": [{}"a/b/c"]"#,
                r#""a/b/c","#.repeat(100)
            )),
        ),
        (What::List, "[]".to_owned()),
    ];
    for (what, given) in wrong {
        let why = reads(what, &json(&given)).expect_err(&given);
        assert_eq!(why.code, Code::NotReadable);
        assert!(!why.why.contains("Camar"), "what was sent is not repeated");
    }
    let long = format!(r#"{{"words": "{}"}}"#, "é ".repeat(101));
    assert!(finds(&json(&long)).is_err());
    assert!(finds(&json(&long.replacen("é é", "é", 1))).is_ok());
    for given in [
        r#"{"concept": "a/b/C"}"#,
        r#"{"text": "a"}"#,
        r#"{"concept": "a/b/C", "text": "  "}"#,
        r#"{"concept": "a/b/C", "text": "a", "known": "2026-12-01T00:00:00+07:00"}"#,
    ] {
        assert!(searches(&json(given)).is_err(), "{given}");
    }
    for given in [
        r#"{"what": "list"}"#,
        r#"{"address": "a/b/C"}"#,
        r#"{"address": "a/b/C", "what": "write"}"#,
    ] {
        assert!(joint(&json(given)).is_err(), "{given}");
    }
}
