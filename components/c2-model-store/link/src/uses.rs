//! How rules use one another: CALC-12, followed through every rule, what is
//! given a helper included; and the level of every rule (CALC-11).

use crate::loops::loops;
use crate::set::{Address, Linker, Set};
use crate::value::Slot;
use model_store_ir::{Body, Module, Node};
use std::collections::{BTreeMap, BTreeSet};

/// The time something is read at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum At {
    /// The `T` of the rule.
    Now,
    /// One a helper or a rule is given: perhaps `T`.
    Given,
    Other,
}

/// One rule used by another.
pub(crate) struct Use {
    pub from: Address,
    pub to: Address,
    pub at: At,
    /// The entity it is read on, where it is certainly that of the rule, or
    /// what the rule is given.
    pub on: Option<Slot>,
    /// It is read on this parameter, if that is an entity.
    pub on_parameter: Option<usize>,
    pub given: Vec<Given>,
    /// A call of a helper that reads a rule on a part of a record it is
    /// given; and, of that reading, the call it is of.
    pub call: Option<usize>,
    pub of_call: Option<usize>,
    pub path: String,
    pub module: String,
}

/// What a rule is given as a parameter.
pub(crate) struct Given {
    pub same: Option<Slot>,
    /// An entity, or a collection of them.
    pub entity: bool,
    /// An entity, if this parameter is one.
    pub of_parameter: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Place {
    Rule,
    Given(usize),
    Call(usize),
}

/// Places numbered in the order they are met, and what each uses.
struct Places<K>(BTreeMap<K, usize>, Vec<Vec<usize>>);

impl<K: Ord> Places<K> {
    fn new() -> Self {
        Places(BTreeMap::new(), Vec::new())
    }

    fn of(&mut self, k: K) -> usize {
        let next = self.0.len();
        let n = *self.0.entry(k).or_insert(next);
        if n == next {
            self.1.push(Vec::new());
        }
        n
    }

