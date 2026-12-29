//! **Whatever a call records, written out under its kind, fits it, in
//! whatever order; and with one fact changed it does not, unless a call
//! could record that** (F-69). Over every kind of the base modules, of a
//! module of an organisation, of the samples, and a few made to be hard to
//! read: a kind with no call here makes the test fail.
//!
//! What a call records is asked of the write gate itself, which is given each
//! call that the change could have come from. **Constraints and change rules
//! are taken out of every module**: neither decides whether facts fit their
//! kind, and a call they refuse would tell nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use kernel::{FactKind, Id, Time, Value, door_6 as stream};
use model_store::door_1::SetFingerprint;
use model_store::door_42::{Example, examples};
use model_store::{ModelStore, door_44, start};
use shared::json::{Json, read};
use write_gate::door_1::{By, Call, Content, Given, One, Part, Sent, identifier};
use write_gate::{Answer, Code, Source};

use crate::run::ready;
use crate::{Made, Names};

/// Every kind of the base modules, called once at least in a small
/// organisation.
const BASE: &str = include_str!("fits/base.json");
/// Kinds whose facts could be read in more than one way.
const HARD: &str = include_str!("fits/hard.json");

/// Two of the samples, which expect recorded what is refused: they wait for
/// the folding (F-78). Refused no longer, they are asked as any other.
const WAITS: [&str; 2] = ["demo/config/limit_restored", "demo/team/ana_added_twice"];
/// The kind that has no other call; `put_back` of the hard ones has its form.
const WAITS_TOO: &str = "demo/config/restore_previous_value";

/// The document, without what the calls are not to be judged by.
fn bare(text: &str) -> String {
    let Ok(Json::Object(mut parts)) = read(text) else {
        panic!("no document")
    };
    for (name, part) in &mut parts {
        if let (true, Json::Object(cards)) = (name == "content", part) {
            cards.retain(|(_, card)| {
                let is = |p: &str| card.get(p).and_then(Json::as_text);
                let called = card.get("call").and_then(|c| c.get("result"));
                match is("form") {
                    Some("constraint" | "change_rule") => false,
                    Some("example") => called.is_some_and(|r| r.get("recorded").is_some()),
                    _ => true,
                }
            });
        }
    }
    let mut out = String::new();
    write(&Json::Object(parts), &mut out);
    out
}

fn write(json: &Json, out: &mut String) {
    let text = |t: &str, out: &mut String| {
        out.push('"');
        for c in t.chars() {
            match c {
                '"' | '\\' => out.extend(['\\', c]),
                c if c.is_control() => out.push_str(&format!("\\u{:04x}", u32::from(c))),
                c => out.push(c),
            }
        }
        out.push('"');
    };
    match json {
        Json::Text(t) => text(t, out),
        Json::YesNo(b) => out.push_str(if *b { "true" } else { "false" }),
        Json::List(of) => {
            out.push('[');
            for (n, v) in of.iter().enumerate() {
                out.push_str(if n == 0 { "" } else { "," });
                write(v, out);
            }
            out.push(']');
        }
        Json::Object(of) => {
            out.push('{');
            for (n, (k, v)) in of.iter().enumerate() {
                out.push_str(if n == 0 { "" } else { "," });
                text(k, out);
                out.push(':');
                write(v, out);
            }
            out.push('}');
        }
    }
}

/// The address of every kind of action of these documents, but for those
/// whose facts are given as written, which no call makes.
fn kinds(documents: &[String]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for text in documents {
        let json = read(text).expect("a document");
        let module = json.get("module").and_then(Json::as_text).expect("a name");
        let cards = json.get("content").and_then(Json::as_object);
        for (name, card) in cards.unwrap_or_default() {
            let written = card.get("as_written").is_some();
            if card.get("form").and_then(Json::as_text) == Some("action_kind") && !written {
                out.insert(format!("{module}/{name}"));
            }
        }
    }
    out
}

