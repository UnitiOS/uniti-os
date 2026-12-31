//! **What is released, and how** (D-183): one entity, or a page of a list,
//! with what is closed said to be closed — never empty, never 0 — and an
//! entity not there answered as one that does not exist.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Display;

use evaluator::door_4::{Answer, begin, begin_after};
use evaluator::{Error as Unanswered, Fault, Reason, Value, door_1 as ask};
use kernel::{Action, AsOf, Id, Kernel, Time, door_10, door_11, door_13};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::door_2::{self as cards, CardWords};
use model_store::door_33::{Readable, readable, using};
use model_store::{ModelStore, door_13 as actors};
use reactions_and_clock::{Clock, door_1 as clock};

use crate::judge::{Judge, Why};
use crate::{Error, Releases, task};

/// For whom a reader reads (D-180).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnBehalf<'a> {
    /// Themselves: a person, or an outside system.
    Themselves,
    /// An agent, for the person its task is for: the task its token holds.
    Task(&'a Id),
    /// An agent in an example, for the person it names: an example has no
    /// task. Of an example kernel only.
    Example(&'a Id),
}

/// Who asks, and about when.
#[derive(Clone, Copy, Debug)]
pub struct Asked<'a> {
    /// From identity, carried by the doors in (D-172); never from the
    /// request.
    pub reader: &'a Id,
    /// From identity too, with the reader.
    pub on_behalf: OnBehalf<'a>,
    /// The time of reading, where the caller read it already for the whole
    /// request, or page (D-355, D-368).
    pub now: Option<i64>,
    /// The valid time asked about; left out, the time of reading.
    pub t: Option<&'a Time>,
    /// As known at; left out, all that is known.
    pub r: Option<AsOf>,
}

/// What an answer ranges over, always said (D-186).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// "As far as you may see."
    AsFarAsYouMaySee,
}

/// A value as one reader is shown it.
#[derive(Clone, Debug, PartialEq)]
pub enum Shown {
    Value(Value),
    /// A reference to an entity not there for the reader, without its
    /// identity.
    Closed,
    Record(Vec<(String, Shown)>),
    List {
        of: Vec<Shown>,
        ordered: bool,
    },
}

/// One property of an entity, for one reader.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Shown(Shown),
    /// There is none, and why. The details may hold values: not given.
    /// *Redacted* among them: its value is never given (the floor).
    NotComputable(Reason),
    /// Its computing failed: a fault of the system, told as such (F-39),
    /// which stops neither the others nor a list.
    Failed,
    /// "Closed to you."
    Closed,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entity {
    pub id: Id,
    /// What it is, as far as this reader may know.
    pub concepts: Vec<String>,
    pub properties: BTreeMap<String, Cell>,
    /// Where a name told here is only what it calls itself.
    pub claims: Option<Claims>,
}

/// **The name of an agent, or of a client, is its own claim** (F-74): any
/// other could choose the same, or that of a person. Whoever shows it shows it
/// as such, beside where it comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claims {
    /// The property that holds the name.
    pub name: String,
    /// The host its client is known by, or the identifier where that is no
    /// address; `None` where it is closed to the reader.
    pub from: Option<String>,
}

/// Which part of a list.
#[derive(Clone, Copy, Debug)]
pub struct Page<'a> {
    /// The last one of the page before.
    pub after: Option<&'a Id>,
    pub most: usize,
}

/// One entity asked about.
#[derive(Clone, Debug, PartialEq)]
pub struct One {
    /// `None` where it is not there for the reader, or not at all: never
    /// said which.
    pub of: Option<Entity>,
    pub scope: Scope,
}

#[derive(Clone, Debug, PartialEq)]
pub struct List {
    pub of: Vec<Entity>,
    /// Whether more are there for the reader after these.
    pub more: bool,
    /// Of an agent: what this was asked by is personal, so closed to it, in
    /// part or whole, whatever there is. Never told as nothing found.
    pub closed: bool,
    pub scope: Scope,
}

/// A person's own page is for them alone (D-173): never for an agent, whose
/// task would open what its person may see.
pub(crate) fn of_a_person(asked: &Asked<'_>) -> Result<(), Error> {
    match asked.on_behalf {
        OnBehalf::Themselves => Ok(()),
        _ => Err(Error::Agent),
    }
}

