//! **Numbers, in MCP's own envelope alone** (F-84, point 3). The system's
//! reader refuses every number, `null`, and key written twice; what MCP asks
//! of its messages holds numbers. So a number, or a `null`, is marked in the
//! text first, and the one reader of the system reads all of it. What a tool
//! is given is ours, and holds none.

use shared::canonical::canonical;
use shared::json::{Json, read};

use crate::{Refusal, unread};

/// Before a number or a `null`, read as a text. No text of a request begins
/// so: one that does is not read at all.
const MARK: char = '\0';
const MARK_WRITTEN: &str = "\\u0000";

/// One message; `None`: it is no JSON document, or none we read.
pub(crate) fn message(body: &[u8]) -> Option<Json> {
    let text = marked(std::str::from_utf8(body).ok()?)?;
    read(&text).ok().filter(no_key_is_marked)
}

/// The whole number that this is.
pub(crate) fn whole(of: &Json) -> Option<&str> {
    let number = of.as_text()?.strip_prefix(MARK)?;
    let digits = number.strip_prefix('-').unwrap_or(number);
    digits.bytes().all(|b| b.is_ascii_digit()).then_some(number)
}

/// The text that this is, and not a number.
pub(crate) fn text(of: &Json) -> Option<&str> {
    of.as_text().filter(|t| !t.starts_with(MARK))
}

/// How many are asked for: taken as a number too, for models write one.
const MOST: &str = "most";

/// What a door that reads is given, in our writing.
pub(crate) fn ours(of: &Json) -> Result<Json, Refusal> {
    Ok(match of {
        Json::Text(t) if t.starts_with(MARK) => {
            return Err(unread(match &t[1..] {
                "null" => "`null` is not used: a part that is not there is left out",
                _ => "a number is written as a text, between quotation marks",
            }));
        }
        Json::Text(_) | Json::YesNo(_) => of.clone(),
        Json::List(all) => Json::List(all.iter().map(ours).collect::<Result<_, _>>()?),
        Json::Object(parts) => {
            let parts = parts.iter().map(|(k, v)| {
                let v = match whole(v) {
                    Some(number) if k == MOST => Json::Text(number.to_owned()),
                    _ => ours(v)?,
                };
                Ok((k.clone(), v))
            });
            Json::Object(parts.collect::<Result<_, Refusal>>()?)
        }
    })
}

/// A number in a schema, whose own words take one: written by [`schemas`].
pub(crate) fn number(of: usize) -> Json {
    Json::Text(format!("{MARK}{of}"))
}

/// What holds schemas, written with their numbers.
pub(crate) fn schemas(of: &Json) -> String {
    let written = canonical(of);
    let written = String::from_utf8_lossy(&written);
    // A quotation mark inside a text has a stroke before the one that ends
    // it, so that nothing written in one is taken for a number.
    let mark = format!("\"{MARK_WRITTEN}");
    let mut parts = written.split(&mark);
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        match part.split_once('"') {
            Some((digits, rest)) if digits.bytes().all(|b| b.is_ascii_digit()) => {
                out.push_str(digits);
                out.push_str(rest);
            }
            _ => {
                out.push('"');
                out.push_str(MARK_WRITTEN);
                out.push_str(part);
            }
        }
    }
    out
}

fn no_key_is_marked(of: &Json) -> bool {
    match of {
        Json::Text(_) | Json::YesNo(_) => true,
        Json::List(all) => all.iter().all(no_key_is_marked),
        Json::Object(parts) => {
            (parts.iter()).all(|(k, v)| !k.starts_with(MARK) && no_key_is_marked(v))
        }
    }
}

fn marked(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len() + 64);
    let (mut from, mut i) = (0, 0);
    while let Some(b) = bytes.get(i) {
        let ends = match b {
            b'"' => {
                i += 1;
                if text[i..].starts_with(MARK_WRITTEN) {
                    return None;
                }
                while !matches!(bytes.get(i)?, b'"') {
                    i += if bytes[i] == b'\\' { 2 } else { 1 };
                }
                i += 1;
                continue;
            }
            b'-' | b'0'..=b'9' => {
                let part = |b: &u8| b.is_ascii_digit() || b"+-.eE".contains(b);
                let more = bytes[i..].iter().take_while(|b| part(b)).count();
                Some(i + more).filter(|to| is_number(&text[i..*to]))?
            }
            b'n' if text[i..].starts_with("null") => i + 4,
            _ => {
                i += 1;
                continue;
            }
        };
        out.push_str(&text[from..i]);
        out.push('"');
        out.push_str(MARK_WRITTEN);
        out.push_str(&text[i..ends]);
        out.push('"');
        (from, i) = (ends, ends);
    }
    out.push_str(&text[from..]);
    Some(out)
}

/// As JSON writes one (RFC 8259, section 6).
fn is_number(of: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let of = of.strip_prefix('-').unwrap_or(of);
    let (of, power) = match of.split_once(['e', 'E']) {
        Some((of, power)) => (of, Some(power.strip_prefix(['+', '-']).unwrap_or(power))),
        None => (of, None),
    };
    let (whole, part) = match of.split_once('.') {
        Some((whole, part)) => (whole, Some(part)),
        None => (of, None),
    };
    digits(whole)
        && (whole == "0" || !whole.starts_with('0'))
        && part.is_none_or(digits)
        && power.is_none_or(digits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_is_written_in_a_schema_alone() {
        let of = |v: Json| schemas(&Json::Object(vec![("maxItems".into(), v)]));
        assert_eq!(of(number(100)), r#"{"maxItems":100}"#);
        let sly = "\"\u{0}7\"";
        let written = of(Json::Text(sly.into()));
        let back = read(&written).expect("JSON");
        assert_eq!(back.get("maxItems").and_then(Json::as_text), Some(sly));
        // Taken as one from a model, where so many are asked for.
        let asks = message(br#"{"with": {"most": 7}}"#).expect("a message");
        let given = ours(&asks).expect("ours");
        let most = given.get("with").and_then(|w| w.get("most"));
        assert_eq!(most.and_then(Json::as_text), Some("7"));
        for bad in [r#"{"most": 7.5}"#, r#"{"most": null}"#, r#"{"more": 7}"#] {
            assert!(ours(&message(bad.as_bytes()).expect("a message")).is_err());
        }
    }

    #[test]
    fn a_number_is_read_as_json_writes_it_and_no_other_way() {
        let read = |s: &str| message(format!(r#"{{"a": {s}}}"#).as_bytes());
        for good in ["0", "-1", "12", "1.5", "2e3", "-0.1E-7", "null", "[1,null]"] {
            assert!(read(good).is_some(), "{good}");
        }
        for bad in [
            "01", "1.", ".5", "+1", "1e", "--1", "1a", "nul", "NaN", "1 2",
        ] {
            assert!(read(bad).is_none(), "{bad}");
        }
        assert!(message(br#"{1: 2}"#).is_none(), "a key is a text");
        assert!(message(br#"{"a": "\u00001"}"#).is_none(), "a mark is ours");
        assert!(message(br#"{"a": "1"#).is_none());
        assert!(message(br#"{"a": "\"#).is_none());
        let of = message(br#"{"a": "say \"7\", null"}"#).expect("a text");
        assert_eq!(of.get("a").and_then(text), Some(r#"say "7", null"#));
    }
}
