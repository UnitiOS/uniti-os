//! The intermediate representation written back as a module document — the
//! first emitter, and the proof of "there and back" (the module text format,
//! guard 4): a well-formed document read and written back has the same
//! fingerprint.

use crate::*;

/// The document of a module version.
pub fn document(m: &Module) -> Json {
    let mut o = Obj::default();
    o.text("module", &m.address);
    o.text("version", &m.version);
    o.put(
        "forms",
        Json::Object(
            m.forms
                .iter()
                .map(|(k, v)| (k.clone(), Json::Text(v.clone())))
                .collect(),
        ),
    );
    if let Some(uses) = &m.uses {
        o.put("uses", text_map(uses));
    }
    if let Some(cards) = &m.cards {
        o.put(
            "content",
            Json::Object(cards.iter().map(|(k, c)| (k.clone(), card(c))).collect()),
        );
    }
    if let Some(applies) = &m.applies_to {
        o.put(
            "applies_to",
            Json::Object(
                applies
                    .iter()
                    .map(|(concept, props)| {
                        let props = props
                            .iter()
                            .map(|(p, a)| {
                                let mut x = Obj::default();
                                x.flag("required", a.required);
                                x.flag("title", a.title);
                                (p.clone(), x.done())
                            })
                            .collect();
                        (concept.clone(), Json::Object(props))
                    })
                    .collect(),
            ),
        );
    }
    o.done()
}

#[derive(Default)]
struct Obj(Vec<(String, Json)>);

impl Obj {
    fn put(&mut self, key: &str, value: Json) {
        self.0.push((key.to_string(), value));
    }
    fn text(&mut self, key: &str, value: &Option<String>) {
        if let Some(v) = value {
            self.put(key, Json::Text(v.clone()));
        }
    }
    fn flag(&mut self, key: &str, on: bool) {
        if on {
            self.put(key, Json::YesNo(true));
        }
    }
    fn yes_no(&mut self, key: &str, value: Option<bool>) {
        if let Some(v) = value {
            self.put(key, Json::YesNo(v));
        }
    }
    fn texts(&mut self, key: &str, value: &Option<Vec<String>>) {
        if let Some(v) = value {
            self.put(key, text_list(v));
        }
    }
    fn done(self) -> Json {
        Json::Object(self.0)
    }
}

fn text_list(v: &[String]) -> Json {
    Json::List(v.iter().map(|t| Json::Text(t.clone())).collect())
}

fn text_map(m: &BTreeMap<String, String>) -> Json {
    Json::Object(
        m.iter()
            .map(|(k, v)| (k.clone(), Json::Text(v.clone())))
            .collect(),
    )
}

fn list_map(m: &BTreeMap<String, Vec<String>>) -> Json {
    Json::Object(m.iter().map(|(k, v)| (k.clone(), text_list(v))).collect())
}

fn powers(p: &Powers) -> Json {
    Json::Object(
        p.iter()
            .map(|(k, v)| (k.clone(), Json::Text(v.to_string())))
            .collect(),
    )
}

