//! How a single text is written: the one way of each kind of value
//! (principle 2), the letters of names (ADDRESS-2), and the standard's
//! writing of names, addresses, and versions (appendix A §2.5, §2.7;
//! NOTATION-16; RELATION-8). Plain functions; no regular expressions.

fn all(s: &str, ok: impl Fn(char) -> bool) -> bool {
    s.chars().all(ok)
}

fn digits(s: &str, n: usize) -> Option<u32> {
    (s.len() == n && all(s, |c| c.is_ascii_digit()))
        .then(|| s.parse().ok())
        .flatten()
}

/// An exact decimal: digits and a point, `-` for negative, no zero to spare,
/// no thousands mark; never minus zero.
pub fn number(s: &str) -> bool {
    let body = s.strip_prefix('-').unwrap_or(s);
    let (whole, fraction) = match body.split_once('.') {
        Some((w, f)) => (w, Some(f)),
        None => (body, None),
    };
    let whole_ok = whole == "0"
        || (!whole.is_empty() && !whole.starts_with('0') && all(whole, |c| c.is_ascii_digit()));
    let fraction_ok = fraction
        .is_none_or(|f| !f.is_empty() && all(f, |c| c.is_ascii_digit()) && !f.ends_with('0'));
    whole_ok && fraction_ok && s != "-0"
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

fn days_in(year: u32, month: u32) -> u32 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400) => {
            29
        }
        2 => 28,
        _ => 31,
    }
}

/// ISO 8601: `2026-10-06`, a day of the calendar.
pub fn date(s: &str) -> bool {
    let p: Vec<&str> = s.split('-').collect();
    let [y, m, d] = p.as_slice() else {
        return false;
    };
    match (digits(y, 4), digits(m, 2), digits(d, 2)) {
        (Some(y), Some(m), Some(d)) => (1..=12).contains(&m) && d >= 1 && d <= days_in(y, m),
        _ => false,
    }
}

/// An offset of a zone: `+07:00`.
pub fn offset(s: &str) -> bool {
    let Some(rest) = s.strip_prefix('+').or_else(|| s.strip_prefix('-')) else {
        return false;
    };
    match rest.split_once(':') {
        Some((h, m)) => {
            matches!((digits(h, 2), digits(m, 2)), (Some(h), Some(m)) if h <= 23 && m <= 59)
        }
        None => false,
    }
}

/// ISO 8601, to the second, always with its offset:
/// `2026-10-06T09:00:00+07:00`.
pub fn instant(s: &str) -> bool {
    let Some((day, rest)) = s.split_once('T') else {
        return false;
    };
    if !date(day) || rest.len() != 14 {
        return false;
    }
    let (time, zone) = rest.split_at(8);
    let t: Vec<&str> = time.split(':').collect();
    let [h, m, sec] = t.as_slice() else {
        return false;
    };
    matches!(
        (digits(h, 2), digits(m, 2), digits(sec, 2)),
        (Some(h), Some(m), Some(s)) if h <= 23 && m <= 59 && s <= 59
    ) && offset(zone)
}

/// A date or an instant.
pub fn time(s: &str) -> bool {
    date(s) || instant(s)
}

/// Small letters, digits, and underscores, starting with a letter: a
/// property, a choice, a rule, an example, a label, a local name.
pub fn small(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_lowercase())
        && all(s, |c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'
        })
}

/// A capital, then letters and digits: a concept, a choice list.
pub fn capital(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_uppercase()) && all(s, |c| c.is_ascii_alphanumeric())
}

/// A code of a code list: letters and digits.
pub fn code(s: &str) -> bool {
    !s.is_empty() && all(s, |c| c.is_ascii_alphanumeric())
}

/// A module's address: two parts of small letters, digits, and hyphens.
pub fn module_address(s: &str) -> bool {
    let part = |p: &str| {
        !p.is_empty()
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
        Some((module, name)) => {
            module_address(module)
                && name.starts_with(|c: char| c.is_ascii_alphabetic())
                && all(name, |c| c.is_ascii_alphanumeric() || c == '_')
        }
        None => false,
    }
}

/// An IRI, as the reference reader takes one: `scheme://…`.
pub fn iri(s: &str) -> bool {
    match s.split_once("://") {
        Some((scheme, rest)) => {
            scheme.starts_with(|c: char| c.is_ascii_lowercase())
                && all(scheme, |c| {
                    c.is_ascii_lowercase() || c.is_ascii_digit() || "+.-".contains(c)
                })
                && !rest.is_empty()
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
    fn numbers_have_one_writing() {
        for ok in ["0", "50000", "-1.5", "0.05", "12.25"] {
            assert!(number(ok), "{ok}");
        }
        for bad in ["", "-0", "1,500", "1.50", "01", ".5", "1.", "+1", "1e3"] {
            assert!(!number(bad), "{bad}");
        }
    }

    #[test]
    fn times_are_iso() {
        assert!(date("2024-02-29") && !date("2026-02-29") && !date("6 Oct 2026"));
        assert!(instant("2026-10-06T09:00:00+07:00"));
        assert!(!instant("2026-10-06T12:00:00") && !instant("2026-10-06T24:00:00+00:00"));
    }

    #[test]
    fn names_and_addresses() {
        assert!(name("daily_rate") && name("m²") && name("IDR/day") && name("kg·m"));
        assert!(!name("1x") && !name(""));
        assert!(module_address("happy-camp/rental") && !module_address("Happy/rental"));
        assert!(card_address("uniti/item/Item") && iri("https://schema.org/Product"));
        assert!(local("x") && !local("sum") && !local("X"));
    }
}