/// A fact as it is written; what it touches, by its place among those the
/// example starts with.
#[derive(Clone, Debug, PartialEq)]
struct Written {
    entity: Id,
    property: String,
    value: Option<Value>,
    valid: Time,
    kind: FactKind,
    target: Option<usize>,
}

/// What came of facts, or of a call.
#[derive(Clone, Debug)]
enum Came {
    Recorded(Vec<Written>),
    /// Not of the kind.
    Misfit,
    /// Refused by a rule that is asked after it.
    Later,
}

/// One example, and a kernel that holds what it starts with.
struct Case<'a> {
    graph: &'a ModelStore,
    set: &'a SetFingerprint,
    at: &'a Path,
    address: String,
    e: Example,
    names: Names,
    /// With the identifiers of what it starts with; made again once
    /// something was recorded in it.
    kernel: Option<(Made, Vec<Id>)>,
    when: i64,
    sent: Sent,
    /// What came of the calls made before, by what they say.
    called: BTreeMap<String, Came>,
}

impl<'a> Case<'a> {
    fn new(
        (graph, set, at): (&'a ModelStore, &'a SetFingerprint, &'a Path),
        address: String,
        e: Example,
    ) -> Case<'a> {
        let names = Names::of(&e).expect("its names");
        let ((made, ids), (when, _, sent)) = begun((graph, set, at), (&e, &names));
        Case {
            graph,
            set,
            at,
            address,
            names,
            kernel: Some((made, ids)),
            when,
            sent,
            e,
            called: BTreeMap::new(),
        }
    }

    fn call(&self) -> &Call {
        match &self.sent.content {
            Content::Call(c) => c,
            _ => panic!("no call"),
        }
    }

    /// Sent to a kernel as the example begins; `kind`: under which facts are
    /// written.
    fn send(&mut self, kind: Option<String>, of: impl Fn(&[Id]) -> Content) -> Came {
        let (mut made, ids) = self.kernel.take().unwrap_or_else(|| {
            let of = (self.graph, self.set, self.at);
            begun(of, (&self.e, &self.names)).0
        });
        let sent = Sent {
            content: of(&ids),
            ..self.sent.clone()
        };
        let by = By::Example {
            kind,
            on_behalf_of: None,
        };
        let told = made.submit(self.graph, self.when, &by, sent);
        match told.expect("an answer") {
            Answer::Recorded(r) => {
                let all = stream::changes(made.kernel(), r.position, 1).expect("read");
                let place = |id: Id| ids.iter().position(|i| *i == id).expect("it began so");
                let facts = all.into_iter().flat_map(|(_, a)| a.facts).map(|f| Written {
                    entity: f.entity,
                    property: f.property,
                    value: f.value,
                    valid: f.valid,
                    kind: f.kind,
                    target: f.target.map(place),
                });
                let facts = facts.collect();
                made.discard().expect("discarded");
                Came::Recorded(facts)
            }
            Answer::Rejected(r) => {
                self.kernel = Some((made, ids));
                let misfit = Source::Code(Code::ActionNotFittingKind);
                if r.reasons.iter().any(|r| r.by == misfit) {
                    return Came::Misfit;
                }
                Came::Later
            }
            other => panic!("{}: {other:?}", self.address),
        }
    }

    /// These facts, written out under the kind.
    fn writes(&mut self, facts: &[Written]) -> Came {
        let kind = Some(self.call().kind.clone());
        self.send(kind, |ids| {
            let given = facts.iter().map(|f| Given {
                entity: f.entity.clone(),
                property: f.property.clone(),
                value: f.value.clone(),
                valid: Some(f.valid.clone()),
                kind: f.kind,
                target: f.target.map(|t| ids[t].clone()),
            });
            Content::Facts(given.collect())
        })
    }

    fn calls(&mut self, call: Call) -> Came {
        let says = format!("{call:?}");
        if let Some(came) = self.called.get(&says) {
            return came.clone();
        }
        let came = self.send(None, |_| Content::Call(call.clone()));
        self.called.insert(says, came.clone());
        came
    }

