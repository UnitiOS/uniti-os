//! Dates, instants, and what lies between (`form/06` §2.5, §2.7).
//!
//! A date used beside an instant is read as the start of its day in the
//! organisation's default zone (VALUE-10), given to every operation that
//! needs it as seconds east of UTC. Nothing here reads a clock.

use std::cmp::Ordering;
use std::fmt;

use shared::unit::Group;
use shared::written::{self, DAYS};

use crate::fraction::Fraction;
use crate::number::Number;
use crate::reason::{Failure, Reason};
use crate::unit::Unit;

const DAY: i64 = 86_400;

/// A day of the calendar, counted since 1970-01-01.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date(i64);

/// A point in time: seconds since 1970-01-01T00:00:00Z, exact, and the
/// offset it is written with. Equal here means written alike too; by time
/// alone, [`Time::compare`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Instant {
    seconds: Fraction,
    offset: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Time {
    Date(Date),
    Instant(Instant),
}

impl Date {
    pub fn read(s: &str) -> Option<Date> {
        written::date_days(s).map(Date)
    }

    /// The same day of the month, so many months later; where there is no
    /// such day, the last of that month. `None` past the calendar.
    fn plus_months(self, n: i64) -> Option<Date> {
        let (year, month, day) = written::civil(self.0);
        let months = (year * 12 + i64::from(month) - 1).checked_add(n)?;
        let (year, month) = (months.div_euclid(12), months.rem_euclid(12) as u32 + 1);
        let day = day.min(written::month_length(year, month)?);
        written::civil_days(year, month, day).map(Date)
    }

    /// The most months after which this date is not past `o`.
    fn months_to(self, o: Date) -> i64 {
        if o < self {
            return -o.months_to(self);
        }
        let ((y, m, _), (oy, om, _)) = (written::civil(self.0), written::civil(o.0));
        let n = (oy - y) * 12 + i64::from(om) - i64::from(m);
        // In the last month, its day may not have come yet.
        match self.plus_months(n) {
            Some(d) if d <= o => n,
            _ => n - 1,
        }
    }
}

impl Instant {
    pub fn read(s: &str) -> Option<Instant> {
        Some(Instant {
            seconds: Fraction::whole(written::instant_seconds(s)?),
            offset: written::offset_seconds(s.get(19..)?)?,
        })
    }

    /// Its one writing; `None` if a value cannot say it: between two seconds,
    /// or past the calendar at its offset.
    pub fn write(&self) -> Option<String> {
        written::write_instant(self.seconds.as_whole()?, self.offset)
    }

    /// The whole second it is in, or, between two, the one after (`up`),
    /// since 1970 in UTC.
    pub fn second(&self, up: bool) -> i64 {
        let whole = if up {
            self.seconds.neg().floor().neg()
        } else {
            self.seconds.floor()
        };
        // Within the calendar, so it fits.
        whole.as_whole().unwrap_or_default()
    }

    /// Up to one day of UTC past each end of the calendar, which covers every
    /// offset (F-19). Not whether its own offset can write it: two equal
    /// instants must not differ in what can be computed from them.
    fn in_calendar(&self) -> bool {
        let (first, past) = ((DAYS.0 - 1) * DAY, (DAYS.1 + 2) * DAY);
        self.seconds >= Fraction::whole(first) && self.seconds < Fraction::whole(past)
    }
}

/// The group of a unit that measures time, and its size.
fn measure(unit: &Unit, what: &str) -> Result<(Group, Fraction), Failure> {
    match unit.single() {
        Some(u) if matches!(u.group, Group::Time | Group::Calendar) => {
            Ok((u.group, Fraction::whole(u.size.0)))
        }
        _ => Err(Failure::new(
            Reason::UnitMismatch,
            format!("{what} in the unit {unit}"),
        )),
    }
}

impl Time {
    /// A date as `2026-10-06`, an instant with its offset.
    pub fn read(s: &str) -> Option<Time> {
        match Date::read(s) {
            Some(d) => Some(Time::Date(d)),
            None => Instant::read(s).map(Time::Instant),
        }
    }

    fn instant(&self, zone: i64) -> Instant {
        match self {
            Time::Instant(i) => i.clone(),
            Time::Date(d) => Instant {
                seconds: Fraction::whole(d.0 * DAY - zone),
                offset: zone,
            },
        }
    }

