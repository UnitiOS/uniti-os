//! **An agent proposes, its person approves, and it is recorded** (F-11,
//! F-61, F-62), on the birth package: Claude works for Sari, an
//! administrator, and for Rina, a member.

#[allow(dead_code)]
mod nusantara;
mod package;

use kernel::{Action, Fact, FactKind, Id, Time, Value, door_2, door_6 as stream, door_9, door_13};
use reactions_and_clock::door_1 as the_clock;
use read_gate::door_6::{self, How, Leaves, Put};
use shared::json::Json;
use write_gate::door_1::{
    After, By, Call, Content, Given, One, Part, Proposes, Sent, identifier, submit,
};
use write_gate::door_2 as results;
use write_gate::door_3::{self, Waiting};
use write_gate::{Answer, Fault, Recorded, Source};

use nusantara::{EMAIL, NAME, NINE, Nusantara, PERSON};
use package::text;

const TYPE: &str = "standard/type";
const ALLOW: &str = "uniti-base/system/allow_client";
const APPROVE: &str = "uniti-base/approvals/approve";
const CARRIED_OUT: &str = "uniti-base/approvals/carried_out";
const HOUR: i64 = 60 * 60;

fn of(id: Option<&Id>, given: Vec<(&str, Part)>) -> One {
    One {
        id: id.cloned(),
        given: given.into_iter().map(|(k, v)| (k.to_owned(), v)).collect(),
        ..One::default()
    }
}

fn call(kind: &str, entities: Vec<(&str, One)>) -> Call {
    let entities = entities
        .into_iter()
        .map(|(k, one)| (k.to_owned(), vec![one]));
    Call {
        kind: kind.to_owned(),
        valid: None,
        entities: entities.collect(),
    }
}

fn record(name: &str) -> Call {
    let given = vec![("name", Part::Value(text(name)))];
    call(
        "uniti-base/system/record_person",
        vec![("person", of(None, given))],
    )
}

fn proposes(call: Call) -> Content {
    Content::Propose(Box::new(Proposes {
        call,
        name: Some("As you asked".into()),
        reason: Some("asked in the chat".into()),
        ..Proposes::default()
    }))
}

fn unmark(package: &mut [String]) {
    let it = |d: &&mut String| d.contains("\"module\": \"uniti-base/system\"");
    let system = package.iter_mut().find(it).expect("System");
    let marked = "\"personal\": true";
    assert!(system.contains(marked));
    *system = system.replace(marked, "\"personal\": false");
}

/// Claude, allowed by Sari for eight hours, and by Rina.
struct Work {
    n: Nusantara,
    sari: Id,
    rina: Id,
    client: Id,
    claude: Id,
    for_sari: Id,
    for_rina: Id,
}

impl Work {
    fn begun(name: &str) -> Option<Work> {
        Work::begun_with(name, |_| ())
    }

    /// Where a name and an e-mail are not marked as personal, so that an agent
    /// may propose a change of them (F-71): for what is the same of any
    /// value it may change.
    fn unmarked(name: &str) -> Option<Work> {
        Work::begun_with(name, |package| unmark(package))
    }

    fn begun_with(name: &str, change: impl Fn(&mut Vec<String>)) -> Option<Work> {
        let mut n = Nusantara::born_with(name, change)?;
        let sari = n.born.founder.clone();
        let rina = n.person("Rina", "rina@nusantara.example");
        n.role("add_member", &rina);
        let mut w = Work {
            client: sari.clone(),
            claude: sari.clone(),
            for_sari: sari.clone(),
            for_rina: sari.clone(),
            n,
            sari: sari.clone(),
            rina: rina.clone(),
        };
        let (client, agent, task) = w.allows(&sari, "Claude", None);
        (w.client, w.claude, w.for_sari) = (client.clone(), agent.clone(), task);
        w.for_rina = w.allows(&rina, "Claude", Some((&client, &agent))).2;
        Some(w)
    }

    /// A client allowed for eight hours, a new one or one known: it, its
    /// agent, and the task.
    fn allows(&mut self, who: &Id, name: &str, known: Option<(&Id, &Id)>) -> (Id, Id, Id) {
        let until = shared::written::write_instant(NINE + 8 * HOUR, 7 * HOUR).expect("an instant");
        let task = of(
            None,
            vec![("lives_until", Part::Value(Value::Instant(until)))],
        );
        let named = |part: &'static str| (part, Part::Value(text(name)));
        let address = Part::Value(text(&format!("https://{name}.example")));
        let (client, agent) = match known {
            Some((client, agent)) => (of(Some(client), vec![]), of(Some(agent), vec![])),
            None => {
                let given = vec![named("client_name"), ("identifier", address)];
                let mut both = (of(None, given), of(None, vec![named("agent_name")]));
                (both.0.new, both.1.new) = (true, true);
                both
            }
        };
        let parts = vec![("client", client), ("agent", agent), ("task", task)];
        let allowing = Content::Call(call(ALLOW, parts));
        let done = self.recorded(who, None, &By::Identity, allowing);
        let new = |role: &str| {
            let of = done.new.iter().find(|(name, _)| name == role);
            of.map(|(_, id)| id.clone())
        };
        let task = new("task").expect("a task");
        match known {
            Some((client, agent)) => (client.clone(), agent.clone(), task),
            None => (
                new("client").expect("made"),
                new("agent").expect("made"),
                task,
            ),
        }
    }

    fn sent(&self, actor: &Id, task: Option<&Id>, content: Content) -> Sent {
        Sent {
            actor: actor.clone(),
            task: task.cloned(),
            approver: None,
            source: "test".into(),
            request_key: self.n.key.clone(),
            name: None,
            reason: None,
            confidence: None,
            authority: None,
            attachments: Vec::new(),
            content,
        }
    }

    fn submit(&mut self, by: &By, sent: Sent) -> Answer {
        self.n.now += 60;
        let clock = the_clock::set(self.n.now);
        let n = &mut self.n;
        let (sent, after) = ([sent], After::Stop);
        let mut told = submit(&mut n.kernel, n.graph, &n.sets, &clock, by, &sent, after);
        told.pop().expect("one answer")
    }

    fn send(&mut self, actor: &Id, task: Option<&Id>, by: &By, content: Content) -> Answer {
        let sent = self.sent(actor, task, content);
        self.submit(by, sent)
    }

    fn recorded(&mut self, actor: &Id, task: Option<&Id>, by: &By, content: Content) -> Recorded {
        match self.send(actor, task, by, content) {
            Answer::Recorded(r) => r,
            other => panic!("{other:?}"),
        }
    }

    /// Claude proposes for Sari.
    fn proposes(&mut self, call: Call) -> Id {
        let (claude, task) = (self.claude.clone(), self.for_sari.clone());
        let done = self.recorded(&claude, Some(&task), &By::Doors, proposes(call));
        assert_eq!(done.new.len(), 1, "the proposal alone is there");
        assert!(done.carried_out.is_none());
        done.new[0].1.clone()
    }

    fn refused(&mut self, task: &Id, content: Content) -> Vec<String> {
        let claude = self.claude.clone();
        let before = door_13::state(&self.n.kernel).last;
        let answer = self.send(&claude, Some(task), &By::Doors, content);
        assert_eq!(door_13::state(&self.n.kernel).last, before);
        by(&answer)
    }

    fn approve(&mut self, who: &Id, proposal: &Id, by: &By) -> Answer {
        let given = vec![("confirmation", Part::Value(text("sha256:1")))];
        let parts = vec![
            ("approval", of(None, given)),
            ("proposal", of(Some(proposal), vec![])),
        ];
        self.send(who, None, by, Content::Call(call(APPROVE, parts)))
    }

    /// What waits of a proposal for this person, as it stands when the next
    /// is sent; nothing is recorded by asking.
    fn waits(&self, proposal: &Id, who: &Id) -> Option<Waiting> {
        let clock = the_clock::set(self.n.now + 60);
        let n = &self.n;
        let before = door_13::state(&n.kernel).last;
        let asked = door_3::proposal(&n.kernel, n.graph, &n.sets, &clock, (proposal, who));
        assert_eq!(door_13::state(&n.kernel).last, before);
        asked.expect("checked")
    }

    /// What became of the action approved: the same as "check only" said of
    /// it just before, reason by reason.
    fn approved(&mut self, proposal: &Id) -> Answer {
        let sari = self.sari.clone();
        let before = self.waits(proposal, &sari).expect("it waits for her");
        let answer = match self.approve(&sari, proposal, &By::Identity) {
            Answer::Recorded(r) => *r.carried_out.expect("an outcome of its own"),
            other => panic!("{other:?}"),
        };
        match (&before.refused, &answer) {
            (None, Answer::Recorded(_)) => {}
            (Some(said), Answer::Rejected(is)) => assert_eq!(said.reasons, is.reasons),
            other => panic!("{other:?}"),
        }
        if let Answer::Recorded(done) = &answer {
            assert_eq!(before.warnings, done.warnings, "told beforehand");
        }
        assert_eq!(self.waits(proposal, &sari), None, "approved once");
        answer
    }

