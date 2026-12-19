//! The units of the standard's code list `uniti/unit/Unit`, and the fixed
//! relation of each to the others (`content/code-lists` §3).
//!
//! One table for every component that needs it, so that no two disagree. The
//! list itself is content; the relations are stated there in words only, so
//! they are written here: a test holds the codes against the list, and the
//! relations against the reference calculator's conversions. A new unit
//! needs a change here, until the form of a list of units is decided (F-20).

/// Units that convert into one another by a fixed factor. A currency is a
/// group of its own: an exchange rate is a fact (CALC-25). Calendar months
/// and years have no fixed relation to days.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Group {
    /// A currency, by its code.
    Money(&'static str),
    /// Seconds up to weeks.
    Time,
    /// Months and years.
    Calendar,
    Mass,
    Length,
}

impl Group {
    /// What its units measure (`form/03` §2.3).
    pub fn quantity(self) -> &'static str {
        match self {
            Group::Money(_) => "money",
            Group::Time | Group::Calendar => "duration",
            Group::Mass => "mass",
            Group::Length => "length",
        }
    }
}

/// One unit of the list.
#[derive(Debug)]
pub struct Unit {
    /// How a module writes it: `day` (appendix A §2.4, D-171).
    pub code: &'static str,
    /// Its choice in the list: `d`.
    pub listed: &'static str,
    pub group: Group,
    /// Its size in the base unit of its group, as a fraction.
    pub size: (i64, i64),
}

const fn unit(code: &'static str, listed: &'static str, group: Group, size: (i64, i64)) -> Unit {
    Unit {
        code,
        listed,
        group,
        size,
    }
}

/// Every unit, in the order of its code.
pub static UNITS: [Unit; 15] = [
    unit("IDR", "IDR", Group::Money("IDR"), (1, 1)),
    unit("USD", "USD", Group::Money("USD"), (1, 1)),
    unit("cm", "cm", Group::Length, (1, 100)),
    unit("day", "d", Group::Time, (86_400, 1)),
    unit("g", "g", Group::Mass, (1, 1)),
    unit("hour", "h", Group::Time, (3_600, 1)),
    unit("kg", "kg", Group::Mass, (1_000, 1)),
    unit("km", "km", Group::Length, (1_000, 1)),
    unit("m", "m", Group::Length, (1, 1)),
    unit("minute", "min", Group::Time, (60, 1)),
    unit("mm", "mm", Group::Length, (1, 1_000)),
    unit("month", "month", Group::Calendar, (1, 1)),
    unit("second", "s", Group::Time, (1, 1)),
    unit("week", "wk", Group::Time, (604_800, 1)),
    unit("year", "year", Group::Calendar, (12, 1)),
];

/// The place of a unit in [`UNITS`], by how it is written.
pub fn place(code: &str) -> Option<usize> {
    UNITS.binary_search_by(|u| u.code.cmp(code)).ok()
}

/// The parts of a unit as it is shown — `IDR/day`, `cm³/kg` —, each
/// with its power, in the order of their codes; `None` for one that is not
/// so shown, not of this list, or with nothing above the line. How a fact writes a unit is not decided
/// yet (F-19, point 6).
pub fn shown(s: &str) -> Option<Vec<(&'static str, i64)>> {
    let mut parts: Vec<(&'static str, i64)> = Vec::new();
    for (i, between) in s.split('/').enumerate() {
        for code in between.split('·') {
            let (code, power) = match (code.strip_suffix('²'), code.strip_suffix('³')) {
                (Some(code), _) => (code, 2),
                (_, Some(code)) => (code, 3),
                _ => (code, 1),
            };
            parts.push((
                UNITS[place(code)?].code,
                if i == 0 { power } else { -power },
            ));
        }
    }
    parts.sort_unstable();
    let twice = parts.windows(2).any(|two| two[0].0 == two[1].0);
    (!parts.is_empty() && !twice && show(&parts) == s).then_some(parts)
}

/// A unit as the standard's notation writes it, one way: the codes in their
/// order, those above the line joined by `·`, each below after its own `/`.
pub fn show(parts: &[(&str, i64)]) -> String {
    let name = |(code, p): &(&str, i64)| {
        let power = match p.unsigned_abs() {
            1 => "",
            2 => "²",
            3 => "³",
            _ => "^",
        };
        format!("{code}{power}")
    };
    let above: Vec<String> = parts.iter().filter(|x| x.1 > 0).map(name).collect();
    let below: String = parts
        .iter()
        .filter(|x| x.1 < 0)
        .map(|x| format!("/{}", name(x)))
        .collect();
    match above.is_empty() && !below.is_empty() {
        true => format!("1{below}"),
        false => above.join("·") + &below,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_unit_is_found_by_its_code() {
        for (i, u) in UNITS.iter().enumerate() {
            assert_eq!(place(u.code), Some(i), "{}", u.code);
        }
        assert_eq!(place("d"), None);
        assert_eq!(place("days"), None);
    }

    #[test]
    fn a_unit_is_shown_one_way() {
        for ok in ["IDR", "IDR/day", "cm³/kg", "cm·kg²/day"] {
            let parts = shown(ok).expect(ok);
            assert_eq!(show(&parts), ok);
        }
        for bad in [
            "", "1", "day/IDR/", "kg·cm", "IDR·IDR", "days", "IDR/IDR", "IDR^",
        ] {
            assert!(shown(bad).is_none(), "{bad}");
        }
    }
}
