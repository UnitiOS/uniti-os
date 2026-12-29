//! **The clients people allowed, and what their agents come in with** (C7,
//! "Agents and outside systems", points 1 and 2; F-73, F-74).
//!
//! - **An allowing** waits here before it is submitted, and becomes a task
//!   once recorded, so that a crash loses none (D-344).
//! - **A client** is one by its identifier, with one agent, in each kernel
//!   (D-343).
//! - **A code** is given for a task, opens for 60 seconds, and is exchanged
//!   once for **a token**, which opens as long as the task lives, exclusive
//!   of its end, as both gates count it, and at one address alone.
//! - Codes and tokens are told once, and kept as their fingerprints.

use rusqlite::{OptionalExtension, Row, Transaction, params};

use crate::{Error, Logins, Result, fingerprint, secret};

/// How long a code opens (F-73, point 2).
pub(crate) const CODE: i64 = 60;

pub(crate) const TABLES: &str = "
CREATE TABLE IF NOT EXISTS client (
    kernel TEXT NOT NULL, identifier TEXT NOT NULL, entity TEXT NOT NULL,
    agent TEXT NOT NULL, returns TEXT NOT NULL,
    PRIMARY KEY (kernel, identifier), UNIQUE (kernel, entity), UNIQUE (kernel, agent)
) STRICT;
CREATE TABLE IF NOT EXISTS allowing (
    request_key TEXT PRIMARY KEY, login TEXT NOT NULL, kernel TEXT NOT NULL,
    identifier TEXT NOT NULL, client TEXT NOT NULL, agent TEXT NOT NULL,
    name TEXT, returns TEXT NOT NULL, task TEXT NOT NULL, until INTEGER NOT NULL,
    FOREIGN KEY (login, kernel) REFERENCES mapped(login, kernel)
) STRICT;
CREATE TABLE IF NOT EXISTS task (
    id INTEGER PRIMARY KEY, login TEXT NOT NULL, kernel TEXT NOT NULL,
    identifier TEXT NOT NULL, entity TEXT NOT NULL, until INTEGER NOT NULL,
    UNIQUE (kernel, entity),
    FOREIGN KEY (login, kernel) REFERENCES mapped(login, kernel),
    FOREIGN KEY (kernel, identifier) REFERENCES client(kernel, identifier)
) STRICT;
CREATE TABLE IF NOT EXISTS code (
    value TEXT PRIMARY KEY, task INTEGER NOT NULL REFERENCES task(id) ON DELETE CASCADE,
    address TEXT NOT NULL, back TEXT NOT NULL, challenge TEXT NOT NULL,
    made INTEGER NOT NULL, used INTEGER NOT NULL DEFAULT 0, closed INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE TABLE IF NOT EXISTS token (
    value TEXT PRIMARY KEY, task INTEGER NOT NULL REFERENCES task(id) ON DELETE CASCADE,
    code TEXT NOT NULL UNIQUE, address TEXT NOT NULL,
    made INTEGER NOT NULL, closed INTEGER NOT NULL DEFAULT 0
) STRICT;
";

/// A client recorded in a kernel, and its one agent there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Client {
    /// Its entity.
    pub client: String,
    pub agent: String,
    /// Where it returned to when it was last allowed here, as its
    /// fingerprint (F-74, point 5).
    pub returns: String,
}

/// An allowing confirmed, not yet known to be recorded. Its entities are
/// chosen here, so that what was recorded is known whatever broke off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Allowing {
    /// Under which it is submitted, again after a crash.
    pub request_key: String,
    pub login: String,
    pub kernel: String,
    pub identifier: String,
    pub client: String,
    pub agent: String,
    /// What a client not recorded yet, and its agent, are named.
    pub name: Option<String>,
    pub returns: String,
    pub task: String,
    pub until: i64,
}

/// A task that lives: one allowing of a client by a person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub task: String,
    pub until: i64,
}

/// What a code is bound to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bound {
    /// The one address its token opens.
    pub address: String,
    /// Where the client had it sent.
    pub back: String,
    pub challenge: String,
}

/// A code that opens, and whose it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code {
    pub identifier: String,
    pub bound: Bound,
}

/// A token, told once, and the seconds it still opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub token: String,
    pub lives: i64,
}

/// Who comes with a token: every entity in the kernel of its task.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agent {
    pub client: String,
    pub agent: String,
    pub person: String,
    pub login: String,
    pub task: String,
    pub until: i64,
}

