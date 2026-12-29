//! **Facts written out under a kind of action are recorded only where one
//! call of the kind would record them all, as they are written** (F-69):
//! what a call records fits its own kind, and what no call would is refused.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::convert::Infallible;
use std::path::{Path, PathBuf};
use std::time::Instant;

use kernel::door_9::{self, Kind};
use kernel::{FactKind, Id, Kernel, Time, Value, door_6, door_13};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::{ModelStore, door_14, door_44};
use reactions_and_clock::door_1 as the_clock;
use write_gate::door_1::{
    After, By, Call, Content, Given, One, Part, Sent, Starting, start, submit,
};
use write_gate::{Answer, Source};

/// 1 December 2026, 09:00 in Jakarta.
const NINE: i64 = 1_796_090_400;
/// When everything here began, and when an action says it holds from.
const BEGAN: &str = "2026-10-01";
const THEN: &str = "2026-10-12";

struct Set(SetFingerprint);

impl SetResolver<Kernel> for Set {
    type Error = Infallible;

    fn set(&self, _: &Kernel, _: At) -> Result<Option<SetFingerprint>, Infallible> {
        Ok(Some(self.0.clone()))
    }
}

/// One entity by a name, the same in every kernel.
fn id(name: &str) -> Id {
    let next = |n: u64, b: u8| (n * 131 + u64::from(b)) & 0xffff_ffff_ffff;
    let n = name.bytes().fold(7, next);
    Id::parse(&format!("00000000-0000-4000-8000-{n:012x}")).expect("an identifier")
}

/// A fact as written; what it touches, by its place among those it began
/// with.
#[derive(Clone)]
struct Row {
    entity: &'static str,
    property: &'static str,
    value: Option<Value>,
    valid: Option<&'static str>,
    kind: FactKind,
    target: Option<usize>,
}

fn row(entity: &'static str, property: &'static str, value: Option<Value>) -> Row {
    Row {
        entity,
        property,
        value,
        valid: None,
        kind: FactKind::Statement,
        target: None,
    }
}

impl Row {
    fn from(self, valid: &'static str) -> Row {
        let valid = Some(valid);
        Row { valid, ..self }
    }

    fn touches(self, kind: FactKind, target: usize) -> Row {
        let target = Some(target);
        Row {
            kind,
            target,
            ..self
        }
    }
}

fn to(name: &str) -> Option<Value> {
    Some(Value::Reference(id(name)))
}

fn number(n: &str, unit: Option<&str>) -> Value {
    Value::Number {
        number: n.into(),
        unit: unit.map(Into::into),
    }
}

/// A module of the system's corpus, and what every kernel of it begins with.
struct World {
    module: &'static str,
    at: PathBuf,
    graph: ModelStore,
    set: Set,
    began: Vec<Row>,
    kernels: Cell<usize>,
}