    /// A date as the start of its day in the zone (VALUE-10).
    pub fn to_instant(&self, zone: i64) -> Time {
        Time::Instant(self.instant(zone))
    }

    /// Both dates, or both instants.
    fn alike(&self, o: &Time, zone: i64) -> (Time, Time) {
        match (self, o) {
            (Time::Date(_), Time::Date(_)) => (self.clone(), o.clone()),
            _ => (
                Time::Instant(self.instant(zone)),
                Time::Instant(o.instant(zone)),
            ),
        }
    }

    pub fn compare(&self, o: &Time, zone: i64) -> Ordering {
        match (self, o) {
            (Time::Date(a), Time::Date(b)) => a.cmp(b),
            _ => self.instant(zone).seconds.cmp(&o.instant(zone).seconds),
        }
    }

    /// Shifted by a length of time, forward, or backward by one below zero.
    /// Months and years shift a date only, and a date only by whole days or
    /// months (CALC-53).
    pub fn shift(&self, by: &Number) -> Result<Time, Failure> {
        let (group, size) = measure(&by.unit, "a time shifted")?;
        let amount = by.value.mul(&size);
        let mismatch = || {
            let detail = format!("{self} shifted by {by}");
            Failure::new(Reason::UnitMismatch, detail)
        };
        let past = || {
            let detail = format!("{self} shifted by {by}: past the calendar");
            Failure::new(Reason::OutsideDomain, detail)
        };
        match (self, group) {
            (Time::Instant(i), Group::Time) => {
                let shifted = Instant {
                    seconds: i.seconds.add(&amount),
                    offset: i.offset,
                };
                if !shifted.in_calendar() {
                    return Err(past());
                }
                Ok(Time::Instant(Instant {
                    seconds: shifted.seconds.limited()?,
                    offset: i.offset,
                }))
            }
            (Time::Instant(_), _) => Err(mismatch()),
            (Time::Date(d), Group::Time) => {
                let day = Fraction::whole(DAY);
                let days = amount.div(&day).filter(Fraction::is_whole);
                let days = days.ok_or_else(mismatch)?;
                let shifted = days.as_whole().and_then(|n| d.0.checked_add(n));
                let shifted = shifted.filter(|n| (DAYS.0..=DAYS.1).contains(n));
                shifted.map(|n| Time::Date(Date(n))).ok_or_else(past)
            }
            (Time::Date(_), _) if !amount.is_whole() => Err(mismatch()),
            (Time::Date(d), _) => {
                let shifted = amount.as_whole().and_then(|n| d.plus_months(n));
                shifted.map(Time::Date).ok_or_else(past)
            }
        }
    }

    /// `difference(a, b, unit)`: exact in the units up to weeks; in months
    /// and years, the whole ones between two dates (`form/06` §2.7).
    pub fn until(&self, o: &Time, unit: &Unit, zone: i64) -> Result<Number, Failure> {
        let (group, size) = measure(unit, "a difference")?;
        let (amount, whole) = match (group, self, o) {
            (Group::Time, Time::Date(a), Time::Date(b)) => {
                (Fraction::whole((b.0 - a.0) * DAY), false)
            }
            (Group::Time, _, _) => {
                let (a, b) = (self.instant(zone), o.instant(zone));
                (b.seconds.sub(&a.seconds), false)
            }
            (_, Time::Date(a), Time::Date(b)) => (Fraction::whole(a.months_to(*b)), true),
            _ => {
                let detail = format!("from {self} to {o} in the unit {unit}");
                return Err(Failure::new(Reason::UnitMismatch, detail));
            }
        };
        let value = amount.div(&size).expect("the size of a unit is never zero");
        // A part of a year does not count, forward or backward.
        let value = match (whole, value.is_negative()) {
            (false, _) => value,
            (true, false) => value.floor(),
            (true, true) => value.neg().floor().neg(),
        };
        Number::result(value, unit.clone())
    }
}

