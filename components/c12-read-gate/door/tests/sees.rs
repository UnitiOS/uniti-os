//! **Who sees what, as the examples say** (D-181): every example `sees` of
//! the system's own samples, each in an example kernel of its own, through
//! the read gate's door — visible, or closed for the reason it states.

#[allow(dead_code)]
#[path = "../../../c3-evaluator/door/tests/example/mod.rs"]
mod example;

use kernel::{AsOf, Kernel, Time};
use model_store::door_1::{At, SetFingerprint, SetResolver};
use model_store::door_16::{Closed, ClosedWhy};
use reactions_and_clock::door_1 as the_clock;
use read_gate::door_1::{Asked, Why, why};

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
    let (mut examples, mut questions) = (0, 0);
    let problems = example::each("sees", "system/read", |graph, set, _, e, at| {
        let Some(sees) = &e.sees else {
            return Vec::new();
        };
        assert!(!sees.of_an_agent, "an agent reads from slice 4 on");
        examples += 1;
        let (kernel, run) = example::prepare(graph, set, e, at);
        let now = example::seconds(e, &sees.read_at);
        let (sets, clock) = (Of(set), the_clock::set(now));
        let mut problems = Vec::new();
        for (n, q) in sees.questions.iter().enumerate() {
            questions += 1;
            let t = Time::parse(&q.t).expect("a time");
            let asked = Asked {
                reader: &run.names[&sees.reader],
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
            match got {
                Ok(got) if got == expected => {}
                other => problems.push(format!(
                    "question {} ({} {property:?}): expected {expected:?}, got {other:?}",
                    n + 1,
                    q.entity
                )),
            }
        }
        problems
    });
    let Some(problems) = problems else { return };
    eprintln!("sees: {examples} examples, {questions} questions");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert_eq!((examples, questions), (28, 126));
}
