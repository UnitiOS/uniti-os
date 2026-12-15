//! The one writing of numbers and times, shared by the components that read
//! them (principle 2 of the module text; VALUE-4, VALUE-8, VALUE-9): an exact
//! decimal, a date, an instant with its offset, and an offset alone. Plain
//! functions, no regular expressions; each check has a reading beside it, so
//! that times can be compared.

use std::cmp::Ordering;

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

/// Compares two numbers, each in its one writing, exactly; `None` if one is
/// not a number.
pub fn compare_numbers(a: &str, b: &str) -> Option<Ordering> {
    if !number(a) || !number(b) {
        return None;
    }
    fn parts(s: &str) -> (bool, &str, &str) {
        let body = s.strip_prefix('-').unwrap_or(s);
        let (whole, fraction) = body.split_once('.').unwrap_or((body, ""));
        (s.starts_with('-'), whole, fraction)
    }
    let ((less_a, whole_a, rest_a), (less_b, whole_b, rest_b)) = (parts(a), parts(b));
    // No zero to spare: a longer whole part is larger; digits of one length,
    // and a fraction's digits, compare as text.
    let size = (whole_a.len(), whole_a, rest_a).cmp(&(whole_b.len(), whole_b, rest_b));
    Some(match (less_a, less_b) {
        (false, false) => size,
        (true, true) => size.reverse(),
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
    })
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

/// The days of a date since 1970-01-01, if it is written as ISO 8601:
/// `2026-10-06`.
pub fn date_days(s: &str) -> Option<i64> {
    let p: Vec<&str> = s.split('-').collect();
    let [y, m, d] = p.as_slice() else {
        return None;
    };
    let (y, m, d) = (digits(y, 4)?, digits(m, 2)?, digits(d, 2)?);
    if !(1..=12).contains(&m) || d < 1 || d > days_in(y, m) {
        return None;
    }
    // The days from the civil calendar (H. Hinnant), for years 0 – 9999.
    let y = i64::from(y) - i64::from(m <= 2);
    let era = y / 400;
    let year_of_era = y - era * 400;
    let month_from_march = i64::from((m + 9) % 12);
    let day_of_year = (153 * month_from_march + 2) / 5 + i64::from(d) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    Some(era * 146_097 + day_of_era - 719_468)
}

/// ISO 8601: `2026-10-06`, a day of the calendar.
pub fn date(s: &str) -> bool {
    date_days(s).is_some()
}

/// The seconds east of UTC of an offset written `+07:00`.
pub fn offset_seconds(s: &str) -> Option<i64> {
    let (sign, rest) = match s.split_at_checked(1)? {
        ("+", rest) => (1, rest),
        ("-", rest) => (-1, rest),
        _ => return None,
    };
    let (h, m) = rest.split_once(':')?;
    let (h, m) = (digits(h, 2)?, digits(m, 2)?);
    (h <= 23 && m <= 59).then(|| sign * i64::from(h * 3600 + m * 60))
}

/// An offset of a zone: `+07:00`.
pub fn offset(s: &str) -> bool {
    offset_seconds(s).is_some()
}

/// The seconds since 1970-01-01T00:00:00Z of an instant written as ISO 8601,
/// to the second, always with its offset: `2026-10-06T09:00:00+07:00`.
pub fn instant_seconds(s: &str) -> Option<i64> {
    let (day, rest) = s.split_once('T')?;
    if rest.len() != 14 || !rest.is_char_boundary(8) {
        return None;
    }
    let (time, zone) = rest.split_at(8);
    let t: Vec<&str> = time.split(':').collect();
    let [h, m, sec] = t.as_slice() else {
        return None;
    };
    let (h, m, sec) = (digits(h, 2)?, digits(m, 2)?, digits(sec, 2)?);
    if h > 23 || m > 59 || sec > 59 {
        return None;
    }
    let local = date_days(day)? * 86_400 + i64::from(h * 3600 + m * 60 + sec);
    Some(local - offset_seconds(zone)?)
}

/// ISO 8601, to the second, always with its offset:
/// `2026-10-06T09:00:00+07:00`.
pub fn instant(s: &str) -> bool {
    instant_seconds(s).is_some()
}

/// A date or an instant.
pub fn time(s: &str) -> bool {
    date(s) || instant(s)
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
    fn numbers_are_compared_exactly() {
        let sorted = [
            "-100",
            "-12.5",
            "-12.05",
            "-1",
            "0",
            "0.05",
            "0.5",
            "0.51",
            "9",
            "10",
            "10.1",
            "99999999999999999999.1",
        ];
        for (i, a) in sorted.iter().enumerate() {
            for (j, b) in sorted.iter().enumerate() {
                assert_eq!(compare_numbers(a, b), Some(i.cmp(&j)), "{a} {b}");
            }
        }
        assert_eq!(compare_numbers("1.50", "1"), None);
    }

    #[test]
    fn times_are_iso() {
        assert!(date("2024-02-29") && !date("2026-02-29") && !date("6 Oct 2026"));
        assert!(instant("2026-10-06T09:00:00+07:00"));
        assert!(!instant("2026-10-06T12:00:00") && !instant("2026-10-06T24:00:00+00:00"));
        assert!(!instant("2026-10-06T09:00:0é+07:00"));
    }

    #[test]
    fn times_are_read_as_counts() {
        assert_eq!(date_days("1970-01-01"), Some(0));
        assert_eq!(date_days("2000-03-01"), Some(11_017));
        assert_eq!(date_days("1969-12-31"), Some(-1));
        assert_eq!(offset_seconds("-05:30"), Some(-19_800));
        assert_eq!(instant_seconds("1970-01-01T07:00:00+07:00"), Some(0));
        assert_eq!(
            instant_seconds("2026-10-06T09:00:00+07:00"),
            instant_seconds("2026-10-06T02:00:00+00:00")
        );
    }
}
