//! **The client an identifier is of** (C7, "Agents and outside systems",
//! point 2; F-86), and its one agent: asked for the page "allow this client",
//! with the person who allows as reader, where the store of logins no longer
//! knows what the kernel does. What is closed to them is told as not there.
//!
//! And **where the name comes from** that an agent, or a client, gave itself
//! (F-74): from the host its client is known by.

use std::fmt::Display;

use evaluator::door_4::Answer;
use evaluator::{Value, door_1 as ask};
use kernel::{Id, Kernel, door_10};
use model_store::ModelStore;
use model_store::door_1::SetResolver;
use reactions_and_clock::Clock;

use crate::reading::{Cell, Claims, Entity, Request, Shown, below, is_a, of_a_person};
use crate::{Asked, Error, Releases};

const CLIENT: &str = "uniti-base/system/Client";
const IDENTIFIER: &str = "uniti-base/system/identifier";
const KIND: &str = "uniti-base/system/client_kind";
const OWN: &str = "uniti-base/system/own_application";
const AGENT: &str = "uniti-base/system/Agent";
/// Of an agent: the client it works through.
const THROUGH: &str = "uniti-base/system/client";
const NAME: &str = "uniti-base/system/name";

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
        for (id, concepts) in ask::entities(
            self.judge.kernel,
            &self.judge.t,
            self.r,
            &below(readable, CLIENT),
        )? {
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
        let agents = self.agents(client)?;
        let [(agent, concepts)] = &agents[..] else {
            return Ok(None);
        };
        let through = self.tells_one(agent, concepts, THROUGH)?;
        let theirs = matches!(through, Some(Value::Entity(of)) if of == *client);
        Ok(theirs.then(|| (client.clone(), agent.clone())))
    }

    /// The agents that work through a client, each with its concepts:
    /// whether they are there for the reader or not.
    fn agents(&self, client: &Id) -> Result<Vec<(Id, Vec<String>)>, Error> {
        let Some((_, readable)) = &self.then else {
            return Ok(Vec::new());
        };
        let (by, to) = ([THROUGH.to_owned()], std::slice::from_ref(client));
        let (kernel, t) = (self.judge.kernel, &self.judge.t);
        let all = door_10::referring(kernel, to, t, self.r, Some(&by), None)?;
        let mut agents = Vec::new();
        for h in all.into_iter().flatten() {
            let concepts = self.concepts(&h.fact.entity)?;
            if concepts.iter().any(|c| is_a(readable, c, AGENT)) {
                agents.push((h.fact.entity, concepts));
            }
        }
        Ok(agents)
    }

    /// Whether a client is the organisation's own application, such as its
    /// shell, **named by the founding and not by itself** (F-90, 3): of that
    /// kind, and with no agent, for one that a person allowed has one,
    /// whatever an administrator marked it as.
    fn own_application(&self, client: &Id) -> Result<bool, Error> {
        let Some((set, _)) = &self.then else {
            return Ok(false);
        };
        let at = (&self.judge.t, self.r);
        let (kernel, graph) = (self.judge.kernel, self.judge.graph);
        let is = ask::values(kernel, graph, set, client, &[KIND], at)?;
        let own = matches!(&is[..], [Answer::Value(Value::Choice(c))] if **c == *OWN);
        Ok(own && self.agents(client)?.is_empty())
    }

    /// Whether the name told of an entity is its own claim, and from where:
    /// that of an agent, or of a client.
    pub(crate) fn claims(&self, e: &Entity, concepts: &[String]) -> Result<Option<Claims>, Error> {
        let Some((_, readable)) = &self.then else {
            return Ok(None);
        };
        let named = matches!(e.properties.get(NAME), Some(Cell::Shown(_)));
        let of = |concept| concepts.iter().any(|c| is_a(readable, c, concept));
        let client = if !named {
            return Ok(None);
        } else if of(CLIENT) {
            if self.own_application(&e.id)? {
                return Ok(None);
            }
            Some((e.id.clone(), concepts.to_vec()))
        } else if of(AGENT) {
            match self.tells_one(&e.id, concepts, THROUGH)? {
                Some(Value::Entity(client)) => {
                    let concepts = self.concepts(&client)?;
                    Some((client, concepts))
                }
                _ => None,
            }
        } else {
            return Ok(None);
        };
        let from = match client {
            Some((id, concepts)) => self.tells_one(&id, &concepts, IDENTIFIER)?,
            None => None,
        };
        Ok(Some(Claims {
            name: NAME.to_owned(),
            from: match from {
                Some(Value::Text { text, .. }) => Some(host(&text).to_owned()),
                _ => None,
            },
        }))
    }

    /// The value of one property, where the reader may be told it.
    fn tells_one(
        &self,
        id: &Id,
        concepts: &[String],
        property: &str,
    ) -> Result<Option<Value>, Error> {
        let read = self.read(id, concepts, Some(&[property]))?;
        let cell = read.and_then(|mut e| e.properties.remove(property));
        Ok(match cell {
            Some(Cell::Shown(Shown::Value(v))) => Some(v),
            _ => None,
        })
    }
}

/// The host of an address, with its port where it says one; whole, where it is
/// no address, or names somebody before its host. The identifiers recorded are
/// in the one form an address is understood in (F-79, point 5).
fn host(identifier: &str) -> &str {
    let schemes = ["https://", "http://"];
    let rest = schemes.iter().find_map(|s| identifier.strip_prefix(s));
    let host = rest.and_then(|r| r.split(['/', '?', '#', '\\']).next());
    host.filter(|h| !h.is_empty() && !h.contains('@'))
        .unwrap_or(identifier)
}

#[cfg(test)]
mod tests {
    use super::host;

    #[test]
    fn a_client_comes_from_its_host_or_is_told_whole() {
        for (identifier, is) in [
            ("https://claude.example/client", "claude.example"),
            ("https://claude.example", "claude.example"),
            ("https://claude.example:8443/a/b", "claude.example:8443"),
            ("http://localhost:8081/", "localhost:8081"),
            ("https://evil.example?claude.example/", "evil.example"),
            (
                "https://claude.example@evil.example/",
                "https://claude.example@evil.example/",
            ),
            ("https:///", "https:///"),
            ("till 4", "till 4"),
            ("", ""),
        ] {
            assert_eq!(host(identifier), is, "{identifier}");
        }
    }
}
