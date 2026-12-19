//! The values a module writes in its formulas, read (the module text format,
//! "Values").

use evaluator_value::{Number, Time, Unit};
use model_store::door_14::{Powers, Value as Written};

use crate::value::{Computed, Value, wrong};

pub fn unit(of: &Powers) -> Computed<Unit> {
    match Unit::of(of.iter().map(|(c, p)| (c.as_str(), *p)))? {
        Some(u) => Ok(u),
        None => wrong(format!("{of:?} is not a unit of the list")),
    }
}

pub fn written(v: &Written) -> Computed<Value> {
    Ok(match v {
        Written::Number { number, unit: of } => {
            let of = match of {
                Some(of) => unit(of)?,
                None => Unit::None,
            };
            match Number::read(number, of)? {
                Some(n) => Value::Number(n),
                None => return wrong(format!("{number:?} is not a number")),
            }
        }
        Written::Percent(number) => match Number::percent(number)? {
            Some(n) => Value::Number(n),
            None => return wrong(format!("{number:?} is not a number")),
        },
        Written::Text { text, lang } => Value::Text {
            text: text.as_str().into(),
            lang: lang.as_deref().map(Into::into),
        },
        Written::YesNo(x) => Value::YesNo(*x),
        Written::Date(s) | Written::Instant(s) => match Time::read(s) {
            Some(t) => Value::Time(t),
            None => return wrong(format!("{s:?} is not a time")),
        },
        Written::Choice(c) => Value::Choice(c.as_str().into()),
        // Of an example alone, whose runner knows its entities.
        Written::Entity(e) => return wrong(format!("{e} names no entity")),
        Written::Concept(c) => return wrong(format!("the concept {c} is no value")),
    })
}
