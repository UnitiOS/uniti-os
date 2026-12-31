//! **What this person may surely not do** (F-96, 4), before anything is sent:
//! the kinds of action the gate would refuse whatever they send, by the same
//! rules it asks when they do — those of the modules, asked by the evaluator
//! (C3, door 3), and the gate's own fence on repairing.
//!
//! **It guards nothing.** Whatever is said here, a call is judged as ever; a
//! kind not named here may still be refused, by a rule that looks at what is
//! sent, or at what it is about.
//!
//! For an agent it is asked as of a proposal: the agent acts, and its person
//! approves. So the rights are the person's, and a rule on the actor itself
//! is held against the agent.
//!
//! **A person is asked about with no approver**, and a rule that asks who is
//! responsible is held against them alone. *This holds only while the gate
//! refuses every approver a person names* (`fences::may_try`,
//! `approval_missing`). With approval by another person (stage 3) it must
//! change: what they may not do alone may then pass with another's yes, and
//! would be named here wrongly.

use std::collections::BTreeMap;

use evaluator::door_3;
use kernel::{Action, Id, Kernel};
use model_store::door_1::SetResolver;
use model_store::{ModelStore, door_8};
use reactions_and_clock::{Clock, door_1 as the_clock};

use crate::agents;
use crate::answer::{Checked, Fault, Reason, Source, Stop};
use crate::fences::{REPAIRS, may_repair};
use crate::gate::set;
use crate::sent::By;
use crate::state::Frame;

/// `task`: of an agent, the one of its login. One with no task that lives has
/// no answer here: nothing is named.
pub fn may_not<R: SetResolver<Kernel>>(
    kernel: &Kernel,
    graph: &ModelStore,
    sets: &R,
    clock: &Clock,
    (actor, task): (&Id, Option<&Id>),
) -> Result<BTreeMap<String, Vec<Reason>>, Fault> {
    let asked = || -> Checked<BTreeMap<String, Vec<Reason>>> {
        let now = the_clock::instant(clock);
        let frame = Frame::new(kernel, graph, clock, set(kernel, sets, &By::Doors)?, now)?;
        let standing = match frame.example {
            true => None,
            false => agents::standing(&frame, actor, task)?,
        };
        let person = standing.map(|s| s.person);
        let responsible = person.as_ref().unwrap_or(actor);
        let action = as_if_sent(&frame, (actor, task), person.as_ref());
        let refused = door_3::may_not(kernel, graph, &frame.set, &action)?;
        let mut out: BTreeMap<String, Vec<Reason>> = BTreeMap::new();
        if !frame.example {
            // One right for all of them: asked once.
            let [first, ..] = REPAIRS;
            if let Some(reason) = may_repair(&frame, first, responsible)? {
                for kind in REPAIRS {
                    if door_8::kind(graph, &frame.set, kind)?.is_some() {
                        out.insert(kind.to_owned(), vec![reason.clone()]);
                    }
                }
            }
        }
        for (kind, by) in refused {
            let told = by.into_iter().map(|r| Reason {
                by: Source::Constraint {
                    address: r.address,
                    module: r.module,
                },
                // A change rule is a fence (F-56).
                stage: if r.of_changing { 3 } else { 5 },
                entity: None,
                at: None,
                part: None,
                message: r.message,
                not_computable: None,
            });
            out.entry(kind).or_default().extend(told);
        }
        Ok(out)
    };
    match asked() {
        Ok(out) => Ok(out),
        Err(Stop::Fault(f)) => Err(f),
        Err(_) => Ok(BTreeMap::new()),
    }
}

/// Who acts, and when: of an action nothing else is known yet.
/// Of a person, no approver: to be changed in stage 3, as said above.
fn as_if_sent(frame: &Frame<'_>, (actor, task): (&Id, Option<&Id>), person: Option<&Id>) -> Action {
    Action {
        // Read by nothing: it is not recorded.
        id: actor.clone(),
        recorded: frame.recorded.as_str().to_owned(),
        actor: actor.clone(),
        on_behalf_of: person.cloned(),
        approver: person.cloned(),
        approval: None,
        source: String::new(),
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        task: task.cloned(),
        request_key: None,
        sent: None,
        kind: None,
        proposed: None,
        attachments: Vec::new(),
        facts: Vec::new(),
    }
}