/// One request: the judge, and the point it asks about.
pub(crate) struct Request<'a> {
    pub(crate) judge: Judge<'a>,
    /// Who is told: an agent, where it reads for a person.
    by: &'a Id,
    /// What was computed then of what an agent is never shown, or may have
    /// been: whose values made it is not known, so it is not told (F-66, 4).
    passes: BTreeSet<String>,
    example: bool,
    pub(crate) r: AsOf,
    /// The set as it was at *R*, with what there is to read in it; `None`
    /// before the birth.
    pub(crate) then: Option<(SetFingerprint, Readable)>,
    /// Whether an entity a value refers to is there for the reader.
    there: RefCell<HashMap<Id, bool>>,
    /// Personal values of others that what is shown was computed from.
    used: RefCell<ask::Read>,
    /// The personal properties of which the reader is told something.
    told: RefCell<ask::Read>,
}

impl Shown {
    /// Whether it says anything but that there is nothing: one closed to the
    /// reader still says that it is there, and how many are.
    fn says(&self) -> bool {
        match self {
            Shown::Value(v) => *v != Value::Empty,
            Shown::Closed => true,
            Shown::Record(parts) => parts.iter().any(|(_, v)| v.says()),
            Shown::List { of, .. } => of.iter().any(Shown::says),
        }
    }
}

/// Whether the reader is told anything of the value, to be written down: why
/// there is none, and that its computing failed, may tell it too — "division
/// by zero" where somebody's number is the one guessed (F-42, 7).
fn says(cell: &Cell) -> bool {
    match cell {
        Cell::Shown(v) => v.says(),
        Cell::NotComputable(_) | Cell::Failed => true,
        Cell::Closed => false,
    }
}

