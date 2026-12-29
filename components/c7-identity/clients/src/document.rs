//! A document that somebody else wrote, as JSON may be written. The system's
//! own reader refuses `null` and every number, which it never writes itself:
//! here one of these is a thing that is there, and that nothing asks for.
//! All else is read as strictly: a key written twice, of which either could
//! be meant, makes a document unreadable.

use shared::json::{self, Json};

pub fn read(document: &str) -> Option<Json> {
    json::read(&without(document)?).ok()
}

/// The same, with `{}` in place of each `null` and number.
fn without(document: &str) -> Option<String> {
    let mut out = String::with_capacity(document.len());
    let mut rest = document;
    while let Some(first) = rest.chars().next() {
        let taken = match first {
            '"' => text(rest),
            'n' if rest.starts_with("null") => 4,
            '-' | '0'..='9' => {
                let ends = |c: char| !(c.is_ascii_alphanumeric() || "+-.".contains(c));
                rest.find(ends).unwrap_or(rest.len())
            }
            c => c.len_utf8(),
        };
        let (this, after) = rest.split_at(taken);
        out.push_str(match first {
            '-' | '0'..='9' if !number(this) => return None,
            '-' | '0'..='9' => "{}",
            'n' if this == "null" => "{}",
            _ => this,
        });
        rest = after;
    }
    Some(out)
}

/// How long the text is that begins here, its quotes with it; one that does
/// not end is the rest.
fn text(from: &str) -> usize {
    let mut escaped = true;
    for (at, b) in from.bytes().enumerate() {
        match b {
            _ if escaped => escaped = false,
            b'\\' => escaped = true,
            b'"' => return at + 1,
            _ => {}
        }
    }
    from.len()
}

/// Whether it is a number as JSON writes one (RFC 8259, section 6).
fn number(of: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let of = of.strip_prefix('-').unwrap_or(of);
    let (of, exponent) = match of.split_once(['e', 'E']) {
        Some((of, e)) => (of, Some(e.strip_prefix(['+', '-']).unwrap_or(e))),
        None => (of, None),
    };
    let (whole, part) = match of.split_once('.') {
        Some((whole, part)) => (whole, Some(part)),
        None => (of, None),
    };
    let whole = digits(whole) && (whole == "0" || !whole.starts_with('0'));
    whole && part.is_none_or(digits) && exponent.is_none_or(digits)
}