    /// Whether one of these calls records every one of these facts; `None`:
    /// one is refused by a later rule, so that what it records is not told.
    fn records(&mut self, calls: Vec<Call>, facts: &[Written]) -> Option<bool> {
        let mut known = Some(false);
        for call in calls {
            match self.calls(call) {
                Came::Recorded(mut has) => {
                    let mut took = |f: &Written| {
                        let at = has.iter().position(|h| h == f);
                        at.map(|at| has.swap_remove(at)).is_some()
                    };
                    if facts.iter().all(&mut took) {
                        return Some(true);
                    }
                }
                Came::Misfit => {}
                Came::Later => known = None,
            }
        }
        known
    }
}

type Begun = ((Made, Vec<Id>), (i64, By, Sent));

fn begun(
    (graph, set, at): (&ModelStore, &SetFingerprint, &Path),
    (e, names): (&Example, &Names),
) -> Begun {
    let folder = at.join(fresh().as_str());
    let mut made = Made::born(graph, set, (&folder, &e.zone)).expect("born");
    let (ids, sent) = ready((graph, set), (e, names), &mut made);
    ((made, ids), sent)
}

fn fresh() -> Id {
    identifier().expect("an identifier")
}

/// What a call says, one after another: whom it is of, and what is given.
fn each(call: &mut Call, f: &mut dyn FnMut(&mut Value)) {
    fn id(id: &mut Option<Id>, f: &mut dyn FnMut(&mut Value)) {
        if let Some(id) = id {
            let mut v = Value::Reference(id.clone());
            f(&mut v);
            if let Value::Reference(new) = v {
                *id = new;
            }
        }
    }
    for one in call.entities.values_mut().flatten() {
        id(&mut one.id, f);
        id(&mut one.within, f);
        if let Some(c) = &mut one.concept {
            let mut v = Value::Choice(c.clone());
            f(&mut v);
            if let Value::Choice(new) = v {
                *c = new;
            }
        }
        for part in one.given.values_mut() {
            match part {
                Part::Value(v) | Part::Of(_, Some(v)) => f(v),
                Part::List(of) => of.iter_mut().for_each(&mut *f),
                Part::Of(_, None) => {}
            }
        }
    }
}

/// The calls that say `to` in some of the places where this one says `from`,
/// or beside it, where several are given; the call itself first.
fn instead(call: &Call, from: &Value, to: &Value) -> Vec<Call> {
    let mut places = 0;
    each(&mut call.clone(), &mut |v| places += u32::from(v == from));
    let mut out = Vec::new();
    for which in 0..1u32 << places.min(5) {
        let mut other = call.clone();
        let mut at = 0;
        each(&mut other, &mut |v| {
            if v == from {
                if which >> at & 1 == 1 {
                    *v = to.clone();
                }
                at += 1;
            }
        });
        out.push(other);
    }
    for (role, ones) in &call.entities {
        for (n, one) in ones.iter().enumerate() {
            let alone = || Call {
                entities: BTreeMap::from([(role.clone(), vec![one.clone()])]),
                ..call.clone()
            };
            // One more of it, for the other.
            if let Some(more) = instead_of(alone(), from, to) {
                let mut other = call.clone();
                let of = other.entities.get_mut(role).expect("the same");
                of.extend(more.entities.into_values().flatten());
                out.push(other);
            }
            // One value more in a list.
            for (part, given) in &one.given {
                if let Part::List(of) = given {
                    let mut other = call.clone();
                    let one = &mut other.entities.get_mut(role).expect("the same")[n];
                    let more = of.iter().cloned().chain([to.clone()]).collect();
                    one.given.insert(part.clone(), Part::List(more));
                    out.push(other);
                }
            }
        }
    }
    out
}

/// The call with every `from` in it another, if there is any.
fn instead_of(mut call: Call, from: &Value, to: &Value) -> Option<Call> {
    let mut any = false;
    each(&mut call, &mut |v| {
        if v == from {
            *v = to.clone();
            any = true;
        }
    });
    any.then_some(call)
}

