//! The operations on values that read no fact (`form/06` §2.5 – §2.9); those
//! on numbers and times alone are `evaluator-value`'s.

use std::cmp::Ordering;
use std::rc::Rc;

use evaluator_value::{Fraction, Number, Range, Reason, Time};
use model_store::door_14::{BinaryOp, Combine, Operation};

use crate::value::{Computed, Members, Stop, Value, not, wrong};

/// Where two choices stand in the ordered list they share, if they do.
pub type Places<'a> = dyn Fn(&str, &str) -> Option<(usize, usize)> + 'a;

/// The code list a unit is a choice of.
const UNIT_MODULE: &str = "uniti/unit";

/// `=`, for every kind of value (`form/06` §2.5). Of two collections with
/// one unordered, the order does not count; the number of times does.
pub fn equal(a: &Value, b: &Value, zone: i64) -> Computed<bool> {
    use Value as V;
    let what = "a comparison";
    Ok(match (a.clone().used(what)?, b.clone().used(what)?) {
        (V::Number(a), V::Number(b)) => a.compare(&b)? == Ordering::Equal,
        (V::Time(a), V::Time(b)) => a.compare(&b, zone) == Ordering::Equal,
        (V::Record(a), V::Record(b)) => {
            if a.len() != b.len() {
                return Ok(false);
            }
            let mut names: Vec<&Rc<str>> = a.iter().map(|(n, _)| n).collect();
            names.sort();
            let part = |r: &[(Rc<str>, Value)], name: &str| {
                r.iter().find(|(n, _)| **n == *name).map(|(_, v)| v.clone())
            };
            if !names.iter().all(|n| part(&b, n).is_some()) {
                return Ok(false);
            }
            for name in names {
                if let (Some(x), Some(y)) = (part(&a, name), part(&b, name))
                    && !equal(&x, &y, zone)?
                {
                    return Ok(false);
                }
            }
            true
        }
        (V::Collection(a), V::Collection(b)) => same_members(&a, &b, zone)?,
        (V::Range(a), V::Range(b)) => {
            a.start().compare(b.start(), zone) == Ordering::Equal
                && a.end().compare(b.end(), zone) == Ordering::Equal
        }
        (V::Text { text: a, lang: x }, V::Text { text: b, lang: y }) => a == b && x == y,
        (V::YesNo(a), V::YesNo(b)) => a == b,
        (V::Choice(a), V::Choice(b)) | (V::Kind(a), V::Kind(b)) => a == b,
        (V::Entity(a), V::Entity(b)) => a == b,
        (a, b) => return wrong(format!("{} is compared with {}", a.word(), b.word())),
    })
}