    fn edge(&mut self, from: K, to: K) -> (usize, usize) {
        let (from, to) = (self.of(from), self.of(to));
        self.1[from].push(to);
        (from, to)
    }
}

/// CALC-12: a rule that uses itself, directly or through others, does so for
/// another entity, at the same time, with the same parameters; a helper
/// without a concept never does.
///
/// Two graphs tell it. In the first a place is a rule with one entity in it,
/// its `this` or a parameter, and an edge hands that same entity on: a loop
/// that comes by a `this` reads a rule for the entity it is read for. In the
/// second a place is a rule, a rule given an entity as a parameter, or one
/// call of a helper given a record with an entity in it.
pub(crate) fn recursion(l: &mut Linker, set: &Set, uses: &[Use]) {
    let (mut same, mut any) = (Places::new(), Places::new());
    let mut edges = Vec::new();
    for u in uses {
        let (from, to) = (u.from.as_str(), u.to.as_str());
        let mut one = Vec::new();
        let mut entity = |slot: Option<Slot>, into: Slot| {
            if let Some(s @ (Slot::This | Slot::Parameter(_))) = slot
                && u.at == At::Now
            {
                one.push(same.edge((from, s), (to, into)));
            }
        };
        entity(u.on, Slot::This);
        for (n, g) in u.given.iter().enumerate() {
            entity(g.same, Slot::Parameter(n));
        }
        let on = match u.of_call {
            Some(call) => Place::Call(call),
            None => u.on_parameter.map_or(Place::Rule, Place::Given),
        };
        let mut all = vec![any.edge((from, on), (to, Place::Rule))];
        if let Some(call) = u.call {
            all.push(any.edge((from, on), (to, Place::Call(call))));
        }
        for (n, g) in u.given.iter().enumerate() {
            if g.entity {
                all.push(any.edge((from, on), (to, Place::Given(n))));
            } else if let Some(of) = g.of_parameter {
                all.push(any.edge((from, Place::Given(of)), (to, Place::Given(n))));
            }
        }
        edges.push((one, all));
    }
    let (in_same, in_any) = (loops(&same.1), loops(&any.1));
    let comes_by_this: BTreeSet<usize> = same
        .0
        .iter()
        .filter(|((_, slot), _)| *slot == Slot::This)
        .map(|(_, n)| in_same[*n])
        .collect();
    let no_concept = |a: &str| set.helpers.get(a).is_some_and(|h| !h.of_a_concept);
    // The loops a helper without a concept is in: that is what is wrong.
    let through_one: BTreeSet<usize> = any
        .0
        .iter()
        .filter(|((a, _), _)| no_concept(a))
        .map(|(_, n)| in_any[*n])
        .collect();
    let around: Vec<Option<usize>> = edges
        .iter()
        .map(|(_, all)| {
            let one = all.iter().find(|(a, b)| in_any[*a] == in_any[*b]);
            one.map(|(a, _)| in_any[*a])
        })
        .collect();
    let others = other_parameters(set, uses, &around);

    let mut found: BTreeSet<(&str, &str, String)> = BTreeSet::new();
    for (n, u) in uses.iter().enumerate() {
        let Some(around) = around[n] else { continue };
        let again = |(a, b): &(usize, usize)| {
            in_same[*a] == in_same[*b] && comes_by_this.contains(&in_same[*a])
        };
        let why = if no_concept(&u.from) {
            "a helper without a concept uses itself"
        } else if u.at == At::Other {
            "a rule uses itself at another time"
        } else if through_one.contains(&around) {
            continue;
        } else if edges[n].0.iter().any(again) {
            "a rule uses itself for the same entity"
        } else if others.contains(&n) {
            "a rule uses itself with other parameters"
        } else {
            continue;
        };
        let message = if u.to == u.from {
            why.to_string()
        } else {
            format!("{why}, through {}", u.to)
        };
        found.insert((&u.module, &u.path, message));
    }
    for (module, path, message) in found {
        let m = l.members[module];
        l.bad(m, path, "CALC-12", message);
    }
}

/// The uses in a loop by which a rule comes back to itself with other
/// parameters. It does not if every use hands on each parameter of the rule,
/// and they come back in their places.
fn other_parameters(set: &Set, uses: &[Use], around: &[Option<usize>]) -> BTreeSet<usize> {
    let takes = |a: &str| {
        let helper = set.helpers.get(a).map(|h| h.parameters);
        helper.or_else(|| set.properties.get(a).map(|p| p.parameters))
    };
    let mut wrong = BTreeSet::new();
    let mut from: BTreeMap<&str, Vec<(usize, Vec<usize>)>> = BTreeMap::new();
    for (n, u) in uses.iter().enumerate() {
        // A contribution takes none, and cannot name those of the property
        // it adds to.
        let (Some(_), Some(a), Some(b)) = (around[n], takes(&u.from), takes(&u.to)) else {
            continue;
        };
        if u.given.len() != b {
            continue;
        }
        let order: Vec<usize> = u
            .given
            .iter()
            .filter_map(|g| match g.same {
                Some(Slot::Parameter(n)) => Some(n),
                _ => None,
            })
            .collect();
        let each: BTreeSet<&usize> = order.iter().collect();
        if a != b || each.len() != b {
            wrong.insert(n);
            continue;
        }
        from.entry(&u.from).or_default().push((n, order));
    }
    // For each rule, which parameter of the first of its loop each of its
    // own is.
    let mut places: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for start in from.keys().copied() {
        if places.contains_key(start) {
            continue;
        }
        places.insert(start, (0..takes(start).unwrap_or(0)).collect());
        let mut todo = vec![start];
        while let Some(at) = todo.pop() {
            for (n, order) in from.get(at).into_iter().flatten() {
                let there: Vec<usize> = order.iter().map(|i| places[at][*i]).collect();
                let to = uses[*n].to.as_str();
                match places.get(to) {
                    Some(known) if *known != there => {
                        wrong.insert(*n);
                    }
                    Some(_) => {}
                    None => {
                        places.insert(to, there);
                        todo.push(to);
                    }
                }
            }
        }
    }
    wrong
}

/// CALC-11: 1; 2 where a rule folds; 3 where it uses itself; 4 where it
/// repeats a step (D-74) — or where a rule it uses does.
///
/// `between`: a helper and a rule read, in a helper it calls in turn, on a
/// part of what it is given.
pub(crate) fn levels(
    members: &[&Module],
    uses: &[Use],
    between: &BTreeSet<(Address, Address)>,
) -> BTreeMap<Address, u8> {
    let mut levels = BTreeMap::new();
    for m in members {
        for (name, card) in m.cards.iter().flatten() {
            let formula = match &card.body {
                Body::Computed(c) => &c.rule.formula,
                Body::Helper(h) => &h.rule.formula,
                Body::Constraint(c) => &c.rule.formula,
                Body::Contribution(c) => &c.rule.formula,
                Body::ReadRule(r) => &r.condition,
                Body::ChangeRule(r) => &r.condition,
                _ => continue,
            };
            let mut level = 1;
            if let Some(formula) = formula {
                formula.each(&mut |n| {
                    if let Node::Call { name, .. } = n {
                        level = level.max(match name.as_str() {
                            "fold" => 2,
                            "iterate" => 4,
                            _ => 1,
                        });
                    }
                });
            }
            let module = m.address.as_deref().unwrap_or_default();
            levels.insert(format!("{module}/{name}"), level);
        }
    }
    let mut used_by = Places::new();
    for u in uses {
        used_by.edge(u.to.as_str(), u.from.as_str());
    }
    for (helper, read) in between {
        used_by.edge(read.as_str(), helper.as_str());
    }
    let in_loops = loops(&used_by.1);
    let mut rules = vec![""; used_by.0.len()];
    for (a, n) in &used_by.0 {
        rules[*n] = a;
    }
    for (n, by) in used_by.1.iter().enumerate() {
        if by.iter().any(|b| in_loops[*b] == in_loops[n])
            && let Some(level) = levels.get_mut(rules[n])
        {
            *level = (*level).max(3);
        }
    }
    // From the highest: each rule is set once for all that use it.
    for level in (2..=4).rev() {
        let mut todo: Vec<usize> = (0..rules.len())
            .filter(|n| levels.get(rules[*n]) == Some(&level))
            .collect();
        while let Some(n) = todo.pop() {
            for b in &used_by.1[n] {
                if let Some(of) = levels.get_mut(rules[*b])
                    && *of < level
                {
                    *of = level;
                    todo.push(*b);
                }
            }
        }
    }
    levels
}
