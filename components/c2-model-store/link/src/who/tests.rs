//! Whom the rules of a ward refuse, as far as who acts tells it.

use model_store_ir::Module;

/// `chief`, stated of a nurse; `is_chief`, computed from it; and the two ways
/// a rule asks it of who acts: at the time of recording, before the action.
const WARD: &str = r#"{"module":"u/ward","version":"v1",
    "forms":{"module":"1","concept":"1","property":"1","applies_to":"1","computed":"1","helper":"1",
      "contribution":"1","formula":"1","constraint":"1","change_rule":"1","action_kind":"1","action_parts":"1"},
    "content":{
      "Nurse":{"form":"concept"},"Shift":{"form":"concept"},"Bed":{"form":"concept"},
      "chief":{"form":"property","personal":false,"type":{"type":"yes_no"}},
      "day":{"form":"property","personal":false,"type":{"type":"date"}},
      "nurse":{"form":"property","personal":false,"type":{"type":"reference","to":"Nurse"}},
      "helpers":{"form":"property","personal":false,"type":{"type":"reference","to":"Nurse","many":true}},
      "is_chief":{"form":"computed","concept":"Nurse","personal":false,"result":{"type":"yes_no"},
        "formula":{"op":"get","name":"chief","from":{"op":"this"}}},
      "chief_at":{"form":"helper","parameters":["who","when"],"result":{"type":"yes_no"},
        "formula":{"op":"call","name":"at","args":[{"op":"name","name":"when"},
          {"op":"get","name":"is_chief","from":{"op":"name","name":"who"}}]}},
      "same":{"form":"helper","concept":"Shift","parameters":["who"],"result":{"type":"yes_no"},
        "formula":{"op":"equal","a":{"op":"get","name":"nurse","from":{"op":"this"}},"b":{"op":"name","name":"who"}}},
      "plan":{"form":"action_kind","entities":{"shift":{"concept":"Shift","is":"new"}},
        "given":{"day":{"entity":"shift","property":"day","required":true}}},
      "move":{"form":"action_kind","entities":{"shift":{"concept":"Shift","is":"existing"}},
        "given":{"day":{"entity":"shift","property":"day","required":true}}},
      "tidy":{"form":"action_kind","entities":{"shift":{"concept":"Shift","is":"existing"}},
        "given":{"day":{"entity":"shift","property":"day"},"nurse":{"entity":"shift","property":"nurse"}}},
      "help":{"form":"action_kind","entities":{"shift":{"concept":"Shift","is":"existing"}},
        "given":{"with":{"entity":"shift","property":"helpers","many":true,"required":true}}},
      "add_help":{"form":"action_kind","entities":{"shift":{"concept":"Shift","is":"existing"}},
        "given":{"with":{"entity":"shift","property":"helpers","required":true,"mode":"add"}}},
      "move_all":{"form":"action_kind","entities":{"shift":{"concept":"Shift","is":"existing","repeats":true}},
        "given":{"day":{"entity":"shift","property":"day","required":true}}},
      "correct":{"form":"action_kind","entities":{"what":{"is":"existing","which_concept":"any"}},
        "given":{"value":{"entity":"what","which_property":"any","mode":"correct","required":true}}},
      RULES},
    "applies_to":{"Nurse":{"chief":{}},"Shift":{"day":{},"nurse":{},"helpers":{}}}}"#;

const ACTOR: &str = r#"{"op":"get","name":"actor","from":{"op":"this_action"}}"#;
const RECORDED: &str = r#"{"op":"get","name":"recorded","from":{"op":"this_action"}}"#;

