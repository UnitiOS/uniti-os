//! **An agent comes in with a token** (C7, "Who comes", points 5 and 9;
//! "Agents and outside systems", point 1; F-73): door 1 for what is no
//! browser's session. Its token was given for one task, by a person who
//! allowed its client, and is meant for one address.

use identity_clients::{Address, Client, NotFit};
use kernel::Id;
use shared::json::Json;

use crate::{KERNEL, LOGINS, People, Refused, fault};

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

/// What any client is told, before it is known (door 7): who gives tokens
/// here (RFC 8414), and for each address a token may be for, that it does
/// (RFC 9728).
pub struct Published {
    pub server: Json,
    pub organisation: Json,
    pub mcp: Json,
}

impl People {
    /// A client known in advance, by its document: what is wrong with it, if
    /// it is none.
    pub fn knows(&mut self, identifier: &str, document: &str) -> Result<(), NotFit> {
        let client = Client::read(&self.server, identifier, document)?;
        self.clients.insert(identifier.to_owned(), client);
        Ok(())
    }

    pub fn published(&self) -> Published {
        Published {
            server: self.server.metadata(!self.clients.is_empty()),
            organisation: self.server.resource(Address::Organisation),
            mcp: self.server.resource(Address::Mcp),
        }
    }

    /// The agent a token is of (door 1). Every refusal is told alike: no such
    /// token, one of another address, and one whose task ended.
    pub fn agent(&self, token: &str, at: Address, now: i64) -> Result<Agent, Refused> {
        let address = self.server.address(at);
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