    /// The page on which this person approves it.
    fn page(&self, proposal: &Id, who: &Id) -> Option<door_6::Proposal> {
        let waits = self.waits(proposal, &self.sari).expect("it waits for Sari");
        let n = &self.n;
        let clock = the_clock::set(n.now + 60);
        let mut releases = read_gate::start::releases(&n.kernel).expect("the record");
        let asked = door_6::Asked {
            reader: who,
            on_behalf: door_6::OnBehalf::Themselves,
            now: None,
            t: None,
            r: None,
        };
        let (at, from) = ((&n.kernel, n.graph), (&n.sets, &clock));
        let of = (&waits.action, proposal);
        door_6::proposal(at, from, &mut releases, &asked, of).expect("read")
    }

    fn holds(&self, entity: &Id, property: &str) -> Vec<Value> {
        let at = shared::written::write_instant(self.n.now, 0).expect("an instant");
        let ask = door_2::Ask {
            entity: entity.clone(),
            property: property.to_owned(),
            t: Time::parse(&at).expect("a time"),
            r: kernel::AsOf::Position(door_13::state(&self.n.kernel).last),
        };
        let held = door_2::holds(&self.n.kernel, &[ask], None).expect("read");
        held.into_iter()
            .flatten()
            .filter_map(|h| h.fact.value)
            .collect()
    }

    fn all(&self) -> Vec<Action> {
        let all = stream::changes(&self.n.kernel, 1, 1000).expect("the journal");
        all.into_iter().map(|(_, a)| a).collect()
    }

    /// The chain broken before its last record, and the kernel opened again:
    /// writing closes. `lost`: the indexes too, which a broken chain never
    /// makes again.
    fn breaks(&mut self, lost: bool) {
        let folder = door_13::state(&self.n.kernel).folder;
        let away = door_9::birth(&self.n.at.join("away"), door_9::Kind::Main, "+00:00");
        drop(std::mem::replace(
            &mut self.n.kernel,
            away.expect("a kernel"),
        ));
        let segment = folder.join("journal/000000000001.journal");
        let whole = std::fs::read_to_string(&segment).expect("the journal");
        let mut lines: Vec<String> = whole.split_inclusive('\n').map(str::to_owned).collect();
        let before_last = lines.len() - 2;
        let changed = lines[before_last].replace("\"source\":\"test\"", "\"source\":\"text\"");
        assert_ne!(changed, lines[before_last]);
        lines[before_last] = changed;
        std::fs::write(&segment, lines.concat()).expect("written");
        for file in ["index.sqlite", "index.sqlite-wal", "index.sqlite-shm"] {
            if lost && folder.join(file).exists() {
                std::fs::remove_file(folder.join(file)).expect("lost");
            }
        }
        self.n.kernel = free(|| kernel::start::open(&folder));
        assert!(door_13::state(&self.n.kernel).writing_closed.is_some());
    }

    /// The indexes take no fact any more; the journal goes on.
    fn indexes_refuse(&self) {
        let code = "import sqlite3, sys\nc = sqlite3.connect(sys.argv[1])\n\
            c.execute(\"CREATE TRIGGER refuses BEFORE INSERT ON indexed_fact \
            BEGIN SELECT RAISE(ABORT, 'refused'); END\")\nc.commit()";
        let index = door_13::state(&self.n.kernel).folder.join("index.sqlite");
        let mut python = std::process::Command::new("python3");
        let ran = python.args(["-I", "-c", code]).arg(index).status();
        assert!(ran.expect("python3").success());
    }

    fn end(self) {
        let _ = std::fs::remove_dir_all(&self.n.at);
    }
}

