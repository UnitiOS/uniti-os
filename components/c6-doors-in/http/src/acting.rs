//! **What an agent proposes, behind the doors** (D-200, F-62, F-85): a kind of
//! action called as a tool. The write gate judges it, whatever a list held
//! (C6, MCP tools, point 2); its answer passes the read gate, with the agent
//! as reader; and it hands on the link to the page where its person approves.
//! **Sent again under its request key, it is given a link again**, while the
//! proposal waits: the first answer may be lost, and its link gone.
//!
//! **Whose it is comes from the login alone** (F-72): the agent, its task,
//! and so the person who approves, whom the write gate reads from the task.

use doors_in_shape::Refusal;
use identity::door_1::Agent;
use identity::{door_7, door_11};
use kernel::Id;
use reactions_and_clock::door_1 as clock;
use shared::json::Json;
use write_gate::Answer;
use write_gate::door_1::{After, By, CONFIRMED, FOUND, submit};

use crate::readings::Reader;
use crate::{Answered, Behind, PROPOSE};

/// The write gate refuses it to everybody until stage 3.
const CORRECT_TIME_ZONE: &str = "uniti-base/system/correct_time_zone";

/// Kinds that stand in no list, whoever asks: identity's acts, the founding,
/// what is refused to everybody, and proposing itself, which is how each of
/// the others is called.
pub(crate) fn never() -> Vec<&'static str> {
    let others = [FOUND, CORRECT_TIME_ZONE, PROPOSE];
    CONFIRMED.into_iter().chain(others).collect()
}

/// What an agent's limits say of one more action, asked right before it is
/// submitted: only what it sent says that it acts.
pub(crate) type MayAct<'a> = &'a dyn Fn() -> Result<(), Refusal>;

impl Behind<'_> {
    pub fn propose(
        &mut self,
        (agent, by): (&Agent, &Reader<'_>),
        (kind, given): (&str, Result<&Json, &Refusal>),
        may: MayAct<'_>,
        request: u64,
    ) -> Answered {
        let wrong = |r: &Refusal| (doors_in_shape::refused(r, request), None);
        let source = self.source;
        let read =
            |given| doors_in_shape::proposal(kind, given, (&agent.agent, &agent.task), source);
        let sent = match given.map_err(Clone::clone).and_then(read) {
            Ok(sent) => sent,
            Err(r) => return wrong(&r),
        };
        if let Err(over) = may() {
            return wrong(&over);
        }
        let o = &mut self.opened;
        let mut answers = submit(
            &mut o.kernel,
            o.graph,
            &o.sets,
            &o.clock,
            &By::Doors,
            &[sent],
            After::Stop,
        );
        let Some(answer) = answers.pop() else {
            return crate::unknown(request);
        };
        // Read as the agent: its task may have ended since, and then nothing
        // of what the answer names is told, though its outcome is.
        let (told, failed) = self.told_to(&by.asks(), &answer, request);
        let proposal = match &answer {
            Answer::Recorded(r) => r.new.iter().find(|(name, _)| name == "proposal"),
            _ => None,
        };
        let proposal = proposal.map(|(_, id)| id).or(match &answer {
            Answer::First { made: Some(m), .. } if m.waits => Some(&m.proposal),
            _ => None,
        });
        let link = proposal.map(|id| self.link_to_approve(id, &agent.person));
        let (link, no_link) = match link {
            Some(Err(why)) => (None, Some(why)),
            Some(Ok(link)) => (Some(link), None),
            None => (None, None),
        };
        let told = doors_in_shape::proposed(told, &answer, link.as_deref());
        (told, failed.or(no_link))
    }

    /// Where this person approves this proposal: identity's page (C7, door
    /// 11), as their own client would ask for it. It opens for them alone, and
    /// their passkey alone approves there.
    fn link_to_approve(&mut self, proposal: &Id, person: &Id) -> Result<String, &'static str> {
        let failed = "a proposal: the link to where it is approved";
        let people = &mut self.opened.people;
        let here = door_7::published(people).organisation;
        let here = here.get("resource").and_then(Json::as_text);
        let here = here.ok_or(failed)?.trim_end_matches('/').to_owned();
        let sent = doors_in_shape::approval(proposal, person, self.source);
        let act = door_11::handed(people, sent, clock::instant(&self.opened.clock));
        let act = act.map_err(|_| failed)?;
        Ok(format!("{here}/confirm#act={act}"))
    }
}