fn card(c: &Card) -> Json {
    let mut o = Obj::default();
    let form = match &c.body {
        Body::Concept { .. } => "concept",
        Body::Property(_) => "property",
        Body::ChoiceList { .. } => "choice_list",
        Body::Choice { .. } => "choice",
        Body::Computed(_) => "computed",
        Body::Helper(_) => "helper",
        Body::Constraint(_) => "constraint",
        Body::Contribution(_) => "contribution",
        Body::Example(_) => "example",
        Body::ActionKind(_) => "action_kind",
        Body::ReadRule(_) => "read_rule",
        Body::ChangeRule(_) => "change_rule",
        Body::NotYetRead { form, .. } => form,
    };
    o.put("form", Json::Text(form.to_string()));
    let t = &c.text;
    if let Some(v) = &t.label {
        o.put("label", text_map(v));
    }
    if let Some(v) = &t.definition {
        o.put("definition", text_map(v));
    }
    if let Some(v) = &t.includes {
        o.put("includes", list_map(v));
    }
    if let Some(v) = &t.excludes {
        o.put("excludes", list_map(v));
    }
    if let Some(v) = &t.note {
        o.put("note", list_map(v));
    }
    if let Some(bridges) = &t.bridges {
        o.put(
            "bridges",
            Json::List(
                bridges
                    .iter()
                    .map(|b| {
                        let mut x = Obj::default();
                        x.put("relation", Json::Text(relation(b.relation).into()));
                        x.put("target", Json::Text(b.target.clone()));
                        x.done()
                    })
                    .collect(),
            ),
        );
    }
    o.texts("clauses", &c.clauses);
    match &c.body {
        Body::Concept { parent, title } => {
            o.text("parent", parent);
            o.text("title", title);
        }
        Body::Property(p) => {
            if let Some(t) = &p.value_type {
                o.put("type", value_type(t));
            }
            o.yes_no("personal", p.personal);
            o.flag("named_only", p.named_only);
            o.flag("setting", p.setting);
            if let Some(v) = &p.default {
                o.put("default", value(v));
            }
            o.flag("searchable", p.searchable);
            o.flag("formatted", p.formatted);
        }
        Body::ChoiceList {
            kind,
            choices,
            ordered,
        } => {
            if let Some(k) = kind {
                let k = match k {
                    ListKind::Open => "open",
                    ListKind::Closed => "closed",
                    ListKind::Code => "code",
                };
                o.put("kind", Json::Text(k.into()));
            }
            o.texts("choices", choices);
            o.flag("ordered", *ordered);
        }
        Body::Choice { list } => o.text("list", list),
        Body::Computed(x) => {
            o.text("concept", &x.concept);
            o.texts("parameters", &x.parameters);
            if let Some(t) = &x.result {
                o.put("result", value_type(t));
            }
            o.yes_no("open", x.open);
            o.flag("named_only", x.named_only);
            rule(&mut o, &x.rule);
        }
        Body::Helper(x) => {
            o.text("concept", &x.concept);
            o.texts("parameters", &x.parameters);
            if let Some(t) = &x.result {
                o.put("result", value_type(t));
            }
            rule(&mut o, &x.rule);
        }
        Body::Constraint(x) => {
            o.text("concept", &x.concept);
            if let Some(m) = &x.message {
                o.put("message", text_map(m));
            }
            rule(&mut o, &x.rule);
        }
        Body::Contribution(x) => {
            if let Some((concept, property)) = &x.to {
                let mut to = Obj::default();
                to.put("concept", Json::Text(concept.clone()));
                to.put("property", Json::Text(property.clone()));
                o.put("to", to.done());
            }
            rule(&mut o, &x.rule);
        }
        Body::Example(e) => example(&mut o, e),
        Body::ActionKind(k) => action_kind(&mut o, k),
        Body::ReadRule(r) => {
            if r.applies_to {
                let mut applies = Obj::default();
                applies.text("concept", &r.concept);
                applies.texts("properties", &r.properties);
                o.put("applies_to", applies.done());
            }
            o.flag("closes", r.closes);
            if let Some(f) = &r.condition {
                o.put("condition", node(f));
            }
        }
        Body::ChangeRule(r) => {
            if r.applies_to {
                let mut applies = Obj::default();
                applies.text("concept", &r.concept);
                applies.texts("properties", &r.properties);
                if let Some(w) = r.which_property {
                    applies.put("which_property", which(w));
                }
                o.put("applies_to", applies.done());
            }
            if let Some(f) = &r.condition {
                o.put("condition", node(f));
            }
            if let Some(m) = &r.message {
                o.put("message", text_map(m));
            }
        }
        Body::NotYetRead { parts, .. } => {
            for (k, v) in parts {
                o.put(k, v.clone());
            }
        }
    }
    o.done()
}

