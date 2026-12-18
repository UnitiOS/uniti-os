//! A strict reader of the system's JSON: the module document (the module
//! text format, principles 2 and 8) and the kernel's journal (F-2) are
//! written alike.
//!
//! Strict on purpose: a JSON number, `null`, and a key written twice cannot
//! be seen once a general reader has read the text, so they are refused here,
//! while reading — `json.no_number` and `json.key_twice`, which the module
//! text names `module.2` and `module.1`. Objects keep their keys in the order
//! written; the canonical form sorts them.

use std::collections::BTreeSet;
use std::fmt;

/// A value. There is no number and no null: the system writes neither — a
/// number is written as text, a part that is not there is left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    Text(String),
    YesNo(bool),
    List(Vec<Json>),
    /// Keys in the order written; never two equal keys.
    Object(Vec<(String, Json)>),
}

impl Json {
    /// The value of a key of an object.
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(parts) => parts.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_text(&self) -> Option<&str> {
        match self {
            Json::Text(t) => Some(t),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&[(String, Json)]> {
        match self {
            Json::Object(parts) => Some(parts),
            _ => None,
        }
    }
}

/// Why a text is not a module document at all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadError {
    /// `json` when the text is not JSON; `json.no_number` for a JSON number
    /// or `null`; `json.key_twice` for a key written twice.
    pub check: &'static str,
    pub message: String,
    /// Byte offset in the text.
    pub at: usize,
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at byte {}: {}", self.check, self.at, self.message)
    }
}

impl std::error::Error for ReadError {}

/// Reads a whole document. Nothing may follow the value but white space.
pub fn read(text: &str) -> Result<Json, ReadError> {
    let mut r = Reader {
        s: text.as_bytes(),
        i: 0,
    };
    r.space();
    let value = r.value(0)?;
    r.space();
    if r.i != r.s.len() {
        return Err(r.error("json", "text after the document"));
    }
    Ok(value)
}

/// Deeper than this, a document is refused rather than risk the stack.
const MAX_DEPTH: usize = 256;

struct Reader<'a> {
    s: &'a [u8],
    i: usize,
}

