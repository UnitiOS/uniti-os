//! A number with its unit, and the operations on it (`form/06` §2.5, §2.8).

use std::cmp::Ordering;
use std::fmt;

use shared::unit::UNITS;

use crate::fraction::Fraction;
use crate::reason::{Failure, Reason};
use crate::unit::Unit;

/// Longer than the writing of any number within the limit of size.
const MAX_LENGTH: usize = 180_000;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Number {
    pub value: Fraction,
    pub unit: Unit,
}

impl Number {
    pub fn new(value: Fraction, unit: Unit) -> Number {
        Number { value, unit }
    }

    /// What an operation gives: no number too large for the machine (F-19).
    pub(crate) fn result(value: Fraction, unit: Unit) -> Result<Number, Failure> {
        Ok(Number::new(value.limited()?, unit))
    }

    /// A number as a fact or a module writes it; `None` if it is none. One
    /// too long is refused by its length, before it is read: the time to read
    /// it grows with the square of that (F-19).
    pub fn read(number: &str, unit: Unit) -> Result<Option<Number>, Failure> {
        if number.len() > MAX_LENGTH {
            return Err(Failure::TooLarge);
        }
        match Fraction::read(number) {
            Some(value) => Number::result(value, unit).map(Some),
            None => Ok(None),
        }
    }

    /// Written in percent: divided by 100.
    pub fn percent(number: &str) -> Result<Option<Number>, Failure> {
        let hundred = Number::plain(Fraction::whole(100));
        match Number::read(number, Unit::None)? {
            Some(n) => n.div(&hundred).map(Some),
            None => Ok(None),
        }
    }

    /// Without a unit.
    pub fn plain(value: Fraction) -> Number {
        Number::new(value, Unit::None)
    }

    /// The one unit of two numbers used together (CALC-24). A zero without
    /// a unit takes the unit of the other.
    fn shared_unit(&self, o: &Number, what: &str) -> Result<Unit, Failure> {
        let free = |n: &Number| n.unit.is_none() && n.value.is_zero();
        if self.unit == o.unit || free(o) {
            Ok(self.unit.clone())
        } else if free(self) {
            Ok(o.unit.clone())
        } else {
            let detail = format!("{what}: {self} and {o}");
            Err(Failure::new(Reason::UnitMismatch, detail))
        }
    }

    pub fn add(&self, o: &Number) -> Result<Number, Failure> {
        let unit = self.shared_unit(o, "+")?;
        Number::result(self.value.add(&o.value), unit)
    }

    pub fn sub(&self, o: &Number) -> Result<Number, Failure> {
        let unit = self.shared_unit(o, "−")?;
        Number::result(self.value.sub(&o.value), unit)
    }

    pub fn neg(&self) -> Number {
        Number::new(self.value.neg(), self.unit.clone())
    }

    pub fn mul(&self, o: &Number) -> Result<Number, Failure> {
        let unit = self.unit.times(&o.unit, 1)?;
        Number::result(self.value.mul(&o.value), unit)
    }

    pub fn div(&self, o: &Number) -> Result<Number, Failure> {
        let Some(value) = self.value.div(&o.value) else {
            let detail = format!("{self} ÷ {o}");
            return Err(Failure::new(Reason::DivisionByZero, detail));
        };
        Number::result(value, self.unit.times(&o.unit, -1)?)
    }

    /// `power(a, n)`, for a whole `n` without a unit.
    pub fn power(&self, n: &Number) -> Result<Number, Failure> {
        if !n.unit.is_none() || !n.value.is_whole() {
            let detail = format!("a power is a whole number without a unit, not {n}");
            return Err(Failure::new(Reason::OutsideDomain, detail));
        }
        // A power that does not fit is far past three for any unit.
        let times = n.value.as_whole().unwrap_or(i64::MAX);
        let Some(value) = self.value.power(&n.value) else {
            let detail = format!("power({self}, {n})");
            return Err(Failure::new(Reason::DivisionByZero, detail));
        };
        let unit = Unit::None.times(&self.unit, times)?;
        Ok(Number::new(value?, unit))
    }

    /// `floor_multiple(n, of: k)`: the largest multiple of `k` not more than
    /// `n` (CALC-56), from which every way of rounding is written.
    pub fn floor_multiple(&self, of: &Number) -> Result<Number, Failure> {
        let unit = self.shared_unit(of, "floor_multiple")?;
        match self.value.div(&of.value) {
            Some(times) if !of.value.is_negative() => {
                Number::result(times.floor().mul(&of.value), unit)
            }
            _ => Err(Failure::new(
                Reason::OutsideDomain,
                format!("a multiple of {of}, which is not more than zero"),
            )),
        }
    }

    /// The order of two numbers of one unit.
    pub fn compare(&self, o: &Number) -> Result<Ordering, Failure> {
        self.shared_unit(o, "comparison")?;
        Ok(self.value.cmp(&o.value))
    }

    /// The same number, with the unit of `o` if it is a zero without one:
    /// `max(0, −2 hours)` is 0 hours (`form/06` §2.8).
    pub fn beside(&self, o: &Number) -> Result<Number, Failure> {
        let unit = self.shared_unit(o, "comparison")?;
        Ok(Number::new(self.value.clone(), unit))
    }