fn which(w: Which) -> Json {
    Json::Text(
        match w {
            Which::Any => "any",
            Which::Setting => "setting",
        }
        .into(),
    )
}

fn mode(o: &mut Obj, m: Option<Mode>) {
    if let Some(m) = m {
        let m = match m {
            Mode::Add => "add",
            Mode::End => "end",
            Mode::Correct => "correct",
            Mode::Retract => "retract",
        };
        o.put("mode", Json::Text(m.into()));
    }
}

fn action_kind(o: &mut Obj, k: &ActionKind) {
    if let Some(entities) = &k.entities {
        let entities = entities.iter().map(|(name, e)| {
            let mut x = Obj::default();
            x.text("concept", &e.concept);
            if let Some(w) = e.which_concept {
                x.put("which_concept", which(w));
            }
            x.flag("narrower", e.narrower);
            if let Some(is) = e.is {
                let is = match is {
                    EntityIs::New => "new",
                    EntityIs::Existing => "existing",
                    EntityIs::ExistingOrNew => "existing_or_new",
                };
                x.put("is", Json::Text(is.into()));
            }
            x.flag("repeats", e.repeats);
            x.text("within", &e.within);
            (name.clone(), x.done())
        });
        o.put("entities", Json::Object(entities.collect()));
    }
    if let Some(given) = &k.given {
        let given = given.iter().map(|(name, g)| {
            let mut x = Obj::default();
            x.text("entity", &g.entity);
            x.text("property", &g.property);
            if let Some(w) = g.which_property {
                x.put("which_property", which(w));
            }
            x.flag("required", g.required);
            x.flag("many", g.many);
            mode(&mut x, g.mode);
            x.flag("when_new", g.when_new);
            (name.clone(), x.done())
        });
        o.put("given", Json::Object(given.collect()));
    }
    if let Some(fixed) = &k.fixed {
        let fixed = fixed.iter().map(|(entity, props)| {
            let props = props.iter().map(|(property, f)| {
                let mut x = Obj::default();
                if let Some(v) = &f.value {
                    let v = match v {
                        FixedValue::Value(v) => value(v),
                        FixedValue::Entity(e) => value(&Value::Entity(e.clone())),
                        FixedValue::Actor | FixedValue::Responsible => {
                            let who = if *v == FixedValue::Actor {
                                "actor"
                            } else {
                                "responsible"
                            };
                            Json::Object(vec![("call".into(), Json::Text(who.into()))])
                        }
                    };
                    x.put("value", v);
                }
                mode(&mut x, f.mode);
                (property.clone(), x.done())
            });
            (entity.clone(), Json::Object(props.collect()))
        });
        o.put("fixed", Json::Object(fixed.collect()));
    }
    o.flag("reason_required", k.reason_required);
    o.flag("as_written", k.as_written);
}

fn call(c: &Call) -> Json {
    let mut x = Obj::default();
    x.text("action_kind", &c.action_kind);
    x.text("recorded", &c.recorded);
    x.text("actor", &c.actor);
    x.text("approver", &c.approver);
    x.text("reason", &c.reason);
    x.text("task", &c.task);
    x.text("on_behalf_of", &c.on_behalf_of);
    x.text("valid", &c.valid);
    if let Some(entities) = &c.entities {
        let entities = entities.iter().map(|(name, list)| {
            let list = list.iter().map(|e| {
                let mut y = Obj::default();
                y.text("id", &e.id);
                if let Some(given) = &e.given {
                    let given = given.iter().map(|(k, g)| {
                        let g = match g {
                            GivenValue::One(v) => value(v),
                            GivenValue::Many(vs) => Json::List(vs.iter().map(value).collect()),
                            GivenValue::Named { property, value: v } => Json::Object(vec![
                                ("property".into(), Json::Text(property.clone())),
                                ("value".into(), value(v)),
                            ]),
                        };
                        (k.clone(), g)
                    });
                    y.put("given", Json::Object(given.collect()));
                }
                y.text("within", &e.within);
                y.flag("new", e.new);
                y.text("concept", &e.concept);
                y.done()
            });
            (name.clone(), Json::List(list.collect()))
        });
        x.put("entities", Json::Object(entities.collect()));
    }
    if let Some(r) = &c.result {
        x.put("result", outcome(r));
    }
    x.done()
}

