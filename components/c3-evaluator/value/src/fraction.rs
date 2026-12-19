//! An exact number: a fraction of two whole numbers, always reduced
//! (VALUE-4, CALC-20).
//!
//! Small numbers are held in two words, and computed in 128 bits, which
//! those cannot overflow; a result that does not fit is held as large
//! numbers, and comes back when it fits again. So every number has **one**
//! form, and two are equal exactly when their forms are — the shape the
//! first gate for Rust measured (D-129).

use std::borrow::Cow;
use std::cmp::Ordering;
use std::fmt;

use num_bigint::{BigInt, Sign};
use num_integer::{Integer, gcd};
use shared::written;

use crate::reason::Failure;

/// The most bits either part of a number may have, about 39,000 digits
/// (F-19). A limit of the machine, not of the meaning: finding the common
/// factor of two numbers of 100,000 bits takes about 0.06 s, of a million
/// bits 6 s.
const MAX_BITS: u64 = 1 << 17;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Fraction(Form);

/// The part below is always more than zero, and shares no factor with the
/// part above.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Form {
    Small(i64, i64),
    Large(Box<(BigInt, BigInt)>),
}

use Form::{Large, Small};

/// `n / d`, reduced already, `d` more than zero.
fn pack(n: i128, d: i128) -> Fraction {
    debug_assert!(d > 0);
    Fraction(match (i64::try_from(n), i64::try_from(d)) {
        (Ok(n), Ok(d)) => Small(n, d),
        _ => Large(Box::new((n.into(), d.into()))),
    })
}

/// `n / d`, `d` not zero, reduced here.
fn reduce(n: BigInt, d: BigInt) -> Fraction {
    let g = n.gcd(&d);
    let g = if d.sign() == Sign::Minus { -g } else { g };
    let (n, d) = (n / &g, d / &g);
    Fraction(match (i64::try_from(&n), i64::try_from(&d)) {
        (Ok(n), Ok(d)) => Small(n, d),
        _ => Large(Box::new((n, d))),
    })
}

impl Fraction {
    pub const ZERO: Fraction = Fraction(Small(0, 1));

    pub fn whole(n: i64) -> Fraction {
        Fraction(Small(n, 1))
    }

    /// `n / d`, or `None` if `d` is zero.
    pub fn new(n: i64, d: i64) -> Option<Fraction> {
        Fraction::whole(n).div(&Fraction::whole(d))
    }

    /// Reads an exact decimal in its one writing: `-1234.5`.
    pub fn read(s: &str) -> Option<Fraction> {
        if !written::number(s) {
            return None;
        }
        let (whole, rest) = s.split_once('.').unwrap_or((s, ""));
        let digits = format!("{whole}{rest}");
        let places = u32::try_from(rest.len()).ok()?;
        if let (Ok(n), Some(d)) = (digits.parse::<i64>(), 10i64.checked_pow(places)) {
            return Fraction::new(n, d);
        }
        Some(reduce(digits.parse().ok()?, BigInt::from(10).pow(places)))
    }

    /// Its one writing, if it ends: a number whose decimals go on for ever
    /// has none (CALC-21).
    pub fn write(&self) -> Option<String> {
        let (n, d) = &*self.parts();
        // Below, only twos and fives; as many decimals as the larger count.
        let twos = d.trailing_zeros().unwrap_or(0);
        let (mut left, five) = (d >> twos, BigInt::from(5));
        let mut fives = 0u64;
        while left != BigInt::from(1) {
            let (q, r) = left.div_rem(&five);
            if r.sign() != Sign::NoSign {
                return None;
            }
            (left, fives) = (q, fives + 1);
        }
        let places = u32::try_from(twos.max(fives)).ok()?;
        let raised = n.magnitude() * BigInt::from(10).pow(places).magnitude();
        // At least one digit before the point. Not by a width in `format!`,
        // which stops the program past 65,535.
        let digits = (raised / d.magnitude()).to_string();
        let missing = (places as usize + 1).saturating_sub(digits.len());
        let digits = "0".repeat(missing) + &digits;
        let (whole, rest) = digits.split_at(digits.len() - places as usize);
        let sign = if self.is_negative() { "-" } else { "" };
        let point = if rest.is_empty() { "" } else { "." };
        Some(format!("{sign}{whole}{point}{rest}"))
    }

    /// Whether its decimals end (CALC-21).
    pub fn ends(&self) -> bool {
        match self.0 {
            Small(_, mut d) => {
                for f in [2, 5] {
                    while d % f == 0 {
                        d /= f;
                    }
                }
                d == 1
            }
            Large(_) => self.write().is_some(),
        }
    }

