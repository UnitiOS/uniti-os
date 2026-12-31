//! A value, written as the module text writes one ("Values"): an object of
//! exactly one kind.

use kernel::{Id, Value};
use shared::json::Json;
use unicode_normalization::UnicodeNormalization;

use crate::{Refusal, unread};

/// Every text that comes in is put in the normal form NFC: a change of
/// shape, not of content (D-197, point 6). **Every value and every reason
/// passes here**: a longest text, once the system's owner has settled it
/// (F-95), is refused here.
pub fn nfc(s: &str) -> String {
    s.nfc().collect()
}

/// A number, a date, or a choice that is none goes on as written: the write
/// gate refuses it with its reason (D-194, point 3). What names no entity,
/// and a unit written in no way a unit is, have no form to go on in: they
/// are refused here (F-50).
pub fn value(v: &Json) -> Result<Value, Refusal> {
    let whole = || unread("a value is an object of one kind, as {\"text\": \"…\"}");
    let parts = v.as_object().ok_or_else(whole)?;
    let of = |key: &str| v.get(key).and_then(Json::as_text);
    let keys: Vec<&str> = parts.iter().map(|(k, _)| k.as_str()).collect();
    let only = |allowed: &[&str]| keys.iter().all(|k| allowed.contains(k));
    if let (Some(text), true) = (of("text"), only(&["text", "lang"])) {
        return Ok(Value::Text {
            text: nfc(text),
            lang: match v.get("lang") {
                None => None,
                Some(l) => Some(l.as_text().ok_or_else(whole)?.to_owned()),
            },
        });
    }
    if let (Some(number), true) = (of("number"), only(&["number", "unit"])) {
        return Ok(Value::Number {
            number: number.to_owned(),
            unit: v.get("unit").map(unit).transpose()?,
        });
    }
    if keys.len() != 1 {
        return Err(whole());
    }
    if let Some(Json::YesNo(x)) = v.get("yes_no") {
        return Ok(Value::YesNo(*x));
    }
    let word = parts[0].1.as_text().ok_or_else(whole)?;
    Ok(match keys[0] {
        "percent" => Value::Number {
            number: hundredth(word),
            unit: None,
        },
        "date" => Value::Date(word.to_owned()),
        "instant" => Value::Instant(word.to_owned()),
        "choice" => Value::Choice(word.to_owned()),
        "entity" => Value::Reference(entity(word)?),
        _ => return Err(whole()),
    })
}

pub fn entity(s: &str) -> Result<Id, Refusal> {
    Id::parse(s).ok_or_else(|| unread("an entity is named by its identifier"))
}

/// `{"IDR": "1", "day": "-1"}`, as a fact shows it: `IDR/day` (F-19).
fn unit(u: &Json) -> Result<String, Refusal> {
    let whole = || unread("a unit is a map from code to power, as {\"IDR\": \"1\"}");
    let mut parts: Vec<(&str, i64)> = Vec::new();
    for (code, power) in u.as_object().ok_or_else(whole)? {
        // A code is one word: `IDR/day` in its place would be read as two.
        let plain = |c: char| c.is_ascii_alphanumeric() || c == '_';
        if code.is_empty() || !code.chars().all(plain) {
            return Err(whole());
        }
        let written = power.as_text().ok_or_else(whole)?;
        let power: i64 = written.parse().map_err(|_| whole())?;
        // One way of writing: no sign or zero to spare.
        if power == 0 || power.to_string() != written {
            return Err(whole());
        }
        parts.push((code, power));
    }
    if parts.is_empty() {
        return Err(whole());
    }
    parts.sort_unstable();
    Ok(shared::unit::show(&parts))
}

/// The number before the sign `%`, divided by 100, exactly. One that is no
/// number keeps the sign, and so is none for the write gate either.
fn hundredth(percent: &str) -> String {
    if !shared::written::number(percent) {
        return format!("{percent}%");
    }
    let (sign, digits) = match percent.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", percent),
    };
    let (whole, part) = digits.split_once('.').unwrap_or((digits, ""));
    let whole = format!("{whole:0>3}");
    let (whole, moved) = whole.split_at(whole.len() - 2);
    let whole = match whole.trim_start_matches('0') {
        "" => "0",
        rest => rest,
    };
    let part = format!("{moved}{part}");
    match part.trim_end_matches('0') {
        "" if whole == "0" => "0".to_owned(),
        "" => format!("{sign}{whole}"),
        part => format!("{sign}{whole}.{part}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(s: &str) -> Result<Value, Refusal> {
        value(&shared::json::read(s).expect("JSON"))
    }

    #[test]
    fn a_percent_is_a_hundredth_exactly() {
        for (percent, number) in [
            ("5", "0.05"),
            ("12.5", "0.125"),
            ("100", "1"),
            ("250", "2.5"),
            ("-1000", "-10"),
            ("0", "0"),
            ("0.5", "0.005"),
        ] {
            assert_eq!(hundredth(percent), number, "{percent} %");
        }
    }

    #[test]
    fn a_value_is_carried_as_written() {
        let number = read(r#"{"number": "50000", "unit": {"day": "-1", "IDR": "1"}}"#);
        let expected = Value::Number {
            number: "50000".into(),
            unit: Some("IDR/day".into()),
        };
        assert_eq!(number, Ok(expected));
        // Not a number: the write gate's to refuse, not the door's.
        let abc = Value::Number {
            number: "abc".into(),
            unit: None,
        };
        assert_eq!(read(r#"{"number": "abc"}"#), Ok(abc));
        // "José" with its accent apart is the same name.
        let name = Value::Text {
            text: "Jos\u{e9}".into(),
            lang: None,
        };
        assert_eq!(read("{\"text\": \"Jose\u{301}\"}"), Ok(name));
    }

    #[test]
    fn what_is_no_value_is_never_guessed() {
        for s in [
            r#""Budi""#,
            r#"{}"#,
            r#"{"txt": "Budi"}"#,
            r#"{"text": "Budi", "date": "2026-12-01"}"#,
            r#"{"text": "Budi", "lang": true}"#,
            r#"{"entity": "budi"}"#,
            r#"{"yes_no": "true"}"#,
            r#"{"number": "5", "unit": {}}"#,
            r#"{"number": "5", "unit": {"IDR": "+1"}}"#,
            r#"{"number": "5", "unit": {"kg": "1", "IDR/day": "-1"}}"#,
            r#"{"number": "5", "unit": {"m²": "1"}}"#,
        ] {
            assert!(read(s).is_err(), "{s}");
        }
    }
}
