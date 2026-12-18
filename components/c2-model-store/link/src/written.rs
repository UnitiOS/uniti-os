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
    /// A duration that is not a whole number of days, weeks, months, or
    /// years.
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
    let (days, of): (u128, u128) = match unit.iter().next() {
        Some((code, 1)) if unit.len() == 1 => match code.as_str() {
            "second" => (1, 86_400),
            "minute" => (1, 1_440),
            "hour" => (1, 24),
            "day" | "month" => (1, 1),
            // Half a year is six whole months.
            "year" => (12, 1),
            "week" => (7, 1),
            _ => return false,
        },
        _ => return false,
    };
    let (whole, part) = digits.split_once('.').unwrap_or((digits, ""));
    let below = u32::try_from(part.len())
        .ok()
        .and_then(|n| 10_u128.checked_pow(n)?.checked_mul(of));
    let above = format!("{whole}{part}").parse::<u128>().ok();
    match (above.and_then(|n| n.checked_mul(days)), below) {
        (Some(above), Some(below)) => above % below != 0,
        _ => false,
    }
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