/// Whether who acts is the chief, at the time of recording.
fn chief() -> String {
    format!(r#"{{"op":"helper","name":"chief_at","args":[{ACTOR},{RECORDED}]}}"#)
}

fn before(x: &str) -> String {
    format!(r#"{{"op":"call","name":"before_action","args":[{x}]}}"#)
}

fn both(op: &str, a: &str, b: &str) -> String {
    format!(r#"{{"op":"{op}","a":{a},"b":{b}}}"#)
}

fn is_kind(name: &str) -> String {
    let kind = r#"{"op":"get","name":"kind","from":{"op":"this_action"}}"#;
    let there = format!(r#"{{"op":"call","name":"exists","args":[{kind}]}}"#);
    let same = both(
        "equal",
        kind,
        &format!(r#"{{"op":"name","name":"{name}"}}"#),
    );
    both("and", &there, &same)
}

fn when(condition: &str, then: &str) -> String {
    let yes = r#"{"op":"value","value":{"yes_no":true}}"#;
    format!(r#"{{"op":"if","condition":{condition},"then":{then},"else":{yes}}}"#)
}

/// The kinds that these rules refuse to some, by who they are alone.
fn kinds(rules: &str) -> Vec<String> {
    let text = WARD.replace("RULES", rules);
    let (m, findings) = model_store_read::read_text(&text).expect("a document");
    assert!(findings.is_empty(), "{findings:?}");
    let m: Module = m;
    let set = crate::link(&[("u/ward", "v1")], &[&m]);
    assert!(set.findings.is_empty(), "{:?}", set.findings);
    let who = crate::plans(&set, &[&m]).who;
    for refusing in who.kinds.values().flatten().flatten().flatten() {
        assert!(refusing.part < who.parts.len());
    }
    let name = |k: &String| k.trim_start_matches("u/ward/").to_owned();
    who.kinds.keys().map(name).collect()
}

fn constraint(formula: &str) -> Vec<String> {
    kinds(&format!(
        r#""rule":{{"form":"constraint","concept":"Shift","message":{{"en":"x"}},"formula":{formula}}}"#
    ))
}

fn change_rule(properties: &str, condition: &str) -> Vec<String> {
    kinds(&format!(
        r#""rule":{{"form":"change_rule","applies_to":{{"concept":"Shift","properties":[{properties}]}},
            "message":{{"en":"x"}},"condition":{condition}}}"#
    ))
}

const NONE: [&str; 0] = [];

/// Those that always record something of a shift: not one whose parts may
/// all be left out, nor whose list may be the one there already, nor one that
/// may be of no shift, nor of any concept.
#[test]
fn a_constraint_is_asked_of_what_is_surely_recorded() {
    assert_eq!(constraint(&before(&chief())), ["add_help", "move", "plan"]);
}

#[test]
fn a_change_rule_is_asked_of_what_is_there_and_surely_stated() {
    // A new one is not guarded.
    assert_eq!(change_rule(r#""day""#, &chief()), ["move"]);
    // One that is stated again as a whole is guarded, though it may be the same.
    assert_eq!(change_rule(r#""helpers""#, &chief()), ["add_help", "help"]);
    assert_eq!(change_rule(r#""nurse""#, &chief()), NONE);
}

/// Only where whichever property the caller names has a rule that says no.
#[test]
fn a_property_the_caller_names_may_be_any() {
    let rule = |name: &str, concept: &str, properties: &str| {
        format!(
            r#""{name}":{{"form":"change_rule","applies_to":{{"concept":"{concept}","properties":[{properties}]}},
                "message":{{"en":"x"}},"condition":{}}}"#,
            chief()
        )
    };
    let shifts = rule("shifts", "Shift", r#""day","nurse","helpers""#);
    let nurses = rule("nurses", "Nurse", r#""chief""#);
    assert_eq!(kinds(&shifts), ["add_help", "help", "move"]);
    let both = kinds(&format!("{shifts},{nurses}"));
    assert_eq!(both, ["add_help", "correct", "help", "move"]);
}

#[test]
fn the_kind_is_known() {
    let of = |name: &str, then: &str| constraint(&when(&is_kind(name), then));
    assert_eq!(of("plan", &before(&chief())), ["plan"]);
    // Neither of the two that are asked.
    assert_eq!(of("tidy", &before(&chief())), NONE);
    // Written the other way: either another kind, or by the chief.
    let not = format!(r#"{{"op":"not","x":{}}}"#, is_kind("plan"));
    assert_eq!(constraint(&both("or", &not, &before(&chief()))), ["plan"]);
    // Of parts joined, the one that asks who acts stands alone.
    let day =
        r#"{"op":"call","name":"exists","args":[{"op":"get","name":"day","from":{"op":"this"}}]}"#;
    assert_eq!(of("plan", &both("and", day, &before(&chief()))), ["plan"]);
}

/// Each says something else for another call, or is not known to say the
/// same: a no here would hide what may be done.
#[test]
fn what_looks_at_what_is_sent_tells_nothing() {
    let day =
        r#"{"op":"call","name":"exists","args":[{"op":"get","name":"day","from":{"op":"this"}}]}"#;
    let (yes, now) = (chief(), r#"{"op":"T"}"#);
    let is_chief = format!(r#"{{"op":"get","name":"is_chief","from":{ACTOR}}}"#);
    let at_t = format!(r#"{{"op":"helper","name":"chief_at","args":[{ACTOR},{now}]}}"#);
    let own = both(
        "equal",
        r#"{"op":"get","name":"nurse","from":{"op":"this"}}"#,
        ACTOR,
    );
    let through =
        format!(r#"{{"op":"get","name":"same","from":{{"op":"this"}},"args":[{ACTOR}]}}"#);
    let until = r#"{"op":"value","value":{"instant":"2026-12-01T09:00:00+07:00"}}"#;
    for formula in [
        // The other side may be yes.
        both("or", &before(&chief()), day),
        // Read with the action in it: it may give the right itself.
        yes,
        // At the time the caller writes on it.
        before(&is_chief),
        before(&at_t),
        // Of the shift itself, plainly and through a helper.
        own.clone(),
        before(&own),
        before(&through),
        // Only of some.
        when(day, &before(&chief())),
        // When, and not who.
        both("less", RECORDED, until),
    ] {
        assert_eq!(constraint(&formula), NONE, "{formula}");
    }
    // And what asks nobody who they are is no answer to who may.
    let never = r#"{"op":"value","value":{"yes_no":false}}"#;
    assert_eq!(constraint(&both("and", &is_kind("plan"), never)), NONE);
}

/// What adds to a computed property is read with it.
#[test]
fn what_adds_to_a_rule_counts_as_the_rule() {
    let rules = |formula: &str| {
        let on = format!(r#"{{"op":"get","name":"on_duty","from":{ACTOR}}}"#);
        let at = format!(r#"{{"op":"call","name":"at","args":[{RECORDED},{on}]}}"#);
        kinds(&format!(
            r#""on_duty":{{"form":"computed","concept":"Nurse","open":true,"personal":false,"result":{{"type":"yes_no"}},
                "formula":{{"op":"call","name":"any_match","args":[{{"op":"contributions"}},{{"bind":["c"],"body":{{"op":"name","name":"c"}}}}]}}}},
              "adds":{{"form":"contribution","to":{{"concept":"Nurse","property":"on_duty"}},"formula":{formula}}},
              "rule":{{"form":"constraint","concept":"Shift","message":{{"en":"x"}},"formula":{}}}"#,
            before(&at)
        ))
    };
    let chief = r#"{"op":"get","name":"chief","from":{"op":"this"}}"#;
    assert_eq!(rules(chief), ["add_help", "move", "plan"]);
}
