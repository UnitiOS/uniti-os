//! **The clients people allowed, and what their agents come in with** (C7,
//! "Agents and outside systems", points 1 and 2; F-73, F-74).
//!
//! - **An allowing** waits here before it is submitted, and becomes a task
//!   once recorded, so that a crash loses none (D-344). One client has one
//!   waiting at a time, whoever's: until it is known whether the client is
//!   recorded, nobody can say whether it is new.
//! - **A person has one task that lives for one client**, also where they
//!   allow it again (F-74, point 3). What waits of another keeps nobody from
//!   going on with theirs.
//! - **Where a client returns to is kept per person**, as they last allowed
//!   it: that another allowed it anew tells them nothing (F-74, point 5).
//! - **Revoking a passkey closes them both** (F-74, point 4): an allowing
//!   begun before may still be recorded, and leaves a task that gives no
//!   code, until its person allows the client anew.
//! - **A client** is one by its identifier, with one agent, in each kernel
//!   (D-343).
//! - **A code** is given for a task, opens for 60 seconds, and is exchanged
//!   once for **a token**, which opens as long as the task lives, exclusive
//!   of its end, as both gates count it, and at one address alone.
//! - Codes and tokens are told once, and kept as their fingerprints.

use std::fmt;

use rusqlite::{OptionalExtension, Row, Transaction, params};

use crate::{Error, Logins, Result, fingerprint, secret};

/// How long a code opens (F-73, point 2).
pub(crate) const CODE: i64 = 60;

pub(crate) const TABLES: &str = "
CREATE TABLE IF NOT EXISTS client (
    kernel TEXT NOT NULL, identifier TEXT NOT NULL, entity TEXT NOT NULL,
    agent TEXT NOT NULL,
    PRIMARY KEY (kernel, identifier), UNIQUE (kernel, entity), UNIQUE (kernel, agent)
) STRICT;
CREATE TABLE IF NOT EXISTS shown (
    login TEXT NOT NULL, kernel TEXT NOT NULL, identifier TEXT NOT NULL,
    returns TEXT NOT NULL,
    PRIMARY KEY (login, kernel, identifier),
    FOREIGN KEY (login, kernel) REFERENCES mapped(login, kernel),
    FOREIGN KEY (kernel, identifier) REFERENCES client(kernel, identifier)
) STRICT;
CREATE TABLE IF NOT EXISTS allowing (
    request_key TEXT PRIMARY KEY, login TEXT NOT NULL, kernel TEXT NOT NULL,
    identifier TEXT NOT NULL, client TEXT NOT NULL, agent TEXT NOT NULL,
    name TEXT, returns TEXT NOT NULL, task TEXT NOT NULL, until INTEGER NOT NULL,
    closed INTEGER NOT NULL DEFAULT 0,
    UNIQUE (kernel, identifier),
    FOREIGN KEY (login, kernel) REFERENCES mapped(login, kernel)
) STRICT;
CREATE TABLE IF NOT EXISTS task (
    id INTEGER PRIMARY KEY, login TEXT NOT NULL, kernel TEXT NOT NULL,
    identifier TEXT NOT NULL, entity TEXT NOT NULL, until INTEGER NOT NULL,
    closed INTEGER NOT NULL DEFAULT 0,
    UNIQUE (kernel, entity), UNIQUE (login, kernel, identifier),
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
    /// Where the client returned to, as it was shown: its fingerprint.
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
#[derive(Clone, PartialEq, Eq)]
pub struct Token {
    pub token: String,
    pub lives: i64,
}

/// Never its value: whoever holds it is let in.
impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut of = f.debug_struct("Token");
        of.field("lives", &self.lives).finish_non_exhaustive()
    }
}

/// What comes of allowing a client, confirmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Allows {
    /// It is kept, to be submitted.
    Waits,
    /// Nothing is recorded anew: the task that lives, open again.
    GoesOn(Task),
    /// An allowing of this client waits already, this person's or another's:
    /// what became of it is known first.
    Another,
}

