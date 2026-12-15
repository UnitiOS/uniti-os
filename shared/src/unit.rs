//! The units of the standard's code list `uniti/unit/Unit`: the quantity of
//! each, and its fixed relation to the others (`content/code-lists` §3, §4).
//!
//! One table for every component that needs to know what a unit measures, so
//! that no two disagree. The list itself is content; the fixed relations are
//! stated there in words only, so they are written here, and a test holds
//! the codes against the list.
//! A new unit needs a change here, until the form of a list of units is
//! decided (F-20).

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

/// One unit of the list.
#[derive(Debug)]
pub struct Unit {
    /// How a module and a fact write it: `day` (appendix A §2.4, D-171).
    pub code: &'static str,
    /// Its choice in the list: `d`.
    pub listed: &'static str,
    pub group: Group,
    /// Its size in the base unit of its group, as a fraction.
    pub size: (i64, i64),
}

impl Unit {
    /// The quantity it measures, by its name in the standard.
    pub fn quantity(&self) -> &'static str {
        match self.group {
            Group::Money(_) => "money",
            Group::Time | Group::Calendar => "duration",
            Group::Mass => "mass",
            Group::Length => "length",
        }
    }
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
}