impl Logins {
    /// A client known in a kernel; `None`: never allowed there.
    pub fn client(&self, kernel: &str, identifier: &str) -> Result<Option<Client>> {
        let find = "SELECT entity, agent, returns FROM client
                    WHERE kernel = ?1 AND identifier = ?2";
        let found = self.0.query_row(find, [kernel, identifier], |r| {
            Ok(Client {
                client: r.get(0)?,
                agent: r.get(1)?,
                returns: r.get(2)?,
            })
        });
        found.optional()
    }

    /// Before it is submitted (D-344).
    pub fn allow(&mut self, of: &Allowing) -> Result<()> {
        let keep = "INSERT INTO allowing (request_key, login, kernel, identifier, client,
                                          agent, name, returns, task, until)
                    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)";
        let kept = params![
            of.request_key,
            of.login,
            of.kernel,
            of.identifier,
            of.client,
            of.agent,
            of.name,
            of.returns,
            of.task,
            of.until
        ];
        self.0.execute(keep, kept).map(|_| ())
    }

    pub fn allowing(&self) -> Result<Vec<Allowing>> {
        let mut find = self.0.prepare(
            "SELECT request_key, login, kernel, identifier, client, agent, name, returns,
                    task, until
             FROM allowing ORDER BY rowid",
        )?;
        find.query_map([], allowing)?.collect()
    }

    /// It is recorded: the client is known, and its task lives; tasks that
    /// ended are not kept, nor what they gave. Twice changes nothing.
    pub fn allowed(&mut self, request_key: &str, now: i64) -> Result<()> {
        let all = self.0.transaction()?;
        let find = "DELETE FROM allowing WHERE request_key = ?1
                    RETURNING request_key, login, kernel, identifier, client, agent, name,
                              returns, task, until";
        let of = all.query_row(find, [request_key], allowing).optional()?;
        let Some(of) = of else {
            return Ok(());
        };
        known(&all, &of)?;
        all.execute("DELETE FROM task WHERE until <= ?1", [now])?;
        let lives = "INSERT INTO task (login, kernel, identifier, entity, until)
                     VALUES (?1, ?2, ?3, ?4, ?5)";
        let task = params![of.login, of.kernel, of.identifier, of.task, of.until];
        all.execute(lives, task)?;
        all.commit()
    }

    /// It was refused: it never was.
    pub fn not_allowed(&mut self, request_key: &str) -> Result<()> {
        let forget = "DELETE FROM allowing WHERE request_key = ?1";
        self.0.execute(forget, [request_key]).map(|_| ())
    }

    /// The task under which a person's client works already: allowed again,
    /// it goes on with that one (C7, "Agents and outside systems", point 1).
    pub fn task(
        &self,
        login: &str,
        (kernel, identifier): (&str, &str),
        now: i64,
    ) -> Result<Option<Task>> {
        let find = "SELECT entity, until FROM task
                    WHERE login = ?1 AND kernel = ?2 AND identifier = ?3 AND until > ?4
                    ORDER BY until DESC LIMIT 1";
        let of = params![login, kernel, identifier, now];
        let found = self.0.query_row(find, of, |r| {
            Ok(Task {
                task: r.get(0)?,
                until: r.get(1)?,
            })
        });
        found.optional()
    }

    /// A code for a task that lives, told once.
    pub fn give(&mut self, kernel: &str, task: &str, of: &Bound, now: i64) -> Result<String> {
        let value = secret()?;
        let all = self.0.transaction()?;
        // Those that open no more are not kept.
        let ended = "DELETE FROM code WHERE abs(?1 - made) >= ?2";
        all.execute(ended, params![now, CODE])?;
        let give = "INSERT INTO code (value, task, address, back, challenge, made)
                    SELECT ?1, id, ?4, ?5, ?6, ?7 FROM task
                    WHERE kernel = ?2 AND entity = ?3 AND until > ?7";
        let kept = params![
            fingerprint(&value),
            kernel,
            task,
            of.address,
            of.back,
            of.challenge,
            now
        ];
        if all.execute(give, kept)? != 1 {
            return Err(Error::QueryReturnedNoRows);
        }
        all.commit()?;
        Ok(value)
    }

    /// What a code is bound to, to be held against who shows it; also of one
    /// exchanged already. `None`: it opens nothing.
    pub fn code(&self, value: &str, now: i64) -> Result<Option<Code>> {
        let find = "SELECT t.identifier, c.address, c.back, c.challenge
                    FROM code c JOIN task t ON t.id = c.task
                    WHERE c.value = ?1 AND c.closed = 0
                    AND abs(?2 - c.made) < ?3 AND t.until > ?2";
        let of = params![fingerprint(value), now, CODE];
        let found = self.0.query_row(find, of, |r| {
            Ok(Code {
                identifier: r.get(0)?,
                bound: Bound {
                    address: r.get(1)?,
                    back: r.get(2)?,
                    challenge: r.get(3)?,
                },
            })
        });
        found.optional()
    }

    /// A code shown by who may ([`Logins::code`]) → its token. **Shown so
    /// again, two hold it**: the token given for it ends, and no other of its
    /// task (F-73, point 2).
    pub fn exchange(&mut self, value: &str, now: i64) -> Result<Option<Token>> {
        let code = fingerprint(value);
        let all = self.0.transaction()?;
        let find = "SELECT c.task, c.address, c.used, t.until
                    FROM code c JOIN task t ON t.id = c.task
                    WHERE c.value = ?1 AND c.closed = 0
                    AND abs(?2 - c.made) < ?3 AND t.until > ?2";
        let found = all.query_row(find, params![code, now, CODE], |r| {
            let one: (i64, String, bool, i64) = (r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?);
            Ok(one)
        });
        let Some((task, address, used, until)) = found.optional()? else {
            return Ok(None);
        };
        if used {
            all.execute("DELETE FROM token WHERE code = ?1", [&code])?;
            all.commit()?;
            return Ok(None);
        }
        let token = secret()?;
        all.execute("UPDATE code SET used = 1 WHERE value = ?1", [&code])?;
        let give = "INSERT INTO token (value, task, code, address, made)
                    VALUES (?1, ?2, ?3, ?4, ?5)";
        let kept = params![fingerprint(&token), task, code, address, now];
        all.execute(give, kept)?;
        all.commit()?;
        let lives = until - now;
        Ok(Some(Token { token, lives }))
    }

    /// Who comes with a token to one address of a kernel. `None`: no such
    /// token, one of another address or kernel, one ended, or its task is.
    pub fn agent(
        &self,
        token: &str,
        (kernel, address): (&str, &str),
        now: i64,
    ) -> Result<Option<Agent>> {
        let find = "SELECT c.entity, c.agent, m.entity, t.login, t.entity, t.until
                    FROM token k JOIN task t ON t.id = k.task
                    JOIN client c ON c.kernel = t.kernel AND c.identifier = t.identifier
                    JOIN mapped m ON m.login = t.login AND m.kernel = t.kernel
                    WHERE k.value = ?1 AND k.closed = 0 AND t.kernel = ?2 AND k.address = ?3
                    AND t.until > ?4 AND k.made - ?4 < t.until - k.made";
        let of = params![fingerprint(token), kernel, address, now];
        let found = self.0.query_row(find, of, |r| {
            Ok(Agent {
                client: r.get(0)?,
                agent: r.get(1)?,
                person: r.get(2)?,
                login: r.get(3)?,
                task: r.get(4)?,
                until: r.get(5)?,
            })
        });
        found.optional()
    }
}

fn allowing(r: &Row<'_>) -> Result<Allowing> {
    Ok(Allowing {
        request_key: r.get(0)?,
        login: r.get(1)?,
        kernel: r.get(2)?,
        identifier: r.get(3)?,
        client: r.get(4)?,
        agent: r.get(5)?,
        name: r.get(6)?,
        returns: r.get(7)?,
        task: r.get(8)?,
        until: r.get(9)?,
    })
}

/// The client of an allowing: kept where it is new; else it is the one
/// known, by both its entities, or nothing is.
fn known(all: &Transaction<'_>, of: &Allowing) -> Result<()> {
    let keep = if of.name.is_some() {
        "INSERT INTO client (kernel, identifier, entity, agent, returns)
         VALUES (?1, ?2, ?3, ?4, ?5)"
    } else {
        "UPDATE client SET returns = ?5
         WHERE kernel = ?1 AND identifier = ?2 AND entity = ?3 AND agent = ?4"
    };
    let client = params![of.kernel, of.identifier, of.client, of.agent, of.returns];
    match all.execute(keep, client)? {
        1 => Ok(()),
        _ => Err(Error::QueryReturnedNoRows),
    }
}