/// `None` where the computing failed; a kernel that cannot be read stops the
/// whole answer (F-45, 2).
fn tried<T>(found: Result<T, Unanswered>) -> Result<Option<T>, Error> {
    match found {
        Ok(found) => Ok(Some(found)),
        Err(Unanswered::Computing(f)) if !matches!(f, Fault::Kernel(_)) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

impl<'a> Request<'a> {
    /// `None` where nothing is installed: nobody sees anything.
    pub(crate) fn new<S>(
        (kernel, graph): (&'a Kernel, &'a ModelStore),
        (sets, the_clock): (&S, &Clock),
        asked: &Asked<'a>,
    ) -> Result<Option<Request<'a>>, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        Request::after((kernel, graph), (sets, the_clock), asked, None)
    }

    /// `plus`: an action the rules are read after, as if it were recorded —
    /// for the entities it would make alone, which are nothing before.
    pub(crate) fn after<S>(
        (kernel, graph): (&'a Kernel, &'a ModelStore),
        (sets, the_clock): (&S, &Clock),
        asked: &Asked<'a>,
        plus: Option<&'a Action>,
    ) -> Result<Option<Request<'a>>, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        Request::made((kernel, graph), (sets, the_clock), asked, plus, None)
    }

    /// `person`: for whom an agent reads, where the caller has found it.
    fn made<S>(
        (kernel, graph): (&'a Kernel, &'a ModelStore),
        (sets, the_clock): (&S, &Clock),
        asked: &Asked<'a>,
        plus: Option<&'a Action>,
        person: Option<&Id>,
    ) -> Result<Option<Request<'a>>, Error>
    where
        S: SetResolver<Kernel>,
        S::Error: Display,
    {
        let state = door_13::state(kernel);
        let example = state.kind == door_13::Kind::Example;
        let mut now = asked.now.unwrap_or_else(|| clock::instant(the_clock));
        let latest = if example {
            // An example is read as known at the time it reads (D-365).
            AsOf::Instant(now)
        } else {
            // A clock gone back brings no right back that was taken away.
            now = now.max(door_13::last_recorded(kernel)?.unwrap_or(now));
            AsOf::Position(state.last)
        };
        let set_at = |at| {
            let set = sets.set(kernel, at);
            set.map_err(|e| Error::Resolver(e.to_string()))
        };
        let Some(set) = set_at(At::Current)? else {
            return Ok(None);
        };
        let offset = shared::written::offset_seconds(&state.zone);
        let written = offset.and_then(|o| shared::written::write_instant(now, o));
        let now = written.as_deref().and_then(Time::parse);
        let now = now.ok_or_else(|| Error::Wrong("the clock is past the calendar".into()))?;

        let is = ask::concepts(kernel, asked.reader, &now, latest)?;
        let is: Vec<&str> = is.iter().map(String::as_str).collect();
        let agent = actors::actor(graph, &set, &is)? == Some(actors::Actor::Agent);
        let person = match asked.on_behalf {
            // None but an agent works for another: nothing is there for it.
            _ if person.is_some() && !agent => return Ok(None),
            _ if person.is_some() => person.cloned(),
            OnBehalf::Themselves if agent => return Err(Error::TaskLife),
            OnBehalf::Themselves => None,
            OnBehalf::Task(_) if !agent => {
                return Err(Error::Wrong("a task is an agent's".into()));
            }
            OnBehalf::Task(task) => {
                let at = (&now, latest);
                Some(task::person((kernel, graph, &set), asked.reader, task, at)?)
            }
            OnBehalf::Example(_) if !example => return Err(Error::NotAnExample),
            OnBehalf::Example(person) => Some(person.clone()),
        };
        let then = set_at(match asked.r {
            None => At::Current,
            Some(AsOf::Instant(i)) => At::Known(i),
            Some(AsOf::Position(p)) => At::Position(p),
        })?;
        let then = match then {
            Some(set) => Some((set.clone(), readable(graph, &set)?)),
            None => None,
        };
        let readable = readable(graph, &set)?;
        let (mut never, mut passes) = (BTreeSet::new(), BTreeSet::new());
        if person.is_some() {
            for of in then.iter().map(|(_, r)| r).chain([&readable]) {
                never.extend(of.personal.union(&of.unsaid).cloned());
            }
            if let Some((set, _)) = &then {
                passes = using(graph, set, &never)?;
            }
        }
        let for_agent = person.is_some();
        let reader = person.unwrap_or_else(|| asked.reader.clone());
        let t = asked.t.cloned().unwrap_or_else(|| now.clone());
        let begins = |reader| {
            let asker = (Some(reader), Some(&t));
            match plus {
                None => begin(kernel, graph, &set, latest, asker),
                Some(action) => {
                    let after = AsOf::Position(state.last + 1);
                    begin_after(kernel, graph, &set, (after, action), asker)
                }
            }
        };
        let asking = begins(&reader)?;
        let closes = readable.rules.iter().any(|r| r.closes);
        let for_agent = match for_agent && closes {
            true => Some(begins(asked.reader)?),
            false => None,
        };
        Ok(Some(Request {
            by: asked.reader,
            passes,
            r: asked.r.unwrap_or(latest),
            then,
            example,
            judge: Judge {
                kernel,
                graph,
                readable,
                reader,
                never,
                asking,
                for_agent,
                t,
                now,
                kept: RefCell::default(),
                kept_of_agent: RefCell::default(),
                failed: RefCell::default(),
            },
            there: RefCell::default(),
            used: RefCell::default(),
            told: RefCell::default(),
        }))
    }

    pub(crate) fn concepts(&self, entity: &Id) -> Result<Vec<String>, Error> {
        Ok(ask::concepts(
            self.judge.kernel,
            entity,
            &self.judge.t,
            self.r,
        )?)
    }

    /// Whether a property of it is open, by the rules, and to an agent only
    /// where nothing personal could have been used for its value.
    fn open(
        &self,
        entity: &Id,
        concepts: &[String],
        property: &str,
    ) -> Result<Result<(), Why>, Error> {
        let judged = self.judge.open(entity, concepts, property)?;
        Ok(match judged {
            Ok(()) if self.passes.contains(property) => Err(Why::Floor),
            judged => judged,
        })
    }

    /// Whether some rule may open a property of an entity of this concept to
    /// this reader: what an agent is never told of is told of none.
    pub(crate) fn may_tell(&self, concept: &String, property: &str) -> Result<bool, Error> {
        Ok(!self.passes.contains(property) && self.judge.may_open_to_them(concept, property)?)
    }

    /// Whether an entity a value refers to is there for the reader.
    fn is_there(&self, entity: &Id) -> Result<bool, Error> {
        if let Some(known) = self.there.borrow().get(entity) {
            return Ok(*known);
        }
        let concepts = self.concepts(entity)?;
        let there = self.judge.there(entity, &concepts)?.is_ok();
        self.there.borrow_mut().insert(entity.clone(), there);
        Ok(there)
    }

    fn shown(&self, v: &Value) -> Result<Shown, Error> {
        Ok(match v {
            Value::Entity(e) if !self.is_there(e)? => Shown::Closed,
            Value::Record(parts) => {
                let mut of = Vec::new();
                for (name, v) in parts.iter() {
                    of.push((name.to_string(), self.shown(v)?));
                }
                Shown::Record(of)
            }
            Value::Collection(m) => {
                let of: Result<_, Error> = m.of.iter().map(|v| self.shown(v)).collect();
                Shown::List {
                    of: of?,
                    ordered: m.ordered,
                }
            }
            _ => Shown::Value(v.clone()),
        })
    }

    /// An entity as the reader is shown it; `None` where it is not there.
    pub(crate) fn entity(
        &self,
        id: &Id,
        concepts: &[String],
        properties: Option<&[&str]>,
    ) -> Result<Option<Entity>, Error> {
        let mut read = self.read(id, concepts, properties)?;
        if let Some(e) = &mut read {
            e.claims = self.claims(e, concepts)?;
        }
        Ok(read)
    }

    /// The same, but whether its name is its own claim. `properties`: those
    /// asked for; none named, every one it has that some
    /// rule may open — of another not even the name is told.
    pub(crate) fn read(
        &self,
        id: &Id,
        concepts: &[String],
        properties: Option<&[&str]>,
    ) -> Result<Option<Entity>, Error> {
        let Some((set, readable)) = &self.then else {
            return Ok(None);
        };
        if self.judge.there(id, concepts)?.is_err() {
            return Ok(None);
        }
        let shown_as = self.judge.shown_as(id, concepts)?;
        let all = || {
            let of = shown_as.iter().filter_map(|c| readable.of.get(c));
            let of = of.flatten().map(String::as_str);
            of.filter(|p| self.judge.may_open(&shown_as, p)).collect()
        };
        let asked: Vec<&str> = properties.map_or_else(all, <[&str]>::to_vec);
        let mut cells = BTreeMap::new();
        let mut open = Vec::new();
        for p in asked {
            let has = |c: &String| readable.of.get(c).is_some_and(|of| of.contains(p));
            let may = concepts.iter().any(has);
            let why = match may {
                true => self.open(id, concepts, p)?.err(),
                false => Some(Why::NoOpening),
            };
            match why {
                None => open.push(p),
                // Not asked for, an agent is not told of what is personal; of
                // what only passes it on, that it is closed (F-45, 3).
                Some(Why::Floor) if properties.is_none() && self.judge.never.contains(p) => {}
                Some(_) => drop(cells.insert(p.to_owned(), Cell::Closed)),
            }
        }
        let (kernel, graph) = (self.judge.kernel, self.judge.graph);
        let at = (&self.judge.t, self.r);
        // A personal one alone, to know what was read for it.
        let alone = |p: &&str| !self.example && self.personal(p);
        let (personal, open): (Vec<&str>, Vec<&str>) = open.into_iter().partition(alone);
        for p in personal {
            let (value, read) = ask::value_and_read(kernel, graph, set, id, p, at)?;
            let cell = self.cell(p, tried(value.map_err(Unanswered::Computing))?)?;
            // An empty one tells something too where it was computed from a
            // personal value: it may be empty for one value alone.
            let from = |(of, names): (&Id, &BTreeSet<String>)| {
                let mut names = names.iter().filter(|n| of != id || *n != p);
                names.any(|n| self.personal(n))
            };
            if says(&cell) || read.iter().any(from) {
                let mut told = self.told.borrow_mut();
                told.entry(id.clone()).or_default().insert(p.to_owned());
                self.carries(id, read);
            }
            cells.insert(p.to_owned(), cell);
        }
        let values = |of: &[&str]| tried(ask::values(kernel, graph, set, id, of, at));
        let mut found: Vec<Option<Answer>> = Vec::new();
        match values(&open)? {
            Some(all) => found.extend(all.into_iter().map(Some)),
            // One of them fails: each is asked alone.
            None => {
                for p in &open {
                    let one = values(std::slice::from_ref(p))?;
                    found.push(one.and_then(|v| v.into_iter().next()));
                }
            }
        }
        for (p, value) in open.into_iter().zip(found) {
            cells.insert(p.to_owned(), self.cell(p, value)?);
        }
        Ok(Some(Entity {
            id: id.clone(),
            concepts: shown_as,
            properties: cells,
            claims: None,
        }))
    }

    /// That a value of it is told, to be written down where it is personal.
    pub(crate) fn tells(&self, id: &Id, property: &str) {
        if !self.example && self.personal(property) {
            let mut told = self.told.borrow_mut();
            told.entry(id.clone())
                .or_default()
                .insert(property.to_owned());
        }
    }

    /// Personal as it is now, or as it was then.
    fn personal(&self, property: &str) -> bool {
        let of = |r: &Readable| r.personal.contains(property);
        of(&self.judge.readable) || self.then.as_ref().is_some_and(|(_, r)| of(r))
    }

    /// A value as the reader is shown it; none where its computing failed.
    fn cell(&self, property: &str, value: Option<Answer>) -> Result<Cell, Error> {
        Ok(match value {
            Some(Answer::Value(v)) => Cell::Shown(self.shown(&v)?),
            Some(Answer::NotComputable { reason, .. }) => Cell::NotComputable(reason),
            None => {
                self.judge.fails(property);
                Cell::Failed
            }
        })
    }

    /// Whose personal values a personal one shown was computed from, where
    /// they are of others: a department that shows the e-mails of its people
    /// (F-42, 8).
    fn carries(&self, entity: &Id, read: ask::Read) {
        let mut used = self.used.borrow_mut();
        for (of, properties) in read.into_iter().filter(|(of, _)| of != entity) {
            let personal: BTreeSet<String> = properties
                .into_iter()
                .filter(|p| self.personal(p))
                .collect();
            if !personal.is_empty() {
                used.entry(of).or_default().extend(personal);
            }
        }
    }

    /// Writes down what is told of personal values, before it leaves
    /// (D-179, D-185). An example holds no one's data.
    pub(crate) fn release(&self, releases: &mut Releases) -> Result<(), Error> {
        // Nothing is noted of an example.
        let (told, used) = (self.told.borrow(), self.used.borrow());
        if told.is_empty() {
            return Ok(());
        }
        if !releases.is_of(self.judge.kernel) {
            return Err(Error::Wrong("the record of another kernel".into()));
        }
        let written = releases.write(&self.judge.now, self.by, &told, &used);
        written.map_err(Error::Releases)
    }
}