/// For a person: as it is written, and between two seconds with the part
/// of a second: `09:00:00.5`. An instant its own offset cannot write is
/// given in seconds.
impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let i = match self {
            Time::Date(d) => return f.write_str(&written::write_date(d.0).unwrap_or_default()),
            Time::Instant(i) => i,
        };
        let second = i.seconds.floor();
        let part = i.seconds.sub(&second);
        let whole = Instant {
            seconds: second,
            offset: i.offset,
        };
        let Some(whole) = whole.write() else {
            return write!(f, "{} s since 1970-01-01T00:00:00Z", i.seconds);
        };
        // After the second, before the offset.
        let (time, offset) = whole.split_at_checked(19).unwrap_or((&whole, ""));
        match part.write() {
            Some(p) => write!(f, "{time}{}{offset}", p.trim_start_matches('0')),
            None => write!(f, "{time} + {part} s{offset}"),
        }
    }
}

/// From a time up to, not including, another (CALC-26); both dates, or both
/// instants.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Range {
    start: Time,
    end: Time,
}

impl Range {
    pub fn new(start: &Time, end: &Time, zone: i64) -> Result<Range, Failure> {
        if end.compare(start, zone) == Ordering::Less {
            let detail = format!("from {start} up to {end}");
            return Err(Failure::new(Reason::ReversedTime, detail));
        }
        let (start, end) = start.alike(end, zone);
        Ok(Range { start, end })
    }

    pub fn start(&self) -> &Time {
        &self.start
    }

    /// The first time after it.
    pub fn end(&self) -> &Time {
        &self.end
    }

    pub fn holds(&self, t: &Time, zone: i64) -> bool {
        self.start.compare(t, zone) != Ordering::Greater
            && t.compare(&self.end, zone) == Ordering::Less
    }

    /// `span(r, unit)`.
    pub fn span(&self, unit: &Unit, zone: i64) -> Result<Number, Failure> {
        self.start.until(&self.end, unit, zone)
    }

    /// `overlap(r1, r2)`: what the two have in common; `None` is empty.
    pub fn overlap(&self, o: &Range, zone: i64) -> Option<Range> {
        let later = |a: &'_ Time, b: &'_ Time| a.compare(b, zone) == Ordering::Less;
        let start = if later(&self.start, &o.start) {
            &o.start
        } else {
            &self.start
        };
        let end = if later(&o.end, &self.end) {
            &o.end
        } else {
            &self.end
        };
        if start.compare(end, zone) != Ordering::Less {
            return None;
        }
        // Instants, if either range is of instants.
        let alike = |t: &Time| match (&self.start, &o.start) {
            (Time::Date(_), Time::Date(_)) => t.clone(),
            _ => Time::Instant(t.instant(zone)),
        };
        Some(Range {
            start: alike(start),
            end: alike(end),
        })
    }

    /// `split(r, step: …)`: pieces one after the other, the last ending
    /// with the range. Given one at a time: a hundred years in minutes are
    /// many.
    pub fn split(&self, step: &Number) -> Result<Pieces, Failure> {
        let pieces = Pieces {
            range: self.clone(),
            step: step.clone(),
            next: Some(0),
        };
        let forward = !step.value.is_zero() && !step.value.is_negative();
        // The unit is judged first, as everywhere (CALC-53): whether it
        // fits these times shows in the first two points. A point past the
        // calendar is past the end, and an empty range asks for no second.
        let empty = self.start.compare(&self.end, 0) == Ordering::Equal;
        let points: &[i64] = if empty && forward { &[0] } else { &[0, 1] };
        for k in points {
            match pieces.point(*k) {
                Err(why) if why.reason() != Some(Reason::OutsideDomain) => return Err(why),
                _ => {}
            }
        }
        if !forward {
            let detail = format!("a step of {step}, which is not more than zero");
            return Err(Failure::new(Reason::OutsideDomain, detail));
        }
        Ok(pieces)
    }
}

/// The pieces of a range, in order. A failure, of the machine's limit only,
/// is the last thing given: the pieces before it are not the whole, and a
/// count of them counts the failure too.
#[derive(Clone, Debug)]
pub struct Pieces {
    range: Range,
    step: Number,
    /// The point the next piece starts at; `None` after the last.
    next: Option<i64>,
}

impl Pieces {
    /// Counted from the start of the range, not from the piece before, so
    /// that the end of a month does not drift.
    fn point(&self, k: i64) -> Result<Time, Failure> {
        let by = self.step.value.mul(&Fraction::whole(k));
        self.range
            .start
            .shift(&Number::new(by, self.step.unit.clone()))
    }

