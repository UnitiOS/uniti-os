//! **What of a kind of action asks only who acts** (F-96, 4): the parts of
//! the rules held against it that say the same whatever is sent, so that
//! whom they refuse is known before anything is — ready for the evaluator to
//! ask.
//!
//! 1. *Which rules are asked, whatever is sent:* a constraint that reads the
//!    action, of an entity the kind always records something of; a change
//!    rule, of an entity already there whose guarded property the kind always
//!    states. A part that may be left out, an entity that may repeat, and one
//!    that may be found or created, count for nothing.
//! 2. *Which parts of them:* with the kind known, what a rule says of others
//!    falls away; of parts joined by *and*, each stands alone, since the rule
//!    never says yes where one of them does not.
//! 3. *Which ask only who acts:* one that reads the actor, the approver, the
//!    person, or the task of the action, and of what is recorded only what
//!    held before it, at a time that is not the caller's to choose.
//!
//! **What this does not know, it leaves out**: a part left out refuses
//! nobody here, and the write gate asks the whole rule as ever.

use std::collections::BTreeSet;

use model_store_ir::{BinaryOp, EntityIs, FixedValue, Value, Which};

use crate::plan::{Node, Operation, Plans, Read, RuleKind, Sure, WhoActs};
use crate::set::{Address, Set};
use crate::{LinkedActionKind, LinkedEntity};

pub(crate) fn who_acts(set: &Set, plans: &Plans) -> WhoActs {
    let mut out = WhoActs::default();
    // Each concept, with what is recorded of an entity of it.
    let applies: Vec<(&Address, BTreeSet<Address>)> = set
        .concepts
        .keys()
        .map(|c| (c, set.applies_to(c).into_keys().collect()))
        .collect();
    for (address, kind) in &set.action_kinds {
        // Its facts are given as written: it is never called.
        if kind.as_written {
            continue;
        }
        let mut refusing: Vec<Vec<Vec<Sure>>> = Vec::new();
        for (role, entity) in &kind.entities {
            let always = Always::of(set, kind, role, entity);
            for rule in always.constraints(plans) {
                let parts = sure(plans, address, rule, &mut out.parts);
                refusing.extend(parts.into_iter().map(|p| vec![vec![p]]));
            }
            for stated in &always.changes {
                let mut every: Vec<Vec<Sure>> = Vec::new();
                for property in stated {
                    let mut any = Vec::new();
                    let guards = plans.changes.iter().filter(|(_, g)| g.contains(property));
                    for (rule, _) in guards {
                        let Some(of) = plans.rules.get(rule).and_then(|r| r.concept.as_ref())
                        else {
                            continue;
                        };
                        let is = entity.concept.as_ref().is_some_and(|c| plans.is_a(c, of));
                        let has = |(_, p): &&(&Address, BTreeSet<Address>)| p.contains(property);
                        let mut with = applies.iter().filter(has).peekable();
                        let all = with.peek().is_some() && with.all(|(c, _)| plans.is_a(c, of));
                        if is || all {
                            any.extend(sure(plans, address, rule, &mut out.parts));
                        }
                    }
                    if !every.contains(&any) {
                        every.push(any);
                    }
                }
                refusing.push(every);
            }
        }
        // One that no rule refuses refuses nobody.
        refusing.retain(|every| !every.is_empty() && every.iter().all(|any| !any.is_empty()));
        if !refusing.is_empty() {
            out.kinds.insert(address.clone(), refusing);
        }
    }
    out
}

/// What every call of a kind does to one of its entities.
struct Always<'a> {
    /// Of which concept it surely is, where a fact of it is surely recorded.
    recorded: Option<&'a Address>,
    /// Of one already there, what is surely stated or ended: for each part,
    /// every property it may be of.
    changes: Vec<BTreeSet<Address>>,
}

