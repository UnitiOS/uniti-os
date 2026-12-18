//! A number written in a formula: what it can never be used for is known
//! before anything is computed.

use model_store_ir::{Argument, Node, Powers, Value};

pub(crate) struct Written {
    pub zero: bool,
    pub negative: bool,
    pub whole: bool,
    pub less_than_two: bool,
    /// 1 ÷ it ends as a decimal: it has no prime factor but 2 and 5.
    pub ends: bool,
    /// The number, where it is whole and not very large.
    pub value: Option<i64>,
    /// Hours, minutes, or seconds, less than a day.
    pub part_of_a_day: bool,
}

pub(crate) fn argument_number(a: Option<&Argument>) -> Option<Written> {
    match a {
        Some(Argument::Node(n)) => written_number(n),
        _ => None,
    }
}

pub(crate) fn written_number(n: &Node) -> Option<Written> {
    let (n, minus) = match n {
        Node::Negate(x) => (x.as_ref(), true),
        n => (n, false),
    };
    let (number, unit, percent) = match n {
        Node::Value(Value::Number { number, unit }) => (number, unit.as_ref(), false),
        Node::Value(Value::Percent(number)) => (number, None, true),
        _ => return None,
    };
    let digits = number.trim_start_matches('-');
    let zero = digits.chars().all(|c| matches!(c, '0' | '.'));
    let negative = !zero && (minus != number.starts_with('-'));
    let whole = zero || (!digits.contains('.') && (!percent || digits.ends_with("00")));
    let value = digits.parse::<i64>().ok().filter(|_| whole).map(|n| {
        let n = if percent { n / 100 } else { n };
        if negative { -n } else { n }
    });
    Some(Written {
        zero,
        negative,
        whole,
        less_than_two: negative || zero || value.is_some_and(|n| n < 2),
        ends: ends(digits),
        value,
        part_of_a_day: !zero && unit.is_some_and(|u| part_of_a_day(digits, u)),
    })
}

fn part_of_a_day(digits: &str, unit: &Powers) -> bool {
    let day = match unit.iter().next() {
        Some((code, 1)) if unit.len() == 1 => match code.as_str() {
            "hour" => 24,
            "minute" => 1_440,
            "second" => 86_400,
            _ => return false,
        },
        _ => return false,
    };
    let whole = digits.split('.').next().unwrap_or_default();
    whole.parse::<u32>().is_ok_and(|n| n < day)
}

fn ends(number: &str) -> bool {
    let digits: String = number.chars().filter(char::is_ascii_digit).collect();
    let Ok(mut v) = digits.parse::<u128>() else {
        return false;
    };
    if v == 0 {
        return true;
    }
    for p in [2, 5] {
        while v % p == 0 {
            v /= p;
        }
    }
    v == 1
}
