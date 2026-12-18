//! How a single text is written: the one way of each kind of value
//! (principle 2) — numbers and times from the shared folder, which the
//! kernel reads too —, the letters of names (ADDRESS-2), and the standard's
//! writing of names, addresses, and versions (appendix A §2.5, §2.7;
//! NOTATION-16; RELATION-8). Plain functions; no regular expressions.

pub use shared::written::{date, instant, number, offset, time};

fn all(s: &str, ok: impl Fn(char) -> bool) -> bool {
    s.chars().all(ok)
}

/// A power of a unit or a quantity: a whole number, never zero.
pub fn power(s: &str) -> Option<i64> {
    let body = s.strip_prefix('-').unwrap_or(s);
    if body.is_empty() || body.starts_with('0') || !all(body, |c| c.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// A whole number written in the head: `"1"`, `"2"`.
pub fn whole(s: &str) -> bool {
    !s.starts_with('-') && power(s).is_some()
}

/// Small letters, digits, and underscores, starting with a letter: a label,
/// a local name.
pub fn small(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_lowercase())
        && all(s, |c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'
        })
}

/// The name of a property, a choice, a rule, an example: as [`small`], an
/// underscore only in the middle (`form/02` §2.4).
pub fn small_name(s: &str) -> bool {
    small(s) && !s.ends_with('_')
}

/// The name of a card in an address, whatever its letters: the names of the
/// system's cards are not the standard's to rule.
pub fn card_name(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphabetic())
        && all(s, |c| c.is_ascii_alphanumeric() || c == '_')
}

/// A capital, then letters and digits: a concept, a choice list.
pub fn capital(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_uppercase()) && all(s, |c| c.is_ascii_alphanumeric())
}

/// A code of a code list: letters and digits.
pub fn code(s: &str) -> bool {
    !s.is_empty() && all(s, |c| c.is_ascii_alphanumeric())
}

/// A module's address: two parts of small letters and digits, a hyphen only
/// in the middle (`form/02` §2.4).
pub fn module_address(s: &str) -> bool {
    let part = |p: &str| {
        !p.is_empty()
            && !p.starts_with('-')
            && !p.ends_with('-')
            && all(p, |c| {
                c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'
            })
    };
    matches!(s.split_once('/'), Some((a, b)) if part(a) && part(b))
}

/// A version: no spaces.
pub fn version(s: &str) -> bool {
    !s.is_empty() && !s.chars().any(char::is_whitespace)
}

/// The address of a card: `owner/module/Name`.
pub fn card_address(s: &str) -> bool {
    match s.rsplit_once('/') {
        Some((module, name)) => module_address(module) && card_name(name),
        None => false,
    }
}

/// An IRI: a scheme, a colon, and more, with no space — `https://…`,
/// `urn:…`. RELATION-8 asks for a permanent address, not for a kind of one;
/// the reference reader takes only those with `://`.
pub fn iri(s: &str) -> bool {
    match s.split_once(':') {
        Some((scheme, rest)) => {
            scheme.starts_with(|c: char| c.is_ascii_lowercase())
                && all(scheme, |c| {
                    c.is_ascii_lowercase() || c.is_ascii_digit() || "+.-".contains(c)
                })
                && !rest.trim_start_matches('/').is_empty()
                && !rest.chars().any(char::is_whitespace)
        }
        None => false,
    }
}

/// What a value type points to: letters, digits, `_`, `/`, `-`.
pub fn type_target(s: &str) -> bool {
    !s.is_empty() && all(s, |c| c.is_ascii_alphanumeric() || "_/-".contains(c))
}

/// One piece of a name as the notation writes it:
/// `[A-Za-z_][A-Za-z0-9_]*(-[A-Za-z0-9]+)*[²³]?`.
fn name_piece(s: &str) -> bool {
    let s = s
        .strip_suffix('²')
        .or_else(|| s.strip_suffix('³'))
        .unwrap_or(s);
    let mut parts = s.split('-');
    let first = parts.next().unwrap_or("");
    first.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && all(first, |c| c.is_ascii_alphanumeric() || c == '_')
        && parts.all(|p| !p.is_empty() && all(p, |c| c.is_ascii_alphanumeric()))
}

/// A name as the notation writes it: pieces joined by `/` or `·`.
pub fn name(s: &str) -> bool {
    !s.is_empty() && s.split(['/', '·']).all(name_piece)
}

/// The words of the notation and the names of operations: never a name.
pub fn keyword(s: &str) -> bool {
    const WORDS: &[&str] = &[
        "this",
        "T",
        "this_action",
        "contributions",
        "yes",
        "no",
        "if",
        "then",
        "else",
        "and",
        "or",
        "not",
        "in",
        "let",
        "with",
    ];
    WORDS.contains(&s) || crate::formula::call_form(s).is_some()
}

/// A name in a formula that is not a word of the notation.
pub fn free_name(s: &str) -> bool {
    name(s) && !keyword(s)
}

/// A local name: a parameter, a binding, `let`.
pub fn local(s: &str) -> bool {
    small(s) && !keyword(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_addresses() {
        assert!(name("daily_rate") && name("m²") && name("IDR/day") && name("kg·m"));
        assert!(!name("1x") && !name(""));
        assert!(module_address("happy-camp/rental") && !module_address("Happy/rental"));
        assert!(card_address("uniti/item/Item") && iri("https://schema.org/Product"));
        assert!(local("x") && !local("sum") && !local("X"));
    }
}