fn world(name: &str, module: &'static str, edit: impl Fn(String) -> String) -> Option<World> {
    let Some(corpus) = std::env::var_os("UNITI_CORPUS") else {
        assert!(std::env::var_os("CI").is_none(), "UNITI_CORPUS is not set");
        eprintln!("written: UNITI_CORPUS not set; skipped (run scripts/ci/check.sh)");
        return None;
    };
    let file = format!("system/system/{}@v1.json", module.replacen('/', ".", 1));
    let text = std::fs::read_to_string(Path::new(&corpus).join(file)).expect("a module");
    let text = edit(text);
    let at = std::env::temp_dir().join(format!("uniti-written-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let graph = model_store::start::open(&at.join("models")).expect("a store");
    let made = door_44::compile(&graph, &[(module, "v1")], &[&*text]).expect("compiled");
    assert_eq!(made.findings, [], "{module}");
    Some(World {
        module,
        at,
        graph,
        set: Set(made.set),
        began: Vec::new(),
        kernels: Cell::new(0),
    })
}

impl World {
    fn is(&self, name: &str) -> Option<Value> {
        Some(Value::Choice(format!("{}/{name}", self.module)))
    }

    fn property(&self, of: &str) -> String {
        match of {
            "type" => "standard/type".into(),
            of => format!("{}/{of}", self.module),
        }
    }

    /// A kernel as it begins, and the identifiers of its facts.
    fn kernel(&self) -> (Kernel, Vec<Id>) {
        self.kernels.set(self.kernels.get() + 1);
        let at = self.at.join(self.kernels.get().to_string());
        let mut kernel = door_9::birth(&at, Kind::Example, "+07:00").expect("a kernel");
        let plans = door_14::plans(&self.graph, &self.set.0).expect("its plans");
        let of = |address: &str, many| door_9::Property {
            address: address.into(),
            many,
            searchable: false,
        };
        let mut register = vec![of("standard/type", true)];
        register.extend(plans.properties.iter().map(|(a, p)| of(a, p.many)));
        door_9::register(&mut kernel, &register).expect("registered");
        let time = |t: &str| Time::parse(t).expect("a time");
        let facts = self.began.iter().map(|r| Starting {
            entity: id(r.entity),
            property: self.property(r.property),
            value: r.value.clone(),
            valid: time(r.valid.unwrap_or(BEGAN)),
            recorded: time(BEGAN),
            kind: r.kind,
            target: r.target,
        });
        let facts: Vec<Starting> = facts.collect();
        let ids = start(&mut kernel, &self.graph, &self.set, &facts).expect("started");
        (kernel, ids)
    }

    fn send(
        &self,
        kernel: &mut Kernel,
        kind: Option<&str>,
        (approver, reason): (Option<&str>, Option<&str>),
        content: Content,
    ) -> Answer {
        let sent = Sent {
            actor: id("eva"),
            task: None,
            approver: approver.map(id),
            source: "example".into(),
            request_key: None,
            name: None,
            reason: reason.map(Into::into),
            confidence: None,
            authority: None,
            attachments: Vec::new(),
            content,
        };
        let by = By::Example {
            kind: kind.map(|k| self.property(k)),
            on_behalf_of: None,
        };
        let clock = the_clock::set(NINE);
        let (graph, all) = (&self.graph, [sent]);
        let mut told = submit(kernel, graph, &self.set, &clock, &by, &all, After::Stop);
        told.pop().expect("one answer")
    }

    fn told(&self, kind: &str, reason: Option<&str>, rows: &[Row]) -> Option<String> {
        self.by(kind, (None, reason), rows)
    }

    /// These facts under this kind, by Eva, and who approves: `None` where
    /// they are recorded; else the parts that do not fit it.
    fn by(&self, kind: &str, who: (Option<&str>, Option<&str>), rows: &[Row]) -> Option<String> {
        let (mut kernel, ids) = self.kernel();
        let facts = rows.iter().map(|r| Given {
            valid: Time::parse(r.valid.unwrap_or(THEN)),
            kind: r.kind,
            target: r.target.map(|t| ids[t].clone()),
            value: r.value.clone(),
            entity: id(r.entity),
            property: self.property(r.property),
        });
        let content = Content::Facts(facts.collect());
        let before = door_13::state(&kernel).last;
        let told = self.send(&mut kernel, Some(kind), who, content);
        let recorded = u64::from(matches!(told, Answer::Recorded(_)));
        assert_eq!(door_13::state(&kernel).last, before + recorded);
        match told {
            Answer::Recorded(_) => None,
            Answer::Rejected(r) => {
                let part = |r: &write_gate::Reason| {
                    let part = r.part.as_deref().unwrap_or_default();
                    let part = part.rsplit('/').next().unwrap_or_default();
                    match &r.by {
                        Source::Code(c) if c.word() == "action_not_fitting_kind" => part.into(),
                        by => format!("{by:?}: {part}"),
                    }
                };
                Some(r.reasons.iter().map(part).collect::<Vec<_>>().join(", "))
            }
            told => Some(format!("{told:?}")),
        }
    }

    /// What a call records, written out as facts, fits its kind.
    fn written_out(&self, kind: &str, valid: &str, entities: &[(&str, One)]) {
        let (mut kernel, ids) = self.kernel();
        let mut call = Call {
            kind: self.property(kind),
            valid: Time::parse(valid),
            entities: BTreeMap::new(),
        };
        for (role, one) in entities {
            let of = call.entities.entry((*role).to_owned()).or_default();
            of.push(one.clone());
        }
        let why = (None, Some("a test"));
        let told = self.send(&mut kernel, None, why, Content::Call(call));
        let Answer::Recorded(r) = told else {
            panic!("{kind}, called: {told:?}")
        };
        let made = door_6::changes(&kernel, r.position, 1)
            .expect("it")
            .remove(0);
        let (mut again, new) = self.kernel();
        let facts = made.1.facts.into_iter().map(|f| Given {
            entity: f.entity,
            property: f.property,
            value: f.value,
            valid: Some(f.valid),
            kind: f.kind,
            target: f.target.map(|t| {
                let place = ids.iter().position(|i| *i == t).expect("it began with");
                new[place].clone()
            }),
        });
        let content = Content::Facts(facts.collect());
        let told = self.send(&mut again, Some(kind), why, content);
        assert!(matches!(told, Answer::Recorded(_)), "{kind}: {told:?}");
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

fn one(name: &str, given: &[(&str, Part)]) -> One {
    let given = given.iter().map(|(k, v)| ((*k).to_owned(), v.clone()));
    One {
        id: Some(id(name)),
        given: given.collect(),
        ..One::default()
    }
}

fn part(v: Option<Value>) -> Part {
    Part::Value(v.expect("a value"))
}

/// One entity: its concept, the parts a kind has, and the values it fixes.
#[test]
fn facts_a_kind_could_not_record_do_not_fit_it() {
    let Some(mut w) = world("party", "demo/registry", |d| d) else {
        return;
    };
    let person = |of| row(of, "type", w.is("Person"));
    w.began = vec![
        row("shop", "type", w.is("Organization")),
        row("bought", "type", w.is("Purchase")),
        person("eva"),
        person("sari"),
    ];
    let text = |t: &str| {
        Some(Value::Text {
            text: t.into(),
            lang: None,
        })
    };
    let told = |kind: &str, rows: &[Row]| w.told(kind, None, rows);
    let misfit = |p: &str| Some(p.to_owned());
    let name = |of| row(of, "name", text("Toko Maju"));

    // A concept below the declared one, where the kind allows it.
    let kind = "register_party";
    let other_type = row("new", "type", w.is("Person"));
    let company = row("new", "type", w.is("Organization"));
    assert_eq!(told(kind, &[company.clone(), name("new")]), None);
    let purchase = row("new", "type", w.is("Purchase"));
    assert_eq!(told(kind, &[name("new"), purchase.clone()]), misfit("type"));
    assert_eq!(told(kind, &[company.clone(), other_type]), misfit("type"));
    // One that is there already is not registered; a part it has not.
    assert_eq!(told(kind, &[name("shop")]), misfit("name"));
    let supplier = row("new", "supplier", to("shop"));
    assert_eq!(told(kind, &[company, supplier.clone()]), misfit("supplier"));

    // Fixed values, the actor among them; whether all are there is not
    // asked.
    let kind = "request_purchase";
    let status = |s| row("new", "status", w.is(s));
    let by = |who| row("new", "requested_by", to(who));
    let all = [purchase.clone(), supplier, status("draft"), by("eva")];
    assert_eq!(told(kind, &all), None);
    assert_eq!(told(kind, &[purchase.clone(), status("draft")]), None);
    let wrong = told(kind, &[purchase.clone(), by("sari")]);
    assert_eq!(wrong, misfit("requested_by"));
    let wrong = told(kind, &[purchase, status("approved")]);
    assert_eq!(wrong, misfit("status"));

    // The one responsible: the approver where one is named.
    let kind = "approve_purchase";
    let by = |of, who| [row(of, "approved_by", to(who))];
    let approved = |rows: &[Row]| w.by(kind, (Some("sari"), None), rows);
    assert_eq!(told(kind, &by("bought", "eva")), None);
    assert_eq!(approved(&by("bought", "sari")), None);
    assert_eq!(approved(&by("bought", "eva")), misfit("approved_by"));
    // What is there is of another concept.
    assert_eq!(told(kind, &by("shop", "eva")), misfit("purchase"));

    let none = told("no_such_kind", &[name("shop")]);
    assert_eq!(
        none.as_deref(),
        Some("Code(UnknownActionKind): no_such_kind")
    );
}

#[test]
fn an_order_is_one_with_its_own_lines_at_one_time() {
    let Some(mut w) = world("order", "demo/sales", |d| d) else {
        return;
    };
    w.began = vec![
        row("budi", "type", w.is("Customer")),
        row("tent", "type", w.is("Item")),
        row("old", "type", w.is("SalesOrder")),
        row("old", "status", w.is("draft")),
        row("old", "customer", to("budi")),
    ];
    let order = |of| {
        vec![
            row(of, "type", w.is("SalesOrder")),
            row(of, "status", w.is("draft")),
            row(of, "customer", to("budi")),
        ]
    };
    let line = |of, order| {
        vec![
            row(of, "type", w.is("OrderLine")),
            row(of, "order", to(order)),
            row(of, "item", to("tent")),
            row(of, "quantity", Some(number("2", None))),
        ]
    };
    let told = |rows: &[Vec<Row>]| w.told("record_order", None, &rows.concat());
    let misfit = |p: &str| Some(p.to_owned());

    assert_eq!(told(&[order("o1")]), None);
    assert_eq!(
        told(&[line("l2", "o1"), order("o1"), line("l1", "o1")]),
        None
    );
    assert_eq!(told(&[order("o1"), order("o2")]), misfit("type"));
    // The line of an order there is, beside a new one, or alone.
    assert_eq!(told(&[order("o1"), line("l1", "old")]), misfit("order"));
    assert_eq!(told(&[line("l1", "old")]), misfit("order"));
    let both = [order("o1"), line("l1", "o1"), line("l2", "old")];
    assert_eq!(told(&both), misfit("order"));
    let later = |rows: Vec<Row>| rows.into_iter().map(|r| r.from("2026-10-20")).collect();
    let all: Vec<Row> = later(line("l1", "o1"));
    let told_later = told(&[order("o1"), all]);
    assert_eq!(told_later, misfit("type, order, item, quantity"));
    let twice = vec![row("o1", "customer", to("budi"))];
    assert_eq!(told(&[order("o1"), twice]), misfit("customer"));

    let line = |of| {
        let given = [
            ("item", part(to("tent"))),
            ("quantity", Part::Value(number("2", None))),
        ];
        ("line", one(of, &given))
    };
    let order = ("order", one("o1", &[("customer", part(to("budi")))]));
    w.written_out("record_order", THEN, &[order, line("l1"), line("l2")]);
}

#[test]
fn what_is_touched_is_in_force_then_and_what_is_added_is_not() {
    use FactKind::{Correction, Ending, Replacement, Retraction};
    let Some(mut w) = world("team", "demo/team", |d| d) else {
        return;
    };
    let (ana, budi, citra) = (to("ana"), to("budi"), to("citra"));
    let person = |of| row(of, "type", w.is("Person"));
    w.began = vec![
        row("team", "lead", ana.clone()),
        row("team", "lead", budi.clone())
            .from("2026-10-05")
            .touches(Replacement, 0),
        row("team", "members", ana.clone()),
        row("team", "members", budi.clone()),
        row("team", "type", w.is("Team")),
        person("ana"),
        person("budi"),
        person("citra"),
    ];
    let lead = |v: &Option<Value>| row("team", "lead", v.clone());
    let member = |v: &Option<Value>| row("team", "members", v.clone());
    let told = |kind: &str, rows: &[Row]| w.told(kind, Some("a test"), rows);
    let misfit = |p: &str| Some(p.to_owned());

    // Set whole: who is not in it leaves, who is new joins.
    let leaves = |n| member(&None).touches(Ending, n);
    assert_eq!(told("set_members", &[leaves(2), member(&citra)]), None);
    assert_eq!(told("set_members", &[leaves(2), leaves(3)]), None);
    assert_eq!(told("set_members", &[member(&ana)]), misfit("members"));
    assert_eq!(told("add_members", &[member(&citra)]), None);
    assert_eq!(told("add_members", &[member(&ana)]), misfit("members"));
    let both = [member(&citra), member(&ana)];
    assert_eq!(told("add_members", &both), misfit("members"));
    assert_eq!(told("add_members", &[leaves(2)]), misfit("members"));
    assert_eq!(told("remove_member", &[leaves(2)]), None);
    // It takes one.
    assert_eq!(
        told("remove_member", &[leaves(2), leaves(3)]),
        misfit("members")
    );
    let before = leaves(2).from("2026-09-01");
    assert_eq!(told("remove_member", &[before]), misfit("member"));

    // Ending the lead: the one there is then, not one replaced before.
    let ends = |n| lead(&None).touches(Ending, n);
    assert_eq!(told("release_lead", &[ends(1)]), None);
    assert_eq!(told("release_lead", &[ends(0)]), misfit("lead"));
    assert_eq!(told("release_lead", &[ends(0).from("2026-10-03")]), None);
    let replaces = |n| lead(&citra).touches(Replacement, n);
    assert_eq!(told("appoint_lead", &[replaces(1)]), None);
    assert_eq!(told("appoint_lead", &[replaces(0)]), misfit("lead"));
    assert_eq!(told("appoint_lead", &[lead(&citra)]), misfit("lead"));

    // At the time of its target; and with a reason.
    let strikes = |n, at| lead(&None).touches(Retraction, n).from(at);
    assert_eq!(told("strike_lead", &[strikes(1, "2026-10-05")]), None);
    assert_eq!(told("strike_lead", &[strikes(1, THEN)]), misfit("lead"));
    let corrects = |at| lead(&citra).touches(Correction, 1).from(at);
    assert_eq!(told("correct_lead", &[corrects("2026-10-05")]), None);
    assert_eq!(
        told("correct_lead", &[corrects("2026-10-04")]),
        misfit("lead")
    );
    let strikes = [strikes(1, "2026-10-05")];
    for none in [None, Some(" ")] {
        let without = w.told("strike_lead", none, &strikes);
        assert_eq!(without, misfit("reason"));
    }

    let called = |kind: &str, given: &[(&str, Part)]| {
        w.written_out(kind, THEN, &[("team", one("team", given))]);
    };
    let list = |of: &[&Option<Value>]| {
        let of = of.iter().map(|v| (*v).clone().expect("a value"));
        Part::List(of.collect())
    };
    called("set_members", &[("members", list(&[&budi, &citra]))]);
    called("set_members", &[("members", list(&[]))]);
    called("add_members", &[("members", list(&[&citra]))]);
    called("remove_member", &[("member", part(ana.clone()))]);
    called("strike_member", &[("member", part(ana.clone()))]);
    called("appoint_lead", &[("lead", part(citra.clone()))]);
    called("release_lead", &[]);
    called("correct_lead", &[("lead", part(citra.clone()))]);
    called("strike_lead", &[]);
}

#[test]
fn a_setting_is_changed_with_a_reason_and_one_at_a_time() {
    let Some(mut w) = world("setting", "demo/config", |d| d) else {
        return;
    };
    w.began = vec![row("nusantara", "type", w.is("Organisation"))];
    let limit = number("5000000", Some("IDR"));
    let limited = row("nusantara", "approval_limit", Some(limit.clone()));
    let policy = row("nusantara", "rate_policy", w.is("policy_a"));
    let kind = "change_setting";
    let one_of = std::slice::from_ref(&limited);
    assert_eq!(w.told(kind, None, one_of).as_deref(), Some("reason"));
    assert_eq!(w.told(kind, Some("a test"), one_of), None);
    let two = w.told(kind, Some("a test"), &[limited, policy]);
    assert_eq!(two.as_deref(), Some("rate_policy"));
    let setting = Part::Of(w.property("approval_limit"), Some(limit));
    let subject = one("nusantara", &[("setting", setting)]);
    w.written_out(kind, THEN, &[("subject", subject)]);
}

/// Lines that repeat, and extras within each: which one an extra is of is
/// read from the fact that says so.
#[test]
fn each_belongs_to_the_one_its_fact_names() {
    let Some(mut w) = world("within", "demo/restaurant", |d| d) else {
        return;
    };
    w.began = vec![
        row("table", "type", w.is("Table")),
        row("burger", "type", w.is("Dish")),
    ];
    let line = |of, of_order| {
        vec![
            row(of, "type", w.is("OrderLine")),
            row(of, "dish", to("burger")),
            row(of, "order", to(of_order)),
        ]
    };
    let extra = |of, of_line| {
        vec![
            row(of, "type", w.is("LineExtra")),
            row(of, "option", w.is("no_onion")),
            row(of, "line", to(of_line)),
        ]
    };
    let order = vec![
        row("order", "type", w.is("TableOrder")),
        row("order", "table", to("table")),
    ];
    let told = |rows: &[Vec<Row>]| w.told("take_order", None, &rows.concat());
    let (a, b) = (line("a", "order"), line("b", "order"));
    let extras = [extra("a1", "a"), extra("b1", "b"), extra("a2", "a")].concat();
    let all = [extras, b, order.clone(), a.clone()];
    assert_eq!(told(&all), None);
    // Which line is not written, nor any line: not asked.
    let alone = &extra("a1", "a")[..2];
    assert_eq!(told(&[alone.to_vec()]), None);
    assert_eq!(told(&[order.clone(), a.clone(), alone.to_vec()]), None);
    // Of the table, which is no line.
    let wrong = [order, a, extra("a1", "table")];
    assert!(told(&wrong).is_some());

    let extra = |of, within| {
        let given = [("option", part(w.is("no_onion")))];
        let within = Some(id(within));
        let one = one(of, &given);
        ("extra", One { within, ..one })
    };
    let line = |of| {
        let given = [
            ("dish", part(to("burger"))),
            ("quantity", Part::Value(number("1", None))),
        ];
        ("line", one(of, &given))
    };
    let order = ("order", one("order", &[("table", part(to("table")))]));
    let all = [
        order,
        line("a"),
        line("b"),
        extra("a1", "a"),
        extra("b1", "b"),
    ];
    w.written_out("take_order", THEN, &all);
}

/// A change rule that lets nobody touch a name: under a kind whose facts are
/// given as written it is not asked, and nothing is kept as rejected.
#[test]
fn a_kind_given_as_written_is_refused_before_anything_else() {
    let guarded = |d: String| {
        let one = r#"{"op": "value", "value": {"number": "1"}}"#;
        let rule = format!(
            r#""content": {{"nobody": {{"form": "change_rule",
                "applies_to": {{"concept": "Party", "properties": ["name"]}},
                "condition": {{"op": "not", "x": {{"op": "equal", "a": {one}, "b": {one}}}}},
                "definition": {{"en": "x"}}, "label": {{"en": "x"}},
                "message": {{"en": "Nobody may."}}}}, "#
        );
        let d = d.replacen(r#""content": {"#, &rule, 1);
        let form = r#""action_kind": "1""#;
        d.replacen(form, &format!(r#"{form}, "change_rule": "1""#), 1)
    };
    let Some(mut w) = world("as-written", "demo/registry", guarded) else {
        return;
    };
    w.began = vec![row("a", "type", w.is("Organization"))];
    let name = Value::Text {
        text: "Toko Maju".into(),
        lang: None,
    };
    let (mut kernel, _) = w.kernel();
    let facts = |property: &str| {
        let property = w.property(property);
        let given = Given::statement(&id("a"), &property, name.clone());
        Content::Facts(vec![given])
    };
    // What is kept of those rejected, in bytes.
    let kept = || -> u64 {
        let files = std::fs::read_dir(w.at.join("1")).expect("the kernel");
        let files = files.map(|f| f.expect("a file"));
        let of = files.filter(|f| f.file_name().to_string_lossy().contains("reject"));
        of.map(|f| size(&f.path())).sum()
    };
    let before = kept();
    let kind = Some("merge_entities");
    let told = w.send(&mut kernel, kind, (None, Some("a test")), facts("name"));
    assert_eq!(told, Answer::AsWritten);
    assert_eq!(kept(), before);
    // The rule is there: under no kind it refuses.
    let told = w.send(&mut kernel, None, (None, None), facts("name"));
    assert!(matches!(told, Answer::Rejected(_)), "{told:?}");
    assert!(kept() > before);
}

fn size(at: &Path) -> u64 {
    if !at.is_dir() {
        return std::fs::metadata(at).expect("a file").len();
    }
    let inside = std::fs::read_dir(at).expect("a folder");
    inside.map(|f| size(&f.expect("a file").path())).sum()
}

/// Kinds of a test's own, before those of the module.
fn with_kinds(kinds: &'static str) -> impl Fn(String) -> String {
    let words = r#""form": "action_kind", "label": {"en": "x"}, "definition": {"en": "x"}"#;
    move |d| {
        let kinds = kinds.replace("\"form\"", words);
        d.replacen(r#""content": {"#, &format!(r#""content": {{{kinds},"#), 1)
    }
}

const ALIKE: &str = r#"
  "two_sides": {"form",
    "entities": {"a": {"concept": "OrderLine", "is": "new", "repeats": true},
                 "b": {"concept": "OrderLine", "is": "new", "repeats": true}},
    "given": {"ai": {"entity": "a", "property": "item"}, "ao": {"entity": "a", "property": "order"},
              "bi": {"entity": "b", "property": "item"}, "bo": {"entity": "b", "property": "order"}},
    "fixed": {"a": {"quantity": {"value": {"number": "1"}}},
              "b": {"quantity": {"value": {"number": "2"}}}}},
  "alike": {"form",
    "entities": {"a": {"concept": "OrderLine", "is": "new", "repeats": true},
                 "b": {"concept": "OrderLine", "is": "new", "repeats": true},
                 "order": {"concept": "SalesOrder", "is": "existing"}},
    "given": {"ai": {"entity": "a", "property": "item"}, "ao": {"entity": "a", "property": "order"},
              "bi": {"entity": "b", "property": "item"}, "bo": {"entity": "b", "property": "order"},
              "aq": {"entity": "a", "property": "quantity"}, "bq": {"entity": "b", "property": "quantity"},
              "status": {"entity": "order", "property": "status"}}},
  "given_too": {"form",
    "entities": {"order": {"concept": "SalesOrder", "is": "existing"}},
    "given": {"status": {"entity": "order", "property": "status"}},
    "fixed": {"order": {"status": {"value": {"choice": "approved"}}}}}"#;

/// Lines of two sorts, told apart by a fixed value alone, are placed at
/// once, however many; and where nothing tells them apart, it is not looked
/// for without end.
#[test]
fn a_call_is_looked_for_as_far_as_it_is_worth() {
    let Some(mut w) = world("alike", "demo/sales", with_kinds(ALIKE)) else {
        return;
    };
    w.began = vec![
        row("tent", "type", w.is("Item")),
        row("old", "type", w.is("SalesOrder")),
        row("old", "status", w.is("draft")),
        row("old", "status", w.is("approved")).from("2026-10-05"),
    ];
    w.began[3] = w.began[3].clone().touches(FactKind::Replacement, 2);
    let names: Vec<&'static str> = (0..2000)
        .map(|n| &*Box::leak(format!("line {n}").into_boxed_str()))
        .collect();
    let line = |of, quantity: &str| {
        let quantity = Some(number(quantity, None));
        vec![
            row(of, "type", w.is("OrderLine")),
            row(of, "item", to("tent")),
            row(of, "order", to("old")),
            row(of, "quantity", quantity),
        ]
    };
    let since = Instant::now();
    let second: Vec<Row> = names[..200].iter().flat_map(|n| line(n, "2")).collect();
    assert_eq!(w.told("two_sides", None, &second), None);
    // Of both sorts; one of neither.
    let mut both = [line("one", "1"), second.clone(), line("last", "1")].concat();
    assert_eq!(w.told("two_sides", None, &both), None);
    both.extend(line("three", "3"));
    assert_eq!(w.told("two_sides", None, &both), Some("quantity".into()));
    assert!(since.elapsed().as_secs() < 30, "{:?}", since.elapsed());

    // Nothing tells them apart: any will do, and the first does.
    let many: Vec<Row> = names.iter().flat_map(|n| line(n, "2")).collect();
    assert_eq!(w.told("alike", None, &many[..4 * 200]), None);
    // What fits in none of those ways: a status replaced long ago.
    let stale = row("old", "status", w.is("cancelled")).touches(FactKind::Replacement, 2);
    let of = |n: usize| [many[..4 * n].to_vec(), vec![stale.clone()]].concat();
    assert_eq!(w.told("alike", None, &of(3)), Some("status".into()));
    // However many there are: a thread has little room.
    for n in [20, 2000] {
        let since = Instant::now();
        let told = w.told("alike", None, &of(n));
        assert_eq!(told, Some("TooManyWays".into()));
        assert!(since.elapsed().as_secs() < 30, "{:?}", since.elapsed());
    }
}

/// What the kind fixes is what it records; a part beside it gives no other.
#[test]
fn a_value_the_kind_fixes_is_no_other() {
    let Some(mut w) = world("given-too", "demo/sales", with_kinds(ALIKE)) else {
        return;
    };
    w.began = vec![
        row("old", "type", w.is("SalesOrder")),
        row("old", "status", w.is("draft")),
    ];
    let status = |s| [row("old", "status", w.is(s)).touches(FactKind::Replacement, 1)];
    assert_eq!(w.told("given_too", None, &status("approved")), None);
    let other = w.told("given_too", None, &status("cancelled"));
    assert_eq!(other, Some("status".into()));
}

const TWO_JOIN: &str = r#"
  "two_join": {"form",
    "entities": {"team": {"concept": "Team", "is": "existing"}},
    "given": {"first": {"entity": "team", "property": "members", "mode": "add"},
              "second": {"entity": "team", "property": "members", "mode": "add"}}}"#;

/// Two parts of one property give a value each.
#[test]
fn two_parts_of_one_property_give_one_value_each() {
    let Some(mut w) = world("two-join", "demo/team", with_kinds(TWO_JOIN)) else {
        return;
    };
    let person = |of| row(of, "type", w.is("Person"));
    w.began = vec![
        row("team", "type", w.is("Team")),
        person("ana"),
        person("budi"),
        person("citra"),
    ];
    let joins = |of| row("team", "members", to(of));
    let all = [joins("ana"), joins("budi"), joins("citra")];
    assert_eq!(w.told("two_join", None, &all[..1]), None);
    assert_eq!(w.told("two_join", None, &all[..2]), None);
    assert_eq!(w.told("two_join", None, &all), Some("members".into()));
}

const FIXED: &str = r#"
  "lend": {"form",
    "entities": {"a": {"concept": "Team", "is": "existing"}, "b": {"concept": "Team", "is": "existing"},
                 "who": {"concept": "Person", "is": "existing"}},
    "given": {"joins": {"entity": "a", "property": "members", "mode": "add"}},
    "fixed": {"b": {"members": {"mode": "add", "value": {"entity": "who"}}}}},
  "clear": {"form",
    "entities": {"a": {"concept": "Team", "is": "existing"}, "b": {"concept": "Team", "is": "existing"}},
    "given": {"leaves": {"entity": "a", "property": "members", "mode": "end"}},
    "fixed": {"b": {"members": {"mode": "end"}}}},
  "join_both": {"form",
    "entities": {"team": {"concept": "Team", "is": "existing"}, "who": {"concept": "Person", "is": "new"}},
    "given": {"also": {"entity": "team", "property": "members", "mode": "add"}},
    "fixed": {"team": {"members": {"mode": "add", "value": {"entity": "who"}}}}}"#;

/// What the kind fixes of a property with many values, as a reference or
/// with no value, it may have recorded, beside a part of the same property.
#[test]
fn a_member_the_kind_adds_or_ends_is_of_its_call() {
    let Some(mut w) = world("fixed", "demo/team", with_kinds(FIXED)) else {
        return;
    };
    let person = |of| row(of, "type", w.is("Person"));
    let joins = |team, of| row(team, "members", to(of));
    w.began = vec![
        row("t1", "type", w.is("Team")),
        row("t2", "type", w.is("Team")),
        person("ana"),
        person("budi"),
        joins("t1", "budi"),
        joins("t2", "ana"),
    ];
    let lent = [joins("t1", "ana"), joins("t2", "budi")];
    assert_eq!(w.told("lend", None, &lent), None);
    let leaves = |team, of| row(team, "members", None).touches(FactKind::Ending, of);
    let cleared = [leaves("t1", 4), leaves("t2", 5)];
    assert_eq!(w.told("clear", None, &cleared), None);
    // In whichever order they are written.
    for first in ["new", "ana"] {
        let then = if first == "new" { "ana" } else { "new" };
        let both = [
            row("new", "type", w.is("Person")),
            joins("t1", first),
            joins("t1", then),
        ];
        assert_eq!(w.told("join_both", None, &both), None, "{first} first");
    }
}

const ORDERS: &str = r#"
  "two_orders": {"form",
    "entities": {"one": {"concept": "SalesOrder", "is": "existing"}, "other": {"concept": "SalesOrder", "is": "existing"},
                 "a": {"concept": "OrderLine", "is": "new", "repeats": true},
                 "b": {"concept": "OrderLine", "is": "new", "repeats": true}},
    "given": {"ai": {"entity": "a", "property": "item"}, "bi": {"entity": "b", "property": "item"},
              "aq": {"entity": "a", "property": "quantity"}, "bq": {"entity": "b", "property": "quantity"}},
    "fixed": {"a": {"order": {"value": {"entity": "one"}}}, "b": {"order": {"value": {"entity": "other"}}}}}"#;

/// Lines told apart by the order they name alone: what one names is known of
/// the next.
#[test]
fn a_line_is_of_the_order_it_names() {
    let Some(mut w) = world("orders", "demo/sales", with_kinds(ORDERS)) else {
        return;
    };
    w.began = vec![
        row("tent", "type", w.is("Item")),
        row("o1", "type", w.is("SalesOrder")),
        row("o2", "type", w.is("SalesOrder")),
        row("o3", "type", w.is("SalesOrder")),
    ];
    let lines = |n: usize, orders: &[&str]| -> Vec<Row> {
        let of = (0..n).flat_map(|n| {
            let line = &*Box::leak(format!("line {n}").into_boxed_str());
            vec![
                row(line, "type", w.is("OrderLine")),
                row(line, "order", to(orders[n % orders.len()])),
                row(line, "item", to("tent")),
                row(line, "quantity", Some(number("2", None))),
            ]
        });
        of.collect()
    };
    let told = |n, orders: &[&str]| w.told("two_orders", None, &lines(n, orders));
    assert_eq!(told(40, &["o1", "o2"]), None);
    assert_eq!(told(40, &["o2"]), None);
    // Of a third there is none, however many lines.
    let three = told(40, &["o1", "o2", "o3"]);
    assert_eq!(three, Some("order".into()));
}

const LEAVE: &str = r#"
  "leave": {"form",
    "entities": {"team": {"concept": "Team", "is": "existing"}, "who": {"concept": "Person", "is": "existing"}},
    "fixed": {"team": {"members": {"mode": "end", "value": {"entity": "who"}}}}},
  "strike": {"form",
    "entities": {"team": {"concept": "Team", "is": "existing"}, "who": {"concept": "Person", "is": "existing"}},
    "fixed": {"team": {"members": {"mode": "retract", "value": {"entity": "who"}}}}},
  "promote": {"form",
    "entities": {"team": {"concept": "Team", "is": "existing"}, "who": {"concept": "Person", "is": "existing"}},
    "given": {"also": {"entity": "team", "property": "members", "mode": "add"}},
    "fixed": {"team": {"members": {"mode": "add", "value": {"entity": "who"}}, "lead": {"value": {"entity": "who"}}}}}"#;

/// Of an ending or a retraction, who it names is the value it touches.
#[test]
fn one_that_leaves_is_the_one_whose_fact_ends() {
    use FactKind::{Ending, Retraction};
    let Some(mut w) = world("leave", "demo/team", with_kinds(LEAVE)) else {
        return;
    };
    let person = |of| row(of, "type", w.is("Person"));
    w.began = vec![
        row("team", "type", w.is("Team")),
        person("ana"),
        person("budi"),
        row("team", "members", to("ana")),
        row("team", "members", to("budi")),
    ];
    let member = |n| row("team", "members", None).touches(Ending, n);
    let told = |kind: &str, rows: &[Row]| w.told(kind, Some("a test"), rows);
    assert_eq!(told("leave", &[member(3)]), None);
    assert_eq!(told("leave", &[member(4)]), None);
    // One leaves, in one call.
    let two = told("leave", &[member(3), member(4)]);
    assert_eq!(two, Some("members".into()));
    let struck = row("team", "members", None).touches(Retraction, 3);
    assert_eq!(told("strike", &[struck.from(BEGAN)]), None);
}

/// One adds `who`, and by its part another: which of the two `who` is, the
/// lead says, wherever it is written.
#[test]
fn the_order_facts_are_written_in_says_nothing() {
    let Some(mut w) = world("order-of-facts", "demo/team", with_kinds(LEAVE)) else {
        return;
    };
    let person = |of| row(of, "type", w.is("Person"));
    w.began = vec![
        row("team", "type", w.is("Team")),
        person("ana"),
        person("budi"),
        person("citra"),
    ];
    let joins = |of| row("team", "members", to(of));
    let lead = || row("team", "lead", to("budi"));
    let (a, b) = (joins("ana"), joins("budi"));
    for rows in [
        [a.clone(), b.clone(), lead()],
        [a.clone(), lead(), b.clone()],
        [b.clone(), a.clone(), lead()],
        [b.clone(), lead(), a.clone()],
        [lead(), a.clone(), b.clone()],
        [lead(), b.clone(), a.clone()],
    ] {
        assert_eq!(w.told("promote", None, &rows), None);
    }
    // Two beside the one who leads: the part gives one.
    let three = [a, joins("citra"), lead()];
    assert_eq!(w.told("promote", None, &three), Some("members".into()));
}