    pub fn is_zero(&self) -> bool {
        matches!(self.0, Small(0, _))
    }

    pub fn is_negative(&self) -> bool {
        match &self.0 {
            Small(n, _) => *n < 0,
            Large(p) => p.0.sign() == Sign::Minus,
        }
    }

    /// Whether it has no part after the point.
    pub fn is_whole(&self) -> bool {
        match &self.0 {
            Small(_, d) => *d == 1,
            Large(p) => p.1 == BigInt::from(1),
        }
    }

    /// The whole number it is, if it is one and fits.
    pub fn as_whole(&self) -> Option<i64> {
        match self.0 {
            Small(n, 1) => Some(n),
            _ => None,
        }
    }

    fn parts(&self) -> Cow<'_, (BigInt, BigInt)> {
        match &self.0 {
            Small(n, d) => Cow::Owned(((*n).into(), (*d).into())),
            Large(p) => Cow::Borrowed(p),
        }
    }

    pub(crate) fn add(&self, o: &Fraction) -> Fraction {
        if let (Small(a, b), Small(c, d)) = (&self.0, &o.0) {
            return small_sum(*a, *b, i128::from(*c), *d);
        }
        let ((a, b), (c, d)) = (&*self.parts(), &*o.parts());
        reduce(a * d + c * b, b * d)
    }

    pub(crate) fn sub(&self, o: &Fraction) -> Fraction {
        if let (Small(a, b), Small(c, d)) = (&self.0, &o.0) {
            return small_sum(*a, *b, -i128::from(*c), *d);
        }
        let ((a, b), (c, d)) = (&*self.parts(), &*o.parts());
        reduce(a * d - c * b, b * d)
    }

    pub(crate) fn mul(&self, o: &Fraction) -> Fraction {
        if let (Small(a, b), Small(c, d)) = (&self.0, &o.0) {
            return small_product([*a, *b].map(i128::from), [*c, *d].map(i128::from));
        }
        let ((a, b), (c, d)) = (&*self.parts(), &*o.parts());
        reduce(a * c, b * d)
    }

    /// `None` if `o` is zero.
    pub(crate) fn div(&self, o: &Fraction) -> Option<Fraction> {
        if o.is_zero() {
            return None;
        }
        if let (Small(a, b), Small(c, d)) = (&self.0, &o.0) {
            let (c, d) = (i128::from(*c), i128::from(*d));
            let turned = if c < 0 { [-d, -c] } else { [d, c] };
            return Some(small_product([*a, *b].map(i128::from), turned));
        }
        let ((a, b), (c, d)) = (&*self.parts(), &*o.parts());
        Some(reduce(a * d, b * c))
    }

    /// Itself, unless it is too large for the machine. [`crate::Number`] and
    /// [`crate::Time`] ask this of every result, so no formula can make one
    /// grow without end; the operations here do not.
    pub(crate) fn limited(self) -> Result<Fraction, Failure> {
        match &self.0 {
            Large(p) if p.0.bits().max(p.1.bits()) > MAX_BITS => Err(Failure::TooLarge),
            _ => Ok(self),
        }
    }

    pub(crate) fn neg(&self) -> Fraction {
        Fraction::ZERO.sub(self)
    }

    /// The largest whole number not more than it.
    pub(crate) fn floor(&self) -> Fraction {
        match &self.0 {
            Small(n, d) => Fraction::whole(Integer::div_floor(n, d)),
            Large(p) => reduce(p.0.div_floor(&p.1), BigInt::from(1)),
        }
    }

    /// To a whole power, within the limit; `None` for zero to a power below
    /// zero.
    pub(crate) fn power(&self, n: &Fraction) -> Option<Result<Fraction, Failure>> {
        let one = Fraction::whole(1);
        if self.is_zero() && n.is_negative() {
            return None;
        }
        // These stay small whatever the power.
        if n.is_zero() || *self == one {
            return Some(Ok(one));
        }
        if self.is_zero() {
            return Some(Ok(Fraction::ZERO));
        }
        if *self == one.neg() {
            let even = n.parts().0.is_even();
            return Some(Ok(if even { one } else { one.neg() }));
        }
        let (a, b) = &*self.parts();
        // At least so many bits, and at most twice as many, has the power:
        // one past the limit is refused before it is computed.
        let bits = a.bits().max(b.bits()) - 1;
        let times = n
            .as_whole()
            .and_then(|n| u32::try_from(n.unsigned_abs()).ok())
            .filter(|t| bits.saturating_mul(u64::from(*t)) < MAX_BITS);
        let Some(times) = times else {
            return Some(Err(Failure::TooLarge));
        };
        let (a, b) = (a.pow(times), b.pow(times));
        let power = if n.is_negative() {
            reduce(b, a)
        } else {
            reduce(a, b)
        };
        Some(power.limited())
    }
}