/// What comes of a code shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shown<E> {
    Token(Token),
    /// It opens nothing, or no more.
    Nothing,
    /// By whom it was not given to; nothing of it is changed.
    ByAnother(E),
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
        let find = "SELECT entity, agent FROM client
                    WHERE kernel = ?1 AND identifier = ?2";
        let found = self.0.query_row(find, [kernel, identifier], |r| {
            Ok(Client {
                client: r.get(0)?,
                agent: r.get(1)?,
            })
        });
        found.optional()
    }

    /// A client the kernel knows, and this store does not: set back, or not
    /// told of what was recorded (F-86). Whether it is learnt: not where either
    /// of its entities is known here by another identifier.
    pub fn learns(&mut self, kernel: &str, identifier: &str, of: &Client) -> Result<bool> {
        let keep = "INSERT OR IGNORE INTO client (kernel, identifier, entity, agent)
                    VALUES (?1, ?2, ?3, ?4)";
        let kept = [kernel, identifier, &of.client, &of.agent];
        self.0.execute(keep, kept).map(|n| n == 1)
    }

    /// Where a client returned to when this person last allowed it; `None`:
    /// they never did.
    pub fn returned(
        &self,
        login: &str,
        (kernel, identifier): (&str, &str),
    ) -> Result<Option<String>> {
        let find = "SELECT returns FROM shown
                    WHERE login = ?1 AND kernel = ?2 AND identifier = ?3";
        let of = [login, kernel, identifier];
        self.0.query_row(find, of, |r| r.get(0)).optional()
    }

    /// Confirmed, before it is submitted (D-344). Refused where it takes a
    /// client known for a new one, or the other way.
    pub fn allow(&mut self, of: &Allowing, now: i64) -> Result<Allows> {
        let all = self.0.transaction()?;
        let lives = "SELECT entity, until FROM task
                     WHERE kernel = ?1 AND identifier = ?2 AND login = ?3 AND until > ?4";
        let of_theirs = params![of.kernel, of.identifier, of.login, now];
        if let Some(task) = all.query_row(lives, of_theirs, task).optional()? {
            let open = "UPDATE task SET closed = 0 WHERE kernel = ?1 AND entity = ?2";
            all.execute(open, [&of.kernel, &task.task])?;
            shown(&all, of)?;
            all.commit()?;
            return Ok(Allows::GoesOn(task));
        }
        let client = [&of.kernel, &of.identifier];
        let waits = "SELECT count(*) FROM allowing WHERE kernel = ?1 AND identifier = ?2";
        let waits: i64 = all.query_row(waits, client, |r| r.get(0))?;
        if waits > 0 {
            return Ok(Allows::Another);
        }
        let known = "SELECT count(*) FROM client
                     WHERE kernel = ?1 AND (identifier = ?2 OR entity = ?3 OR agent = ?4)
                     AND (?5 OR identifier <> ?2 OR entity <> ?3 OR agent <> ?4)";
        let is = params![
            of.kernel,
            of.identifier,
            of.client,
            of.agent,
            of.name.is_some()
        ];
        let otherwise: i64 = all.query_row(known, is, |r| r.get(0))?;
        let there = "SELECT count(*) FROM client WHERE kernel = ?1 AND identifier = ?2";
        let there: i64 = all.query_row(there, client, |r| r.get(0))?;
        if otherwise > 0 || (there == 0 && of.name.is_none()) {
            return Err(Error::QueryReturnedNoRows);
        }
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
        all.execute(keep, kept)?;
        all.commit()?;
        Ok(Allows::Waits)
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
    /// ended are not kept, nor what they gave. **Nor is another of the same
    /// person and client**, which lives where the clock was set back since:
    /// the one allowed last stands. Twice changes nothing.
    pub fn allowed(&mut self, request_key: &str, now: i64) -> Result<()> {
        let all = self.0.transaction()?;
        let closed = "SELECT closed FROM allowing WHERE request_key = ?1";
        let closed: Option<i64> = all
            .query_row(closed, [request_key], |r| r.get(0))
            .optional()?;
        let find = "DELETE FROM allowing WHERE request_key = ?1
                    RETURNING request_key, login, kernel, identifier, client, agent, name,
                              returns, task, until";
        let of = all.query_row(find, [request_key], allowing).optional()?;
        let Some(of) = of else {
            return Ok(());
        };
        known(&all, &of)?;
        shown(&all, &of)?;
        let ended = "DELETE FROM task WHERE until <= ?1
                     OR (login = ?2 AND kernel = ?3 AND identifier = ?4)";
        all.execute(ended, params![now, of.login, of.kernel, of.identifier])?;
        let lives = "INSERT INTO task (login, kernel, identifier, entity, until, closed)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)";
        let task = params![
            of.login,
            of.kernel,
            of.identifier,
            of.task,
            of.until,
            closed
        ];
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
                    WHERE login = ?1 AND kernel = ?2 AND identifier = ?3 AND until > ?4";
        let of = params![login, kernel, identifier, now];
        self.0.query_row(find, of, task).optional()
    }

    /// A code for a task that lives and is open, told once.
    pub fn give(&mut self, kernel: &str, task: &str, of: &Bound, now: i64) -> Result<String> {
        let value = secret()?;
        let all = self.0.transaction()?;
        // Those that open no more are not kept.
        let ended = "DELETE FROM code WHERE abs(?1 - made) >= ?2";
        all.execute(ended, params![now, CODE])?;
        let give = "INSERT INTO code (value, task, address, back, challenge, made)
                    SELECT ?1, id, ?4, ?5, ?6, ?7 FROM task
                    WHERE kernel = ?2 AND entity = ?3 AND until > ?7 AND closed = 0";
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

    /// A code shown → its token, in one step: `may` holds what it is bound
    /// to against who shows it. **Shown again by who may, two hold it**: the
    /// token given for it ends, and no other of its task (F-73, point 2).
    pub fn exchange<E>(
        &mut self,
        value: &str,
        now: i64,
        may: impl FnOnce(&Code) -> std::result::Result<(), E>,
    ) -> Result<Shown<E>> {
        let code = fingerprint(value);
        let all = self.0.transaction()?;
        let find = "SELECT c.task, c.used, t.until, t.identifier, c.address, c.back, c.challenge
                    FROM code c JOIN task t ON t.id = c.task
                    WHERE c.value = ?1 AND c.closed = 0
                    AND abs(?2 - c.made) < ?3 AND t.until > ?2";
        let found = all.query_row(find, params![code, now, CODE], |r| {
            let bound = Bound {
                address: r.get(4)?,
                back: r.get(5)?,
                challenge: r.get(6)?,
            };
            let identifier = r.get(3)?;
            let one: (i64, bool, i64) = (r.get(0)?, r.get(1)?, r.get(2)?);
            Ok((one, Code { identifier, bound }))
        });
        let Some(((task, used, until), of)) = found.optional()? else {
            return Ok(Shown::Nothing);
        };
        if let Err(why) = may(&of) {
            return Ok(Shown::ByAnother(why));
        }
        if used {
            all.execute("DELETE FROM token WHERE code = ?1", [&code])?;
            all.commit()?;
            return Ok(Shown::Nothing);
        }
        let token = secret()?;
        all.execute("UPDATE code SET used = 1 WHERE value = ?1", [&code])?;
        let give = "INSERT INTO token (value, task, code, address, made)
                    VALUES (?1, ?2, ?3, ?4, ?5)";
        let kept = params![fingerprint(&token), task, code, of.bound.address, now];
        all.execute(give, kept)?;
        all.commit()?;
        let lives = until - now;
        Ok(Shown::Token(Token { token, lives }))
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

fn task(r: &Row<'_>) -> Result<Task> {
    Ok(Task {
        task: r.get(0)?,
        until: r.get(1)?,
    })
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
    let client = params![of.kernel, of.identifier, of.client, of.agent];
    if of.name.is_some() {
        let keep = "INSERT INTO client (kernel, identifier, entity, agent)
                    VALUES (?1, ?2, ?3, ?4)";
        return all.execute(keep, client).map(drop);
    }
    let is = "SELECT 1 FROM client
              WHERE kernel = ?1 AND identifier = ?2 AND entity = ?3 AND agent = ?4";
    all.query_row(is, client, |_| Ok(()))
}

/// Where the client returns to, as this person saw it when they allowed it.
fn shown(all: &Transaction<'_>, of: &Allowing) -> Result<()> {
    let keep = "INSERT INTO shown (login, kernel, identifier, returns)
                VALUES (?1, ?2, ?3, ?4)
                ON CONFLICT DO UPDATE SET returns = excluded.returns";
    let shown = [&of.login, &of.kernel, &of.identifier, &of.returns];
    all.execute(keep, shown).map(drop)
}