impl<'a> Always<'a> {
    fn of(set: &Set, kind: &LinkedActionKind, role: &str, entity: &'a LinkedEntity) -> Always<'a> {
        let mut always = Always {
            recorded: None,
            changes: Vec::new(),
        };
        // None may be given of one that repeats.
        if entity.repeats {
            return always;
        }
        let many = |p: &Address| {
            let of = set.properties.get(p).and_then(|p| p.value_type.as_ref());
            of.is_none_or(|t| t.many)
        };
        let mut fact = entity.is == Some(EntityIs::New);
        let given = kind
            .given
            .values()
            .filter(|g| g.entity.as_deref() == Some(role) && g.required && !g.when_new);
        for g in given {
            let of = match (&g.property, g.which_property) {
                (Some(p), _) => {
                    // A list may be the one there already: nothing is said.
                    fact |= g.mode.is_some() || !many(p);
                    BTreeSet::from([p.clone()])
                }
                (None, Some(which)) => {
                    let setting = which == Which::Setting;
                    let all = set.properties.iter();
                    let all = all.filter(|(_, p)| !p.computed && p.setting == setting);
                    all.map(|(a, _)| a.clone()).collect()
                }
                (None, None) => continue,
            };
            always.changes.push(of);
        }
        for (p, f) in kind.fixed.get(role).into_iter().flatten() {
            // It may speak of none of another that repeats.
            let of_none = match &f.value {
                Some(FixedValue::Entity(of)) => kind.entities.get(of).is_none_or(|e| e.repeats),
                _ => false,
            };
            fact |= !of_none && (f.mode.is_some() || !many(p));
            always.changes.push(BTreeSet::from([p.clone()]));
        }
        if entity.is != Some(EntityIs::Existing) {
            // Of a new one no change rule is asked (F-23).
            always.changes.clear();
        }
        always.recorded = entity.concept.as_ref().filter(|_| fact);
        always
    }

    fn constraints<'p>(&self, plans: &'p Plans) -> Vec<&'p Address> {
        let Some(concept) = self.recorded else {
            return Vec::new();
        };
        let asked = plans.rules.iter().filter(|(_, r)| {
            // One that does not read the action may be broken before it, and
            // then refuses nothing.
            let reads = matches!(
                r.kind,
                RuleKind::Constraint {
                    reads_action: true,
                    ..
                }
            );
            reads && r.concept.as_ref().is_some_and(|of| plans.is_a(concept, of))
        });
        asked.map(|(a, _)| a).collect()
    }
}

/// The parts of a rule that ask only who acts, for this kind.
fn sure(plans: &Plans, kind: &str, address: &Address, parts: &mut Vec<Node>) -> Vec<Sure> {
    let Some(rule) = plans.rules.get(address) else {
        return Vec::new();
    };
    if plans.not_built(std::iter::once(address.as_str())).is_some() {
        return Vec::new();
    }
    // A change rule reads all as it stood before, at the time of recording.
    let change = rule.kind == RuleKind::Change;
    let at = At {
        fixed: change,
        before: change,
        own: true,
    };
    let mut todo = vec![known(kind, &rule.formula)];
    let mut out = Vec::new();
    while let Some(part) = todo.pop() {
        if let Node::Binary {
            op: BinaryOp::And,
            a,
            b,
        } = part
        {
            todo.extend([*a, *b]);
            continue;
        }
        let mut walk = Walk {
            plans,
            who: false,
            seen: BTreeSet::new(),
        };
        if !(walk.rests_on_who(&part, at) && walk.who) {
            continue;
        }
        let n = parts.iter().position(|p| *p == part).unwrap_or_else(|| {
            parts.push(part);
            parts.len() - 1
        });
        out.push(Sure {
            rule: address.clone(),
            part: n,
        });
    }
    out
}

fn yes_no(x: bool) -> Node {
    Node::Value(Value::YesNo(x))
}

fn says(n: &Node) -> Option<bool> {
    match n {
        Node::Value(Value::YesNo(x)) => Some(*x),
        _ => None,
    }
}

/// The formula with the kind of the action known: only where that decides
/// something is it another.
fn known(kind: &str, n: &Node) -> Node {
    let is_kind = |n: &Node| {
        matches!(n, Node::Get { from, name, .. }
            if **from == Node::ThisAction && name == "kind")
    };
    match n {
        Node::Operation {
            op: Operation::Exists,
            args,
        } if matches!(&args[..], [of] if is_kind(of)) => yes_no(true),
        Node::Binary { op, a, b } => {
            let named = match (&**a, &**b) {
                (Node::Kind(k), of) | (of, Node::Kind(k)) if is_kind(of) => Some(k == kind),
                _ => None,
            };
            match (op, named) {
                (BinaryOp::Equal, Some(same)) => return yes_no(same),
                (BinaryOp::NotEqual, Some(same)) => return yes_no(!same),
                _ => {}
            }
            if !matches!(op, BinaryOp::And | BinaryOp::Or) {
                return n.clone();
            }
            let (a, b) = (known(kind, a), known(kind, b));
            // The one that decides it, and the one that says nothing of it.
            let decides = *op == BinaryOp::Or;
            match (says(&a), says(&b)) {
                (Some(x), _) if x == decides => a,
                (Some(_), _) => b,
                // What stands before it may be not computable: not a no.
                (None, Some(x)) if x != decides => a,
                _ => Node::Binary {
                    op: *op,
                    a: Box::new(a),
                    b: Box::new(b),
                },
            }
        }
        Node::Not(x) => {
            let x = known(kind, x);
            says(&x).map_or_else(|| Node::Not(Box::new(x)), |x| yes_no(!x))
        }
        Node::If {
            condition,
            then,
            otherwise,
        } => {
            let condition = known(kind, condition);
            match says(&condition) {
                Some(true) => known(kind, then),
                Some(false) => known(kind, otherwise),
                None => n.clone(),
            }
        }
        _ => n.clone(),
    }
}