impl Reader<'_> {
    fn error(&self, check: &'static str, message: &str) -> ReadError {
        ReadError {
            check,
            message: message.to_string(),
            at: self.i,
        }
    }

    fn space(&mut self) {
        while let Some(b' ' | b'\t' | b'\n' | b'\r') = self.s.get(self.i) {
            self.i += 1;
        }
    }

    fn word(&mut self, word: &[u8]) -> bool {
        if self.s[self.i..].starts_with(word) {
            self.i += word.len();
            true
        } else {
            false
        }
    }

    fn value(&mut self, depth: usize) -> Result<Json, ReadError> {
        if depth > MAX_DEPTH {
            return Err(self.error("json", "the document is nested too deeply"));
        }
        match self.s.get(self.i) {
            None => Err(self.error("json", "the text ends where a value is expected")),
            Some(b'{') => self.object(depth),
            Some(b'[') => self.list(depth),
            Some(b'"') => Ok(Json::Text(self.text()?)),
            Some(b't') if self.word(b"true") => Ok(Json::YesNo(true)),
            Some(b'f') if self.word(b"false") => Ok(Json::YesNo(false)),
            Some(b'n') if self.s[self.i..].starts_with(b"null") => Err(self.error(
                "json.no_number",
                "`null` is not used: a part that is not there is left out",
            )),
            Some(b'-' | b'0'..=b'9') => Err(self.error(
                "json.no_number",
                "a JSON number is not allowed: numbers are written as text",
            )),
            Some(_) => Err(self.error("json", "not a JSON value")),
        }
    }

    fn object(&mut self, depth: usize) -> Result<Json, ReadError> {
        self.i += 1; // {
        let mut parts: Vec<(String, Json)> = Vec::new();
        let mut keys: BTreeSet<String> = BTreeSet::new();
        self.space();
        if self.s.get(self.i) == Some(&b'}') {
            self.i += 1;
            return Ok(Json::Object(parts));
        }
        loop {
            self.space();
            if self.s.get(self.i) != Some(&b'"') {
                return Err(self.error("json", "a key is expected"));
            }
            let at = self.i;
            let key = self.text()?;
            if !keys.insert(key.clone()) {
                return Err(ReadError {
                    check: "json.key_twice",
                    message: format!("key written twice: {key:?}"),
                    at,
                });
            }
            self.space();
            if self.s.get(self.i) != Some(&b':') {
                return Err(self.error("json", "`:` is expected after a key"));
            }
            self.i += 1;
            self.space();
            let value = self.value(depth + 1)?;
            parts.push((key, value));
            self.space();
            match self.s.get(self.i) {
                Some(b',') => self.i += 1,
                Some(b'}') => {
                    self.i += 1;
                    return Ok(Json::Object(parts));
                }
                _ => return Err(self.error("json", "`,` or `}` is expected")),
            }
        }
    }

    fn list(&mut self, depth: usize) -> Result<Json, ReadError> {
        self.i += 1; // [
        let mut members = Vec::new();
        self.space();
        if self.s.get(self.i) == Some(&b']') {
            self.i += 1;
            return Ok(Json::List(members));
        }
        loop {
            self.space();
            members.push(self.value(depth + 1)?);
            self.space();
            match self.s.get(self.i) {
                Some(b',') => self.i += 1,
                Some(b']') => {
                    self.i += 1;
                    return Ok(Json::List(members));
                }
                _ => return Err(self.error("json", "`,` or `]` is expected")),
            }
        }
    }

    /// A string, its escapes undone. The input is UTF-8 already (a `&str`).
    fn text(&mut self) -> Result<String, ReadError> {
        self.i += 1; // "
        let mut out = String::new();
        let mut start = self.i;
        loop {
            match self.s.get(self.i) {
                None => return Err(self.error("json", "a text is not closed")),
                Some(b'"') => {
                    out.push_str(self.slice(start));
                    self.i += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    out.push_str(self.slice(start));
                    self.i += 1;
                    let c = match self.s.get(self.i) {
                        Some(b'"') => '"',
                        Some(b'\\') => '\\',
                        Some(b'/') => '/',
                        Some(b'b') => '\u{8}',
                        Some(b'f') => '\u{c}',
                        Some(b'n') => '\n',
                        Some(b'r') => '\r',
                        Some(b't') => '\t',
                        Some(b'u') => {
                            self.i += 1;
                            let c = self.unicode_escape()?;
                            out.push(c);
                            start = self.i;
                            continue;
                        }
                        _ => return Err(self.error("json", "an unknown escape")),
                    };
                    out.push(c);
                    self.i += 1;
                    start = self.i;
                }
                Some(&b) if b < 0x20 => {
                    return Err(self.error("json", "a control character inside a text"));
                }
                Some(_) => self.i += 1,
            }
        }
    }

    fn slice(&self, start: usize) -> &str {
        // Boundaries are always at ASCII bytes, so the slice is valid UTF-8.
        std::str::from_utf8(&self.s[start..self.i]).unwrap_or_default()
    }

    fn hex4(&mut self) -> Result<u32, ReadError> {
        let digits = self
            .s
            .get(self.i..self.i + 4)
            .ok_or_else(|| self.error("json", "`\\u` needs four hex digits"))?;
        // Digits only: the reading of a number takes a sign too, `+041`.
        let text = std::str::from_utf8(digits)
            .ok()
            .filter(|t| t.bytes().all(|b| b.is_ascii_hexdigit()))
            .unwrap_or_default();
        let n = u32::from_str_radix(text, 16)
            .map_err(|_| self.error("json", "`\\u` needs four hex digits"))?;
        self.i += 4;
        Ok(n)
    }

    fn unicode_escape(&mut self) -> Result<char, ReadError> {
        let first = self.hex4()?;
        let code = if (0xD800..0xDC00).contains(&first) {
            if !self.word(b"\\u") {
                return Err(self.error("json", "a lone surrogate"));
            }
            let second = self.hex4()?;
            if !(0xDC00..0xE000).contains(&second) {
                return Err(self.error("json", "a lone surrogate"));
            }
            0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
        } else {
            first
        };
        char::from_u32(code).ok_or_else(|| self.error("json", "a lone surrogate"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_objects_lists_text_and_yes_no() {
        let v = read(r#" {"a": ["x", true, {"b": false}], "c": "é😀\n"} "#).unwrap();
        assert_eq!(v.get("c").and_then(Json::as_text), Some("é😀\n"));
        assert!(matches!(v.get("a"), Some(Json::List(m)) if m.len() == 3));
    }

    #[test]
    fn refuses_what_a_general_reader_would_hide() {
        assert_eq!(read(r#"{"a": 1}"#).unwrap_err().check, "json.no_number");
        assert_eq!(read(r#"{"a": -1}"#).unwrap_err().check, "json.no_number");
        assert_eq!(read(r#"{"a": null}"#).unwrap_err().check, "json.no_number");
        assert_eq!(
            read(r#"{"a": "1", "a": "2"}"#).unwrap_err().check,
            "json.key_twice"
        );
    }

    #[test]
    fn refuses_broken_json() {
        for bad in [
            "",
            "{",
            r#"{"a" "b"}"#,
            r#"["a",]"#,
            r#""\ud800""#,
            r#""\u+041""#,
            r#""\u00g1""#,
            r#""\u04""#,
            "\"a\u{1}\"",
            r#"{} x"#,
        ] {
            assert!(read(bad).is_err(), "{bad:?} should be refused");
        }
    }
}
