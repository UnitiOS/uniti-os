//! The seven value types of the standard (`form/03` §2.1), and what the
//! kernel checks of them: only that a value is **well formed** (D-44). Whether
//! it fits its property needs the model, and is the write gate's.

use shared::written;

use crate::id::Id;

/// A value of a fact. Kept apart from the frame of its fact (D-42).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// Text, with an optional language code.
    Text {
        text: String,
        lang: Option<String>,
    },
    /// An exact decimal (VALUE-4), with an optional unit — the unit an
    /// opaque label, as written.
    Number {
        number: String,
        unit: Option<String>,
    },
    YesNo(bool),
    /// A day of the calendar.
    Date(String),
    /// An instant, always with its offset (VALUE-8).
    Instant(String),
    /// The address of a choice.
    Choice(String),
    /// The identifier of an entity.
    Reference(Id),
}

impl Value {
    /// Whether the value is well formed; the reason if not.
    pub fn check(&self) -> Result<(), &'static str> {
        let (ok, why) = match self {
            Value::Text { lang, .. } => (
                lang.as_deref().is_none_or(language),
                "a language code is subtags of letters and digits",
            ),
            Value::Number { number, unit } => {
                if !written::number(number) {
                    return Err("a number is an exact decimal, written one way");
                }
                (
                    unit.as_deref().is_none_or(label),
                    "a unit is a label with no space",
                )
            }
            Value::YesNo(_) | Value::Reference(_) => (true, ""),
            Value::Date(d) => (written::date(d), "a date is ISO 8601"),
            Value::Instant(i) => (
                written::instant(i),
                "an instant is ISO 8601, to the second, with its offset",
            ),
            Value::Choice(c) => (address(c), "a choice has the form of an address"),
        };
        if ok { Ok(()) } else { Err(why) }
    }
}

/// An opaque label: not empty, no space or control character.
pub(crate) fn label(s: &str) -> bool {
    !s.is_empty() && !s.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// A language code (BCP 47, its shape only): subtags of one to eight letters
/// and digits joined by `-`, the first of letters — `x-` and `i-`, of one
/// letter, only with more after them.
fn language(s: &str) -> bool {
    let mut tags = s.split('-');
    let first = tags.next().unwrap_or("");
    let alone = matches!(first, "x" | "X" | "i" | "I") && s.len() > 2;
    (alone || (2..=8).contains(&first.len()))
        && first.chars().all(|c| c.is_ascii_alphabetic())
        && tags.all(|t| (1..=8).contains(&t.len()) && t.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// The form of an address, written without its root (`form/02` §2.2, §2.4):
/// `owner/module/name`, or `standard/name` for a part of the form. Only the
/// letters are checked; what it names is never opened (D-46).
pub fn address(s: &str) -> bool {
    let part = |p: &str| {
        !p.is_empty()
            && !p.starts_with('-')
            && !p.ends_with('-')
            && p.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    };
    let name = |n: &str| {
        n.starts_with(|c: char| c.is_ascii_alphabetic())
            && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    };
    let parts: Vec<&str> = s.split('/').collect();
    match parts.as_slice() {
        ["standard", n] => name(n),
        [owner, module, n] => part(owner) && part(module) && name(n),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(n: &str, unit: Option<&str>) -> Value {
        Value::Number {
            number: n.into(),
            unit: unit.map(Into::into),
        }
    }

    #[test]
    fn values_are_well_formed() {
        assert!(number("150000", Some("standard/units/IDR")).check().is_ok());
        assert!(number("1.50", None).check().is_err());
        assert!(number("1", Some("kilo gram")).check().is_err());
        assert!(
            Value::Instant("2026-10-06T09:00:00+07:00".into())
                .check()
                .is_ok()
        );
        assert!(
            Value::Instant("2026-10-06T09:00:00".into())
                .check()
                .is_err()
        );
        assert!(Value::Date("2026-02-30".into()).check().is_err());
        assert!(Value::Choice("lena/guarantee/cash".into()).check().is_ok());
        assert!(Value::Choice("cash".into()).check().is_err());
        let text = |lang: &str| Value::Text {
            text: "Sam".into(),
            lang: Some(lang.into()),
        };
        assert!(text("id").check().is_ok() && text("en-GB").check().is_ok());
        assert!(text("x-pasar").check().is_ok() && text("i-klingon").check().is_ok());
        for bad in ["e", "en GB", "x", "x-", "a-b"] {
            assert!(text(bad).check().is_err(), "{bad}");
        }
    }

    #[test]
    fn addresses_have_their_letters() {
        for ok in [
            "standard/type",
            "alex/rental/Rental",
            "happy-camp/rental/rental_date",
        ] {
            assert!(address(ok), "{ok}");
        }
        for bad in [
            "alex/rental",
            "Alex/rental/Rental",
            "alex/-rental/x",
            "a/b/c/d",
            "alex/rental/_x",
        ] {
            assert!(!address(bad), "{bad}");
        }
    }
}