/// Opened once it is free: a program another test starts just then holds, for a
/// moment until it has begun, every file open here, a kernel's lock among them.
fn free(open: impl Fn() -> Result<kernel::Kernel, kernel::Error>) -> kernel::Kernel {
    for _ in 0..100 {
        match open() {
            Err(kernel::Error::InUse) => {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            other => return other.expect("open"),
        }
    }
    panic!("the kernel was never let go");
}

/// What refused, in order; one that fails at several times, once.
fn by(answer: &Answer) -> Vec<String> {
    let Answer::Rejected(r) = answer else {
        panic!("{answer:?}")
    };
    let name = |by: &Source| match by {
        Source::Constraint { address, .. } => address.rsplit('/').next().unwrap_or("").to_owned(),
        Source::Rule(rule) => rule.clone(),
        Source::Code(code) => code.word().to_owned(),
    };
    let mut out: Vec<String> = r.reasons.iter().map(|r| name(&r.by)).collect();
    out.dedup();
    out
}

#[test]
fn it_is_recorded_exactly_as_proposed_once_approved() {
    let Some(mut w) = Work::begun("proposed") else {
        return;
    };
    let proposal = w.proposes(record("Budi"));
    let proposing = w.all().pop().expect("it");
    let kept = proposing.proposed.clone().expect("what it proposes");
    // It waits, and nothing of it is true.
    let budi = kept.facts[0].entity.clone();
    assert!(w.holds(&budi, TYPE).is_empty());
    assert!(w.holds(&budi, NAME).is_empty());
    // Who proposes says for whom, and by what they were allowed to.
    assert_eq!(proposing.actor, w.claude);
    assert_eq!(proposing.on_behalf_of.as_ref(), Some(&w.sari));
    assert_eq!(proposing.approver.as_ref(), Some(&w.sari));
    assert_eq!(proposing.task.as_ref(), Some(&w.for_sari));

    // Approved long after its task has ended (D-95, point 7).
    w.n.now += 20 * HOUR;
    let Answer::Recorded(done) = w.approved(&proposal) else {
        panic!("not recorded")
    };
    assert_eq!(done.new, [(PERSON.to_owned(), budi.clone())]);
    assert_eq!(w.holds(&budi, NAME), [text("Budi")]);
    assert_eq!(w.holds(&proposal, CARRIED_OUT), [Value::YesNo(true)]);
    let all = w.all();
    let [.., approving, action] = &all[..] else {
        panic!()
    };
    assert_eq!(approving.kind.as_deref(), Some(APPROVE));
    assert_eq!(approving.actor, w.sari);
    assert_eq!(action.actor, w.claude);
    assert_eq!(action.on_behalf_of.as_ref(), Some(&w.sari));
    assert_eq!(action.approver.as_ref(), Some(&w.sari));
    assert_eq!(action.task.as_ref(), Some(&w.for_sari));
    assert_eq!(action.kind.as_deref(), Some(kept.kind.as_str()));
    assert_eq!((&action.name, &action.reason), (&kept.name, &kept.reason));
    let approval = approving.facts.iter().find(|f| f.property == TYPE);
    let approval = approval.map(|f| f.entity.as_str().to_owned());
    assert_eq!(action.approval, approval);
    // The same facts with the times they were proposed for, under
    // identifiers of their own.
    let (last, copied) = action.facts.split_last().expect("facts");
    assert_eq!(last.property, CARRIED_OUT);
    assert_eq!(copied.len(), kept.facts.len());
    for (a, b) in copied.iter().zip(&kept.facts) {
        assert_ne!(a.id, b.id);
        let said = |f: &kernel::Fact| {
            let of = (f.entity.clone(), f.property.clone(), f.value.clone());
            (of, f.valid.clone(), f.kind, f.target.clone())
        };
        assert_eq!(said(a), said(b));
    }

    // Approved again, nothing is recorded again (F-11, example 2).
    let (sari, before) = (w.sari.clone(), w.all().len());
    let again = w.approve(&sari, &proposal, &By::Identity);
    assert_eq!(by(&again), ["approved_once"]);
    assert_eq!(w.all().len(), before);
    w.end();
}

#[test]
fn nothing_but_a_proposal_is_an_agents() {
    let Some(mut w) = Work::begun("agents") else {
        return;
    };
    let (task, claude, sari) = (w.for_sari.clone(), w.claude.clone(), w.sari.clone());
    let direct = Content::Call(record("Budi"));
    assert_eq!(w.refused(&task, direct), ["proposal_only"]);
    let facts = vec![Given::statement(&sari, NAME, text("Another"))];
    assert_eq!(
        w.refused(&task, Content::Facts(facts)),
        ["no_right_add_facts"]
    );

    // An approval, by its door or proposed (F-11, example 3).
    let proposal = w.proposes(record("Budi"));
    let given = vec![("confirmation", Part::Value(text("sha256:1")))];
    let parts = vec![
        ("approval", of(None, given)),
        ("proposal", of(Some(&proposal), vec![])),
    ];
    let approve = call(APPROVE, parts);
    let sent = Content::Call(approve.clone());
    assert_eq!(w.refused(&task, sent), ["approval_through_agent_door"]);
    assert_eq!(w.refused(&task, proposes(approve)), ["not_confirmed"]);
    // By its person, but not on the system's own page.
    let answer = w.approve(&sari, &proposal, &By::Doors);
    assert_eq!(by(&answer), ["not_confirmed"]);
    // By another, on it.
    let rina = w.rina.clone();
    let answer = w.approve(&rina, &proposal, &By::Identity);
    assert_eq!(by(&answer), ["approved_by_its_approver"]);

    // A proposal of a proposal, the founding, a file, another approver.
    for kind in [
        "uniti-base/approvals/propose",
        "uniti-base/permissions/found",
    ] {
        let refused = w.refused(&task, proposes(call(kind, vec![])));
        assert_eq!(refused, ["action_not_fitting_kind"], "{kind}");
    }
    let unknown = proposes(call("demo/none/of_it", vec![]));
    assert_eq!(w.refused(&task, unknown), ["unknown_action_kind"]);
    let other = Content::Propose(Box::new(Proposes {
        call: record("Budi"),
        approver: Some(rina.clone()),
        ..Proposes::default()
    }));
    assert_eq!(w.refused(&task, other), ["action_not_fitting_kind"]);
    for (approver, confidence, authority) in [
        (Some(rina.clone()), None, None),
        (None, Some("high"), None),
        (None, None, Some("the chat")),
    ] {
        let sent = Sent {
            approver,
            confidence: confidence.map(str::to_owned),
            authority: authority.map(str::to_owned),
            ..w.sent(&claude, Some(&task), proposes(record("Budi")))
        };
        let answer = w.submit(&By::Doors, sent);
        assert_eq!(by(&answer), ["action_not_fitting_kind"]);
    }
    let file = format!("sha256:{}", "0".repeat(64));
    let with_file = Content::Propose(Box::new(Proposes {
        call: record("Budi"),
        attachments: vec![kernel::Fingerprint::parse(&file).expect("a fingerprint")],
        ..Proposes::default()
    }));
    assert_eq!(w.refused(&task, with_file), ["action_not_fitting_kind"]);

    // A task that is another agent's, one that is none, no task, one ended.
    let (_, _, others) = w.allows(&sari, "Another", None);
    assert_eq!(w.refused(&others, proposes(record("Budi"))), ["task_life"]);
    let nobody = w.sari.clone();
    assert_eq!(w.refused(&nobody, proposes(record("Budi"))), ["task_life"]);
    let answer = w.send(&claude, None, &By::Doors, proposes(record("Budi")));
    assert_eq!(by(&answer), ["task_life"]);
    w.n.now = NINE + 8 * HOUR - 61;
    let _ = w.proposes(record("Eko"));
    w.n.now = NINE + 8 * HOUR - 60;
    assert_eq!(w.refused(&task, proposes(record("Budi"))), ["task_life"]);

    // A person proposes nothing yet, and has no task.
    let answer = w.send(&sari, None, &By::Doors, proposes(record("Budi")));
    assert_eq!(by(&answer), ["action_not_fitting_kind"]);
    let answer = w.send(&sari, Some(&task), &By::Doors, Content::Call(record("B")));
    assert!(matches!(answer, Answer::Door(_)), "{answer:?}");
    w.end();
}

#[test]
fn an_agent_may_what_its_person_may_and_no_more() {
    let Some(mut w) = Work::begun("rights") else {
        return;
    };
    // Rina is no administrator: refused when proposed, and nothing waits
    // (F-11, example 4).
    let (for_rina, for_sari) = (w.for_rina.clone(), w.for_sari.clone());
    let refused = w.refused(&for_rina, proposes(record("Budi")));
    assert_eq!(refused, ["who_records_people"]);
    let sari = w.sari.clone();
    let email = |value: &str| {
        let part = Part::Of(EMAIL.to_owned(), Some(text(value)));
        let one = of(Some(&sari), vec![("value", part)]);
        call("uniti-base/system/retract_value", vec![("subject", one)])
    };
    // Whether the guess is right or wrong, the same.
    for guess in ["sari@nusantara.example", "wrong@nusantara.example"] {
        let refused = w.refused(&for_rina, proposes(email(guess)));
        assert_eq!(refused, ["no_right_repair"], "{guess}");
    }

    // A customer's contact is there for Sari, not for Rina; to Rina's agent
    // the same as one who does not exist (D-207).
    let joko = w.n.person("Joko", "joko@else.example");
    let nobody = Id::parse("11111111-1111-4111-8111-111111111111").expect("an identifier");
    let renamed = |who: &Id| {
        let given = vec![("name", Part::Value(text("Another")))];
        let one = of(Some(who), given);
        proposes(call(
            "uniti-base/system/change_person",
            vec![("person", one)],
        ))
    };
    let claude = w.claude.clone();
    let told: Vec<_> = [&joko, &nobody]
        .into_iter()
        .map(|who| {
            let answer = w.send(&claude, Some(&for_rina), &By::Doors, renamed(who));
            let Answer::Rejected(r) = answer else {
                panic!("{answer:?}")
            };
            let [reason] = &r.reasons[..] else { panic!() };
            assert_eq!(reason.entity.as_ref(), Some(who));
            (reason.by.clone(), reason.message.clone(), reason.stage)
        })
        .collect();
    assert_eq!(told[0], told[1]);
    assert_eq!(told[0].0, Source::Code(write_gate::Code::NotThere));
    // Naming it once more as something new hides nothing: by a part the kind
    // does not have, by the same one, or by one it creates.
    let mut new = of(Some(&joko), vec![]);
    new.new = true;
    let given = vec![("name", Part::Value(text("Another")))];
    let twice = |part: &str| {
        let mut call = call(
            "uniti-base/system/change_person",
            vec![("person", of(Some(&joko), given.clone()))],
        );
        let ones = call.entities.entry(part.to_owned()).or_default();
        ones.push(new.clone());
        proposes(call)
    };
    assert_eq!(w.refused(&for_rina, twice("zzz")), ["not_there"]);
    let counted = w.refused(&for_rina, twice("person"));
    assert_eq!(counted, ["action_not_fitting_kind"]);
    let alone = proposes(call(
        "uniti-base/system/change_person",
        vec![("person", new.clone())],
    ));
    assert_eq!(w.refused(&for_rina, alone), ["not_there"]);
    // Nor does one referred to hide as the new one it is said of: Joko, whom
    // Rina may not see, against one who is nobody and may be made.
    let within = |who: &Id| {
        let mut one = of(Some(who), vec![("name", Part::Value(text("Another")))]);
        one.within = Some(who.clone());
        proposes(call(
            "uniti-base/system/record_person",
            vec![("person", one)],
        ))
    };
    assert_eq!(w.refused(&for_rina, within(&joko)), ["not_there"]);
    assert_ne!(w.refused(&for_rina, within(&nobody)), ["not_there"]);
    // Referred to, as much as spoken of.
    let organisation = w.n.born.organisation.clone();
    let parts = vec![
        ("organisation", of(Some(&organisation), vec![])),
        ("person", of(Some(&nobody), vec![])),
    ];
    let member = proposes(call("uniti-base/permissions/add_member", parts));
    assert_eq!(w.refused(&for_sari, member), ["not_there"]);
    // Sari may see Joko, and change him; an agent in a chat may not (F-71).
    assert_eq!(w.refused(&for_sari, renamed(&joko)), ["closed"]);
    w.end();
}

/// However many are given where one is asked, one reason: none of them is
/// looked at, or each would be told as lacking its name, not there, or
/// closed. The same of a value given many times, and of more than an action
/// holds, whatever they are.
#[test]
fn too_many_are_refused_by_their_number_before_any_is_looked_at() {
    let Some(mut w) = Work::begun("many") else {
        return;
    };
    let (sari, claude, task) = (w.sari.clone(), w.claude.clone(), w.for_sari.clone());
    let both = |w: &mut Work, call: Call| {
        let own = w.send(&sari, None, &By::Doors, Content::Call(call.clone()));
        let proposed = w.send(&claude, Some(&task), &By::Doors, proposes(call));
        [own, proposed].map(|answer| {
            let Answer::Rejected(r) = answer else {
                panic!("{answer:?}")
            };
            assert!(r.new.is_empty(), "none is given an identifier");
            let [reason] = &r.reasons[..] else {
                panic!("{} reasons", r.reasons.len())
            };
            let code = write_gate::Code::ActionNotFittingKind;
            assert_eq!((&reason.by, reason.stage), (&Source::Code(code), 3));
            (
                reason.part.clone().expect("a part"),
                reason.message["en"].clone(),
            )
        })
    };
    let nobody = |n: usize| Id::parse(&format!("11111111-1111-4111-8111-{n:012x}"));
    let many = |kind: &str, role: &str, n: usize, of: &dyn Fn(usize) -> One| {
        let mut call = call(kind, vec![]);
        let ones = (0..n).map(of).collect();
        call.entities.insert(role.to_owned(), ones);
        call
    };
    let empty = |_: usize| One::default();
    let there_not = |n: usize| of(nobody(n).as_ref(), vec![("name", Part::Value(text("A")))]);
    let (record, change) = (
        "uniti-base/system/record_person",
        "uniti-base/system/change_person",
    );
    for n in [2, 30, 50_000] {
        let said = ("person".to_owned(), format!("given {n} times, not once"));
        let all = [
            both(&mut w, many(record, "person", n, &empty)),
            both(&mut w, many(change, "person", n, &there_not)),
        ];
        assert_eq!(all, [[said.clone(), said.clone()], [said.clone(), said]]);

        // One value asked, and a list given, of someone closed to an agent.
        let list = Part::List((0..n).map(|n| text(&format!("{n}"))).collect());
        let listed = call(
            change,
            vec![("person", of(Some(&sari), vec![("name", list)]))],
        );
        let said = ("name".to_owned(), "not given as this part is".to_owned());
        assert_eq!(both(&mut w, listed), [said.clone(), said]);
    }
    // More than an action holds: of a name the kind does not have, of many
    // such names, and of a kind there is not.
    let mut names = call(record, vec![]);
    names.entities = (0..10_001).map(|n| (format!("p{n}"), Vec::new())).collect();
    for (call, part) in [
        (many(record, "zzz", 10_001, &there_not), record),
        (names, record),
        (many("zzz", "zzz", 10_001, &empty), "zzz"),
    ] {
        let [own, proposed] = both(&mut w, call);
        assert_eq!((own.0.as_str(), &own), (part, &proposed));
        assert!(own.1.ends_with("holds at most 10000 facts"), "{}", own.1);
    }
    w.end();
}

/// F-71: what is closed to an agent, or to its person, it proposes no change
/// of; and what it is told, and what is kept, are the same whatever it named.
#[test]
fn a_guess_at_what_is_closed_is_told_nothing() {
    let Some(mut w) = Work::begun("guesses") else {
        return;
    };
    let (sari, claude) = (w.sari.clone(), w.claude.clone());
    let (for_sari, for_rina) = (w.for_sari.clone(), w.for_rina.clone());
    let joko = w.n.person("Joko", "joko@else.example");
    let done = w.recorded(&sari, None, &By::Doors, Content::Call(record("Dewi")));
    let dewi = done.new[0].1.clone();
    const RIGHT: &str = "joko@else.example";
    const WRONG: &str = "wrong@else.example";

    // All that is told but of whom, and when.
    let told = |w: &mut Work, task: &Id, call: Call| {
        let answer = w.send(&claude, Some(task), &By::Doors, proposes(call));
        let Answer::Rejected(r) = answer else {
            panic!("{answer:?}")
        };
        assert!(r.new.is_empty() && r.warnings.is_empty());
        let [reason] = &r.reasons[..] else {
            panic!("{:?}", r.reasons)
        };
        assert_eq!(reason.by, Source::Code(write_gate::Code::Closed));
        assert_eq!((reason.stage, &reason.not_computable), (3, &None));
        (reason.part.clone(), reason.message.clone())
    };
    let named = |kind: &str, who: &Id, property: &str, value: Option<&str>| {
        let part = Part::Of(property.to_owned(), value.map(text));
        let one = of(Some(who), vec![("value", part)]);
        call(&format!("uniti-base/system/{kind}"), vec![("subject", one)])
    };
    for kind in ["retract_value", "correct_value"] {
        let cases = [
            // Right, wrong, none named; none recorded; of no card, or not
            // written as an address; and what an entity is.
            (&joko, EMAIL, Some(RIGHT)),
            (&joko, EMAIL, Some(WRONG)),
            (&joko, EMAIL, None),
            (&dewi, EMAIL, Some(RIGHT)),
            (&dewi, EMAIL, None),
            (&joko, "uniti-base/system/e_mail", Some(RIGHT)),
            (&joko, "\u{202e} ", Some(RIGHT)),
            (&joko, TYPE, Some(PERSON)),
        ];
        let all = cases.map(|(who, property, value)| {
            told(&mut w, &for_sari, named(kind, who, property, value))
        });
        assert!(all.iter().all(|one| *one == all[0]), "{all:?}");
        // At another time as now.
        let mut before = named(kind, &joko, EMAIL, Some(RIGHT));
        before.valid = Time::parse("2026-12-01");
        assert_eq!(told(&mut w, &for_sari, before), all[0]);
    }

    // By the part of a kind that names its property itself, whatever is said
    // beside it: as a new one, or as the value of a property.
    let changes = |one: One| call("uniti-base/system/change_person", vec![("person", one)]);
    let email = |part: Part| of(Some(&joko), vec![("email", part)]);
    let as_new = |value: &str| {
        let mut one = email(Part::Value(text(value)));
        one.new = true;
        one
    };
    let list = |value: &str| email(Part::List(vec![text(value), text("another")]));
    let of_another = |value: &str| email(Part::Of(NAME.to_owned(), Some(text(value))));
    let ways: [&dyn Fn(&str) -> One; 3] = [
        &|value| email(Part::Value(text(value))),
        &as_new,
        &of_another,
    ];
    let first = told(&mut w, &for_sari, changes(email(Part::Value(text(RIGHT)))));
    for way in ways {
        for value in [RIGHT, WRONG] {
            assert_eq!(told(&mut w, &for_sari, changes(way(value))), first);
        }
        // Closed to Rina herself, who may see that Sari is there.
        for value in ["sari@nusantara.example", WRONG] {
            let mut one = way(value);
            one.id = Some(sari.clone());
            assert_eq!(told(&mut w, &for_rina, changes(one)), first);
        }
    }

    // A list where one value is asked is refused as that, before.
    let misfit = |w: &mut Work, one: One| {
        let answer = w.send(&claude, Some(&for_sari), &By::Doors, proposes(changes(one)));
        let Answer::Rejected(r) = answer else {
            panic!("{answer:?}")
        };
        let code = write_gate::Code::ActionNotFittingKind;
        assert_eq!(r.reasons[0].by, Source::Code(code));
        let of = |r: &write_gate::Reason| (r.part.clone(), r.message.clone(), r.entity.clone());
        r.reasons.iter().map(of).collect::<Vec<_>>()
    };
    assert_eq!(misfit(&mut w, list(RIGHT)), misfit(&mut w, list(WRONG)));

    // What is kept of it holds no value: not even that one was named.
    for (n, value) in [RIGHT, WRONG].into_iter().enumerate() {
        let key = format!("guess-{n}");
        w.n.key = Some(key.clone());
        let mut call = proposes(named("retract_value", &joko, EMAIL, Some(value)));
        if let Content::Propose(of) = &mut call {
            of.reason = None;
        }
        assert_eq!(w.refused(&for_sari, call), ["closed"]);
        let kept = kernel::door_8::by_request_key(&w.n.kernel, &claude, &key);
        let (_, kept) = kept.expect("read").expect("kept");
        let proposed = kept.tried.proposed.as_ref().expect("what it proposed");
        assert!(proposed.facts.is_empty() && kept.tried.facts.is_empty());
        let kept = format!("{kept:?}");
        assert!(!kept.contains(value) && !kept.contains(EMAIL), "{kept}");
    }
    w.n.key = None;

    // One it would make is new, and nothing is asked of it; and what is not
    // closed is changed as before.
    let mut new = record("Budi");
    let ones = new.entities.get_mut("person").expect("a person");
    let given = Part::Value(text("budi@nusantara.example"));
    ones[0].given.insert("email".into(), given);
    w.proposes(new);
    let organisation = w.n.born.organisation.clone();
    w.proposes(call(
        "uniti-base/permissions/add_member",
        vec![
            ("organisation", of(Some(&organisation), vec![])),
            ("person", of(Some(&joko), vec![])),
        ],
    ));
    w.end();
}

#[test]
fn changed_in_between_it_is_refused_and_ended() {
    let Some(mut w) = Work::unmarked("between") else {
        return;
    };
    let (sari, rina) = (w.sari.clone(), w.rina.clone());
    let organisation = w.n.born.organisation.clone();
    let role = |kind: &str| {
        let parts = vec![
            ("organisation", of(Some(&organisation), vec![])),
            ("person", of(Some(&rina), vec![])),
        ];
        call(&format!("uniti-base/permissions/{kind}"), parts)
    };
    // F-11, example 5.
    let proposal = w.proposes(role("appoint_administrator"));
    w.recorded(
        &sari,
        None,
        &By::Doors,
        Content::Call(role("end_membership")),
    );
    let answer = w.approved(&proposal);
    assert_eq!(by(&answer), ["administrators_are_members"]);
    assert!(w.holds(&proposal, CARRIED_OUT).is_empty());
    let last = w.all().pop().expect("the approval");
    assert_eq!(last.kind.as_deref(), Some(APPROVE));
    // Ended: approved once, and never again.
    let again = w.approve(&sari, &proposal, &By::Identity);
    assert_eq!(by(&again), ["approved_once"]);

    // Two proposals of one change: what the second replaces is no more.
    let renamed = |name: &str| {
        let one = of(Some(&rina), vec![("name", Part::Value(text(name)))]);
        call("uniti-base/system/change_person", vec![("person", one)])
    };
    let (first, second) = (w.proposes(renamed("Rina A")), w.proposes(renamed("Rina B")));
    assert!(matches!(w.approved(&first), Answer::Recorded(_)));
    assert_eq!(by(&w.approved(&second)), ["action_not_fitting_kind"]);
    assert_eq!(w.holds(&rina, NAME), [text("Rina A")]);
    // In the other order too; and a value given meanwhile by a person,
    // where there was one and where there was none: what is refused is never
    // told as done.
    let (first, second) = (w.proposes(renamed("Rina X")), w.proposes(renamed("Rina A")));
    assert!(matches!(w.approved(&second), Answer::Recorded(_)));
    assert_eq!(by(&w.approved(&first)), ["action_not_fitting_kind"]);
    let waiting = w.proposes(renamed("Rina X"));
    w.recorded(&sari, None, &By::Doors, Content::Call(renamed("Rina A")));
    assert_eq!(by(&w.approved(&waiting)), ["action_not_fitting_kind"]);
    assert!(w.holds(&waiting, CARRIED_OUT).is_empty());
    let done = w.recorded(&sari, None, &By::Doors, Content::Call(record("Dewi")));
    let dewi = done.new[0].1.clone();
    let reached = |at: &str| {
        let one = of(Some(&dewi), vec![("email", Part::Value(text(at)))]);
        call("uniti-base/system/change_person", vec![("person", one)])
    };
    let waiting = w.proposes(reached("one@else.example"));
    let given = Content::Call(reached("two@else.example"));
    w.recorded(&sari, None, &By::Doors, given);
    assert_eq!(by(&w.approved(&waiting)), ["action_not_fitting_kind"]);
    assert_eq!(w.holds(&dewi, EMAIL), [text("two@else.example")]);
    // Nothing changed: it is recorded.
    let waiting = w.proposes(reached("three@else.example"));
    assert!(matches!(w.approved(&waiting), Answer::Recorded(_)));

    // One role ended twice: the second does nothing, and says so, as it
    // would sent now.
    w.recorded(&sari, None, &By::Doors, Content::Call(role("add_member")));
    let (first, second) = (
        w.proposes(role("end_membership")),
        w.proposes(role("end_membership")),
    );
    assert!(matches!(w.approved(&first), Answer::Recorded(_)));
    assert_eq!(by(&w.approved(&second)), ["action_not_fitting_kind"]);
    assert!(w.holds(&second, CARRIED_OUT).is_empty());
    // In the other order as well, though the first ends it earlier.
    w.recorded(&sari, None, &By::Doors, Content::Call(role("add_member")));
    let (first, second) = (
        w.proposes(role("end_membership")),
        w.proposes(role("end_membership")),
    );
    assert!(matches!(w.approved(&second), Answer::Recorded(_)));
    assert_eq!(by(&w.approved(&first)), ["action_not_fitting_kind"]);
    // Ended by its person meanwhile, and a value replaced before it is
    // corrected or taken back.
    w.recorded(&sari, None, &By::Doors, Content::Call(role("add_member")));
    let ending = w.proposes(role("end_membership"));
    w.recorded(
        &sari,
        None,
        &By::Doors,
        Content::Call(role("end_membership")),
    );
    assert_eq!(by(&w.approved(&ending)), ["action_not_fitting_kind"]);
    let repair = |kind: &str| {
        let part = Part::Of(NAME.to_owned(), Some(text("Rina A")));
        let one = of(Some(&rina), vec![("value", part)]);
        call(&format!("uniti-base/system/{kind}"), vec![("subject", one)])
    };
    let taking_back = w.proposes(repair("retract_value"));
    w.recorded(&sari, None, &By::Doors, Content::Call(renamed("Rina C")));
    assert_eq!(by(&w.approved(&taking_back)), ["action_not_fitting_kind"]);
    assert_eq!(w.holds(&rina, NAME), [text("Rina C")]);
    // A role planned ahead is withdrawn by a proposal as directly (F-64);
    // one that begins while the proposal waits is not (F-29).
    let gita = w.n.person("Gita", "gita@nusantara.example");
    let from = |kind: &str, at: &str| {
        let parts = vec![
            ("organisation", of(Some(&organisation), vec![])),
            ("person", of(Some(&gita), vec![])),
        ];
        let mut call = call(&format!("uniti-base/permissions/{kind}"), parts);
        call.valid = Time::parse(at);
        assert!(call.valid.is_some());
        call
    };
    let june = "2099-06-01";
    w.recorded(
        &sari,
        None,
        &By::Doors,
        Content::Call(from("add_member", june)),
    );
    let withdrawing = w.proposes(from("withdraw_membership", june));
    let done = w.approved(&withdrawing);
    assert!(matches!(done, Answer::Recorded(_)), "{done:?}");
    let soon = shared::written::write_instant(w.n.now + HOUR, 0).expect("an instant");
    w.recorded(
        &sari,
        None,
        &By::Doors,
        Content::Call(from("add_member", &soon)),
    );
    let withdrawing = w.proposes(from("withdraw_membership", &soon));
    w.n.now += 2 * HOUR;
    assert_eq!(
        by(&w.approved(&withdrawing)),
        ["withdrawn_before_it_begins"]
    );
    // And begun twice.
    let (first, second) = (
        w.proposes(role("add_member")),
        w.proposes(role("add_member")),
    );
    assert!(matches!(w.approved(&first), Answer::Recorded(_)));
    assert_eq!(by(&w.approved(&second)), ["action_not_fitting_kind"]);

    // Whoever lost the right since is told that alone, whether or not what
    // they approve is still in force (F-43).
    w.recorded(
        &sari,
        None,
        &By::Doors,
        Content::Call(role("appoint_administrator")),
    );
    let (claude, for_rina) = (w.claude.clone(), w.for_rina.clone());
    let budi = w.n.person("Budi", "budi@nusantara.example");
    let eko = w.n.person("Eko", "eko@nusantara.example");
    for who in [&budi, &eko] {
        w.n.role("add_member", who);
    }
    let ends = |who: &Id| {
        let parts = vec![
            ("organisation", of(Some(&organisation), vec![])),
            ("person", of(Some(who), vec![])),
        ];
        proposes(call("uniti-base/permissions/end_membership", parts))
    };
    let waiting = [&budi, &eko].map(|who| {
        let done = w.recorded(&claude, Some(&for_rina), &By::Doors, ends(who));
        done.new[0].1.clone()
    });
    w.n.role("end_membership", &budi);
    w.recorded(
        &sari,
        None,
        &By::Doors,
        Content::Call(role("remove_administrator")),
    );
    let told = waiting.map(|proposal| {
        let Answer::Recorded(r) = w.approve(&rina, &proposal, &By::Identity) else {
            panic!("the approval is Rina's to give")
        };
        by(&r.carried_out.expect("an outcome"))
    });
    assert_eq!(told[0], told[1]);
    assert_ne!(told[0], ["action_not_fitting_kind"]);
    w.end();
}

#[test]
fn a_request_key_sent_again_proposes_and_approves_once() {
    let Some(mut w) = Work::begun("keys") else {
        return;
    };
    let (claude, task) = (w.claude.clone(), w.for_sari.clone());
    w.n.key = Some("one".into());
    let done = w.recorded(&claude, Some(&task), &By::Doors, proposes(record("Budi")));
    // It names the proposal it made then, for the one it sent it for alone.
    let made = |waits| Some((done.new[0].1.clone(), waits));
    let named = |answer: &Answer| match answer {
        Answer::First { made, .. } => made.as_ref().map(|m| (m.proposal.clone(), m.waits)),
        _ => panic!("{answer:?}"),
    };
    let answer = w.send(&claude, Some(&task), &By::Doors, proposes(record("Budi")));
    assert_eq!(named(&answer), made(true));
    let answer = w.send(&claude, Some(&task), &By::Doors, proposes(record("Eko")));
    assert!(matches!(answer, Answer::KeyReused), "{answer:?}");
    // For Rina, whose agent it is too, it is another's: neither told nor
    // taken for hers (F-62, 8).
    let for_rina = w.for_rina.clone();
    for task in [Some(&for_rina), None] {
        let answer = w.send(&claude, task, &By::Doors, proposes(record("Budi")));
        assert!(matches!(answer, Answer::KeyReused), "{answer:?}");
    }
    // Under a new task for the same person, it is the first result still.
    let known = (w.client.clone(), w.claude.clone());
    let key = w.n.key.take();
    let again = w
        .allows(&w.sari.clone(), "Claude", Some((&known.0, &known.1)))
        .2;
    w.n.key = key;
    // With another proposal after it, it names its own.
    w.n.key = Some("between".into());
    w.recorded(&claude, Some(&again), &By::Doors, proposes(record("Joko")));
    w.n.key = Some("one".into());
    let answer = w.send(&claude, Some(&again), &By::Doors, proposes(record("Budi")));
    assert_eq!(named(&answer), made(true));
    // The approver's own key; sent again, nothing is carried out again.
    let proposal = done.new[0].1.clone();
    assert!(matches!(w.approved(&proposal), Answer::Recorded(_)));
    let (sari, before) = (w.sari.clone(), w.all().len());
    let answer = w.approve(&sari, &proposal, &By::Identity);
    assert_eq!(named(&answer), None, "she proposed nothing");
    assert_eq!(w.all().len(), before);
    // Approved, it waits no longer: there is no link to give.
    w.n.key = Some("one".into());
    let asked = results::by_key(&w.n.kernel, &claude, Some(&sari), "one");
    assert_eq!(named(&asked.expect("read").expect("hers")), made(false));

    // Refused, its first result is told again too: what is not installed is
    // no label that stays.
    w.n.key = Some("two".into());
    let unknown = || proposes(call("demo/none/of_it", vec![]));
    let first = w.send(&claude, Some(&task), &By::Doors, unknown());
    let again = w.send(&claude, Some(&task), &By::Doors, unknown());
    assert_eq!(by(&first), by(&again));
    let kept = kernel::door_8::by_request_key(&w.n.kernel, &claude, "two");
    let (_, kept) = kept.expect("read").expect("kept");
    assert_eq!(kept.tried.approver.as_ref(), Some(&w.sari));
    let proposed = kept.tried.proposed.expect("what was proposed");
    assert_eq!(proposed.kind, "");
    let told = String::from_utf8(shared::canonical::canonical(&kept.told.expect("words")));
    assert!(told.expect("text").contains("demo/none/of_it"));

    // What may not be tried is kept as it was sent, with no approver.
    w.n.key = Some("three".into());
    let direct = Content::Call(record("Budi"));
    let _ = w.send(&claude, Some(&task), &By::Doors, direct);
    let kept = kernel::door_8::by_request_key(&w.n.kernel, &claude, "three");
    let (_, kept) = kept.expect("read").expect("kept");
    assert_eq!((kept.tried.approver, kept.tried.approval), (None, None));
    assert_eq!(kept.tried.on_behalf_of.as_ref(), Some(&w.sari));
    w.end();
}

/// F-72: one agent works for several people, and what it sent for one is told
/// for that one alone, whichever door is asked.
#[test]
fn a_request_key_answers_for_one_person() {
    let Some(mut w) = Work::begun("one-person") else {
        return;
    };
    let (claude, sari, rina) = (w.claude.clone(), w.sari.clone(), w.rina.clone());
    let (for_sari, for_rina) = (w.for_sari.clone(), w.for_rina.clone());
    let asked = |w: &Work, person: Option<&Id>, key: &str| {
        results::by_key(&w.n.kernel, &claude, person, key).expect("read")
    };

    // Recorded, for Sari.
    w.n.key = Some("one".into());
    let done = w.recorded(
        &claude,
        Some(&for_sari),
        &By::Doors,
        proposes(record("Budi")),
    );
    let Some(Answer::First {
        action, position, ..
    }) = asked(&w, Some(&sari), "one")
    else {
        panic!("her own result")
    };
    assert_eq!((&action, position), (&done.action, done.position));
    // To another, and to one who is said to be nobody's agent, one bit.
    for other in [Some(&rina), Some(&claude), None] {
        assert_eq!(asked(&w, other, "one"), Some(Answer::KeyReused));
    }
    // A key never used is nobody's.
    for person in [Some(&sari), Some(&rina), None] {
        assert_eq!(asked(&w, person, "never"), None);
    }

    // Rejected, for Rina.
    w.n.key = Some("two".into());
    let first = w.send(
        &claude,
        Some(&for_rina),
        &By::Doors,
        Content::Call(record("Budi")),
    );
    assert_eq!(by(&first), ["proposal_only"]);
    let told = asked(&w, Some(&rina), "two").expect("her own result");
    assert_eq!(by(&told), ["proposal_only"]);
    for other in [Some(&sari), None] {
        assert_eq!(asked(&w, other, "two"), Some(Answer::KeyReused));
    }

    // Kept without a person, for its task had ended: the task tells whose
    // it was, at both doors.
    w.n.key = Some("three".into());
    w.n.now += 9 * HOUR;
    let late = || Content::Call(record("Budi"));
    let first = w.send(&claude, Some(&for_sari), &By::Doors, late());
    assert_eq!(by(&first), ["task_life"]);
    let kept = kernel::door_8::by_request_key(&w.n.kernel, &claude, "three");
    let kept = kept.expect("read").expect("kept").1.tried;
    assert_eq!(
        (kept.on_behalf_of, kept.task),
        (None, Some(for_sari.clone()))
    );
    let told = asked(&w, Some(&sari), "three").expect("her own result");
    assert_eq!(by(&told), ["task_life"]);
    assert_eq!(asked(&w, Some(&rina), "three"), Some(Answer::KeyReused));
    let again = w.send(&claude, Some(&for_sari), &By::Doors, late());
    assert_eq!(by(&again), ["task_life"]);
    let other = w.send(&claude, Some(&for_rina), &By::Doors, late());
    assert!(matches!(other, Answer::KeyReused), "{other:?}");

    // Kept under a task that is not its own, which does not tell for whom:
    // told to nobody, not even as it was sent.
    w.n.key = None;
    let bot = w.allows(&rina, "Bot", None).1;
    w.n.key = Some("four".into());
    let first = w.send(&bot, Some(&for_sari), &By::Doors, late());
    assert_eq!(by(&first), ["task_life"]);
    for person in [Some(&sari), Some(&rina), None] {
        let told = results::by_key(&w.n.kernel, &bot, person, "four").expect("read");
        assert_eq!(told, Some(Answer::KeyReused));
    }
    let again = w.send(&bot, Some(&for_sari), &By::Doors, late());
    assert!(matches!(again, Answer::KeyReused), "{again:?}");

    // Sent with no task at all, it was for no person, and no person's is it.
    w.n.key = Some("five".into());
    let first = w.send(&claude, None, &By::Doors, late());
    assert_eq!(by(&first), ["task_life"]);
    assert_eq!(asked(&w, Some(&sari), "five"), Some(Answer::KeyReused));
    let told = asked(&w, None, "five").expect("its own result");
    assert_eq!(by(&told), ["task_life"]);
    w.end();
}

/// F-72: also where what was sent is destroyed, and while writing is closed;
/// then a key not found may have been used, and nobody is told it was not.
#[test]
fn whose_a_request_key_is_stays_known() {
    let Some(mut w) = Work::begun("stays") else {
        return;
    };
    let (claude, sari, rina) = (w.claude.clone(), w.sari.clone(), w.rina.clone());
    let (for_sari, for_rina) = (w.for_sari.clone(), w.for_rina.clone());
    w.n.key = Some("one".into());
    let done = w.recorded(
        &claude,
        Some(&for_sari),
        &By::Doors,
        proposes(record("Budi")),
    );

    // No gate redacts yet: the kernel is told itself.
    let proposed = w.all().pop().expect("the proposal");
    assert!(proposed.sent.is_some());
    let target = proposed.facts.iter().find(|f| f.property != TYPE);
    let target = target.expect("one more than its type").clone();
    w.n.now += 60;
    let redacts = Action {
        id: identifier().expect("one"),
        recorded: shared::written::write_instant(w.n.now, 7 * HOUR).expect("an instant"),
        actor: sari.clone(),
        on_behalf_of: None,
        approver: None,
        approval: None,
        task: None,
        request_key: None,
        sent: None,
        kind: None,
        proposed: None,
        facts: vec![Fact {
            id: identifier().expect("one"),
            value: None,
            kind: FactKind::Redaction,
            target: Some(target.id.clone()),
            ..target
        }],
        ..proposed
    };
    let last = door_13::state(&w.n.kernel).last;
    kernel::door_1::add(&mut w.n.kernel, last, &[redacts]).expect("redacted");
    let sent = kernel::door_1::sent(&w.n.kernel, &done.action).expect("read");
    assert_eq!(sent, None, "destroyed with the value");

    let budi = || proposes(record("Budi"));
    let hers = w.send(&claude, Some(&for_sari), &By::Doors, budi());
    assert!(matches!(hers, Answer::First { .. }), "{hers:?}");
    for task in [Some(&for_rina), None] {
        let other = w.send(&claude, task, &By::Doors, budi());
        assert!(matches!(other, Answer::KeyReused), "{other:?}");
    }

    // The chain broken after it: writing closes.
    w.n.key = None;
    w.recorded(
        &claude,
        Some(&for_sari),
        &By::Doors,
        proposes(record("Eko")),
    );
    w.recorded(
        &claude,
        Some(&for_sari),
        &By::Doors,
        proposes(record("Joko")),
    );
    w.breaks(false);
    assert!(door_13::state(&w.n.kernel).writing_closed.is_some());

    let asked = |person: Option<&Id>, key: &str| results::by_key(&w.n.kernel, &claude, person, key);
    let hers = asked(Some(&sari), "one");
    assert!(matches!(hers, Ok(Some(Answer::First { .. }))), "{hers:?}");
    assert_eq!(asked(Some(&rina), "one"), Ok(Some(Answer::KeyReused)));
    for person in [&sari, &rina] {
        assert_eq!(asked(Some(person), "never"), Err(Fault::WritingClosed));
    }
    w.n.key = Some("one".into());
    let other = w.send(&claude, Some(&for_rina), &By::Doors, budi());
    assert!(matches!(other, Answer::KeyReused), "{other:?}");
    w.n.key = Some("never".into());
    let new = w.send(&claude, Some(&for_sari), &By::Doors, budi());
    assert_eq!(new, Answer::Fault(Fault::WritingClosed));
    w.end();
}

/// F-32; F-59, point 2: **for whom an agent works is asked before its key**,
/// and where that cannot be read, its first may be recorded. Told as nothing
/// recorded, it would propose twice.
#[test]
fn an_agents_key_the_indexes_may_lack_is_not_told_as_unrecorded() {
    let Some(mut w) = Work::begun("behind") else {
        return;
    };
    let (claude, sari, for_sari) = (w.claude.clone(), w.sari.clone(), w.for_sari.clone());
    let budi = || proposes(record("Budi"));
    // Rejected, under a task that is nobody's: for whom is asked of the key
    // found.
    w.n.key = Some("nobodys".into());
    let refused = w.send(&claude, Some(&sari), &By::Doors, budi());
    assert!(matches!(refused, Answer::Rejected(_)), "{refused:?}");

    w.indexes_refuse();
    w.n.key = Some("one".into());
    let before = door_13::state(&w.n.kernel).last;
    w.send(&claude, Some(&for_sari), &By::Doors, budi());
    assert_eq!(door_13::state(&w.n.kernel).last, before + 1, "recorded");

    let unknown = || Answer::Fault(Fault::RecordingUnknown);
    for key in ["one", "never", "nobodys"] {
        w.n.key = Some(key.into());
        let again = w.send(&claude, Some(&for_sari), &By::Doors, budi());
        assert_eq!(again, unknown(), "{key}");
        let asked = results::by_key(&w.n.kernel, &claude, Some(&sari), key);
        assert_eq!(asked, Err(Fault::RecordingUnknown), "{key}");
    }
    // As it was told to a person before.
    let person = w.send(&sari, None, &By::Doors, Content::Call(record("Eko")));
    assert_eq!(person, unknown());
    w.end();
}

/// The same, where the chain is broken: writing is closed, and that is told.
#[test]
fn an_agents_key_is_told_that_writing_is_closed() {
    let Some(mut w) = Work::begun("lost") else {
        return;
    };
    let (claude, sari, for_sari) = (w.claude.clone(), w.sari.clone(), w.for_sari.clone());
    for (key, who) in [(Some("one"), "Budi"), (None, "Eko"), (None, "Joko")] {
        w.n.key = key.map(str::to_owned);
        w.recorded(&claude, Some(&for_sari), &By::Doors, proposes(record(who)));
    }
    w.breaks(true);
    for key in ["one", "never"] {
        w.n.key = Some(key.into());
        let told = w.send(
            &claude,
            Some(&for_sari),
            &By::Doors,
            proposes(record("Budi")),
        );
        assert_eq!(told, Answer::Fault(Fault::WritingClosed), "{key}");
    }
    // Door 2 is told for whom: what is known of the first is still given.
    let asked = |key: &str| results::by_key(&w.n.kernel, &claude, Some(&sari), key);
    let first = asked("one");
    assert!(matches!(first, Ok(Some(Answer::First { .. }))), "{first:?}");
    assert_eq!(asked("never"), Err(Fault::WritingClosed));
    w.end();
}

/// F-65: the one who approves sees every fact of it, or nothing.
#[test]
fn it_is_shown_whole_to_the_one_who_approves_or_not_at_all() {
    let Some(mut w) = Work::unmarked("page") else {
        return;
    };
    let (sari, rina) = (w.sari.clone(), w.rina.clone());
    let joko = w.n.person("Joko", "joko@else.example");
    let put = |of: &str| Some(Put::Value(text(of)));

    // One it would make: judged as if it were made, and named as new.
    let mut call_of_dewi = record("Dewi");
    let ones = call_of_dewi.entities.get_mut("person").expect("a person");
    ones[0]
        .given
        .insert("email".into(), Part::Value(text("d@else.example")));
    let new = w.proposes(call_of_dewi);
    let page = w.page(&new, &sari).expect("open to her");
    assert_eq!(page.act.label["en"], "Record a person");
    assert_eq!(
        page.organisation.title.as_deref(),
        Some("PT Nusantara Sejahtera")
    );
    assert_eq!(page.person.id, sari);
    let agent = (
        page.agent.title.as_deref(),
        page.agent.concept.label["en"].as_str(),
    );
    assert_eq!(agent, (Some("Claude"), "Agent"));
    assert_eq!(page.name.as_deref(), Some("As you asked"));
    assert_eq!(page.reason.as_deref(), Some("asked in the chat"));
    let [dewi] = &page.touches[..] else {
        panic!("{:?}", page.touches)
    };
    assert!(dewi.new && dewi.of.title.is_none());
    assert_eq!(dewi.of.concept.label["en"], "Person");
    let mut said: Vec<_> = dewi
        .changes
        .iter()
        .map(|c| (c.how, c.value.clone()))
        .collect();
    said.sort_by_key(|(_, value)| format!("{value:?}"));
    assert_eq!(
        said,
        [
            (How::Given, put("Dewi")),
            (How::Given, put("d@else.example"))
        ]
    );
    assert!(
        dewi.changes
            .iter()
            .all(|c| c.was.is_none() && c.from.is_none())
    );
    // Seen by nobody else, who is not told why; nor does it wait for them.
    assert_eq!(w.page(&new, &rina), None);
    assert_eq!(w.waits(&new, &rina), None);
    assert_eq!(w.waits(&joko, &sari), None, "no proposal");

    // One there already: what stands there, and what would.
    let given = vec![("name", Part::Value(text("Djoko")))];
    let renamed = call(
        "uniti-base/system/change_person",
        vec![("person", of(Some(&joko), given))],
    );
    let change = w.proposes(renamed);
    let page = w.page(&change, &sari).expect("open to her");
    let [touched] = &page.touches[..] else {
        panic!("{:?}", page.touches)
    };
    assert_eq!(
        (touched.new, touched.of.title.as_deref()),
        (false, Some("Joko"))
    );
    let [name] = &touched.changes[..] else {
        panic!("{:?}", touched.changes)
    };
    assert_eq!(
        (name.how, &name.value, &name.was),
        (How::Replaced, &put("Djoko"), &put("Joko"))
    );

    // Sari is no administrator any more: Joko is closed to her, and so is
    // the whole of it; what is of herself is not. What the proposal would
    // give opens nothing that stands there.
    let own = call(
        "uniti-base/system/change_person",
        vec![(
            "person",
            of(Some(&sari), vec![("name", Part::Value(text("Sari W")))]),
        )],
    );
    let own = w.proposes(own);
    w.n.role("appoint_administrator", &rina);
    let organisation = w.n.born.organisation.clone();
    let back = w.proposes(call(
        "uniti-base/permissions/add_member",
        vec![
            ("organisation", of(Some(&organisation), vec![])),
            ("person", of(Some(&joko), vec![])),
        ],
    ));
    assert!(w.page(&back, &sari).is_some());
    w.n.role("remove_administrator", &sari);
    assert_eq!(w.page(&change, &sari), None);
    assert_eq!(w.page(&back, &sari), None);
    assert!(w.page(&own, &sari).is_some());
    let refused = w.waits(&change, &sari).and_then(|w| w.refused);
    assert!(refused.is_some(), "nor may she change him");
    w.end();
}

/// One value of a person corrected, or taken back where none is given; at
/// the date asked about, or now.
fn repair(who: &Id, property: &str, to: Option<&str>, at: Option<&str>) -> Call {
    let kind = to.map_or("retract_value", |_| "correct_value");
    let part = Part::Of(property.to_owned(), to.map(text));
    let one = of(Some(who), vec![("value", part)]);
    let mut call = call(&format!("uniti-base/system/{kind}"), vec![("subject", one)]);
    call.valid = at.map(|t| Time::parse(t).expect("a time"));
    call
}

fn change_of(who: &Id, name: &str, to: &str) -> Content {
    let one = of(Some(who), vec![(name, Part::Value(text(to)))]);
    Content::Call(call(
        "uniti-base/system/change_person",
        vec![("person", one)],
    ))
}

/// F-65: which value a repair is of is said, the one of the past or the one
/// there now; and the gate's warning is told before it is approved.
#[test]
fn a_repair_says_which_value_it_is_of_and_warns_beforehand() {
    let Some(mut w) = Work::unmarked("repairs") else {
        return;
    };
    let sari = w.sari.clone();
    let joko = w.n.person("Joko", "joko@else.example");
    let then = shared::written::write_instant(w.n.now, 7 * HOUR).expect("an instant");
    for name in ["Djoko", "Joko"] {
        w.n.now += HOUR;
        w.recorded(&sari, None, &By::Doors, change_of(&joko, "name", name));
    }
    let past = w.proposes(repair(&joko, NAME, Some("Yoko"), Some(&then)));
    let present = w.proposes(repair(&joko, NAME, Some("Yoko"), None));
    let said = |w: &Work, proposal: &Id| {
        let page = w.page(proposal, &w.sari).expect("open to her");
        let change = page.touches[0].changes[0].clone();
        assert_eq!(change.how, How::Corrected);
        assert_eq!(change.was, Some(Put::Value(text("Joko"))));
        (change.from.expect("its date"), change.leaves)
    };
    let (of_past, of_present) = (said(&w, &past), said(&w, &present));
    assert_ne!(of_past.0, of_present.0);
    let stays = |name| Some(Leaves::Another(Some(Put::Value(text(name)))));
    assert_eq!((of_past.1, of_present.1), (stays("Joko"), None));
    assert!(matches!(w.approved(&past), Answer::Recorded(_)));
    assert_eq!(w.holds(&joko, NAME), [text("Joko")], "as the page said");

    // The correction taken back brings back not what it corrected but what
    // stood before both, and that is told first.
    assert!(matches!(w.approved(&present), Answer::Recorded(_)));
    assert_eq!(w.holds(&joko, NAME), [text("Yoko")]);
    let back = w.proposes(repair(&joko, NAME, None, None));
    let page = w.page(&back, &sari).expect("open to her");
    assert_eq!(page.touches[0].changes[0].leaves, stays("Djoko"));
    let waits = w.waits(&back, &sari).expect("it waits");
    let warned: Vec<_> = waits.warnings.iter().map(|w| w.word()).collect();
    assert_eq!(warned, ["correction_retracted"]);
    assert_eq!(waits.checked_at, door_13::state(&w.n.kernel).last);
    assert!(matches!(w.approved(&back), Answer::Recorded(_)));
    assert_eq!(w.holds(&joko, NAME), [text("Djoko")]);
    w.end();
}

/// F-65: whatever a change does, what holds now once it is recorded is said
/// beforehand, and it is what holds then.
#[test]
fn what_holds_after_it_is_said_beforehand() {
    let Some(mut w) = Work::unmarked("leaves") else {
        return;
    };
    let sari = w.sari.clone();
    let at = |w: &Work| shared::written::write_instant(w.n.now, 7 * HOUR).expect("an instant");
    let joko = w.n.person("Joko", "joko@else.example");
    let done = w.recorded(&sari, None, &By::Doors, Content::Call(record("Dewi")));
    let dewi = done.new[0].1.clone();
    w.n.now += HOUR;
    let between = at(&w);
    w.n.now += HOUR;
    w.recorded(&sari, None, &By::Doors, change_of(&joko, "name", "Djoko"));
    let mailed = change_of(&dewi, "email", "new@else.example");
    w.recorded(&sari, None, &By::Doors, mailed);
    let dated = |who: &Id, name: &str, to: &str, at: &str| {
        let Content::Call(mut call) = change_of(who, name, to) else {
            panic!()
        };
        call.valid = Some(Time::parse(at).expect("a time"));
        call
    };
    let another = |of: &str| Some(Leaves::Another(Some(Put::Value(text(of)))));
    let nothing = Some(Leaves::Nothing);
    let Content::Call(mut renamed) = change_of(&joko, "name", "Iko") else {
        panic!()
    };
    let eko = w.n.person("Eko", "eko@else.example");
    let subject = renamed.entities.get_mut("person").expect("a person");
    subject[0].id = Some(eko.clone());
    let cases = [
        // Of the past, in place of a value and where there was none: today's
        // stays.
        (
            dated(&joko, "name", "Yoko", &between),
            NAME,
            another("Djoko"),
        ),
        (
            dated(&dewi, "email", "old@else.example", &between),
            EMAIL,
            another("new@else.example"),
        ),
        // Of the future.
        (
            dated(&dewi, "name", "Dewi A", "2099-06-01"),
            NAME,
            another("Dewi"),
        ),
        // Of now; taken back, with one before it and with none.
        (renamed, NAME, None),
        (repair(&joko, NAME, None, None), NAME, another("Yoko")),
        (
            repair(&eko, EMAIL, Some("iko@else.example"), None),
            EMAIL,
            None,
        ),
        (repair(&eko, EMAIL, None, None), EMAIL, nothing),
    ];
    for (n, (call, property, leaves)) in cases.into_iter().enumerate() {
        let who = call.entities.values().next().expect("one")[0].id.clone();
        let who = who.expect("one there already");
        let proposal = w.proposes(call);
        let page = w.page(&proposal, &sari).expect("open to her");
        let [change] = &page.touches[0].changes[..] else {
            panic!("{n}: {:?}", page.touches)
        };
        assert_eq!(change.leaves, leaves, "case {n}");
        let answer = w.approved(&proposal);
        assert!(matches!(answer, Answer::Recorded(_)), "{n}: {answer:?}");
        let holds: Vec<_> = w
            .holds(&who, property)
            .into_iter()
            .map(Put::Value)
            .collect();
        let said = match &change.leaves {
            None => change.value.clone(),
            Some(Leaves::Another(value)) => value.clone(),
            _ => None,
        };
        assert_eq!(holds, Vec::from_iter(said), "case {n}");
    }
    w.end();
}

/// The same of a property with many values, the members: whether this one
/// holds now, by whichever fact.
#[test]
fn whether_one_of_many_holds_after_it_is_said_beforehand() {
    const MEMBERS: &str = "uniti-base/permissions/";
    let Some(mut w) = Work::begun("many-leaves") else {
        return;
    };
    let sari = w.sari.clone();
    let organisation = w.n.born.organisation.clone();
    let role = |kind: &str, who: &Id, at: Option<&str>| {
        let parts = vec![
            ("organisation", of(Some(&organisation), vec![])),
            ("person", of(Some(who), vec![])),
        ];
        let mut call = call(&format!("{MEMBERS}{kind}"), parts);
        call.valid = at.map(|t| Time::parse(t).expect("a time"));
        call
    };
    let gita = w.n.person("Gita", "gita@else.example");
    let hadi = w.n.person("Hadi", "hadi@else.example");
    let (still, not_this) = (Some(Leaves::Still), Some(Leaves::NotThis));
    let (later, last) = (Some("2098-01-01"), Some("2099-01-01"));
    // Each: whether they are a member now, once it is recorded.
    let cases = [
        // Planned, and the plan withdrawn, while no member.
        ("add_member", &hadi, last, not_this, false),
        ("withdraw_membership", &hadi, last, None, false),
        // A member now; ended later, planned again, and that withdrawn.
        ("add_member", &gita, None, None, true),
        ("end_membership", &gita, later, still.clone(), true),
        ("add_member", &gita, last, None, true),
        ("withdraw_membership", &gita, last, still, true),
        ("add_member", &hadi, None, None, true),
        ("end_membership", &hadi, None, None, false),
    ];
    for (n, (kind, who, at, leaves, member)) in cases.into_iter().enumerate() {
        let proposal = w.proposes(role(kind, who, at));
        let page = w.page(&proposal, &sari).expect("open to her");
        let all: Vec<_> = page.touches.iter().flat_map(|t| &t.changes).collect();
        let [change] = &all[..] else {
            panic!("{n}: {:?}", page.touches)
        };
        assert_eq!(change.leaves, leaves, "case {n}");
        let answer = w.approved(&proposal);
        assert!(matches!(answer, Answer::Recorded(_)), "{n}: {answer:?}");
        let members = w.holds(&organisation, "uniti-base/permissions/members");
        assert_eq!(
            members.contains(&Value::Reference(who.clone())),
            member,
            "case {n}"
        );
    }
    w.end();
}

/// F-65: a value of the past is judged at its own time, as in a history (the
/// read rule, rule 7): a proposal does not open what a rule keeps closed, also
/// where it was open when it was proposed. E-mails of before ten are closed
/// here for whoever had a language of their own by then.
#[test]
fn a_past_value_closed_at_its_time_is_not_shown() {
    const CLOSED_BEFORE_TEN: &str = r#"{"form":"read_rule","closes":true,
        "applies_to":{"concept":"uniti/party/Person","properties":["uniti-base/system/email"]},
        "condition":{"op":"and","a":{"op":"at_most","a":{"op":"question_time"},
        "b":{"op":"value","value":{"instant":"2026-12-01T09:59:59+07:00"}}},
        "b":{"op":"call","name":"exists","args":[{"op":"get","from":{"op":"this"},
        "name":"uniti-base/system/own_language"}]}}}"#;
    let change = |package: &mut Vec<String>| {
        let it = |d: &&mut String| d.contains("\"module\": \"uniti-base/permissions\"");
        let document = package.iter_mut().find(it).expect("Permissions");
        let mut module = shared::json::read(document).expect("a document");
        let Json::Object(parts) = &mut module else {
            panic!("not an object")
        };
        let content = parts.iter_mut().find(|(k, _)| k == "content");
        let Some((_, Json::Object(content))) = content else {
            panic!("no content")
        };
        let rule = shared::json::read(CLOSED_BEFORE_TEN).expect("a rule");
        content.push(("emails_of_before_ten".into(), rule));
        *document = String::from_utf8(shared::canonical::canonical(&module)).expect("text");
    };
    let both = |package: &mut Vec<String>| {
        unmark(package);
        change(package);
    };
    let Some(mut w) = Work::begun_with("question-time", both) else {
        return;
    };
    let sari = w.sari.clone();
    let joko = w.n.person("Joko", "old@else.example");
    let then = shared::written::write_instant(w.n.now, 7 * HOUR).expect("an instant");
    w.n.now += 2 * HOUR;
    let new = change_of(&joko, "email", "new@else.example");
    w.recorded(&sari, None, &By::Doors, new);
    let past = [
        w.proposes(repair(&joko, EMAIL, None, Some(&then))),
        w.proposes(repair(
            &joko,
            EMAIL,
            Some("older@else.example"),
            Some(&then),
        )),
        // Taken back, the one of today lets the old one stand again: it would
        // be told as what holds afterwards.
        w.proposes(repair(&joko, EMAIL, None, None)),
    ];
    let present = w.proposes(repair(&joko, EMAIL, Some("newer@else.example"), None));
    for of in past.iter().chain([&present]) {
        assert!(w.page(of, &sari).is_some());
    }

    // Closed since: it is recorded that he had a language of his own then.
    let Content::Call(mut spoke) = change_of(&joko, "own_language", "id") else {
        panic!()
    };
    spoke.valid = Time::parse(&then);
    w.recorded(&sari, None, &By::Doors, Content::Call(spoke));
    for of in &past {
        assert_eq!(w.page(of, &sari), None);
    }
    assert!(w.page(&present, &sari).is_some());

    // Nor does an agent name a value of then any more (F-71), right or wrong.
    let for_sari = w.for_sari.clone();
    for value in [None, Some("old@else.example"), Some("wrong@else.example")] {
        let part = Part::Of(EMAIL.to_owned(), value.map(text));
        let one = of(Some(&joko), vec![("value", part)]);
        let mut call = call("uniti-base/system/retract_value", vec![("subject", one)]);
        call.valid = Time::parse(&then);
        let refused = w.refused(&for_sari, proposes(call));
        assert_eq!(refused, ["closed"], "{value:?}");
    }
    w.end();
}

/// F-65: what refuses the approval itself is told beforehand too.
#[test]
fn one_who_is_no_member_any_more_is_told_before_approving() {
    let Some(mut w) = Work::unmarked("left") else {
        return;
    };
    let (claude, rina, task) = (w.claude.clone(), w.rina.clone(), w.for_rina.clone());
    let Content::Call(own) = change_of(&rina, "name", "Rina A") else {
        panic!()
    };
    let done = w.recorded(&claude, Some(&task), &By::Doors, proposes(own));
    let proposal = done.new[0].1.clone();
    assert_eq!(w.waits(&proposal, &rina).expect("it waits").refused, None);
    w.n.role("end_membership", &rina);
    let refused = w.waits(&proposal, &rina).expect("it waits").refused;
    let refused = by(&Answer::Rejected(refused.expect("refused")));
    assert_eq!(refused, ["approved_by_its_approver"]);
    assert_eq!(by(&w.approve(&rina, &proposal, &By::Identity)), refused);
    w.end();
}
