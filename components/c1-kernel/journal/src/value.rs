//! The writing of a value in the value store (F-2): one JSON object with
//! one key, its type, and the parts the type has.
//!
//! | Type | Written |
//! |---|---|
//! | Text | `{"text": "Sam", "lang": "id"}` — `lang` only when given |
//! | Number | `{"number": "150000", "unit": "standard/units/IDR"}` — `unit` only when given |
//! | Yes or no | `{"yes_no": true}` |
//! | Date | `{"date": "2026-10-06"}` |
//! | Instant | `{"instant": "2026-10-06T09:00:00+07:00"}` |
//! | Choice | `{"choice": "lena/guarantee/cash"}` |
//! | Reference | `{"reference": "8c21f0d4-…"}` |
//!
//! An action's own words — [`kernel_form::WORDS`] — are kept there too,
//! each as a JSON text.

use kernel_form::{Id, Value};
use shared::json::Json;

fn text(s: &str) -> Json {
    Json::Text(s.to_owned())
}

/// A value, written.
pub fn write(value: &Value) -> Json {
    let mut parts = match value {
        Value::Text { text: t, lang } => {
            let mut p = vec![("text".to_owned(), text(t))];
            if let Some(l) = lang {
                p.push(("lang".to_owned(), text(l)));
            }
            p
        }
        Value::Number { number, unit } => {
            let mut p = vec![("number".to_owned(), text(number))];
            if let Some(u) = unit {
                p.push(("unit".to_owned(), text(u)));
            }
            p
        }
        Value::YesNo(b) => vec![("yes_no".to_owned(), Json::YesNo(*b))],
        Value::Date(d) => vec![("date".to_owned(), text(d))],
        Value::Instant(i) => vec![("instant".to_owned(), text(i))],
        Value::Choice(c) => vec![("choice".to_owned(), text(c))],
        Value::Reference(r) => vec![("reference".to_owned(), text(r.as_str()))],
    };
    parts.sort_by(|a, b| a.0.cmp(&b.0));
    Json::Object(parts)
}

/// A value read back; `None` if it is not one written so, or not well
/// formed.
pub fn read(json: &Json) -> Option<Value> {
    read_tried(json).filter(|v| v.check().is_ok())
}

/// The same of a value that was tried and rejected: it may not be well formed.
pub fn read_tried(json: &Json) -> Option<Value> {
    let parts = json.as_object()?;
    let get = |k: &str| json.get(k).and_then(Json::as_text).map(str::to_owned);
    let only = |n: usize| parts.len() == n;
    Some(if let Some(t) = get("text") {
        let lang = get("lang");
        only(1 + usize::from(lang.is_some())).then_some(Value::Text { text: t, lang })?
    } else if let Some(n) = get("number") {
        let unit = get("unit");
        only(1 + usize::from(unit.is_some())).then_some(Value::Number { number: n, unit })?
    } else if let (Some(Json::YesNo(b)), true) = (json.get("yes_no"), only(1)) {
        Value::YesNo(*b)
    } else if !only(1) {
        return None;
    } else if let Some(d) = get("date") {
        Value::Date(d)
    } else if let Some(i) = get("instant") {
        Value::Instant(i)
    } else if let Some(c) = get("choice") {
        Value::Choice(c)
    } else {
        Value::Reference(Id::parse(&get("reference")?)?)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::canonical::canonical;

    #[test]
    fn every_type_there_and_back() {
        let values = [
            Value::Text {
                text: "Budi \"B\"\n".into(),
                lang: Some("id".into()),
            },
            Value::Text {
                text: String::new(),
                lang: None,
            },
            Value::Number {
                number: "-12.5".into(),
                unit: Some("standard/units/IDR".into()),
            },
            Value::Number {
                number: "3".into(),
                unit: None,
            },
            Value::YesNo(false),
            Value::Date("2026-10-06".into()),
            Value::Instant("2026-10-06T09:00:00+07:00".into()),
            Value::Choice("lena/guarantee/cash".into()),
            Value::Reference(Id::parse("8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11").unwrap()),
        ];
        for v in values {
            let written = canonical(&write(&v));
            let back = shared::json::read(std::str::from_utf8(&written).unwrap()).unwrap();
            assert_eq!(read(&back), Some(v));
        }
        assert_eq!(
            String::from_utf8(canonical(&write(&Value::Number {
                number: "150000".into(),
                unit: Some("standard/units/IDR".into()),
            })))
            .unwrap(),
            r#"{"number":"150000","unit":"standard/units/IDR"}"#
        );
    }

    #[test]
    fn what_is_not_a_value_is_refused() {
        for bad in [
            r#"{}"#,
            r#"{"date": "2026-02-30"}"#,
            r#"{"date": "2026-10-06", "lang": "id"}"#,
            r#"{"choice": "cash"}"#,
            r#"{"reference": "not-an-id"}"#,
            r#"{"colour": "red"}"#,
            r#"["text"]"#,
        ] {
            assert_eq!(read(&shared::json::read(bad).unwrap()), None, "{bad}");
        }
    }
}
