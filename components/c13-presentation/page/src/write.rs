//! The writing of a page description.

use shared::json::Json;

use crate::*;

/// The parts that are there, in order.
fn object<const N: usize>(parts: [(&str, Option<Json>); N]) -> Json {
    let there = parts
        .into_iter()
        .filter_map(|(k, v)| Some((k.to_owned(), v?)));
    Json::Object(there.collect())
}

fn text(s: &str) -> Option<Json> {
    Some(Json::Text(s.to_owned()))
}

fn list<T>(items: &[T], write: impl Fn(&T) -> Json) -> Option<Json> {
    Some(Json::List(items.iter().map(write).collect()))
}

pub fn page(p: &Page) -> Json {
    let f = &p.frame;
    let frame = object([
        ("page", Some(link(&f.page))),
        ("reader", Some(reference(&f.reader))),
        ("title", Some(label(&f.title))),
        ("language", text(&f.language)),
        ("times", Some(times(&f.times))),
        ("scope", Some(label(&f.scope))),
        ("navigation", list(&f.navigation, |g| group(g, entry))),
    ]);
    let (pattern, body) = match &p.body {
        Body::List(l) => ("list", rows(l)),
        Body::Detail(d) => ("detail", detail(d)),
        Body::Form(f) => ("form", form(f)),
    };
    object([
        ("form", text(FORM)),
        ("frame", Some(frame)),
        ("pattern", text(pattern)),
        ("regions", Some(body)),
    ])
}

fn times(t: &Times) -> Json {
    object([
        ("valid", text(&t.valid)),
        ("known", text(&t.known)),
        ("now", Some(Json::YesNo(t.now))),
    ])
}

fn link(l: &Link) -> Json {
    let (model, view) = match &l.to {
        Address::Model(a) => (text(a), None),
        Address::View(a) => (None, text(a)),
    };
    object([
        ("model", model),
        ("view", view),
        ("on", l.on.as_deref().and_then(text)),
        ("property", l.property.as_deref().and_then(text)),
    ])
}

fn label(l: &Label) -> Json {
    object([
        ("text", text(&l.text)),
        ("language", l.language.as_deref().and_then(text)),
    ])
}

fn card(c: &Card) -> Json {
    object([
        ("address", text(&c.address)),
        ("label", Some(label(&c.label))),
        ("definition", Some(label(&c.definition))),
    ])
}

/// A part's own keys come first, then what it holds.
fn part<const N: usize>(p: &Part, holds: [(&str, Option<Json>); N]) -> Json {
    let own = object([
        ("name", text(&p.name)),
        ("label", Some(label(&p.label))),
        ("card", p.card.as_ref().map(card)),
    ]);
    match (own, object(holds)) {
        (Json::Object(mut own), Json::Object(holds)) => {
            own.extend(holds);
            Json::Object(own)
        }
        (own, _) => own,
    }
}

fn group<T>(g: &Group<T>, write: impl Fn(&T) -> Json) -> Json {
    part(&g.part, [("items", list(&g.items, write))])
}

fn entry(e: &Entry) -> Json {
    object([
        ("label", Some(label(&e.label))),
        ("link", Some(link(&e.link))),
    ])
}

fn action(a: &Action) -> Json {
    let (form, own) = match &a.at {
        At::Form(l) => (Some(link(l)), None),
        At::Own(Own::AddPasskey) => (None, text("add_passkey")),
    };
    part(&a.part, [("link", form), ("own", own)])
}

fn rows(l: &List) -> Json {
    object([
        ("columns", list(&l.columns, |c| part(c, []))),
        ("rows", list(&l.rows, row)),
        ("more", l.more.as_deref().and_then(text)),
        ("search", l.search.as_ref().map(search)),
        ("actions", list(&l.actions, action)),
    ])
}

fn search(s: &Search) -> Json {
    object([
        ("text", s.text.as_deref().and_then(text)),
        ("more", Some(Json::YesNo(s.more))),
    ])
}

fn row(r: &Row) -> Json {
    let (title, refused) = titled(&r.title);
    object([
        ("entity", text(&r.entity)),
        ("concept", Some(label(&r.concept))),
        ("title", title),
        ("signal", refused),
        ("link", r.link.as_ref().map(link)),
        ("cells", list(&r.cells, cell)),
    ])
}

fn detail(d: &Detail) -> Json {
    object([
        ("entity", text(&d.entity)),
        ("head", list(&d.head, field)),
        ("sections", list(&d.sections, |s| group(s, field))),
        ("related", list(&d.related, related)),
        ("actions", list(&d.actions, action)),
    ])
}

fn field(f: &Field) -> Json {
    let actions = (!f.actions.is_empty()).then(|| list(&f.actions, action));
    let cell = Some(cell(&f.cell));
    part(&f.part, [("cell", cell), ("actions", actions.flatten())])
}

