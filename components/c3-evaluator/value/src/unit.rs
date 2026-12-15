//! The unit of a number: codes with their powers (`form/06` §2.8).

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

    /// The quantity it measures, by name and power, in the order of the
    /// names: `IDR/day` is money per duration. `None`: codes of one quantity
    /// above and below the line, which cancel only by a conversion —
    /// `IDR·hour/day` measures nothing (CALC-24).
    pub fn quantity(&self) -> Option<Vec<(&'static str, i64)>> {
        let mut out: Vec<(&'static str, i64)> = Vec::new();
        for (code, p) in self.parts() {
            let (name, p) = (UNITS[usize::from(code)].quantity(), i64::from(p));
            match out.iter_mut().find(|q| q.0 == name) {
                Some(q) if q.1.signum() != p.signum() => return None,
                Some(q) => q.1 += p,
                None => out.push((name, p)),
            }
        }
        out.sort_unstable();
        Some(out)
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

    /// Reads a unit as it is shown, and only so: `IDR/day`, `cm³/kg`. How a
    /// fact writes a unit is not decided yet (F-19, point 4).
    pub fn read(s: &str) -> Option<Unit> {
        let mut parts = Vec::new();
        for (i, between) in s.split('/').enumerate() {
            for code in between.split('·') {
                let (code, power) = match (code.strip_suffix('²'), code.strip_suffix('³')) {
                    (Some(code), _) => (code, 2),
                    (_, Some(code)) => (code, 3),
                    _ => (code, 1),
                };
                parts.push((code, if i == 0 { power } else { -power }));
            }
        }
        let unit = Unit::of(parts).ok()??;
        (unit.to_string() == s).then_some(unit)
    }
}

/// As the standard's notation writes it, one way: the codes in their order,
/// those above the line joined by `·`, each below after its own `/`.
impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (above, below): (Vec<_>, Vec<_>) = self.parts().into_iter().partition(|x| x.1 > 0);
        let name = |(code, p): (u8, i8)| {
            let power = ["", "", "²", "³"][usize::from(p.unsigned_abs())];
            format!("{}{power}", UNITS[usize::from(code)].code)
        };
        if above.is_empty() && !below.is_empty() {
            f.write_str("1")?;
        }
        f.write_str(&above.into_iter().map(name).collect::<Vec<_>>().join("·"))?;
        below
            .into_iter()
            .try_for_each(|part| write!(f, "/{}", name(part)))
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
        assert_eq!(
            (odd.to_string().as_str(), odd.quantity()),
            ("IDR·hour/day", None)
        );
        let rate = vec![("duration", -1), ("money", 1)];
        assert_eq!(u("IDR/day").quantity(), Some(rate));
        let past = u("cm³").times(&u("cm"), 1).expect_err("past three");
        assert_eq!(past.reason(), Some(Reason::UnitMismatch));
    }
}
