//! **Facts written out, held against the kind of action an example names**
//! (F-69): every one of them must be one the kind could record — a type, or
//! a property it declares, of an entity it declares —, else an example could
//! pass that the gate would never record. Each entity is taken as one of
//! those the kind declares, the same for all its facts.
//!
//! *Not asked:* whether they are all the kind would record, together and at
//! one valid time. Examples of the kind `call` prove that.

use std::collections::BTreeMap;

use kernel::{Action, Fact, FactKind, Id, Time, Value, door_2};
use model_store::door_8::{ActionKind, EntityIs, FixedValue, LinkedEntity, Mode, Which};
use model_store::door_10;

use crate::answer::{Checked, Stop, fault};
use crate::call::misfit;
use crate::state::{Frame, TYPE, concept, held};

pub fn check(frame: &Frame<'_>, action: &Action, kind: &ActionKind) -> Checked<()> {
    if kind.as_written {
        let why = "a kind whose facts are given as written has a fence of its own, not built yet";
        return Err(Stop::Door(why.to_owned()));
    }
    let mut entities: BTreeMap<&Id, Vec<&Fact>> = BTreeMap::new();
    for f in &action.facts {
        entities.entry(&f.entity).or_default().push(f);
    }
    let fitting = Fitting {
        frame,
        action,
        kind,
    };
    let mut wrong = Vec::new();
    for facts in entities.values() {
        // Of the one it comes nearest to being, the first that does not fit.
        let mut furthest = Some(0);
        for (role, declared) in &kind.entities {
            let until = fitting.whole(role, declared, facts)?;
            furthest = furthest.zip(until).map(|(a, b)| a.max(b));
        }
        if let Some(f) = furthest.and_then(|n| facts.get(n)) {
            let why = "not a fact that this kind could record";
            wrong.push(misfit(&f.property, why).at(&f.entity, &f.valid));
        }
    }
    match wrong.is_empty() {
        true => Ok(()),
        false => Err(Stop::Rejected(wrong)),
    }
}

struct Fitting<'a> {
    frame: &'a Frame<'a>,
    action: &'a Action,
    kind: &'a ActionKind,
}

/// A property of one entity of the kind, as one of its parts or a fixed fact
/// records it.
struct Part {
    mode: Option<Mode>,
    /// The list given is the whole of what holds from now on.
    listed: bool,
}

impl Fitting<'_> {
    /// The facts of one entity, taken as `role`: `None` where all fit, else
    /// the place of the first that does not.
    fn whole(
        &self,
        role: &str,
        declared: &LinkedEntity,
        facts: &[&Fact],
    ) -> Checked<Option<usize>> {
        let types = || facts.iter().filter(|f| f.property == TYPE);
        let new = match declared.is {
            Some(EntityIs::New) => true,
            Some(EntityIs::ExistingOrNew) => types().next().is_some(),
            _ => false,
        };
        let there = door_2::used(self.frame.kernel, &facts[0].entity)?.is_some();
        // A new one was nothing before, and is stated to be one thing.
        if new && (there || types().count() > 1) {
            return Ok(Some(0));
        }
        for (n, f) in facts.iter().enumerate() {
            let fits = match f.property == TYPE {
                true => new && self.stated(declared, f)?,
                false => {
                    (new || self.is_one(declared, &f.entity, &f.valid)?)
                        && self.declared(role, new, f)?
                }
            };
            if !fits {
                return Ok(Some(n));
            }
        }
        Ok(None)
    }

    /// The type of a new one: the concept declared, or one below it where the
    /// kind allows that.
    fn stated(&self, declared: &LinkedEntity, f: &Fact) -> Checked<bool> {
        let (Some(of), Some(stated)) = (&declared.concept, concept(&f.value)) else {
            return Ok(false);
        };
        Ok(f.kind == FactKind::Statement
            && (stated == *of || declared.narrower && self.frame.is_a(&[stated], of)?))
    }

    /// Whether an entity is of the concept declared. One that is nothing at
    /// all is not judged here, as of a call.
    fn is_one(&self, declared: &LinkedEntity, entity: &Id, t: &Time) -> Checked<bool> {
        let Some(of) = &declared.concept else {
            return Ok(true);
        };
        let of_it = |f: &&Fact| f.entity == *entity && f.property == TYPE;
        let stated = self.action.facts.iter().filter(of_it);
        let mut types: Vec<String> = stated.filter_map(|f| concept(&f.value)).collect();
        if types.is_empty() {
            types = self.frame.types(entity, t, None)?;
        }
        Ok(types.is_empty() || self.frame.is_a(&types, of)?)
    }

    /// Whether a part of `role`, or a fixed fact of it, records this one.
    fn declared(&self, role: &str, new: bool, f: &Fact) -> Checked<bool> {
        let Some((of, _)) = self.frame.property(&f.property)? else {
            return Ok(false);
        };
        // A setting has one way to change (F-13, point 9).
        let setting = door_10::is_setting(self.frame.graph, &self.frame.set, &f.property)?;
        let records = |part: Part| recorded(&part, of.many, new, f.kind);
        for g in self.kind.given.values() {
            let named = match (&g.property, g.which_property) {
                (Some(p), _) => *p == f.property && !setting,
                (None, Some(which)) => setting == (which == Which::Setting),
                (None, None) => false,
            };
            let part = Part {
                mode: g.mode,
                listed: g.many || g.which_property.is_some(),
            };
            let its_own = g.entity.as_deref() == Some(role) && (new || !g.when_new);
            if named && its_own && records(part) {
                return Ok(true);
            }
        }
        let fixed = self.kind.fixed.get(role).and_then(|of| of.get(&f.property));
        let Some(fixed) = fixed.filter(|_| !setting) else {
            return Ok(false);
        };
        let part = Part {
            mode: fixed.mode,
            listed: false,
        };
        Ok(records(part) && self.is_fixed(fixed.value.as_ref(), f)?)
    }

    /// Whether what it states, or the value it ends, is the one the kind
    /// fixes.
    fn is_fixed(&self, fixed: Option<&FixedValue>, f: &Fact) -> Checked<bool> {
        let Some(fixed) = fixed else {
            return Ok(true);
        };
        let value = match (&f.value, &f.target) {
            (Some(v), _) => Some(v.clone()),
            (None, Some(target)) => {
                let found = door_2::facts(self.frame.kernel, std::slice::from_ref(target))?;
                found.into_iter().flatten().find_map(|h| h.fact.value)
            }
            (None, None) => None,
        };
        let is = |id: &Id| value == Some(Value::Reference(id.clone()));
        Ok(match fixed {
            FixedValue::Value(v) => {
                let of = || fault(format!("{}: a fixed value of no fact", f.property));
                value == Some(held(v).ok_or_else(of)?)
            }
            FixedValue::Actor => is(&self.action.actor),
            FixedValue::Responsible => {
                is(self.action.approver.as_ref().unwrap_or(&self.action.actor))
            }
            FixedValue::Entity(role) => match (&value, self.kind.entities.get(role)) {
                (Some(Value::Reference(id)), Some(of)) => self.is_one(of, id, &f.valid)?,
                _ => false,
            },
        })
    }
}