fn related(r: &Related) -> Json {
    let (there, refused) = match &r.list {
        Ok(l) => (Some(rows(l)), None),
        Err(s) => (None, Some(signal(s))),
    };
    let of = r.of.as_ref().map(label);
    part(&r.part, [("of", of), ("list", there), ("signal", refused)])
}

fn form(f: &Form) -> Json {
    object([
        ("action", text(&f.action)),
        ("entities", list(&f.entities, entity)),
        ("reason_required", Some(Json::YesNo(f.reason_required))),
        ("confirm", f.confirm.then_some(Json::YesNo(true))),
        ("groups", list(&f.groups, |g| group(g, input))),
    ])
}

fn entity(e: &Entity) -> Json {
    let (on, chosen) = match &e.is {
        Stands::New => (None, None),
        Stands::On(r) => (Some(r), None),
        Stands::Chosen(concept, among, first) => (None, Some((concept, among, first))),
    };
    object([
        ("name", text(&e.name)),
        ("on", on.and_then(|r| text(&r.entity))),
        ("shown", on.map(reference)),
        ("concept", chosen.map(|(c, _, _)| card(c))),
        ("among", chosen.map(|(_, a, _)| among(a))),
        (
            "first",
            chosen.and_then(|(_, _, first)| {
                let first: Vec<&Reference> = first.iter().collect();
                list(&first, |r| object([("reference", Some(reference(r)))]))
            }),
        ),
    ])
}

fn among(a: &Among) -> Json {
    object([
        ("of", list(&a.of, reference)),
        ("more", Some(Json::YesNo(a.more))),
        ("search", a.search.then_some(Json::YesNo(true))),
    ])
}

fn input(i: &Input) -> Json {
    let (kind, units, choices, chosen) = match &i.kind {
        Kind::Text => ("text", None, None, None),
        Kind::Number(units) => ("number", list(units, choice), None, None),
        Kind::YesNo => ("yes_no", None, None, None),
        Kind::Date => ("date", None, None, None),
        Kind::Instant => ("instant", None, None, None),
        Kind::Choice(choices) => ("choice", None, list(choices, choice), None),
        Kind::Reference(concept, among) => ("reference", None, None, Some((concept, among))),
    };
    part(
        &i.part,
        [
            ("entity", text(&i.entity)),
            ("given", text(&i.given)),
            ("names", i.names.then_some(Json::YesNo(true))),
            ("type", text(kind)),
            ("units", units),
            ("choices", choices),
            ("concept", chosen.map(|(c, _)| card(c))),
            ("among", chosen.map(|(_, a)| among(a))),
            ("required", Some(Json::YesNo(i.required))),
            ("many", Some(Json::YesNo(i.many))),
            ("first", list(&i.first, value)),
        ],
    )
}

fn choice(c: &Choice) -> Json {
    object([
        ("address", text(&c.address)),
        ("label", Some(label(&c.label))),
    ])
}

/// Exactly one of `values`, `empty`, and `signal`.
fn cell(c: &Cell) -> Json {
    match c {
        Cell::Values(first, more) => {
            let values = std::iter::once(first).chain(more).map(value).collect();
            object([("values", Some(Json::List(values)))])
        }
        Cell::Empty => object([("empty", Some(Json::YesNo(true)))]),
        Cell::Signal(s) => object([("signal", Some(signal(s)))]),
    }
}

fn signal(s: &Signal) -> Json {
    let code = match s.code {
        Code::Closed => "closed",
        Code::NotComputable => "not_computable",
    };
    object([("code", text(code)), ("text", Some(label(&s.text)))])
}

/// A value under the name of its type.
fn value(v: &Value) -> Json {
    match v {
        Value::Text(t) => object([("text", text(t))]),
        Value::Number(n, unit) => {
            object([("number", text(n)), ("unit", unit.as_ref().map(choice))])
        }
        Value::YesNo(y) => object([("yes_no", Some(Json::YesNo(*y)))]),
        Value::Date(d) => object([("date", text(d))]),
        Value::Instant(i) => object([("instant", text(i))]),
        Value::Choice(c) => object([("choice", Some(choice(c)))]),
        Value::Reference(r) => object([("reference", Some(reference(r)))]),
    }
}

fn titled(t: &Title) -> (Option<Json>, Option<Json>) {
    match t {
        Title::Text(t) => (text(t), None),
        Title::None => (None, None),
        Title::Signal(s) => (None, Some(signal(s))),
    }
}

fn reference(r: &Reference) -> Json {
    let (title, refused) = titled(&r.title);
    object([
        ("entity", text(&r.entity)),
        ("concept", Some(label(&r.concept))),
        ("title", title),
        ("signal", refused),
        ("link", r.link.as_ref().map(link)),
    ])
}