/// `a/b + c/d`. Only factors `b` and `d` share can be left in the sum.
fn small_sum(a: i64, b: i64, c: i128, d: i64) -> Fraction {
    if b == 1 && d == 1 {
        return pack(i128::from(a) + c, 1);
    }
    let g = gcd(b, d);
    let (b1, d1) = (i128::from(b / g), i128::from(d / g));
    let n = i128::from(a) * d1 + c * b1;
    // The remainder is below `g`, so it fits.
    let left = gcd((n % i128::from(g)) as i64, g);
    pack(n / i128::from(left), b1 * i128::from(d / left))
}

/// `a/b × c/d`, each reduced, `b` and `d` more than zero. Every part fits
/// 64 bits without its sign, so common factors are found there, and the
/// products fit 128 bits.
fn small_product([a, b]: [i128; 2], [c, d]: [i128; 2]) -> Fraction {
    let common = |x: i128, y: i128| {
        if y == 1 {
            return 1;
        }
        i128::from(gcd(x.unsigned_abs() as u64, y.unsigned_abs() as u64))
    };
    let (g, h) = (common(a, d), common(c, b));
    pack((a / g) * (c / h), (b / h) * (d / g))
}

impl PartialOrd for Fraction {
    fn partial_cmp(&self, o: &Fraction) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Fraction {
    fn cmp(&self, o: &Fraction) -> Ordering {
        if let (Small(a, b), Small(c, d)) = (&self.0, &o.0) {
            return (i128::from(*a) * i128::from(*d)).cmp(&(i128::from(*c) * i128::from(*b)));
        }
        let ((a, b), (c, d)) = (&*self.parts(), &*o.parts());
        (a * d).cmp(&(c * b))
    }
}

/// For a person: its writing if it ends, otherwise `1/3`.
impl fmt::Display for Fraction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.write() {
            Some(s) => f.write_str(&s),
            None => {
                let (n, d) = &*self.parts();
                write!(f, "{n}/{d}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(s: &str) -> Fraction {
        Fraction::read(s).expect(s)
    }

    #[test]
    fn numbers_are_never_rounded() {
        assert_eq!(f("0.1").add(&f("0.2")), f("0.3"));
        let third = f("1000000").div(&f("3")).expect("not by zero");
        assert_eq!(third.add(&third).add(&third), f("1000000"));
        assert_eq!((third.write(), f("1").div(&f("0"))), (None, None));
        assert!(!third.ends() && f("0.05").ends() && f("-3").ends());
    }

    #[test]
    fn a_number_is_written_back_as_it_was_read() {
        for s in [
            "0",
            "-1",
            "0.05",
            "-1234.55",
            "9223372036854775807",
            "-9223372036854775808",
            "9223372036854775808",
            "0.0000000000000000000000001",
            "-123456789012345678901234567890.000000001",
        ] {
            assert_eq!(f(s).write().as_deref(), Some(s));
        }
        assert_eq!(Fraction::read("1,000"), None);
    }

    /// A large result that shrinks is held as small again, so that equal
    /// numbers are always equal.
    #[test]
    fn every_number_has_one_form() {
        let most = Fraction::whole(i64::MAX);
        let past = most.add(&f("1"));
        assert!(matches!(past.0, Large(_)));
        assert_eq!(past.sub(&f("1")), most);
        let least = Fraction::whole(i64::MIN);
        assert_eq!(least.neg(), past);
        assert_eq!(past.neg(), least);
        assert_eq!(least.div(&least), Some(f("1")));
        assert_eq!(least.div(&f("-1")), Some(past.clone()));
        assert_eq!(past.mul(&past).div(&past), Some(past));
    }

    #[test]
    fn a_power_too_large_is_not_a_result() {
        let p = |a: &str, n: &str| f(a).power(&f(n));
        assert_eq!(p("2", "-3"), Some(Ok(f("0.125"))));
        assert_eq!(p("0", "-1"), None);
        assert_eq!(p("0", "0"), Some(Ok(f("1"))));
        for (a, n, past) in [
            ("2", "131071", "131072"),
            ("0.5", "131071", "131072"),
            ("10", "39456", "39457"),
            ("2", "-131071", "-99999999999999999999"),
        ] {
            assert!(matches!(p(a, n), Some(Ok(_))), "{a} to the {n}");
            assert_eq!(
                p(a, past),
                Some(Err(Failure::TooLarge)),
                "{a} to the {past}"
            );
        }
        assert_eq!(p("-1", "99999999999999999999"), Some(Ok(f("-1"))));
    }
}
