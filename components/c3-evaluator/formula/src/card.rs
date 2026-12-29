//! What a rule gives, held against its card (CALC-8, CALC-21, CALC-24,
//! CALC-33, CALC-55).

use evaluator_value::{Number, Reason, Time};
use model_store::door_14::{Direction, Type, TypeKind};

use crate::operations::every;
use crate::value::{Computed, Value, not, wrong};

/// `last`: the value of a computed property, whose decimals end.
pub fn fits(address: &str, of: &Type, v: Value, last: bool) -> Computed<Value> {
    if v.is_empty() || !of.many {
        return one(address, of, v, last);
    }
    let k = v.members(address)?;
    let members = k.of.iter().map(|m| match m {
        // A collection of values (CALC-8): an empty one is none (F-40).
        Value::Empty => m.clone().used(address),
        m => one(address, of, m.clone(), last),
    });
    if k.ordered {
        return Ok(Value::collection(members.collect::<Computed<_>>()?, false));
    }
    Ok(Value::collection(every(members)?, false))
}

pub fn one(address: &str, of: &Type, v: Value, last: bool) -> Computed<Value> {
    let same = match (&v, of.kind) {
        (Value::Empty, _) => true,
        (Value::Number(n), TypeKind::Number) => {
            number(address, of, n, last)?;
            true
        }
        (Value::Text { .. }, TypeKind::Text)
        | (Value::YesNo(_), TypeKind::YesNo)
        | (Value::Time(Time::Date(_)), TypeKind::Date)
        | (Value::Time(Time::Instant(_)), TypeKind::Instant)
        | (Value::Choice(_), TypeKind::Choice)
        | (Value::Entity(_), TypeKind::Reference)
        | (Value::Collection(_), TypeKind::Collection)
        | (Value::Record(_), TypeKind::Record)
        | (Value::Range(_), TypeKind::Range) => true,
        _ => false,
    };
    if same {
        Ok(v)
    } else {
        wrong(format!(
            "{address} gives {}, another than its card says",
            v.word()
        ))
    }
}

fn number(address: &str, of: &Type, n: &Number, last: bool) -> Computed<()> {
    // A helper may leave out what is said of its number.
    let Some(direction) = of.direction else {
        return Ok(());
    };
    if !n.unit.measures(of.quantity.as_ref()) {
        // A zero without a unit (CALC-55); any other unit the same (F-37).
        let why = format!("{address} gives {n}, not in a unit of the quantity of its card");
        return not(Reason::UnitMismatch, why);
    }
    if last && !n.value.ends() {
        let why = format!("{address} gives {n}, whose decimals do not end");
        return not(Reason::NeedsRounding, why);
    }
    if last && direction == Direction::NoDirection && n.value.is_negative() {
        let why = format!("{address} gives {n}, and its card has no direction");
        return not(Reason::DirectionViolated, why);
    }
    Ok(())
}