/// One entity; where it is not there for the reader, that is all they are
/// told (D-82, point 6).
pub fn one<S>(
    at: (&Kernel, &ModelStore),
    from: (&S, &Clock),
    releases: &mut Releases,
    asked: &Asked<'_>,
    entity: &Id,
    properties: Option<&[&str]>,
) -> Result<One, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let mut out = One {
        of: None,
        scope: Scope::AsFarAsYouMaySee,
    };
    let Some(request) = Request::new(at, from, asked)? else {
        return Ok(out);
    };
    let concepts = request.concepts(entity)?;
    out.of = request.entity(entity, &concepts, properties)?;
    request.release(releases)?;
    Ok(out)
}

/// The entities of a concept, and of those below it, that are there for the
/// reader: filtered before they are counted into pages (D-119, D-183). In
/// the order of their identifiers. *Not yet:* the sort asked for.
pub fn list<S>(
    at: (&Kernel, &ModelStore),
    from: (&S, &Clock),
    releases: &mut Releases,
    asked: &Asked<'_>,
    (concept, properties): (&str, Option<&[&str]>),
    page: Page<'_>,
) -> Result<List, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let mut out = List {
        of: Vec::new(),
        more: false,
        closed: false,
        scope: Scope::AsFarAsYouMaySee,
    };
    let Some(request) = Request::new(at, from, asked)? else {
        return Ok(out);
    };
    let Some((_, readable)) = &request.then else {
        return Ok(out);
    };
    let is = |c: &String| is_a(readable, c, concept);
    for (id, concepts) in
        ask::entities(at.0, &request.judge.t, request.r, &below(readable, concept))?
    {
        if page.after.is_some_and(|a| id <= *a) || !concepts.iter().any(is) {
            continue;
        }
        if request.judge.there(&id, &concepts)?.is_err() {
            continue;
        }
        // Of this concept for the reader too: never told by the list that it
        // is one they may not know of.
        let shown_as = request.judge.shown_as(&id, &concepts)?;
        if !shown_as.iter().any(is) {
            continue;
        }
        if out.of.len() == page.most {
            out.more = true;
            break;
        }
        out.of.extend(request.entity(&id, &concepts, properties)?);
    }
    request.release(releases)?;
    Ok(out)
}