/// Every call one step from this one: two of its values change places, one
/// becomes another, which these facts or their targets name; an entity is
/// taken as another of the kind, or is one more; a part is given of another
/// entity, or of none, or a list has one value more.
fn near(call: &Call, named: &[Value]) -> Vec<Call> {
    let mut out = Vec::new();
    let mut values = Vec::new();
    each(&mut call.clone(), &mut |v| values.push(v.clone()));
    let mut set = |to: &dyn Fn(usize) -> Option<Value>| {
        let (mut other, mut at) = (call.clone(), 0);
        each(&mut other, &mut |v| {
            *v = to(at).unwrap_or_else(|| v.clone());
            at += 1;
        });
        out.push(other);
    };
    let sort = |v: &Value| std::mem::discriminant(v);
    for (a, v) in values.iter().enumerate() {
        for (b, w) in values.iter().enumerate().skip(a + 1) {
            if v != w && sort(v) == sort(w) {
                set(&|at| match at {
                    at if at == a => Some(w.clone()),
                    at if at == b => Some(v.clone()),
                    _ => None,
                });
            }
        }
        for w in named.iter().filter(|w| *w != v && sort(w) == sort(v)) {
            set(&|at| (at == a).then(|| w.clone()));
        }
    }
    let all = || {
        call.entities
            .iter()
            .flat_map(|(r, of)| (0..of.len()).map(move |n| (r, n)))
    };
    for (role, n) in all() {
        let one = &call.entities[role][n];
        let with = |f: &dyn Fn(&mut Call)| {
            let mut other = call.clone();
            f(&mut other);
            other
        };
        for (to, of) in &call.entities {
            // The parts of the other are named otherwise, in the same order.
            let names = of
                .iter()
                .map(|o| &o.given)
                .find(|g| g.len() == one.given.len());
            let Some(names) = names.filter(|_| to != role) else {
                continue;
            };
            let given = names.keys().cloned().zip(one.given.values().cloned());
            let moved = One {
                given: given.collect(),
                ..one.clone()
            };
            out.push(with(&|c| {
                c.entities.get_mut(role).expect("the same").remove(n);
                let of = c.entities.get_mut(to).expect("the same");
                of.push(moved.clone());
            }));
        }
        for id in named {
            if let Value::Reference(id) = id {
                let id = Some(id.clone());
                let more = One { id, ..one.clone() };
                out.push(with(&|c| {
                    c.entities
                        .get_mut(role)
                        .expect("the same")
                        .push(more.clone());
                }));
            }
        }
        for (name, part) in &one.given {
            out.push(with(&|c| {
                let of = c.entities.get_mut(role).expect("the same");
                of[n].given.remove(name);
            }));
            for m in 0..call.entities[role].len() {
                if m != n && !call.entities[role][m].given.contains_key(name) {
                    out.push(with(&|c| {
                        let of = c.entities.get_mut(role).expect("the same");
                        of[n].given.remove(name);
                        of[m].given.insert(name.clone(), part.clone());
                    }));
                }
            }
            if let Part::List(of) = part {
                for v in named {
                    let more = of.iter().chain([v]).cloned().collect();
                    let more = Part::List(more);
                    out.push(with(&|c| {
                        let of = c.entities.get_mut(role).expect("the same");
                        of[n].given.insert(name.clone(), more.clone());
                    }));
                }
            }
        }
    }
    out
}

/// Other values of the same sort: those met in the example, and one that is
/// in none.
fn others(of: &Value, met: &[Value]) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let sort = std::mem::discriminant(of);
    for v in met {
        if v != of && std::mem::discriminant(v) == sort && !out.contains(v) {
            out.push(v.clone());
        }
    }
    out.extend(match of {
        Value::Reference(_) => Some(Value::Reference(fresh())),
        Value::Text { .. } => Some(Value::Text {
            text: "in none".into(),
            lang: None,
        }),
        Value::Number { unit, .. } => Some(Value::Number {
            number: "77".into(),
            unit: unit.clone(),
        }),
        Value::YesNo(b) => Some(Value::YesNo(!b)),
        Value::Date(_) => Some(Value::Date("2027-03-03".into())),
        Value::Instant(_) => Some(Value::Instant("2027-03-03T03:03:03+07:00".into())),
        _ => None,
    });
    out
}