fn same_members(a: &Members, b: &Members, zone: i64) -> Computed<bool> {
    if a.of.len() != b.of.len() {
        return Ok(false);
    }
    if a.ordered && b.ordered {
        for (x, y) in a.of.iter().zip(b.of.iter()) {
            if !equal(x, y, zone)? {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    // With no order, every pair is compared, so that a pair that cannot be
    // is told whatever order they came in.
    let mut taken = vec![false; b.of.len()];
    let (mut all, mut failed) = (true, Vec::new());
    for x in a.of.iter() {
        let mut found = None;
        for (n, y) in b.of.iter().enumerate() {
            match equal(x, y, zone) {
                Ok(true) if !taken[n] && found.is_none() => found = Some(n),
                Ok(_) => {}
                Err(e) => failed.push(e),
            }
        }
        match found {
            Some(n) => taken[n] = true,
            None => all = false,
        }
    }
    match failed.is_empty() {
        true => Ok(all),
        false => Err(topmost(failed)),
    }
}

/// Every one of them, with no order among them: of several that fail, the
/// topmost reason (CALC-52).
pub fn every(of: impl Iterator<Item = Computed<Value>>) -> Computed<Vec<Value>> {
    let (mut values, mut failed) = (Vec::new(), Vec::new());
    for one in of {
        match one {
            Ok(v) => values.push(v),
            Err(e) => failed.push(e),
        }
    }
    match failed.is_empty() {
        true => Ok(values),
        false => Err(topmost(failed)),
    }
}

/// The order of two numbers of one unit, two times, or two choices of one
/// ordered list; `places` gives where they stand there.
pub fn order(a: &Value, b: &Value, zone: i64, places: &Places<'_>) -> Computed<Ordering> {
    let what = "a comparison";
    Ok(match (a.clone().used(what)?, b.clone().used(what)?) {
        (Value::Number(a), Value::Number(b)) => a.compare(&b)?,
        (Value::Time(a), Value::Time(b)) => a.compare(&b, zone),
        (Value::Choice(a), Value::Choice(b)) => match places(&a, &b) {
            Some((a, b)) => a.cmp(&b),
            None => return wrong(format!("{a} and {b} have no order")),
        },
        (a, b) => return wrong(format!("{} and {} have no order", a.word(), b.word())),
    })
}

/// `+ − × ÷`.
pub fn arithmetic(op: BinaryOp, a: Value, b: Value) -> Computed<Value> {
    let what = op.word();
    if matches!(op, BinaryOp::Add | BinaryOp::Subtract) {
        let a = a.used(what)?;
        if let Value::Time(t) = a {
            let by = b.number(what)?;
            let by = if op == BinaryOp::Add { by } else { by.neg() };
            return Ok(Value::Time(t.shift(&by)?));
        }
        let (a, b) = (a.number(what)?, b.number(what)?);
        let n = if op == BinaryOp::Add {
            a.add(&b)?
        } else {
            a.sub(&b)?
        };
        return Ok(Value::Number(n));
    }
    let (a, b) = (a.number(what)?, b.number(what)?);
    Ok(Value::Number(if op == BinaryOp::Multiply {
        a.mul(&b)?
    } else {
        a.div(&b)?
    }))
}

/// `t in r` for a range, `x in k` for a collection.
pub fn within(x: &Value, y: &Value, zone: i64) -> Computed<bool> {
    match y.clone().used("`in`")? {
        Value::Range(r) => Ok(r.holds(&x.clone().time("`in` a range")?, zone)),
        Value::Collection(k) if k.ordered => {
            for m in k.of.iter() {
                if equal(x, m, zone)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        // With no order, `x` is compared with every member: otherwise the
        // one it meets first would decide.
        Value::Collection(k) => {
            let same = k.of.iter().map(|m| equal(x, m, zone).map(Value::YesNo));
            Ok(every(same)?.contains(&Value::YesNo(true)))
        }
        v => wrong(format!(
            "`in` takes a range or a collection, not {}",
            v.word()
        )),
    }
}

/// The five ways members are combined, over the values given; `ordered`:
/// whether the order they come in means something.
pub fn combine(
    how: Combine,
    values: Vec<Value>,
    ordered: bool,
    zone: i64,
    places: &Places<'_>,
) -> Computed<Value> {
    match how {
        Combine::Sum => {
            let mut total = Number::plain(Fraction::ZERO);
            let (mut numbers, mut mixed) = (Vec::with_capacity(values.len()), false);
            for v in values {
                let n = v.number("sum")?;
                total = total.add(&n)?;
                mixed |= numbers.first().is_some_and(|m: &Number| m.unit != n.unit);
                numbers.push(n);
            }
            if mixed {
                let numbers: Vec<Value> = numbers.into_iter().map(Value::Number).collect();
                alike(&numbers, zone, places)?;
            }
            Ok(Value::Number(total))
        }
        Combine::AllMatch | Combine::AnyMatch => {
            let all = how == Combine::AllMatch;
            let mut result = all;
            for v in values {
                let x = v.yes_no("a condition")?;
                result = if all { result && x } else { result || x };
            }
            Ok(Value::YesNo(result))
        }
        Combine::Min | Combine::Max => pick(how == Combine::Max, values, ordered, zone, places),
    }
}

/// The smallest or the largest. A zero without a unit takes the unit of the
/// others, also when it is the one chosen (`form/06` §2.8). Of two that are
/// equal and written otherwise — one instant at two offsets —, the first if
/// they have an order, and the same one always if not.
pub fn pick(
    larger: bool,
    all: Vec<Value>,
    ordered: bool,
    zone: i64,
    places: &Places<'_>,
) -> Computed<Value> {
    let what = if larger { "max" } else { "min" };
    let mut values = all.iter().cloned();
    let Some(first) = values.next() else {
        return not(
            Reason::EmptyCollection,
            format!("{what} of an empty collection"),
        );
    };
    let mut best = first.used(what)?;
    let wanted = if larger {
        Ordering::Greater
    } else {
        Ordering::Less
    };
    for x in values {
        let mut x = x.used(what)?;
        if let (Value::Number(a), Value::Number(b)) = (&x, &best) {
            let (a, b) = (a.beside(b)?, b.beside(a)?);
            (x, best) = (Value::Number(a), Value::Number(b));
        }
        let found = order(&x, &best, zone, places)?;
        let other = || !ordered && found.is_eq() && x != best && form(&x) < form(&best);
        if found == wanted || other() {
            best = x;
        }
    }
    alike(&all, zone, places)?;
    Ok(best)
}

/// Whether every one of these can be compared with every other, as the
/// members of a summary must be (CALC-24). Asked once the result is there:
/// on the way to it a zero may have stood between two that cannot — 1 − 1,
/// then 5 kg — in one order of the members, and not in another.
fn alike(values: &[Value], zone: i64, places: &Places<'_>) -> Computed<()> {
    match unlike(values.iter(), &|a, b| order(a, b, zone, places)) {
        Some(why) => Err(why),
        None => Ok(()),
    }
}

/// `group(k, by: …)`: records `{key, members}`, with no order.
pub fn group(pairs: Vec<(Value, Value)>, ordered: bool, zone: i64) -> Computed<Value> {
    let groups = match ordered {
        true => by_the_first(pairs, zone)?,
        false => by_every(pairs, zone)?,
    };
    let records = groups.into_iter().map(|(key, members)| {
        record(vec![
            ("key", key),
            ("members", Value::collection(members, ordered)),
        ])
    });
    Ok(Value::collection(records.collect(), false))
}

type Groups = Vec<(Value, Vec<Value>)>;

/// Of members with an order: the first key of each group is its key.
fn by_the_first(pairs: Vec<(Value, Value)>, zone: i64) -> Computed<Groups> {
    let mut groups: Groups = Vec::new();
    for (member, key) in pairs {
        let mut found = None;
        for (n, (k, _)) in groups.iter().enumerate() {
            if equal(k, &key, zone)? && found.is_none() {
                found = Some(n);
            }
        }
        match found {
            Some(n) => groups[n].1.push(member),
            None => groups.push((key, vec![member])),
        }
    }
    Ok(groups)
}

/// Of members with none, the answer hangs on no order of theirs (CALC-52):
/// every two keys that differ are compared, so that a zero between two
/// units joins them by no accident; and of keys that are equal and written
/// otherwise — 0 and 0 IDR — [`form`] chooses the one told. One written the
/// same twice is compared with itself: a part of it that is empty is then
/// used, and told.
fn by_every(pairs: Vec<(Value, Value)>, zone: i64) -> Computed<Groups> {
    // Each key once, whether it came again, and which is each member's.
    let mut keys: Vec<&Value> = Vec::new();
    let (mut again, mut whose) = (Vec::new(), Vec::new());
    for (_, key) in &pairs {
        let of = keys.iter().position(|k| *k == key);
        match of {
            Some(n) => again[n] = true,
            None => {
                keys.push(key);
                again.push(false);
            }
        }
        whose.push(of.unwrap_or(keys.len() - 1));
    }
    // Of each key, the first it is equal to.
    let mut first: Vec<usize> = Vec::new();
    let (mut failed, mut apart) = (Vec::new(), false);
    for (n, key) in keys.iter().enumerate() {
        if again[n] {
            failed.extend(equal(key, key, zone).err());
        }
        let mut same = vec![false; n];
        for (m, other) in keys[..n].iter().enumerate() {
            match equal(other, key, zone) {
                Ok(x) => same[m] = x,
                Err(e) => failed.push(e),
            }
        }
        let of = same.iter().position(|x| *x).unwrap_or(n);
        apart |= (0..n).any(|m| same[m] != (first[m] == of));
        first.push(of);
    }
    if !failed.is_empty() {
        return Err(topmost(failed));
    }
    if apart {
        let why = "two keys that differ are both equal to a third";
        return not(Reason::UndefinedOrder, why);
    }
    let mut groups: Vec<(usize, Value, Vec<Value>)> = Vec::new();
    for (n, key) in keys.iter().enumerate() {
        match groups.iter_mut().find(|g| g.0 == first[n]) {
            Some(g) if form(key) < form(&g.1) => g.1 = (*key).clone(),
            Some(_) => {}
            None => groups.push((n, (*key).clone(), Vec::new())),
        }
    }
    for ((member, _), n) in pairs.iter().zip(whose) {
        if let Some(g) = groups.iter_mut().find(|g| g.0 == first[n]) {
            g.2.push(member.clone());
        }
    }
    Ok(groups.into_iter().map(|g| (g.1, g.2)).collect())
}

/// How a value is written, to choose always the same one of several that are
/// equal: with a unit before without, a date before an instant, with an
/// order before with none.
fn form(v: &Value) -> String {
    let all = |of: &[Value]| -> Vec<String> { of.iter().map(form).collect() };
    match v {
        Value::Number(n) => format!("{}{n}", u8::from(n.unit.is_none())),
        Value::Time(t) => format!("{}{t:?}", u8::from(matches!(t, Time::Instant(_)))),
        Value::Record(parts) => {
            let mut of: Vec<_> = parts.iter().map(|(n, v)| (n, form(v))).collect();
            of.sort();
            format!("{of:?}")
        }
        Value::Collection(m) => {
            let mut of = all(&m.of);
            if !m.ordered {
                of.sort();
            }
            format!("{}{of:?}", u8::from(!m.ordered))
        }
        v => format!("{v:?}"),
    }
}

pub fn record(parts: Vec<(&str, Value)>) -> Value {
    Value::record(parts.into_iter().map(|(n, v)| (n.into(), v)).collect())
}

fn single(k: Value) -> Computed<Value> {
    let k = k.members("single")?;
    match k.of.as_slice() {
        [one] => Ok(one.clone()),
        many => not(
            Reason::NotSingle,
            format!("the collection holds {} members", many.len()),
        ),
    }
}

/// `unit_of(n)`: its unit as a choice; empty for a number without one.
fn unit_of(v: Value) -> Computed<Value> {
    let n = v.number("unit_of")?;
    if n.unit.is_none() {
        return Ok(Value::Empty);
    }
    match n.unit.single() {
        Some(u) => Ok(Value::Choice(format!("{UNIT_MODULE}/{}", u.listed).into())),
        None => not(
            Reason::UnitMismatch,
            format!("unit_of({n}): its unit is not one code"),
        ),
    }
}

/// An operation on values alone, its arguments computed.
pub fn of_values(o: Operation, given: Vec<Value>, zone: i64) -> Computed<Value> {
    let mut given = given.into_iter();
    let mut next = || match given.next() {
        Some(v) => Ok(v),
        None => wrong("an operation with an argument missing"),
    };
    Ok(match o {
        Operation::Single => single(next()?)?,
        Operation::Count => {
            let n = next()?.members("count")?.of.len();
            Value::Number(Number::plain(Fraction::whole(n as i64)))
        }
        Operation::Exists => Value::YesNo(!next()?.is_empty()),
        Operation::UnitOf => unit_of(next()?)?,
        Operation::Power => {
            let (a, n) = (next()?.number("power")?, next()?.number("power")?);
            Value::Number(a.power(&n)?)
        }
        Operation::FloorMultiple => {
            let what = "floor_multiple";
            let (n, of) = (next()?.number(what)?, next()?.number(what)?);
            Value::Number(n.floor_multiple(&of)?)
        }
        Operation::Range => {
            let (a, b) = (next()?.time("range")?, next()?.time("range")?);
            Value::Range(Range::new(&a, &b, zone)?)
        }
        Operation::Overlap => {
            let (a, b) = (next()?.range("overlap")?, next()?.range("overlap")?);
            a.overlap(&b, zone).map_or(Value::Empty, Value::Range)
        }
        Operation::Append => append(next()?, next()?)?,
        Operation::Split => {
            let (r, step) = (next()?.range("split")?, next()?.number("split")?);
            let mut out = Vec::new();
            for piece in r.split(&step)? {
                out.push(Value::Range(piece?));
            }
            Value::collection(out, true)
        }
        Operation::NotComputable => match next()? {
            Value::Text { text, .. } => return not(Reason::DeclaredByRule, &*text),
            v => return wrong(format!("not_computable takes a text, not {}", v.word())),
        },
    })
}

fn append(k: Value, x: Value) -> Computed<Value> {
    let k = k.members("append")?;
    if !k.ordered {
        return wrong("append takes a collection that has an order");
    }
    let mut of = k.of.to_vec();
    of.push(x);
    Ok(Value::collection(of, true))
}

/// A part of a record or of a range; of an empty value, empty.
pub fn part(x: &Value, name: &str) -> Computed<Value> {
    match x {
        Value::Empty => Ok(Value::Empty),
        Value::Record(parts) => match parts.iter().find(|(n, _)| **n == *name) {
            Some((_, v)) => Ok(v.clone()),
            None => wrong(format!("the record has no part {name}")),
        },
        Value::Range(r) if name == "start" => Ok(Value::Time(r.start().clone())),
        Value::Range(r) if name == "end" => Ok(Value::Time(r.end().clone())),
        v => wrong(format!("{} has no part {name}", v.word())),
    }
}

/// `r with a: x`.
pub fn with(r: Value, name: &str, value: Value) -> Computed<Value> {
    match r.used("with")? {
        Value::Record(parts) => {
            let mut parts = parts.to_vec();
            match parts.iter_mut().find(|(n, _)| **n == *name) {
                Some(p) => p.1 = value,
                None => parts.push((name.into(), value)),
            }
            Ok(Value::record(parts))
        }
        v => wrong(format!("`with` takes a record, not {}", v.word())),
    }
}

/// Sorts by a comparison that may fail, keeping the order of equals. A
/// failure is given whatever else is: the topmost of the kinds met.
pub fn sort<T: Clone>(
    of: &[T],
    compare: &mut dyn FnMut(&T, &T) -> Computed<Ordering>,
) -> Computed<Vec<T>> {
    if of.len() < 2 {
        return Ok(of.to_vec());
    }
    let (a, b) = of.split_at(of.len() / 2);
    let (a, b) = match (sort(a, compare), sort(b, compare)) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(x), Err(y)) => return Err(topmost(vec![x, y])),
        (Err(e), _) | (_, Err(e)) => return Err(e),
    };
    let mut out = Vec::with_capacity(of.len());
    let (mut x, mut y) = (a.into_iter().peekable(), b.into_iter().peekable());
    while let (Some(p), Some(q)) = (x.peek(), y.peek()) {
        let next = if compare(p, q)? == Ordering::Greater {
            y.next()
        } else {
            x.next()
        };
        out.extend(next);
    }
    out.extend(x);
    out.extend(y);
    Ok(out)
}

/// Why some two keys cannot be compared, if any cannot: each is held against
/// one of every kind met before it.
pub fn unlike<'v>(
    keys: impl Iterator<Item = &'v Value>,
    order: &dyn Fn(&Value, &Value) -> Computed<Ordering>,
) -> Option<Stop> {
    let entity = |v: &Value| matches!(v, Value::Entity(_));
    let zero = |v: &Value| matches!(v, Value::Number(n) if n.unit.is_none() && n.value.is_zero());
    let (mut kinds, mut failed): (Vec<&Value>, Vec<Stop>) = (Vec::new(), Vec::new());
    // Entities have an order of their own; a zero is compared with any.
    for key in keys.filter(|v| !entity(v) && !zero(v)) {
        let mut new = true;
        for kind in &kinds {
            match order(kind, key) {
                Ok(_) => new = false,
                Err(e) => failed.push(e),
            }
        }
        if new {
            kinds.push(key);
        }
    }
    (!failed.is_empty()).then(|| topmost(failed))
}

/// Of several that failed with no order between them: the reason topmost in
/// the standard's table (CALC-52); a fault before any reason.
pub fn topmost(failed: Vec<Stop>) -> Stop {
    let place = |s: &Stop| match s {
        Stop::Fault(_) => None,
        Stop::Reason { reason, .. } => Some(*reason),
    };
    let mut failed = failed.into_iter();
    let first = failed.next().expect("one that failed");
    failed.fold(first, |a, b| if place(&b) < place(&a) { b } else { a })
}

/// A time as the kernel is asked: facts are valid from whole seconds, so a
/// time between two reads as the one before, or, as the end of a range, as
/// the one after.
pub fn asked(t: &Time, up: bool) -> kernel::Time {
    let clamped = |s: i64| shared::written::write_instant(s.clamp(FIRST, LAST), 0);
    let written = match t {
        Time::Date(_) => return kernel::Time::Date(t.to_string()),
        Time::Instant(i) => i.write().or_else(|| clamped(i.second(up))),
    };
    kernel::Time::Instant(written.unwrap_or_default())
}

/// The first and the last second that can be written, in UTC.
const FIRST: i64 = -62_167_219_200;
const LAST: i64 = 253_402_300_799;
