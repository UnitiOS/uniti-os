//! What no example of the standard says: where computing ends without a
//! result. The rest is held against the standard's examples, which the
//! module lifecycle runs (its `door/tests/examples.rs`).

use std::path::PathBuf;

use evaluator_value::{Reason, Time};
use kernel::{AsOf, Kernel, door_9};
use model_store::door_14::{BinaryOp, Node, Plans, Rule, RuleKind, Value as Written};

use crate::compute::{Env, Evaluator};
use crate::facts::Facts;
use crate::operations::pick;
use crate::value::{Computed, Fault, NESTED, Stop, Value};

fn kernel(name: &str) -> (PathBuf, Kernel) {
    let at = std::env::temp_dir().join(format!("uniti-formula-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let kernel = door_9::birth(&at, door_9::Kind::Test, "+07:00").expect("a kernel");
    (at, kernel)
}

fn number(n: &str) -> Node {
    Node::Value(Written::Number {
        number: n.into(),
        unit: None,
    })
}

fn helper(formula: Node) -> Rule {
    Rule {
        kind: RuleKind::Helper,
        module: "a/b@v1".into(),
        concept: None,
        parameters: 1,
        result: None,
        formula,
        reads: Default::default(),
        message: Default::default(),
    }
}

fn eval(name: &str, rules: Vec<(&str, Rule)>, node: &Node) -> Computed<Value> {
    let (at, kernel) = kernel(name);
    let mut plans = Plans::default();
    plans
        .rules
        .extend(rules.into_iter().map(|(a, r)| (a.to_owned(), r)));
    let facts = Facts::new(&kernel, AsOf::Position(0), None, 7 * 3600);
    let evaluator = Evaluator::new(&plans, std::rc::Rc::new(facts), 7 * 3600);
    let t = Time::read("2026-12-20").expect("a date");
    let found = evaluator.eval(&Env::at(t, false), node);
    let _ = std::fs::remove_dir_all(&at);
    found
}

fn call(argument: Node) -> Node {
    Node::Helper {
        rule: "a/b/down".into(),
        args: vec![argument],
    }
}

fn add_one() -> Node {
    Node::Binary {
        op: BinaryOp::Add,
        a: Box::new(Node::Local(0)),
        b: Box::new(number("1")),
    }
}

/// A rule that uses itself with other arguments for ever ends in an error,
/// never in a result, and never stops the program.
#[test]
fn rules_without_end_are_an_error() {
    let found = eval(
        "deep",
        vec![("a/b/down", helper(call(add_one())))],
        &call(number("0")),
    );
    assert!(
        matches!(found, Err(Stop::Fault(Fault::TooDeep))),
        "{found:?}"
    );
}

#[test]
fn a_rule_back_at_itself_is_a_cycle() {
    let same = helper(call(Node::Local(0)));
    let found = eval("cycle", vec![("a/b/down", same)], &call(number("0")));
    let reason = match found {
        Err(Stop::Reason { reason, .. }) => Some(reason),
        _ => None,
    };
    assert_eq!(reason, Some(Reason::Cycle));
}

/// CALC-51: what is not used is not computed.
#[test]
fn a_name_not_used_is_never_computed() {
    let body = Node::Let {
        value: Box::new(Node::NotBuilt("nothing".into())),
        body: Box::new(number("7")),
    };
    let found = eval("unused", Vec::new(), &body).expect("a number");
    assert!(matches!(found, Value::Number(n) if n.to_string() == "7"));
    let nested = Node::Value(Written::Number {
        number: "9".repeat(200_000),
        unit: None,
    });
    let found = eval("long", Vec::new(), &nested);
    assert!(matches!(found, Err(Stop::Fault(Fault::TooLarge))));
}

/// `x = x`, of a value that many lists deep.
fn nested(lists: usize) -> Node {
    let list = |inner| Node::List(vec![inner]);
    Node::Let {
        value: Box::new((0..lists).fold(number("1"), |inner, _| list(inner))),
        body: Box::new(Node::Binary {
            op: BinaryOp::Equal,
            a: Box::new(Node::Local(0)),
            b: Box::new(Node::Local(0)),
        }),
    }
}

/// F-39: to compare a value takes the stack for each it is nested in, so
/// that depth is counted too.
#[test]
fn a_value_nested_without_end_is_an_error() {
    let deepest = eval("nested", Vec::new(), &nested(NESTED)).expect("a value");
    assert_eq!(deepest, Value::YesNo(true));
    let found = eval("nested-more", Vec::new(), &nested(NESTED + 1));
    assert!(
        matches!(found, Err(Stop::Fault(Fault::TooDeep))),
        "{found:?}"
    );
}

/// One instant written at two offsets: of members with no order, the same
/// one is chosen however they came (CALC-14).
#[test]
fn of_two_that_are_equal_the_same_one_is_chosen() {
    let time = |s: &str| Value::Time(Time::read(s).expect("a time"));
    let here = time("2026-12-01T08:00:00+07:00");
    let there = time("2026-12-01T01:00:00+00:00");
    let chosen = |a: &Value, b: &Value| {
        let of = vec![a.clone(), b.clone()];
        pick(true, of, false, 0, &|_, _| None).expect("one")
    };
    assert_ne!(here, there);
    assert_eq!(chosen(&here, &there), chosen(&there, &here));
}