/// The concepts that are this one, or below it.
pub(crate) fn below(readable: &Readable, concept: &str) -> Vec<String> {
    let below = readable.above.keys().filter(|c| is_a(readable, c, concept));
    below.cloned().collect()
}

pub(crate) fn is_a(readable: &Readable, c: &str, concept: &str) -> bool {
    let above = readable.above.get(c);
    above.is_some_and(|a| a.iter().any(|a| a == concept))
}

/// **Search: a way in** (D-198): the entities of a concept with a text that
/// holds the words, the best match first. A match counts only on a value the
/// reader may read, of an entity there for them, before anything is counted
/// (D-119, D-183): neither the answer, nor whether there are more, says that
/// something closed holds the words. **What matched is told**, and written
/// down as any release. As it holds now, by the latest known (F-6).
pub fn search<S>(
    at: (&Kernel, &ModelStore),
    from: (&S, &Clock),
    releases: &mut Releases,
    asked: &Asked<'_>,
    (concept, properties): (&str, &[&str]),
    (text, most): (&str, usize),
) -> Result<List, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let mut out = List {
        of: Vec::new(),
        more: false,
        closed: false,
        scope: Scope::AsFarAsYouMaySee,
    };
    if asked.r.is_some() {
        return Err(Error::Wrong("search is of what is known now".into()));
    }
    let Some(request) = Request::new(at, from, asked)? else {
        return Ok(out);
    };
    let Some((_, readable)) = &request.then else {
        return Ok(out);
    };
    let below = below(readable, concept);
    let searched = readable.searchable.iter().filter(|p| {
        let mut of = below.iter().filter_map(|c| readable.of.get(c));
        of.any(|of| of.contains(*p))
    });
    let (never, searched): (Vec<_>, Vec<_>) =
        searched.partition(|p| request.judge.never.contains(*p));
    out.closed = !never.is_empty();
    // What the rules ask of the reader is worked out before anything is
    // found: worked out at the first match, the time taken would tell of one
    // that is closed (F-60).
    request.is_there(&request.judge.reader)?;
    // **Each property is searched alone**: searched together, one closed to
    // the reader would move an entity up, and so say that it holds the words.
    let mut matches = Vec::new();
    for p in searched {
        let mut search = door_11::Search {
            text: text.to_owned(),
            matching: door_11::Match::Part,
            properties: vec![p.clone()],
            concepts: Some(below.clone()),
            t: request.judge.t.clone(),
            limit: 2 * most + 1,
        };
        // Those judged already; more are asked for where too few of them may
        // be told.
        let (mut judged, mut open) = (0, 0);
        loop {
            let found = door_11::search(at.0, &search)?;
            for f in &found[judged..] {
                let concepts = request.concepts(&f.entity)?;
                let shown_as = request.judge.shown_as(&f.entity, &concepts)?;
                if !shown_as.iter().any(|c| is_a(readable, c, concept))
                    || !request.is_there(&f.entity)?
                    || request.open(&f.entity, &concepts, p)?.is_err()
                {
                    continue;
                }
                let written = f.matched.first().and_then(|(_, h)| h.fact.value.as_ref());
                let written = match written {
                    Some(kernel::Value::Text { text, .. }) => text.to_lowercase(),
                    _ => String::new(),
                };
                matches.push((f.how, written, f.entity.clone(), p.as_str()));
                open += 1;
                if open > most {
                    break;
                }
            }
            judged = found.len();
            if open > most || judged < search.limit {
                break;
            }
            search.limit *= 4;
        }
    }
    matches.sort();
    let mut order: Vec<(&Id, Vec<&str>)> = Vec::new();
    for (_, _, id, p) in &matches {
        match order.iter_mut().find(|(of, _)| *of == id) {
            Some((_, by)) => by.push(p),
            None => order.push((id, vec![p])),
        }
    }
    out.more = order.len() > most;
    for (id, by) in order.into_iter().take(most) {
        let mut told = properties.to_vec();
        told.extend(by.into_iter().filter(|p| !properties.contains(p)));
        let concepts = request.concepts(id)?;
        out.of.extend(request.entity(id, &concepts, Some(&told))?);
    }
    request.release(releases)?;
    Ok(out)
}

