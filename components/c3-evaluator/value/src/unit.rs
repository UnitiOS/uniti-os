//! The unit of a number: codes with their powers (`form/06` §2.8).

use std::collections::BTreeMap;
use std::fmt;

use shared::unit::{Group, UNITS, place};

use crate::reason::{Failure, Reason};

/// The highest power a code may reach (appendix A §2.4).
const MAX_POWER: u64 = 3;

/// None for a plain number. One code — almost every unit — takes no memory
/// of its own.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Unit {
    #[default]
    None,
    /// One code, to the power one: its place in the list of units.
    One(u8),
    /// Any other: in the order of the codes, no power zero.
    Many(Box<[(u8, i8)]>),
}

impl Unit {
    /// One code, as a module writes it: `day`.
    pub fn code(code: &str) -> Option<Unit> {
        Some(Unit::One(u8::try_from(place(code)?).ok()?))
    }

    /// From codes with their powers. `Ok(None)`: a code not in the list.
    pub fn of<'a>(
        parts: impl IntoIterator<Item = (&'a str, i64)>,
    ) -> Result<Option<Unit>, Failure> {
        let mut unit = Unit::None;
        for (code, power) in parts {
            let Some(one) = Unit::code(code) else {
                return Ok(None);
            };
            unit = unit.times(&one, power)?;
        }
        Ok(Some(unit))
    }

    pub(crate) fn parts(&self) -> Vec<(u8, i8)> {
        match self {
            Unit::None => Vec::new(),
            Unit::One(code) => vec![(*code, 1)],
            Unit::Many(parts) => parts.to_vec(),
        }
    }

    /// This unit times another to a power. Past the power three a code has
    /// no meaning, and the result cannot be computed.
    pub fn times(&self, o: &Unit, power: i64) -> Result<Unit, Failure> {
        if o.is_none() || power == 0 {
            return Ok(self.clone());
        }
        if self.is_none() && power == 1 {
            return Ok(o.clone());
        }
        let mut parts = self.parts();
        for (code, p) in o.parts() {
            let at = parts.binary_search_by_key(&code, |x| x.0);
            let before = at.map_or(0, |i| parts[i].1);
            let p = i64::from(p)
                .saturating_mul(power)
                .saturating_add(before.into());
            let after = match i8::try_from(p) {
                Ok(after) if p.unsigned_abs() <= MAX_POWER => after,
                _ => {
                    let code = UNITS[usize::from(code)].code;
                    let detail = format!("the unit {code} to the power {p}");
                    return Err(Failure::new(Reason::UnitMismatch, detail));
                }
            };
            match (at, after) {
                (Ok(i), 0) => drop(parts.remove(i)),
                (Ok(i), _) => parts[i].1 = after,
                (Err(i), _) => parts.insert(i, (code, after)),
            }
        }
        Ok(match parts.as_slice() {
            [] => Unit::None,
            [(code, 1)] => Unit::One(*code),
            _ => Unit::Many(parts.into()),
        })
    }

    pub fn is_none(&self) -> bool {
        matches!(self, Unit::None)
    }

    /// What is known of the one code it is, if it is one, without a power.
    pub fn single(&self) -> Option<&'static shared::unit::Unit> {
        match self {
            Unit::One(code) => Some(&UNITS[usize::from(*code)]),
            _ => None,
        }
    }

    /// The groups it measures in, with their powers: two units convert into
    /// one another when these are the same.
    pub(crate) fn groups(&self) -> Vec<(Group, i64)> {
        let mut out: Vec<(Group, i64)> = Vec::new();
        for (code, p) in self.parts() {
            let group = UNITS[usize::from(code)].group;
            match out.iter_mut().find(|x| x.0 == group) {
                Some(x) => x.1 += i64::from(p),
                None => out.push((group, i64::from(p))),
            }
        }
        out.retain(|x| x.1 != 0);
        out.sort_unstable();
        out
    }

    /// What it measures, `{duration: -1, money: 1}` for IDR/day; `None` for
    /// nothing: different units of one quantity do not cancel each other, as
    /// in IDR·hour/day (`form/06` §2.8).
    pub fn quantity(&self) -> Option<BTreeMap<&'static str, i64>> {
        let mut out: BTreeMap<&str, i64> = BTreeMap::new();
        let mut above: BTreeMap<&str, bool> = BTreeMap::new();
        for (code, p) in self.parts() {
            let name = UNITS[usize::from(code)].group.quantity();
            *out.entry(name).or_default() += i64::from(p);
            if *above.entry(name).or_insert(p > 0) != (p > 0) {
                return None;
            }
        }
        out.retain(|_, p| *p != 0);
        Some(out)
    }

    /// Whether it is a unit of the quantity a card says (VALUE-5, CALC-24).
    /// None said: no unit. One with nothing left, `money/money` of an
    /// exchange rate: a unit whose quantities cancel, IDR/USD — and never
    /// none, as of IDR/IDR: every value of it carries its unit. Which
    /// quantity it was a document does not say, so kg/g passes too (F-40).
    pub fn measures(&self, card: Option<&BTreeMap<String, i64>>) -> bool {
        match card {
            None => self.is_none(),
            Some(card) if card.is_empty() => {
                let mut sums: BTreeMap<&str, i64> = BTreeMap::new();
                for (code, p) in self.parts() {
                    let name = UNITS[usize::from(code)].group.quantity();
                    *sums.entry(name).or_default() += i64::from(p);
                }
                !sums.is_empty() && sums.values().all(|p| *p == 0)
            }
            Some(card) => self.quantity().is_some_and(|found| {
                found.len() == card.len() && found.iter().all(|(q, p)| card.get(*q) == Some(p))
            }),
        }
    }

    /// Reads a unit as it is shown, and only so: `IDR/day`, `cm³/kg`. How a
    /// fact writes a unit is not decided yet (F-19, point 6).
    pub fn read(s: &str) -> Option<Unit> {
        Unit::of(shared::unit::shown(s)?).ok()?
    }
}

/// As the standard's notation writes it (`shared::unit::show`).
impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let named = |(code, p): (u8, i8)| (UNITS[usize::from(code)].code, i64::from(p));
        let parts: Vec<_> = self.parts().into_iter().map(named).collect();
        f.write_str(&shared::unit::show(&parts))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_unit_is_read_as_it_is_shown() {
        for s in ["IDR", "day", "IDR/day", "cm³/kg", "cm²·kg/day²/m"] {
            assert_eq!(Unit::read(s).expect(s).to_string(), s);
        }
        // Not in the order of the codes, not of the list, cancelled, or
        // with nothing above the line.
        for s in [
            "",
            "days",
            "d",
            "kg·cm",
            "IDR/day·kg",
            "1/day",
            "m/m",
            "m⁴",
            "IDR/",
        ] {
            assert_eq!(Unit::read(s), None, "{s}");
        }
    }

    #[test]
    fn codes_cancel_only_themselves() {
        let u = |s| Unit::read(s).expect(s);
        assert_eq!(u("IDR/day").times(&u("day"), 1), Ok(u("IDR")));
        assert_eq!(u("day").times(&u("day"), -1), Ok(Unit::None));
        let odd = u("IDR/day").times(&u("hour"), 1).expect("a unit");
        assert_eq!(odd.to_string(), "IDR·hour/day");
        let past = u("cm³").times(&u("cm"), 1).expect_err("past three");
        assert_eq!(past.reason(), Some(Reason::UnitMismatch));
    }
}
