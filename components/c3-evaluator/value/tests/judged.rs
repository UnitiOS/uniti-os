//! The evaluator's values held against the standard's reference calculator
//! (CALC-19: the result is exactly the same, the kind of reason included),
//! on the cases `tools/corpus/values.py` draws; and the table of units
//! against the standard's list.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::path::PathBuf;

use evaluator_value::{Failure, Fraction, Number, Range, Time, Unit};
use shared::json::{self, Json};

/// The organisation's default zone in the cases.
const ZONE: i64 = 7 * 3600;

fn corpus() -> Option<PathBuf> {
    let corpus = std::env::var_os("UNITI_CORPUS");
    if corpus.is_none() {
        assert!(std::env::var_os("CI").is_none(), "UNITI_CORPUS is not set");
        eprintln!("values: UNITI_CORPUS not set; skipped (run scripts/ci/check.sh)");
    }
    corpus.map(PathBuf::from)
}

/// A decimal, or `n/d` where its decimals do not end.
fn number(s: &str) -> Number {
    let (value, unit) = match s.split_once(' ') {
        Some((value, unit)) => (value, read_unit(unit)),
        None => (s, Unit::None),
    };
    let (n, d) = value.split_once('/').unwrap_or((value, "1"));
    let read = |s| Fraction::read(s).unwrap_or_else(|| panic!("the number {s}"));
    Number::new(read(n).div(&read(d)).expect("not by zero"), unit)
}

/// A unit the calculator made, one with nothing above the line included,
/// which no fact can hold.
fn read_unit(s: &str) -> Unit {
    let (above, below) = match s.strip_prefix("1/") {
        Some(below) => (Unit::None, Unit::read(&below.replace('/', "·"))),
        None => return Unit::read(s).unwrap_or_else(|| panic!("the unit {s}")),
    };
    let below = below.unwrap_or_else(|| panic!("the unit {s}"));
    above.times(&below, -1).expect("a unit")
}

fn time(s: &str) -> Time {
    Time::read(s).unwrap_or_else(|| panic!("the time {s}"))
}

fn range(s: &str) -> Range {
    let (a, b) = s.split_once(" .. ").expect("a range");
    Range::new(&time(a), &time(b), ZONE).expect("in order")
}

fn write_range(r: &Range) -> String {
    format!("{} .. {}", r.start(), r.end())
}

fn yes_no(x: bool) -> String {
    if x { "yes" } else { "no" }.into()
}

/// The last piece of `split` ends with the range, at the range's own offset;
/// the calculator may write the same moment at the offset of its start.
fn same_pieces(got: &str, expected: &str) -> bool {
    match (got.rsplit_once(" .. "), expected.rsplit_once(" .. ")) {
        (Some((a, x)), Some((b, y))) => {
            a == b && time(x).compare(&time(y), ZONE) == Ordering::Equal
        }
        _ => false,
    }
}

/// What the evaluator gives for one case.
fn outcome(operation: &str, takes: &[&str]) -> Result<String, Failure> {
    let n = |i: usize| number(takes[i]);
    let t = |i: usize| time(takes[i]);
    let r = |i: usize| range(takes[i]);
    let u = |i: usize| match takes[i] {
        "" => Unit::None,
        unit => read_unit(unit),
    };
    Ok(match operation {
        "add" => n(0).add(&n(1))?.to_string(),
        "sub" => n(0).sub(&n(1))?.to_string(),
        "mul" => n(0).mul(&n(1))?.to_string(),
        "div" => n(0).div(&n(1))?.to_string(),
        "less" => yes_no(n(0).compare(&n(1))? == Ordering::Less),
        "equal" => yes_no(n(0).compare(&n(1))? == Ordering::Equal),
        "floor_multiple" => n(0).floor_multiple(&n(1))?.to_string(),
        "power" => n(0).power(&n(1))?.to_string(),
        "negate" => n(0).neg().to_string(),
        "beside" => n(0).beside(&n(1))?.to_string(),
        "convert" => n(0).convert(&u(1))?.to_string(),
        "shift" => t(0).shift(&n(1))?.to_string(),
        "difference" => t(0).until(&t(1), &u(2), ZONE)?.to_string(),
        "range" => write_range(&Range::new(&t(0), &t(1), ZONE)?),
        "before" => yes_no(t(0).compare(&t(1), ZONE) == Ordering::Less),
        "overlap" => match r(0).overlap(&r(1), ZONE) {
            Some(common) => write_range(&common),
            None => "empty".into(),
        },
        "in" => yes_no(r(1).holds(&t(0), ZONE)),
        "span" => r(0).span(&u(1), ZONE)?.to_string(),
        "split" => {
            let pieces = r(0).split(&n(1))?;
            pieces
                .map(|p| Ok(write_range(&p?)))
                .collect::<Result<Vec<_>, Failure>>()?
                .join(" ; ")
        }
        other => panic!("an operation not known: {other}"),
    })
}

#[test]
fn every_operation_gives_what_the_reference_calculator_gives() {
    let Some(corpus) = corpus() else { return };
    let cases = std::fs::read_to_string(corpus.join("values.tsv")).expect("values.tsv");
    let mut seen: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut wrong = Vec::new();
    for line in cases.lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        let [operation, takes @ .., expected] = parts.as_slice() else {
            panic!("a case: {line}");
        };
        let got = match outcome(operation, takes) {
            Ok(value) => value,
            Err(why) => format!("! {}", why.reason().expect("a result").written()),
        };
        let count = seen.entry(operation).or_default();
        count.0 += 1;
        count.1 += usize::from(expected.starts_with('!'));
        let same = got == *expected || operation == &"split" && same_pieces(&got, expected);
        if !same {
            wrong.push(format!("{line}\n    got {got}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong, the first:\n{}",
        wrong.len(),
        wrong[..wrong.len().min(8)].join("\n")
    );
    eprintln!("values: {seen:?} (cases, of them not computable)");
    assert_eq!(seen.len(), 19, "{seen:?}");
}

/// The fixed relations are written in our code, the codes in the standard's
/// list: neither has one the other lacks.
#[test]
fn the_table_of_units_is_the_standards_list() {
    let Some(corpus) = corpus() else { return };
    let path = corpus.join("standard/code-lists/uniti.unit@v1.json");
    let text = std::fs::read_to_string(path).expect("the standard's units in the corpus");
    let document = json::read(&text).expect("a document");
    let list = ["content", "Unit", "choices"]
        .into_iter()
        .try_fold(&document, |x, part| x.get(part));
    let Some(Json::List(choices)) = list else {
        panic!("the list of units");
    };
    let mut listed: Vec<&str> = choices.iter().filter_map(Json::as_text).collect();
    let mut ours: Vec<&str> = shared::unit::UNITS.iter().map(|u| u.listed).collect();
    listed.sort_unstable();
    ours.sort_unstable();
    assert_eq!(listed, ours);
}
