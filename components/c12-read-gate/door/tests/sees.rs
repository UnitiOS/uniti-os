//! **Who sees what, as the examples say** (D-181): every example `sees` of
//! the system's own samples, each in an example kernel of its own, through
//! the read gate's door — visible, or closed for the reason it states.
//! **And an agent that reads for that reader** sees the same, but for what is
//! personal (D-180, point 1; F-66).

#[allow(dead_code)]
#[path = "../../../c3-evaluator/door/tests/example/mod.rs"]
mod example;

use std::collections::BTreeSet;

use kernel::{AsOf, Id, Kernel, Time};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::door_16::{Closed, ClosedWhy};
use model_store::door_33::readable;
use reactions_and_clock::door_1 as the_clock;
use read_gate::door_1::{Asked, OnBehalf, Why, why};

/// The set of the example's module and those it uses.
struct Of<'a>(&'a SetFingerprint);

impl SetResolver<Kernel> for Of<'_> {
    type Error = std::convert::Infallible;

    fn set(&self, _: &Kernel, _: At) -> Result<Option<SetFingerprint>, Self::Error> {
        Ok(Some(self.0.clone()))
    }
}

#[test]
fn every_reader_sees_what_the_example_says() {
    let (mut examples, mut questions, mut kept) = (0, 0, 0);
    let mut of_agents = BTreeSet::new();
    let problems = example::each("sees", "system/read", |graph, set, _, e, at| {
        let Some(sees) = &e.sees else {
            return Vec::new();
        };
        assert!(!sees.of_an_agent, "no sample has one yet");
        examples += 1;
        let (kernel, run) = example::prepare(graph, set, e, at);
        let now = example::seconds(e, &sees.read_at);
        let (sets, clock) = (Of(set), the_clock::set(now));
        // A draft's card that does not say is taken as if it said yes.
        let cards = readable(graph, set).expect("what is read");
        let personal = |p: &str| cards.personal.contains(p) || cards.unsaid.contains(p);
        // An agent of which the facts say nothing.
        let agent = Id::parse("00000000-0000-4000-8000-00000000a9e7").expect("an identifier");
        let mut problems = Vec::new();
        for (n, q) in sees.questions.iter().enumerate() {
            questions += 1;
            let t = Time::parse(&q.t).expect("a time");
            let asked = Asked {
                reader: &run.names[&sees.reader],
                on_behalf: OnBehalf::Themselves,
                now: None,
                t: Some(&t),
                r: Some(AsOf::Instant(example::seconds(e, &q.r))),
            };
            let of = &run.names[&q.entity];
            let property = q.property.as_deref();
            let got = why((&kernel, graph), (&sets, &clock), &asked, of, property);
            let expected = q.closed.as_ref().map(|c| match c {
                Closed::Why(ClosedWhy::NoOpening) => Why::NoOpening,
                Closed::Why(ClosedWhy::NotThere) => Why::NotThere,
                Closed::Why(ClosedWhy::Floor) => panic!("the floor is asked of agents"),
                Closed::By(rule) => Why::ClosedBy(rule.clone()),
            });
            let through = Asked {
                reader: &agent,
                on_behalf: OnBehalf::Example(&run.names[&sees.reader]),
                ..asked
            };
            let agents = why((&kernel, graph), (&sets, &clock), &through, of, property);
            let floor = expected.is_none() && property.is_some_and(personal);
            kept += usize::from(floor);
            let to_an_agent = if floor {
                Some(Why::Floor)
            } else {
                expected.clone()
            };
            match got {
                Ok(got) if got == expected => {}
                other => problems.push(format!(
                    "question {} ({} {property:?}): expected {expected:?}, got {other:?}",
                    n + 1,
                    q.entity
                )),
            }
            // A closing is asked of the agent too, and closes where it cannot
            // tell: these ask what only a person has.
            let to_an_agent = match &agents {
                Ok(Some(Why::ClosedBy(rule))) if expected.is_none() => {
                    of_agents.insert(rule.clone());
                    continue;
                }
                _ => to_an_agent,
            };
            match agents {
                Ok(got) if got == to_an_agent => {}
                other => problems.push(format!(
                    "question {}, of an agent: expected {to_an_agent:?}, got {other:?}",
                    n + 1
                )),
            }
        }
        problems
    });
    let Some(problems) = problems else { return };
    eprintln!("sees: {examples} examples, {questions} questions");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert_eq!((examples, questions), (28, 126));
    let of_agents: Vec<&str> = of_agents.iter().map(String::as_str).collect();
    let closed = [
        "nusantara/app/directors_salaries_are_closed_to_finance",
        "nusantara/app/restricted_records_are_closed",
        "nusantara/pricing/cost_is_for_purchasing",
    ];
    assert_eq!(of_agents, closed, "closed to an agent, open to its person");
    assert!(kept > 0, "something personal is visible to a person");
}