fn rule(o: &mut Obj, r: &Rule) {
    o.yes_no("personal", r.personal);
    if let Some(f) = &r.formula {
        o.put("formula", node(f));
    }
}

fn relation(r: Relation) -> &'static str {
    match r {
        Relation::SameAs => "same_as",
        Relation::Broader => "broader",
        Relation::Narrower => "narrower",
        Relation::Similar => "similar",
    }
}

pub fn value_type(t: &ValueType) -> Json {
    let mut o = Obj::default();
    let kind = match t.kind {
        TypeKind::Text => "text",
        TypeKind::Number => "number",
        TypeKind::YesNo => "yes_no",
        TypeKind::Date => "date",
        TypeKind::Instant => "instant",
        TypeKind::Choice => "choice",
        TypeKind::Reference => "reference",
        TypeKind::Collection => "collection",
        TypeKind::Record => "record",
        TypeKind::Range => "range",
    };
    o.put("type", Json::Text(kind.into()));
    o.text("to", &t.to);
    if let Some(q) = &t.quantity {
        o.put("quantity", powers(q));
    }
    if let Some(d) = t.direction {
        let d = match d {
            Direction::Increase => "increase",
            Direction::Decrease => "decrease",
            Direction::NoDirection => "no_direction",
            Direction::Position => "position",
        };
        o.put("direction", Json::Text(d.into()));
    }
    o.flag("many", t.many);
    o.done()
}

pub fn value(v: &Value) -> Json {
    let mut o = Obj::default();
    match v {
        Value::Number { number, unit } => {
            o.put("number", Json::Text(number.clone()));
            if let Some(u) = unit {
                o.put("unit", powers(u));
            }
        }
        Value::Percent(n) => o.put("percent", Json::Text(n.clone())),
        Value::Text { text, lang } => {
            o.put("text", Json::Text(text.clone()));
            o.text("lang", lang);
        }
        Value::YesNo(b) => o.put("yes_no", Json::YesNo(*b)),
        Value::Date(d) => o.put("date", Json::Text(d.clone())),
        Value::Instant(i) => o.put("instant", Json::Text(i.clone())),
        Value::Choice(c) => o.put("choice", Json::Text(c.clone())),
        Value::Entity(e) => o.put("entity", Json::Text(e.clone())),
        Value::Concept(c) => o.put("concept", Json::Text(c.clone())),
    }
    o.done()
}

