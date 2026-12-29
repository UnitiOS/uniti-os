//! **The client an identifier is of** (C7, "Agents and outside systems",
//! point 2; F-86), and its one agent: asked for the page "allow this client",
//! with the person who allows as reader, where the store of logins no longer
//! knows what the kernel does. What is closed to them is told as not there.

use std::fmt::Display;

use evaluator::{Value, door_1 as ask};
use kernel::{Id, Kernel, door_10};
use model_store::ModelStore;
use model_store::door_1::SetResolver;
use reactions_and_clock::Clock;

use crate::reading::{Cell, Request, Shown, is_a, of_a_person};
use crate::{Asked, Error, Releases};

const CLIENT: &str = "uniti-base/system/Client";
const IDENTIFIER: &str = "uniti-base/system/identifier";
const AGENT: &str = "uniti-base/system/Agent";
/// Of an agent: the client it works through.
const THROUGH: &str = "uniti-base/system/client";

/// The client with exactly this identifier, and the agent that works through
/// it. `None`: there is none such for the person; or not exactly one agent
/// does, as through the organisation's own shell.
pub fn client<S>(
    at: (&Kernel, &ModelStore),
    from: (&S, &Clock),
    releases: &mut Releases,
    asked: &Asked<'_>,
    identifier: &str,
) -> Result<Option<(Id, Id)>, Error>
where
    S: SetResolver<Kernel>,
    S::Error: Display,
{
    of_a_person(asked)?;
    let Some(request) = Request::new(at, from, asked)? else {
        return Ok(None);
    };
    let found = request.client(identifier)?;
    request.release(releases)?;
    Ok(found)
}

impl Request<'_> {
    fn client(&self, identifier: &str) -> Result<Option<(Id, Id)>, Error> {
        let Some((_, readable)) = &self.then else {
            return Ok(None);
        };
        let of = |concepts: &[String], concept| concepts.iter().any(|c| is_a(readable, c, concept));
        let mut found = Vec::new();
        for (id, concepts) in ask::entities(self.judge.kernel, &self.judge.t, self.r)? {
            if !of(&concepts, CLIENT) {
                continue;
            }
            let is = self.tells_one(&id, &concepts, IDENTIFIER)?;
            if matches!(is, Some(Value::Text { text, .. }) if *text == *identifier) {
                found.push(id);
            }
        }
        let [client] = &found[..] else {
            return Ok(None);
        };
        // Counted whether they are there for the person or not.
        let by = [THROUGH.to_owned()];
        let to = std::slice::from_ref(client);
        let all = door_10::referring(
            self.judge.kernel,
            to,
            &self.judge.t,
            self.r,
            Some(&by),
            None,
        )?;
        let mut agents = Vec::new();
        for h in all.into_iter().flatten() {
            let concepts = self.concepts(&h.fact.entity)?;
            if of(&concepts, AGENT) {
                agents.push((h.fact.entity, concepts));
            }
        }
        let [(agent, concepts)] = &agents[..] else {
            return Ok(None);
        };
        let through = self.tells_one(agent, concepts, THROUGH)?;
        let theirs = matches!(through, Some(Value::Entity(of)) if of == *client);
        Ok(theirs.then(|| (client.clone(), agent.clone())))
    }

    /// The value of one property, where the reader may be told it.
    fn tells_one(
        &self,
        id: &Id,
        concepts: &[String],
        property: &str,
    ) -> Result<Option<Value>, Error> {
        let read = self.entity(id, concepts, Some(&[property]))?;
        let cell = read.and_then(|mut e| e.properties.remove(property));
        Ok(match cell {
            Some(Cell::Shown(Shown::Value(v))) => Some(v),
            _ => None,
        })
    }
}