/// These facts, each with one of them changed; and the calls that it could
/// have come from.
fn changed(case: &Case<'_>, facts: &[Written]) -> Vec<(String, Vec<Written>, Vec<Call>)> {
    let began: Vec<Written> = case.began();
    let all = || began.iter().chain(facts);
    let mut met: Vec<Value> = all().map(|f| Value::Reference(f.entity.clone())).collect();
    met.extend(all().filter_map(|f| f.value.clone()));
    let call = case.call();
    let mut out = Vec::new();
    let mut add = |what: &str, n: usize, to: Written, calls: Vec<Call>| {
        let mut other = facts.to_vec();
        let told = format!("{what} of {:?}: {to:?}", facts[n]);
        other[n] = to;
        out.push((told, other, calls));
    };
    for (n, f) in facts.iter().enumerate() {
        let now = Value::Reference(f.entity.clone());
        for to in others(&now, &met) {
            let Value::Reference(entity) = &to else {
                continue;
            };
            let entity = entity.clone();
            let other = Written {
                entity,
                ..f.clone()
            };
            add("another entity", n, other, instead(call, &now, &to));
        }
        if let Some(now) = &f.value {
            for to in others(now, &met) {
                let value = Some(to.clone());
                let other = Written { value, ..f.clone() };
                let mut calls = instead(call, now, &to);
                // What a type is said of is not always said to be of it.
                for (role, ones) in &call.entities {
                    for n in 0..ones.len() {
                        if let Value::Choice(c) = &to {
                            let mut other = call.clone();
                            let of = other.entities.get_mut(role).expect("the same");
                            of[n].concept = Some(c.clone());
                            calls.push(other);
                        }
                    }
                }
                add("another value", n, other, calls);
            }
        }
        if let Some(target) = f.target {
            for (t, to) in began.iter().enumerate() {
                if t == target || to.property != f.property {
                    continue;
                }
                let valid = match f.kind {
                    FactKind::Correction | FactKind::Retraction => to.valid.clone(),
                    _ => f.valid.clone(),
                };
                let other = Written {
                    entity: to.entity.clone(),
                    target: Some(t),
                    valid: valid.clone(),
                    ..f.clone()
                };
                let entity = |f: &Written| Value::Reference(f.entity.clone());
                let mut calls = Vec::new();
                for call in instead(call, &entity(f), &entity(to)) {
                    let value = |f: &Written| f.value.clone().expect("a value");
                    for call in instead(&call, &value(&began[target]), &value(to)) {
                        let then = valid.clone();
                        calls.push(Call {
                            valid: Some(then),
                            ..call.clone()
                        });
                        calls.push(call);
                    }
                }
                add("another target", n, other, calls);
            }
        }
        for t in ["2026-10-20", "2026-09-01"] {
            let valid = Time::parse(t).expect("a time");
            let then = Call {
                valid: Some(valid.clone()),
                ..call.clone()
            };
            let other = Written { valid, ..f.clone() };
            add("another time", n, other, vec![then]);
        }
    }
    for f in facts {
        let mut twice = facts.to_vec();
        twice.push(f.clone());
        out.push((format!("twice {f:?}"), twice, vec![call.clone()]));
    }
    out
}