pub fn node(n: &Node) -> Json {
    let mut o = Obj::default();
    let op = |o: &mut Obj, op: &str| o.put("op", Json::Text(op.into()));
    match n {
        Node::Value(v) => {
            op(&mut o, "value");
            o.put("value", value(v));
        }
        Node::Name(name) => {
            op(&mut o, "name");
            o.put("name", Json::Text(name.clone()));
        }
        Node::This => op(&mut o, "this"),
        Node::T => op(&mut o, "T"),
        Node::ThisAction => op(&mut o, "this_action"),
        Node::Contributions => op(&mut o, "contributions"),
        Node::Reader => op(&mut o, "reader"),
        Node::QuestionTime => op(&mut o, "question_time"),
        Node::Subject => op(&mut o, "subject"),
        Node::SubjectKey => op(&mut o, "subject_key"),
        Node::Get { from, name, args } => {
            op(&mut o, "get");
            o.put("from", node(from));
            o.put("name", Json::Text(name.clone()));
            if let Some(args) = args {
                o.put("args", Json::List(args.iter().map(node).collect()));
            }
        }
        Node::Call { name, args, named } => {
            op(&mut o, "call");
            o.put("name", Json::Text(name.clone()));
            o.put("args", Json::List(args.iter().map(argument).collect()));
            if let Some(named) = named {
                o.put(
                    "named",
                    Json::Object(
                        named
                            .iter()
                            .map(|(k, a)| (k.clone(), argument(a)))
                            .collect(),
                    ),
                );
            }
        }
        Node::Helper { name, args } => {
            op(&mut o, "helper");
            o.put("name", Json::Text(name.clone()));
            o.put("args", Json::List(args.iter().map(node).collect()));
        }
        Node::Negate(x) => {
            op(&mut o, "negate");
            o.put("x", node(x));
        }
        Node::Not(x) => {
            op(&mut o, "not");
            o.put("x", node(x));
        }
        Node::Binary { op: b, a, b: c } => {
            op(&mut o, b.word());
            o.put("a", node(a));
            o.put("b", node(c));
        }
        Node::If {
            condition,
            then,
            otherwise,
        } => {
            op(&mut o, "if");
            o.put("condition", node(condition));
            o.put("then", node(then));
            o.put("else", node(otherwise));
        }
        Node::With {
            record,
            name,
            value,
        } => {
            op(&mut o, "with");
            o.put("record", node(record));
            o.put("name", Json::Text(name.clone()));
            o.put("value", node(value));
        }
        Node::Let { name, value, body } => {
            op(&mut o, "let");
            o.put("name", Json::Text(name.clone()));
            o.put("value", node(value));
            o.put("body", node(body));
        }
        Node::Record(parts) => {
            op(&mut o, "record");
            o.put(
                "parts",
                Json::List(
                    parts
                        .iter()
                        .map(|(name, v)| {
                            let mut p = Obj::default();
                            p.put("name", Json::Text(name.clone()));
                            p.put("value", node(v));
                            p.done()
                        })
                        .collect(),
                ),
            );
        }
        Node::List(members) => {
            op(&mut o, "list");
            o.put("members", Json::List(members.iter().map(node).collect()));
        }
        Node::Hole => op(&mut o, "hole"),
    }
    o.done()
}

fn argument(a: &Argument) -> Json {
    match a {
        Argument::Node(n) => node(n),
        Argument::Bind { names, body } => {
            let mut o = Obj::default();
            o.put("bind", text_list(names));
            o.put("body", node(body));
            o.done()
        }
        Argument::Unit(u) => {
            let mut o = Obj::default();
            o.put("unit", powers(u));
            o.done()
        }
    }
}

