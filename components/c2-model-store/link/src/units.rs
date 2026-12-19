//! A unit written in a module, judged against a quantity (VALUE-5, CALC-24,
//! NOTATION-8), from the one table of units (`shared::unit`, F-20).

use model_store_ir::Powers;
use shared::unit::{Group, UNITS, place};
use std::collections::BTreeMap;

/// What a unit measures.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Measures {
    /// A quantity, `{money: 1, duration: -1}` for IDR/day; empty for none.
    Quantity(Powers),
    /// None: different units of one quantity do not cancel each other, as in
    /// IDR·hour/day (`form/06` §2.8).
    Nothing,
}

/// The group of a unit's code; an unknown code is the error.
pub(crate) fn group(code: &str) -> Result<Group, String> {
    place(code)
        .map(|n| UNITS[n].group)
        .ok_or_else(|| format!("{code:?} is not a unit of the list of units"))
}

/// The quantity of a unit, its codes held against the list.
pub(crate) fn measures(unit: &Powers) -> Result<Measures, String> {
    let mut out = Powers::new();
    let mut above: BTreeMap<&str, bool> = BTreeMap::new();
    let mut nothing = false;
    for (code, power) in unit {
        let name = group(code)?.quantity();
        let sum = out.entry(name.to_string()).or_insert(0);
        *sum = sum.saturating_add(*power);
        nothing |= *above.entry(name).or_insert(*power > 0) != (*power > 0);
    }
    out.retain(|_, p| *p != 0);
    Ok(if nothing {
        Measures::Nothing
    } else {
        Measures::Quantity(out)
    })
}

/// Whether a unit is of the quantity a card says (VALUE-5, CALC-24). None
/// said: no unit. One with nothing left, `money/money` of an exchange rate:
/// any unit whose quantities cancel, IDR/USD, and none, as IDR/IDR.
pub(crate) fn of_card(card: Option<&Powers>, unit: &Powers) -> Result<bool, String> {
    let found = measures(unit)?;
    Ok(match card {
        None => unit.is_empty(),
        Some(card) if card.is_empty() => {
            let mut sums = Powers::new();
            for (code, power) in unit {
                let sum = sums.entry(group(code)?.quantity().to_owned()).or_insert(0);
                *sum = sum.saturating_add(*power);
            }
            sums.values().all(|p| *p == 0)
        }
        Some(card) => found == Measures::Quantity(card.clone()),
    })
}

/// A unit or a quantity as text, for a finding: `IDR/day`, `money/duration`.
pub(crate) fn written(powers: &Powers) -> String {
    let side = |above: bool| -> String {
        powers
            .iter()
            .filter(|(_, p)| (**p > 0) == above)
            .map(|(c, p)| match p.unsigned_abs() {
                1 => c.clone(),
                n => format!("{c}^{n}"),
            })
            .collect::<Vec<_>>()
            .join("·")
    };
    match (side(true), side(false)) {
        (a, b) if a.is_empty() && b.is_empty() => "no unit".into(),
        (a, b) if b.is_empty() => a,
        (a, b) if a.is_empty() => format!("1/{b}"),
        (a, b) => format!("{a}/{b}"),
    }
}

/// Multiplies two units or two quantities; `times` is -1 to divide.
pub(crate) fn multiplied(a: &Powers, b: &Powers, times: i64) -> Powers {
    let mut out = a.clone();
    for (k, p) in b {
        let sum = out.entry(k.clone()).or_insert(0);
        *sum = sum.saturating_add(p.saturating_mul(times));
    }
    out.retain(|_, p| *p != 0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn powers(p: &[(&str, i64)]) -> Powers {
        p.iter().map(|(k, n)| (k.to_string(), *n)).collect()
    }

    /// As the reference calculator's `quantity_of`.
    #[test]
    fn a_unit_measures_its_quantity_or_nothing() {
        let rate = powers(&[("IDR", 1), ("day", -1)]);
        assert_eq!(
            measures(&rate),
            Ok(Measures::Quantity(powers(&[
                ("money", 1),
                ("duration", -1)
            ])))
        );
        let hours = powers(&[("IDR", 1), ("day", -1), ("hour", 1)]);
        assert_eq!(measures(&hours), Ok(Measures::Nothing));
        assert!(measures(&powers(&[("days", 1)])).is_err());
        assert_eq!(written(&rate), "IDR/day");
        // A power as large as can be written stays one.
        let most = powers(&[("IDR", i64::MAX)]);
        assert_eq!(multiplied(&most, &most, 1), most);
        assert!(measures(&powers(&[("IDR", i64::MAX), ("USD", 1)])).is_ok());
    }
}