impl Case<'_> {
    /// What the example starts with.
    fn began(&self) -> Vec<Written> {
        let place = |label: &String| self.e.facts.iter().position(|f| f.label == *label);
        let facts = self.e.facts.iter().map(|f| Written {
            entity: self.names.id(&f.entity).expect("named").clone(),
            property: f.property.clone(),
            value: f.value.as_ref().and_then(|v| self.names.held(v)),
            valid: Time::parse(&f.valid).expect("a time"),
            kind: FactKind::Statement,
            target: f.target.as_ref().and_then(place),
        });
        facts.collect()
    }

    /// Whom and what these facts name, those they touch too.
    fn named(&self, facts: &[Written]) -> Vec<Value> {
        let began = self.began();
        let mut out = Vec::new();
        for f in facts {
            let touched = f.target.and_then(|t| began[t].value.clone());
            let entity = Value::Reference(f.entity.clone());
            // Who stays in a list set as a whole is named by no fact.
            let there = began.iter().filter(|b| b.entity == f.entity);
            let there = there.filter(|b| b.property == f.property);
            for v in [Some(entity), f.value.clone(), touched]
                .into_iter()
                .chain(there.map(|b| b.value.clone()))
                .flatten()
            {
                if !out.contains(&v) {
                    out.push(v);
                }
            }
        }
        out
    }

    /// Everything asked of one example; what is not as it should be.
    fn all(&mut self) -> (usize, usize, Vec<String>) {
        let mut wrong = Vec::new();
        let (mut asked, mut unknown) = (0, 0);
        let facts = match self.calls(self.call().clone()) {
            Came::Recorded(facts) => facts,
            Came::Misfit if WAITS.contains(&&*self.address) => return (0, 0, Vec::new()),
            came => return (0, 0, vec![format!("its call: {came:?}")]),
        };
        // In every order that is tried; and each without the others, and the
        // others without it.
        let mut orders = vec![facts.clone(), facts.iter().rev().cloned().collect()];
        let mut seed = 7u64;
        for _ in 0..4 {
            let mut order = facts.clone();
            for n in (1..order.len()).rev() {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let with = usize::try_from(seed >> 33).expect("small") % (n + 1);
                order.swap(n, with);
            }
            orders.push(order);
        }
        for order in &orders {
            asked += 1;
            let came = self.writes(order);
            if !matches!(came, Came::Recorded(_)) {
                wrong.push(format!("as recorded, {came:?}: {order:?}"));
            }
        }
        for n in 0..facts.len() {
            let mut but_one = facts.clone();
            let one = vec![but_one.remove(n)];
            for some in [one, but_one].iter().filter(|some| !some.is_empty()) {
                asked += 1;
                if let Came::Misfit = self.writes(some) {
                    wrong.push(format!("some of those recorded: {some:?}"));
                }
            }
        }
        for (what, facts, calls) in changed(self, &facts) {
            let mut back = facts.clone();
            back.reverse();
            let came = self.writes(&facts);
            let fits = !matches!(came, Came::Misfit);
            if fits == matches!(self.writes(&back), Came::Misfit) {
                wrong.push(format!("by its order alone: {what}"));
            }
            asked += 1;
            let mut records = self.records(calls, &facts);
            // It may be of a call further from the one it was changed from.
            let recorded = matches!(came, Came::Recorded(_));
            if fits && (records == Some(false) || recorded && records.is_none()) {
                let named = self.named(&facts);
                let first = near(self.call(), &named);
                let second = first.clone().into_iter().map(|c| near(&c, &named));
                for calls in std::iter::once(first).chain(second) {
                    match self.records(calls, &facts) {
                        Some(false) => {}
                        found => records = found,
                    }
                    if records == Some(true) {
                        break;
                    }
                }
            }
            match records {
                // It cannot be judged, but nothing of it may be recorded.
                None if recorded => {
                    wrong.push(format!(
                        "recorded, and no call tells whether it may be: {what}"
                    ));
                }
                None => unknown += 1,
                Some(records) if records == fits => {}
                Some(true) => wrong.push(format!("a call records it, and it is refused: {what}")),
                Some(false) => wrong.push(format!("no call records it, and it fits: {what}")),
            }
        }
        (asked, unknown, wrong)
    }
}