/// Whether a value entering by this mode is recorded as a fact of this kind
/// (D-159): the table of `call`.
fn recorded(part: &Part, many: bool, new: bool, kind: FactKind) -> bool {
    use FactKind::{Correction, Ending, Replacement, Retraction, Statement};
    match (part.mode, kind) {
        (None, Statement) => !many || part.listed,
        (None, Replacement) => !many && !new,
        (None, Ending) => many && part.listed && !new,
        (Some(Mode::Add), Statement) => many,
        (Some(Mode::End), Ending) | (Some(Mode::Retract), Retraction) => !new,
        (Some(Mode::Correct), Correction) => !many && !new,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The kinds of fact by which each mode enters, as the table of `call`
    /// has them: of a property with one value, with many, and of a new
    /// entity.
    #[test]
    fn each_mode_records_its_own_kinds_of_fact() {
        use FactKind::{Correction, Ending, Redaction, Replacement, Retraction, Statement};
        let all = [
            Statement,
            Replacement,
            Ending,
            Correction,
            Retraction,
            Redaction,
        ];
        let kinds = |mode, many, new| {
            let listed = many;
            let of = |k: &FactKind| recorded(&Part { mode, listed }, many, new, *k);
            all.into_iter().filter(of).collect::<Vec<_>>()
        };
        let (one, many) = (|m| kinds(m, false, false), |m| kinds(m, true, false));
        assert_eq!(one(None), [Statement, Replacement]);
        assert_eq!(many(None), [Statement, Ending]);
        assert_eq!(
            (one(Some(Mode::Add)), many(Some(Mode::Add))),
            (vec![], vec![Statement])
        );
        assert_eq!(
            (one(Some(Mode::End)), many(Some(Mode::End))),
            (vec![Ending], vec![Ending])
        );
        let retracts = Some(Mode::Retract);
        assert_eq!(
            (one(retracts), many(retracts)),
            (vec![Retraction], vec![Retraction])
        );
        let corrects = Some(Mode::Correct);
        assert_eq!((one(corrects), many(corrects)), (vec![Correction], vec![]));
        for (mode, many, only) in [
            (None, false, vec![Statement]),
            (None, true, vec![Statement]),
            (Some(Mode::Add), true, vec![Statement]),
            (Some(Mode::End), true, vec![]),
            (corrects, false, vec![]),
            (retracts, false, vec![]),
        ] {
            assert_eq!(kinds(mode, many, true), only, "{mode:?} of a new one");
        }
    }
}