/// **What refers to an entity** (D-198), by each of these properties: the
/// entities there for the reader that hold a reference to it, in a property
/// open to them there; in the order of their identifiers, a page of each.
/// Of one that is not there for the reader, nothing refers.
pub fn referring<S>(
    at: (&Kernel, &ModelStore),
    from: (&S, &Clock),
    releases: &mut Releases,
    asked: &Asked<'_>,
    (entity, by): (&Id, &[(&str, &[&str])]),
    page: Page<'_>,
) -> Result<Vec<List>, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let nothing = || List {
        of: Vec::new(),
        more: false,
        closed: false,
        scope: Scope::AsFarAsYouMaySee,
    };
    let mut out: Vec<List> = by.iter().map(|_| nothing()).collect();
    let Some(request) = Request::new(at, from, asked)? else {
        return Ok(out);
    };
    for (of, (property, _)) in out.iter_mut().zip(by) {
        of.closed = request.judge.never.contains(*property);
    }
    if by.is_empty() || !request.is_there(entity)? {
        return Ok(out);
    }
    let names: Vec<String> = by.iter().map(|(p, _)| (*p).to_owned()).collect();
    let (t, of) = (&request.judge.t, std::slice::from_ref(entity));
    let found = door_10::referring(at.0, of, t, request.r, Some(&names), None)?;
    let mut refer: Vec<BTreeSet<Id>> = by.iter().map(|_| BTreeSet::new()).collect();
    for h in found.into_iter().flatten() {
        if let Some(n) = names.iter().position(|p| *p == h.fact.property) {
            refer[n].insert(h.fact.entity);
        }
    }
    for (n, (property, columns)) in by.iter().enumerate() {
        for id in &refer[n] {
            if page.after.is_some_and(|a| id <= a) {
                continue;
            }
            let concepts = request.concepts(id)?;
            if request.open(id, &concepts, property)?.is_err() {
                continue;
            }
            if out[n].of.len() == page.most {
                out[n].more = true;
                break;
            }
            // The property itself is told: that it holds this one.
            let mut told = columns.to_vec();
            if !told.contains(property) {
                told.push(property);
            }
            out[n]
                .of
                .extend(request.entity(id, &concepts, Some(&told))?);
        }
    }
    request.release(releases)?;
    Ok(out)
}