    /// The point, if it lies before the end of the range: both are dates,
    /// or both instants, so no zone is asked for. The end is in the
    /// calendar, so a point that is not lies past it.
    fn before_end(&self, k: i64) -> Result<Option<Time>, Failure> {
        match self.point(k) {
            Ok(at) if at.compare(&self.range.end, 0) == Ordering::Less => Ok(Some(at)),
            Ok(_) => Ok(None),
            Err(why) if why.reason() == Some(Reason::OutsideDomain) => Ok(None),
            Err(why) => Err(why),
        }
    }

    fn piece(&self, k: i64) -> Result<Option<Range>, Failure> {
        let Some(start) = self.before_end(k)? else {
            return Ok(None);
        };
        // The end as the range has it, at its own offset.
        let end = self.before_end(k + 1)?;
        let end = end.unwrap_or_else(|| self.range.end.clone());
        Ok(Some(Range { start, end }))
    }
}

impl Iterator for Pieces {
    type Item = Result<Range, Failure>;

    fn next(&mut self) -> Option<Self::Item> {
        let k = self.next.take()?;
        let piece = self.piece(k).transpose()?;
        self.next = piece.is_ok().then_some(k + 1);
        Some(piece)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIB: i64 = 7 * 3600;

    fn t(s: &str) -> Time {
        Time::read(s).expect(s)
    }

    fn by(n: &str, unit: &str) -> Number {
        Number::new(
            Fraction::read(n).expect(n),
            Unit::read(unit).expect("a unit"),
        )
    }

    fn range(a: &str, b: &str) -> Range {
        Range::new(&t(a), &t(b), WIB).expect("in order")
    }

    #[test]
    fn months_keep_the_day_or_the_last_of_the_month() {
        let end = t("2026-01-31");
        let shifted = |n| end.shift(&by(n, "month")).map(|t| t.to_string());
        assert_eq!(shifted("1"), Ok("2026-02-28".into()));
        assert_eq!(shifted("2"), Ok("2026-03-31".into()));
        assert_eq!(shifted("-11"), Ok("2025-02-28".into()));
        let months = |b: &str| end.until(&t(b), &Unit::code("month").expect("a unit"), WIB);
        assert_eq!(months("2026-02-28"), Ok(by("1", "month")));
        assert_eq!(months("2026-02-27"), Ok(by("0", "month")));
        assert_eq!(months("2025-12-31"), Ok(by("-1", "month")));
    }

    #[test]
    fn a_shift_without_meaning_is_not_computable() {
        let why = |a: &str, n: &str, u: &str| {
            let r = t(a).shift(&by(n, u));
            r.expect_err("no time").reason().expect("a result")
        };
        let instant = "2026-10-06T09:00:00+07:00";
        assert_eq!(why("2026-10-06", "12", "hour"), Reason::UnitMismatch);
        assert_eq!(why("2026-10-06", "0.5", "month"), Reason::UnitMismatch);
        assert_eq!(why(instant, "1", "month"), Reason::UnitMismatch);
        assert_eq!(why(instant, "1", "kg"), Reason::UnitMismatch);
        assert_eq!(why("2026-10-06", "8000", "year"), Reason::OutsideDomain);
        assert_eq!(why("2026-10-06", "9999999", "day"), Reason::OutsideDomain);
        assert_eq!(
            why(instant, "99999999999999999999", "day"),
            Reason::OutsideDomain
        );
    }

    /// The end is not in it: no day is counted twice.
    #[test]
    fn a_range_is_half_open() {
        let (a, b) = (
            range("2026-10-10", "2026-10-13"),
            range("2026-10-13", "2026-10-15"),
        );
        assert_eq!(a.overlap(&b, WIB), None);
        assert!(a.holds(&t("2026-10-12"), WIB) && !a.holds(&t("2026-10-13"), WIB));
        assert!(a.holds(&t("2026-10-12T23:59:59+07:00"), WIB));
        assert!(!a.holds(&t("2026-10-13T00:00:00+07:00"), WIB));
        let back = Range::new(&t("2026-10-13"), &t("2026-10-10"), WIB);
        assert_eq!(
            back.expect_err("reversed").reason(),
            Some(Reason::ReversedTime)
        );
    }

    #[test]
    fn pieces_are_counted_from_the_start() {
        let r = range("2026-01-31", "2026-04-15");
        let starts = |step: Number| -> Vec<String> {
            let pieces = r.split(&step).expect("a step");
            pieces
                .map(|p| p.expect("a piece").start().to_string())
                .collect()
        };
        assert_eq!(
            starts(by("1", "month")),
            ["2026-01-31", "2026-02-28", "2026-03-31"]
        );
        let last = r.split(&by("1", "month")).expect("a step").last();
        let last = last.expect("pieces").expect("a piece");
        assert_eq!(last.end(), &t("2026-04-15"));
        let why = |step| r.split(&step).expect_err("no step").reason();
        assert_eq!(why(by("12", "hour")), Some(Reason::UnitMismatch));
        assert_eq!(why(by("0", "day")), Some(Reason::OutsideDomain));
        // The unit is judged before the size of the step.
        assert_eq!(why(by("-12", "hour")), Some(Reason::UnitMismatch));
        assert_eq!(why(by("-1", "kg")), Some(Reason::UnitMismatch));
        // A piece reaching past the calendar ends with the range.
        let late = range("9998-06-01", "9999-12-31");
        let pieces = late.split(&by("1", "year")).expect("a step");
        assert_eq!(pieces.count(), 2);
    }

    /// A part of a second may be too fine for the machine (F-19): no time is
    /// given, and no piece that only looks like the last.
    #[test]
    fn no_time_is_finer_than_the_machine_holds() {
        let part = |base: i64, n: i64| {
            let part = Fraction::whole(base).power(&Fraction::whole(-n));
            let part = part.expect("not zero").expect("within the limit");
            Number::new(part, Unit::code("second").expect("a unit"))
        };
        let (a, b) = ("2026-10-06T09:00:00+07:00", "2026-10-06T09:00:01+07:00");
        let (fine, other) = (part(2, 70_000), part(3, 45_000));
        let at = t(a).shift(&fine).expect("a time");
        assert_eq!(at.shift(&other), Err(Failure::TooLarge));
        let on_a_date = t("2026-10-06").shift(&fine).expect_err("no whole days");
        assert_eq!(on_a_date.reason(), Some(Reason::UnitMismatch));
        assert!(on_a_date.to_string().len() > 70_000);
        let late = Range::new(&at, &t(b), WIB).expect("in order");
        assert_eq!(late.split(&other).err(), Some(Failure::TooLarge));
        // Three parts of 50,000 bits: the first two points hold two of them
        // each, the third point all three.
        let (two, three, five) = (part(2, 50_000), part(3, 31_546), part(5, 21_533));
        let from = t(a).shift(&three).and_then(|t| t.shift(&five));
        let step = by("1", "second").add(&two).and_then(|n| n.sub(&three));
        let long = Range::new(&from.expect("a time"), &t("2026-10-06T10:00:00+07:00"), WIB);
        let pieces = long.expect("in order").split(&step.expect("a step"));
        let given: Vec<_> = pieces.expect("two points").collect();
        assert!(matches!(given[..], [Ok(_), Err(Failure::TooLarge)]));
    }

    /// Where the calendar ends does not depend on the offset an instant is
    /// written with.
    #[test]
    fn equal_instants_have_one_end_of_the_calendar() {
        let last = range("9999-12-31T22:00:00+07:00", "9999-12-31T22:00:00-05:00");
        let pieces = last.split(&by("1", "hour")).expect("a step");
        let hours: Vec<Number> = pieces
            .map(|p| p?.span(&Unit::code("hour").expect("a unit"), WIB))
            .collect::<Result<_, _>>()
            .expect("spans");
        assert_eq!(hours, vec![by("1", "hour"); 12]);
        let pieces = last.split(&by("6", "hour")).expect("a step");
        let end = pieces.last().expect("pieces").expect("a piece");
        assert_eq!(end.end(), last.end());
        for at in ["9999-12-31T22:00:00+07:00", "9999-12-31T10:00:00-05:00"] {
            assert!(t(at).shift(&by("12", "hour")).is_ok(), "{at}");
            let far = t(at).shift(&by("3", "day")).expect_err("past");
            assert_eq!(far.reason(), Some(Reason::OutsideDomain), "{at}");
        }
    }
}