fn example(o: &mut Obj, e: &Example) {
    if let Some(k) = e.kind {
        let k = match k {
            ExampleKind::Compute => "compute",
            ExampleKind::Accept => "accept",
            ExampleKind::Reject => "reject",
            ExampleKind::Call => "call",
            ExampleKind::Sees => "sees",
        };
        o.put("kind", Json::Text(k.into()));
    }
    o.text("title", &e.title);
    o.text("explanation", &e.explanation);
    o.text("domain", &e.domain);
    o.text("zone", &e.zone);
    if let Some(s) = e.status {
        let s = match s {
            Status::Active => "active",
            Status::Replaced => "replaced",
        };
        o.put("status", Json::Text(s.into()));
    }
    o.text("reason", &e.reason);
    o.text("replaced_by", &e.replaced_by);
    if let Some(f) = &e.facts {
        let mut x = Obj::default();
        x.text("as_in", &f.as_in);
        x.text("recorded", &f.recorded);
        if let Some(rows) = &f.rows {
            x.put("rows", Json::List(rows.iter().map(fact).collect()));
        }
        o.put("facts", x.done());
    }
    if let Some(a) = &e.action {
        let mut x = Obj::default();
        x.text("recorded", &a.recorded);
        x.text("actor", &a.actor);
        x.text("approver", &a.approver);
        x.text("action_kind", &a.action_kind);
        x.text("reason", &a.reason);
        x.text("task", &a.task);
        x.text("on_behalf_of", &a.on_behalf_of);
        if let Some(facts) = &a.facts {
            x.put("facts", Json::List(facts.iter().map(fact).collect()));
        }
        if let Some(r) = &a.result {
            x.put("result", outcome(r));
        }
        o.put("action", x.done());
    }
    if let Some(c) = &e.call {
        o.put("call", call(c));
    }
    o.text("reader", &e.reader);
    o.text("read_at", &e.read_at);
    o.text("on_behalf_of", &e.on_behalf_of);
    o.text("workflow", &e.workflow);
    if let Some(questions) = &e.questions {
        let questions = questions
            .iter()
            .map(|q| {
                let mut x = Obj::default();
                x.text("entity", &q.entity);
                x.text("property", &q.property);
                if let Some(args) = &q.args {
                    x.put("args", Json::List(args.iter().map(node).collect()));
                }
                x.text("T", &q.t);
                x.text("R", &q.r);
                if let Some(r) = &q.result {
                    x.put("result", outcome(r));
                }
                x.texts("cites", &q.cites);
                x.done()
            })
            .collect();
        o.put("questions", Json::List(questions));
    }
}

fn fact(f: &Fact) -> Json {
    let mut o = Obj::default();
    o.put("label", Json::Text(f.label.clone()));
    o.put("entity", Json::Text(f.entity.clone()));
    o.put("property", Json::Text(f.property.clone()));
    if let Some(v) = &f.value {
        o.put("value", value(v));
    }
    o.text("valid", &f.valid);
    o.text("recorded", &f.recorded);
    if let Some(k) = f.kind {
        let k = match k {
            FactKind::Replacement => "replacement",
            FactKind::Ending => "ending",
            FactKind::Correction => "correction",
            FactKind::Retraction => "retraction",
            FactKind::Redaction => "redaction",
        };
        o.put("kind", Json::Text(k.into()));
    }
    o.text("target", &f.target);
    o.done()
}

fn outcome(r: &Outcome) -> Json {
    let mut o = Obj::default();
    match r {
        Outcome::Value(n) => o.put("value", node(n)),
        Outcome::Empty => o.put("empty", Json::YesNo(true)),
        Outcome::NotComputable(why) => o.put("not_computable", Json::Text(why.clone())),
        Outcome::Accepted => o.put("accepted", Json::YesNo(true)),
        Outcome::RejectedBy {
            constraint,
            entity,
            at,
        } => {
            o.put("rejected_by", Json::Text(constraint.clone()));
            o.text("entity", entity);
            o.text("at", at);
        }
        Outcome::Recorded(facts) => {
            let facts = facts.iter().map(|f| {
                let mut x = Obj::default();
                x.put("entity", Json::Text(f.entity.clone()));
                x.put("property", Json::Text(f.property.clone()));
                if let Some(v) = &f.value {
                    x.put("value", value(v));
                }
                if let Some(m) = f.mark {
                    let m = match m {
                        Mark::Added => "added",
                        Mark::Ended => "ended",
                        Mark::Corrected => "corrected",
                        Mark::Retracted => "retracted",
                    };
                    x.put(m, Json::YesNo(true));
                }
                x.done()
            });
            o.put("recorded", Json::List(facts.collect()));
        }
        Outcome::Visible => o.put("visible", Json::YesNo(true)),
        Outcome::Closed(why) => {
            let why = match why {
                ClosedWhy::NoOpening => "no_opening",
                ClosedWhy::NotThere => "not_there",
                ClosedWhy::Floor => "floor",
            };
            o.put("closed", Json::Text(why.into()));
        }
        Outcome::ClosedBy(rule) => o.put("closed_by", Json::Text(rule.clone())),
    }
    o.done()
}
