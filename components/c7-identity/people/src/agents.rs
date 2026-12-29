//! **An agent comes in with a token** (C7, "Who comes", points 5 and 9;
//! "Agents and outside systems", point 1; F-73): door 1 for what is no
//! browser's session. Its token was given for one task, by a person who
//! allowed its client, and is meant for one address.

use kernel::Id;

use crate::{KERNEL, LOGINS, People, Refused, fault};

/// The addresses a token may be meant for; one of the one does not open the
/// other (F-73, point 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Address {
    /// The organisation's own.
    Organisation,
    /// The MCP server's: `/mcp` under it.
    Mcp,
}

/// Who a request with a token is of, in the kernel asked. *Not yet:* the
/// client's kind; every client allowed so far is an agent platform.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agent {
    pub client: Id,
    /// The one that acts.
    pub agent: Id,
    /// On whose behalf, and their login.
    pub person: Id,
    pub login: String,
    pub task: Id,
    /// The task's end, exclusive.
    pub until: i64,
}

impl People {
    /// An address of this organisation, as a client writes it.
    pub(crate) fn address(&self, of: Address) -> String {
        match of {
            Address::Organisation => self.address.clone(),
            Address::Mcp => format!("{}/mcp", self.address),
        }
    }

    /// The agent a token is of (door 1). Every refusal is told alike: no such
    /// token, one of another address, and one whose task ended.
    pub fn agent(&self, token: &str, at: Address, now: i64) -> Result<Agent, Refused> {
        let address = self.address(at);
        let found = self.logins.agent(token, (KERNEL, &address), now);
        let found = found.map_err(fault(LOGINS))?;
        let found = found.ok_or(Refused::NotRecognised)?;
        let id = |s: &str| Id::parse(s).ok_or(Refused::Fault("identity: a task of no entity"));
        Ok(Agent {
            client: id(&found.client)?,
            agent: id(&found.agent)?,
            person: id(&found.person)?,
            login: found.login,
            task: id(&found.task)?,
            until: found.until,
        })
    }
}