#[test]
fn what_a_call_records_fits_its_kind_and_nothing_else_does() {
    let Some(corpus) = std::env::var_os("UNITI_CORPUS") else {
        assert!(std::env::var_os("CI").is_none(), "UNITI_CORPUS is not set");
        eprintln!("fits: UNITI_CORPUS not set; skipped (run scripts/ci/check.sh)");
        return;
    };
    let folder = |at: PathBuf| -> Vec<String> {
        let files = std::fs::read_dir(&at).expect("a folder");
        let mut files: Vec<_> = files.map(|f| f.expect("a file").path()).collect();
        files.retain(|p| p.extension().is_some_and(|x| x == "json"));
        files.sort();
        let text = |p: &PathBuf| std::fs::read_to_string(p).expect("a document");
        files.iter().map(text).collect()
    };
    let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../content");
    let mut base = folder(content.join("uniti-base"));
    base.push(std::fs::read_to_string(content.join("demo/boat-hire@v1.json")).expect("it"));
    let samples = folder(Path::new(&corpus).join("system/system"));
    let mut lacking = kinds(&base);
    lacking.extend(kinds(&samples));
    lacking.extend(kinds(&[HARD.to_owned()]));
    assert!(lacking.remove(WAITS_TOO), "it is one of the samples");

    base.extend(folder(Path::new(&corpus).join("standard/party")));
    base.push(BASE.to_owned());
    let mut sets = vec![base, vec![HARD.to_owned()]];
    sets.extend(samples.into_iter().map(|text| vec![text]));

    let at = std::env::temp_dir().join(format!("uniti-fits-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    // Side by side, each set with a store of its own.
    let found: Vec<Found> = std::thread::scope(|s| {
        let sets = sets.iter().enumerate();
        let ran = sets.map(|(n, documents)| (documents, at.join(n.to_string())));
        let ran = ran.map(|(documents, at)| s.spawn(move || of_a_set(documents, &at)));
        let ran: Vec<_> = ran.collect();
        ran.into_iter()
            .map(|t| t.join().expect("it ends"))
            .collect()
    });
    let _ = std::fs::remove_dir_all(&at);
    let mut wrong = Vec::new();
    for (called, not) in found {
        lacking.retain(|kind| !called.contains(kind));
        wrong.extend(not);
    }
    assert!(
        wrong.is_empty(),
        "not as it should be:\n{}",
        wrong.join("\n")
    );
    assert!(lacking.is_empty(), "kinds with no call here: {lacking:?}");
}

/// The kinds called, and what is not as it should be.
type Found = (BTreeSet<String>, Vec<String>);

/// Every example that calls, of the last of these documents.
fn of_a_set(documents: &[String], at: &Path) -> Found {
    let graph = start::open(&at.join("models")).expect("a store");
    let documents: Vec<String> = documents.iter().map(|d| bare(d)).collect();
    let drafts: Vec<&str> = documents.iter().map(String::as_str).collect();
    let json = read(drafts.last().expect("one")).expect("a document");
    let part = |name| json.get(name).and_then(Json::as_text).expect("written");
    let (module, version) = (part("module"), part("version"));
    let compiled = door_44::compile(&graph, &[(module, version)], &drafts).expect("compiled");
    let findings = compiled.findings;
    assert!(findings.is_empty(), "{module}: {findings:?}");
    let (mut called, mut wrong) = (BTreeSet::new(), Vec::new());
    for (address, e) in examples(&graph, &compiled.set, module).expect("the examples") {
        // The kind of one not run is lacking in the end.
        let Ok(e) = e else {
            continue;
        };
        let mut case = Case::new((&graph, &compiled.set, at), address.clone(), e);
        let (asked, unknown, found) = case.all();
        if asked > 0 {
            called.insert(case.call().kind.clone());
        }
        println!("{address}: {asked} asked, {unknown} of them not known");
        wrong.extend(found.into_iter().map(|w| format!("{address}: {w}")));
    }
    (called, wrong)
}