    /// `convert(n, to: unit)`, by fixed factors only: between currencies,
    /// or months and days, there is none.
    pub fn convert(&self, to: &Unit) -> Result<Number, Failure> {
        if self.unit == *to {
            return Ok(self.clone());
        }
        if self.unit.groups() != to.groups() {
            let detail = format!("{self} cannot be converted to {to}");
            return Err(Failure::new(Reason::UnitMismatch, detail));
        }
        let from = self.unit.parts().into_iter();
        let to_turned = to.parts().into_iter().map(|(code, p)| (code, -p));
        // All the factors first, which stay short, then the number once.
        let mut factors = Fraction::whole(1);
        for (code, power) in from.chain(to_turned) {
            let (above, below) = UNITS[usize::from(code)].size;
            let (n, d) = if power > 0 {
                (above, below)
            } else {
                (below, above)
            };
            let factor = Fraction::new(n, d).expect("the size of a unit is never zero");
            for _ in 0..power.unsigned_abs() {
                factors = factors.mul(&factor);
            }
        }
        Number::result(self.value.mul(&factors), to.clone())
    }
}

/// For a person: `50000 IDR/day`.
impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)?;
        if !self.unit.is_none() {
            write!(f, " {}", self.unit)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(s: &str) -> Number {
        let (value, unit) = match s.split_once(' ') {
            Some((value, unit)) => (value, Unit::read(unit).expect(s)),
            None => (s, Unit::None),
        };
        Number::new(Fraction::read(value).expect(s), unit)
    }

    fn fails(r: Result<Number, Failure>, why: Reason) {
        assert_eq!(r.expect_err("no value").reason(), Some(why));
    }

    #[test]
    fn units_are_calculated_too() {
        assert_eq!(n("50000 IDR/day").mul(&n("3 day")), Ok(n("150000 IDR")));
        assert_eq!(n("3 day").div(&n("1 day")), Ok(n("3")));
        fails(n("1 kg").add(&n("500 g")), Reason::UnitMismatch);
        fails(n("1").add(&n("1 IDR")), Reason::UnitMismatch);
        assert_eq!(n("0").add(&n("5 IDR")), Ok(n("5 IDR")));
        assert_eq!(n("0").beside(&n("-2 hour")), Ok(n("0 hour")));
        fails(n("1 IDR").div(&n("0")), Reason::DivisionByZero);
    }

    #[test]
    fn only_fixed_relations_convert() {
        let to = |a: &str, u: &str| n(a).convert(&Unit::read(u).expect(u));
        assert_eq!(to("36 hour", "day"), Ok(n("1.5 day")));
        assert_eq!(to("1 m²", "cm²"), Ok(n("10000 cm²")));
        assert_eq!(to("2 year", "month"), Ok(n("24 month")));
        assert_eq!(to("240 IDR/day", "IDR/hour"), Ok(n("10 IDR/hour")));
        for (a, u) in [("10 USD", "IDR"), ("1 month", "day"), ("1 kg", "m")] {
            fails(to(a, u), Reason::UnitMismatch);
        }
    }

    /// F-19: whatever the operation, a number too large is no result.
    #[test]
    fn no_operation_gives_a_number_too_large() {
        let most = n("2 cm").value.power(&n("131071").value);
        let most = Number::plain(most.expect("a power").expect("within the limit"));
        let small = n("1").div(&most).expect("within the limit");
        let too_large = |r: Result<Number, Failure>| assert_eq!(r, Err(Failure::TooLarge));
        too_large(most.add(&most));
        too_large(most.neg().sub(&most));
        too_large(most.mul(&n("2")));
        too_large(most.div(&n("0.5")));
        too_large(most.mul(&most));
        too_large(small.div(&n("2")));
        let length = Number::new(most.value.clone(), Unit::code("km").expect("a unit"));
        too_large(length.convert(&Unit::code("mm").expect("a unit")));
        assert_eq!(most.mul(&small), Ok(n("1")));
        assert_eq!(most.sub(&most), Ok(n("0")));
        assert_eq!(most.compare(&small), Ok(Ordering::Greater));
    }

    /// Every number within the limit can be written, in a reason too.
    #[test]
    fn a_number_with_many_decimals_is_written() {
        for places in [65_534, 65_535, 131_071] {
            let power = Number::plain(Fraction::whole(-places));
            let fine = n("2").power(&power).expect("within the limit");
            let written = fine.value.write().expect("it ends");
            assert_eq!(written.len(), 2 + places as usize);
            assert_eq!(Fraction::read(&written).as_ref(), Some(&fine.value));
            fails(fine.add(&n("1 IDR")), Reason::UnitMismatch);
            fails(fine.div(&n("0")), Reason::DivisionByZero);
        }
    }

    /// F-19: a value the operation does not take has a reason of its own.
    #[test]
    fn a_value_outside_what_an_operation_takes() {
        assert_eq!(n("-4.8 kg").floor_multiple(&n("0.5 kg")), Ok(n("-5 kg")));
        fails(n("5 kg").floor_multiple(&n("0 kg")), Reason::OutsideDomain);
        fails(n("5").floor_multiple(&n("-1")), Reason::OutsideDomain);
        fails(n("4").power(&n("0.5")), Reason::OutsideDomain);
        fails(n("4").power(&n("1 day")), Reason::OutsideDomain);
        fails(n("2 cm").power(&n("4")), Reason::UnitMismatch);
    }
}