/// Why something is closed, or that it is not: of an example kernel, which
/// holds no one's data, and to no one else (D-355, D-365). With no
/// property, whether the entity is there.
pub fn why<S>(
    at: (&Kernel, &ModelStore),
    from: (&S, &Clock),
    asked: &Asked<'_>,
    entity: &Id,
    property: Option<&str>,
) -> Result<Option<Why>, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    if door_13::state(at.0).kind != door_13::Kind::Example {
        return Err(Error::NotAnExample);
    }
    let Some(request) = Request::new(at, from, asked)? else {
        return Ok(Some(Why::NoOpening));
    };
    let concepts = request.concepts(entity)?;
    let judged = match property {
        None => request.judge.there(entity, &concepts)?,
        Some(p) => request.open(entity, &concepts, p)?,
    };
    Ok(judged.err())
}

/// Which of these entities are there for an agent and the person it works for,
/// as the write gate has found (D-186, D-201): what it proposed is asked
/// about again once approved, when its task may have ended.
pub fn there_for_agent<S>(
    at: (&Kernel, &ModelStore),
    from: (&S, &Clock),
    (agent, person): (&Id, &Id),
    now: i64,
    entities: &[&Id],
) -> Result<Vec<bool>, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let asked = Asked {
        reader: agent,
        on_behalf: OnBehalf::Themselves,
        now: Some(now),
        t: None,
        r: None,
    };
    let Some(request) = Request::made(at, from, &asked, None, Some(person))? else {
        return Ok(vec![false; entities.len()]);
    };
    let there = |entity: &&Id| {
        let concepts = request.concepts(entity)?;
        Ok(request.judge.there(entity, &concepts)?.is_ok())
    };
    entities.iter().map(there).collect()
}