/// Where a node stands.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct At {
    /// *T* is one that is known before anything is sent.
    fixed: bool,
    /// The facts are read as they were before the action.
    before: bool,
    /// `this` is the entity of the call; else one that is known.
    own: bool,
}

impl At {
    /// Whether what is recorded is known here, whatever is sent.
    fn reads(self) -> bool {
        self.fixed && self.before
    }
}

struct Walk<'p> {
    plans: &'p Plans,
    /// Who acts was read.
    who: bool,
    seen: BTreeSet<(&'p str, At)>,
}

impl<'p> Walk<'p> {
    fn rule(&mut self, address: &str, at: At) -> bool {
        let Some((address, rule)) = self.plans.rules.get_key_value(address) else {
            return false;
        };
        if !self.seen.insert((address, at)) {
            return true;
        }
        let mut adds = self.plans.contributions.get(address).into_iter().flatten();
        self.rests_on_who(&rule.formula, at) && adds.all(|c| self.rule(c, at))
    }

    fn all<'n>(&mut self, of: impl IntoIterator<Item = &'n Node>, at: At) -> bool {
        of.into_iter().all(|n| self.rests_on_who(n, at))
    }

    /// Whether it says the same whatever is sent. A name stands for what was
    /// looked at where it was given.
    fn rests_on_who(&mut self, n: &Node, at: At) -> bool {
        match n {
            Node::Value(_)
            | Node::Local(_)
            | Node::Choice(_)
            | Node::Kind(_)
            // Gone through with the rule that gathers them.
            | Node::Contributions => true,
            Node::This => !at.own,
            Node::T => at.fixed,
            Node::Get { from, name, .. } if **from == Node::ThisAction => {
                let who = ["actor", "approver", "on_behalf_of", "task"].contains(&name.as_str());
                self.who |= who;
                who || name == "recorded"
            }
            Node::Get {
                from, read, args, ..
            } => {
                let of = self.rests_on_who(from, at) && self.all(args.iter().flatten(), at);
                of && match read {
                    Read::Part => true,
                    Read::Property(_) => at.reads(),
                    // Whether it is of the concept is read too.
                    Read::Rule(a) => at.reads() && self.rule(a, At { own: false, ..at }),
                }
            }
            Node::Helper { rule, args } => {
                self.all(args, at) && self.rule(rule, At { own: false, ..at })
            }
            Node::At { time, body } => {
                self.rests_on_who(time, at) && self.rests_on_who(body, At { fixed: true, ..at })
            }
            Node::BeforeAction(body) => self.rests_on_who(body, At { before: true, ..at }),
            Node::All { condition, .. } => {
                at.reads() && self.all(condition.iter().map(AsRef::as_ref), at)
            }
            Node::History { from, range, .. } => {
                at.before && self.rests_on_who(from, at) && self.rests_on_who(range, at)
            }
            Node::Negate(x) | Node::Not(x) => self.rests_on_who(x, at),
            Node::Binary { a, b, .. } | Node::OfTwo { a, b, .. } | Node::Difference { a, b, .. } => {
                self.rests_on_who(a, at) && self.rests_on_who(b, at)
            }
            Node::If {
                condition,
                then,
                otherwise,
            } => self.all([&**condition, &**then, &**otherwise], at),
            Node::With { record, value, .. } => self.all([&**record, &**value], at),
            Node::Let { value, body } => self.all([&**value, &**body], at),
            Node::Record(parts) => self.all(parts.iter().map(|(_, n)| n), at),
            Node::List(of) => self.all(of, at),
            Node::Each { of, body, .. } => self.all([&**of, &**body], at),
            Node::Group { of, by } => self.all([&**of, &**by], at),
            Node::Combine { of, body, .. } => {
                self.rests_on_who(of, at) && self.all(body.iter().map(AsRef::as_ref), at)
            }
            Node::Fold {
                of,
                order_by,
                initial,
                step,
            } => {
                self.all([&**of, &**initial, &**step], at)
                    && self.all(order_by.iter().map(AsRef::as_ref), at)
            }
            Node::Convert { value, .. } => self.rests_on_who(value, at),
            Node::Span { range, .. } => self.rests_on_who(range, at),
            Node::Operation { args, .. } => self.all(args, at),
            Node::ThisAction | Node::Reader | Node::QuestionTime | Node::NotBuilt(_) => false,
        }
    }
}

#[cfg(test)]
mod tests;