/// Which of these properties, of whom, are open to an agent and the person it
/// works for, asked before a value it names is compared with one recorded
/// (F-71). **Nothing of a value is read.** One of no card is not open: what
/// it is called tells nothing else.
///
/// `t`: the time the change is of, where it names one: open now, and at that
/// time as well, since a value of the past is judged at its own (rule 7).
pub fn open_for_agent<S>(
    at: (&Kernel, &ModelStore),
    from: (&S, &Clock),
    (agent, person): (&Id, &Id),
    (now, t): (i64, Option<&Time>),
    of: &[(&Id, &str)],
) -> Result<Vec<bool>, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let mut out = vec![true; of.len()];
    for t in [None].into_iter().chain(t.map(Some)) {
        let asked = Asked {
            reader: agent,
            on_behalf: OnBehalf::Themselves,
            now: Some(now),
            t,
            r: None,
        };
        let Some(request) = Request::made(at, from, &asked, None, Some(person))? else {
            return Ok(vec![false; of.len()]);
        };
        let cards = &request.judge.readable.of;
        for (open, (entity, property)) in out.iter_mut().zip(of) {
            let known = cards.values().any(|all| all.contains(*property));
            let concepts = request.concepts(entity)?;
            let judged = request.open(entity, &concepts, property)?;
            *open &= known && judged.is_ok();
        }
    }
    Ok(out)
}

/// Of what an answer to a writer names — an entity, or one property of it —,
/// whether this reader may be told of it (D-98, point 4): one that does not
/// exist is as one closed (D-186), so an entity an action refused would have
/// made is not told either.
pub fn told<S>(
    at: (&Kernel, &ModelStore),
    from: (&S, &Clock),
    asked: &Asked<'_>,
    of: &[(&Id, Option<&str>)],
) -> Result<Vec<bool>, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let Some(request) = Request::new(at, from, asked)? else {
        return Ok(vec![false; of.len()]);
    };
    let mut out = Vec::new();
    for (entity, property) in of {
        let concepts = request.concepts(entity)?;
        let judged = match property {
            None => request.judge.there(entity, &concepts)?,
            Some(p) => request.open(entity, &concepts, p)?,
        };
        out.push(judged.is_ok());
    }
    Ok(out)
}

/// What of the model itself a reader is told (D-82, point 7), as far as
/// slice 2 of stage 1: the words of cards, and the set they are of.
#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    /// The set read at the point asked; `None` before the birth, when
    /// nothing is installed and nothing is told.
    pub set: Option<SetFingerprint>,
    /// The time of reading, as the organisation writes it: in its time zone.
    pub at: Option<String>,
    /// By address; a card not told is not in it.
    pub words: BTreeMap<String, CardWords>,
    pub scope: Scope,
}

/// **The model itself, through the meta view**, by the defaults of D-82,
/// point 7: **a community module is open to every reader**. Every module a
/// set can hold until stage 5 is one: the birth package, and what a trial
/// installs; an organisation's own modules come with the Studio, with their
/// default — open to its members — and with the read rules an organisation
/// writes over the meta view. No value of a person is in it: nothing is
/// recorded among the releases.
pub fn model<S>(
    at: (&Kernel, &ModelStore),
    from: (&S, &Clock),
    asked: &Asked<'_>,
    addresses: &[&str],
) -> Result<Model, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    let mut out = Model {
        set: None,
        at: None,
        words: BTreeMap::new(),
        scope: Scope::AsFarAsYouMaySee,
    };
    let Some(request) = Request::new(at, from, asked)? else {
        return Ok(out);
    };
    out.at = Some(request.judge.now.as_str().to_owned());
    let Some((set, _)) = request.then else {
        return Ok(out);
    };
    for address in addresses {
        if let Some(words) = cards::words(at.1, &set, address)? {
            out.words.insert((*address).to_owned(), words);
        }
    }
    out.set = Some(set);
    Ok(out)
}
