//! C7 — Identity: **the logins of one organisation**, kept in its folder.
//!
//! Specification (v1.0.6): `specification/spec/3-components/c7-identity.md`,
//! "Who comes", points 4 and 9; "The life of an identity" and its numbers
//! (D-391).
//!
//! **Never a password, a name, or a contact**: those are facts in the kernel.
//! What a person shows to come in — an invitation, a session — is kept only
//! as its fingerprint, so a copy of this file opens nothing. Every instant is
//! given by the caller, in seconds since 1970 UTC.
//!
//! **A session's value is replaced** by the first request 15 minutes after it
//! was given (D-391). The one before still opens for a minute, for requests
//! already on their way, and never gives another. **Every value a session had
//! is remembered as long as it lives**: one shown later than that is held by
//! two, and the session ends.
//!
//! **A clock that is wrong** ends no invitation: one is refused while the
//! clock is further from when it was made than it lives, either way. A
//! session is refused in the same way while the clock is behind, and ends
//! where it is ahead, which costs a new login. A clock set back lets either
//! live at most as long again.
//!
//! **What an agent comes in with** is kept beside them ([`agents`]).

mod agents;
#[cfg(test)]
mod agents_tests;

use std::fmt;
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, Row, params};
use shared::canonical::sha256;

pub use agents::{Agent, Allowing, Allows, Bound, Client, Code, Shown, Task, Token};
pub use rusqlite::Error;
pub type Result<T> = std::result::Result<T, Error>;

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// The numbers of logging in (D-391).
pub const INVITATION: i64 = 72 * HOUR;
pub const SESSION: i64 = 7 * DAY;
const IDLE: i64 = 12 * HOUR;
const VALUE: i64 = 15 * MINUTE;
const LONGEST_WAIT: i64 = 15 * MINUTE;
/// Requests already on their way when a new value was given.
const LATE: i64 = MINUTE;

/// The form of the file (B-18), and the one before, which had nothing of
/// agents and is brought to this one; one of another form is not opened.
const FORM: i64 = 5;
const BEFORE: i64 = 4;

/// What a passkey opened, by its table, and of whose login one is.
const OPENED: [(&str, &str); 3] = [
    ("session", "login"),
    (
        "code",
        "(SELECT t.login FROM task t WHERE t.id = code.task)",
    ),
    (
        "token",
        "(SELECT t.login FROM task t WHERE t.id = token.task)",
    ),
];

/// What leads to more of them, and is kept though a passkey is revoked, for
/// it is recorded or may be: closed (1) from the confirmation, and for good
/// (2) once the revoking is carried out. Only allowing anew opens a task.
const LEADS: [&str; 2] = ["allowing", "task"];

const TABLES: &str = "
CREATE TABLE IF NOT EXISTS login (
    id TEXT PRIMARY KEY, failures INTEGER NOT NULL DEFAULT 0,
    wait_from INTEGER NOT NULL DEFAULT 0, wait_until INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE TABLE IF NOT EXISTS mapped (
    login TEXT NOT NULL REFERENCES login(id), kernel TEXT NOT NULL, entity TEXT NOT NULL,
    PRIMARY KEY (login, kernel), UNIQUE (kernel, entity)
) STRICT;
CREATE TABLE IF NOT EXISTS invitation (
    secret TEXT PRIMARY KEY, entity TEXT NOT NULL UNIQUE, login TEXT NOT NULL REFERENCES login(id),
    made INTEGER NOT NULL, used INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE TABLE IF NOT EXISTS passkey (
    handle TEXT PRIMARY KEY, login TEXT NOT NULL REFERENCES login(id), owner TEXT NOT NULL UNIQUE,
    credential TEXT NOT NULL UNIQUE, key TEXT NOT NULL,
    request_key TEXT NOT NULL, invitation TEXT, live INTEGER NOT NULL DEFAULT 0,
    entity TEXT NOT NULL UNIQUE, made INTEGER NOT NULL, used INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS revoking (
    handle TEXT PRIMARY KEY REFERENCES passkey(handle) ON DELETE CASCADE,
    request_key TEXT NOT NULL, actor TEXT NOT NULL, reason TEXT,
    invitation TEXT, invitation_key TEXT
) STRICT;
CREATE TABLE IF NOT EXISTS session (
    id INTEGER PRIMARY KEY, login TEXT NOT NULL REFERENCES login(id),
    value TEXT NOT NULL UNIQUE, made INTEGER NOT NULL,
    since INTEGER NOT NULL, used INTEGER NOT NULL, closed INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE TABLE IF NOT EXISTS earlier (
    value TEXT PRIMARY KEY, session INTEGER NOT NULL REFERENCES session(id) ON DELETE CASCADE,
    until INTEGER NOT NULL
) STRICT;
";

pub struct Logins(Connection);

/// Who an invitation is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invited {
    pub login: String,
    /// The invitation's own entity in the kernel.
    pub invitation: String,
}

/// A passkey made, its registering not yet known to be recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    /// Opaque: how the kernel names it.
    pub handle: String,
    pub login: String,
    /// What the device was given for its owner: one for each passkey, since a
    /// device puts a second of the same owner in place of its first.
    pub owner: String,
    pub credential: String,
    pub key: String,
    /// Under which it is submitted, again after a crash.
    pub request_key: String,
    pub invitation: Option<String>,
    /// Its own entity in the kernel.
    pub entity: String,
    pub made: i64,
}

/// A passkey that logs in, as its person tells it from their others: a
/// device's name is never kept (D-343).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub handle: String,
    pub entity: String,
    pub made: i64,
    /// When it was last shown.
    pub used: i64,
}

/// A passkey whose revoking is confirmed, and not yet known to be recorded:
/// it opens nothing meanwhile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Revoking {
    pub handle: String,
    pub login: String,
    pub entity: String,
    /// Under which it is submitted, again after a crash.
    pub request_key: String,
    /// Who confirmed it, and why.
    pub actor: String,
    pub reason: Option<String>,
    /// The invitation it follows, and the request key of that: it is revoked
    /// only once the invitation is recorded.
    pub invitation: Option<(String, String)>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Session {
    pub login: String,
    /// The value to show from now on, where it is a new one.
    pub renewed: Option<String>,
}

/// Never its value: whoever holds it is let in.
impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let renewed = self.renewed.is_some();
        let mut of = f.debug_struct("Session");
        of.field("login", &self.login).field("renewed", &renewed);
        of.finish()
    }
}

/// 256 bits of the operating system's, in hexadecimal.
pub fn secret() -> Result<String> {
    random::<32>()
}

/// An identifier that says nothing: 128 bits.
pub fn opaque() -> Result<String> {
    random::<16>()
}

fn random<const N: usize>() -> Result<String> {
    let mut bytes = [0_u8; N];
    getrandom::fill(&mut bytes).map_err(|e| Error::ToSqlConversionFailure(Box::new(e)))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

fn fingerprint(value: &str) -> String {
    sha256(value.as_bytes())
}

impl Logins {
    /// Those of the organisation kept in `folder`.
    pub fn open(folder: &Path) -> Result<Logins> {
        let mut db = Connection::open(folder.join("logins.sqlite"))?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "FULL")?;
        db.pragma_update(None, "secure_delete", "ON")?;
        db.pragma_update(None, "foreign_keys", "ON")?;
        let form: i64 = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
        let find = "SELECT count(*) FROM sqlite_schema";
        let tables: i64 = db.query_row(find, [], |r| r.get(0))?;
        if form != FORM {
            if form != BEFORE && (form, tables) != (0, 0) {
                return Err(Error::InvalidParameterName(format!(
                    "the file is of the form {form}, not {FORM}"
                )));
            }
            // Whole, or as it was.
            let all = db.transaction()?;
            all.execute_batch(TABLES)?;
            all.execute_batch(agents::TABLES)?;
            all.pragma_update(None, "user_version", FORM)?;
            all.commit()?;
        }
        Ok(Logins(db))
    }

    /// The login an entity of a kernel has.
    pub fn login_of(&self, kernel: &str, entity: &str) -> Result<Option<String>> {
        let find = "SELECT login FROM mapped WHERE kernel = ?1 AND entity = ?2";
        let found = self.0.query_row(find, [kernel, entity], |r| r.get(0));
        found.optional()
    }

    /// A login for an entity of a kernel, or the one it has.
    pub fn login(&mut self, kernel: &str, entity: &str) -> Result<String> {
        if let Some(login) = self.login_of(kernel, entity)? {
            return Ok(login);
        }
        let login = opaque()?;
        let all = self.0.transaction()?;
        all.execute("INSERT INTO login (id) VALUES (?1)", [&login])?;
        let map = "INSERT INTO mapped (login, kernel, entity) VALUES (?1, ?2, ?3)";
        all.execute(map, [&login, kernel, entity])?;
        all.commit()?;
        Ok(login)
    }

    /// Who a login is in a kernel.
    pub fn entity(&self, login: &str, kernel: &str) -> Result<Option<String>> {
        let find = "SELECT entity FROM mapped WHERE login = ?1 AND kernel = ?2";
        let found = self.0.query_row(find, [login, kernel], |r| r.get(0));
        found.optional()
    }

    /// The secret of the link that lets its holder register a passkey. Made
    /// again for the same invitation, the one before opens nothing; nor does
    /// a link of any earlier invitation of the login ([`Logins::invited`]).
    pub fn invite(&mut self, login: &str, invitation: &str, now: i64) -> Result<String> {
        let secret = secret()?;
        let all = self.0.transaction()?;
        // Kept anew, so that it is the newest.
        let before = "DELETE FROM invitation WHERE entity = ?1 AND used = 0";
        all.execute(before, [invitation])?;
        let keep = "INSERT INTO invitation (secret, entity, login, made) VALUES (?1, ?2, ?3, ?4)
                    ON CONFLICT (entity) DO NOTHING";
        let of = params![fingerprint(&secret), invitation, login, now];
        all.execute(keep, of)?;
        all.commit()?;
        Ok(secret)
    }

    /// The invitation was refused: it never was.
    pub fn uninvite(&mut self, invitation: &str) -> Result<()> {
        let forget = "DELETE FROM invitation WHERE entity = ?1 AND used = 0";
        self.0.execute(forget, [invitation]).map(|_| ())
    }

    /// `None`: no such invitation, one used, one past its 72 hours, one
    /// followed by a newer — whoever holds an old link comes in no more —, or one
    /// for a login that has a passkey — never said which. Inviting one again
    /// revokes those they had; so no link opens a login in use.
    pub fn invited(&self, secret: &str, now: i64) -> Result<Option<Invited>> {
        let find = "SELECT login, entity FROM invitation i
                    WHERE secret = ?1 AND used = 0 AND abs(?2 - made) < ?3
                    AND NOT EXISTS (SELECT 1 FROM invitation n
                        WHERE n.login = i.login AND n.rowid > i.rowid)
                    AND NOT EXISTS (SELECT 1 FROM passkey p WHERE login = i.login AND live = 1
                        AND NOT EXISTS (SELECT 1 FROM revoking WHERE handle = p.handle))";
        let of = params![fingerprint(secret), now, INVITATION];
        let found = self.0.query_row(find, of, |r| {
            Ok(Invited {
                login: r.get(0)?,
                invitation: r.get(1)?,
            })
        });
        found.optional()
    }

    /// A new link in place of one never used, where nobody can log in yet; it
    /// ends when the first would have.
    pub fn invite_again(&mut self) -> Result<Option<String>> {
        let secret = secret()?;
        let again = "UPDATE invitation SET secret = ?1 WHERE used = 0
                     AND NOT EXISTS (SELECT 1 FROM passkey) AND (SELECT count(*) FROM invitation) = 1";
        let changed = self.0.execute(again, [fingerprint(&secret)])?;
        Ok((changed == 1).then_some(secret))
    }

    /// Before its registering is submitted, so that after a crash it is
    /// carried out, not lost (D-344).
    pub fn wait(&mut self, of: &Waiting) -> Result<()> {
        let keep =
            "INSERT INTO passkey (handle, login, owner, credential, key, request_key, invitation,
                                  entity, made, used)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)";
        let Waiting {
            handle,
            login,
            owner,
            credential,
            key,
            request_key,
            invitation,
            entity,
            made,
        } = of;
        let of = params![
            handle,
            login,
            owner,
            credential,
            key,
            request_key,
            invitation,
            entity,
            made
        ];
        self.0.execute(keep, of).map(|_| ())
    }

    pub fn waiting(&self) -> Result<Vec<Waiting>> {
        let mut find = self.0.prepare(
            "SELECT handle, login, owner, credential, key, request_key, invitation, entity, made
             FROM passkey WHERE live = 0 ORDER BY rowid",
        )?;
        let read = |r: &Row<'_>| {
            Ok(Waiting {
                handle: r.get(0)?,
                login: r.get(1)?,
                owner: r.get(2)?,
                credential: r.get(3)?,
                key: r.get(4)?,
                request_key: r.get(5)?,
                invitation: r.get(6)?,
                entity: r.get(7)?,
                made: r.get(8)?,
            })
        };
        find.query_map([], read)?.collect()
    }

    /// Its registering is recorded: from now on it logs in, and its
    /// invitation is used. Twice changes nothing.
    pub fn live(&mut self, handle: &str) -> Result<()> {
        let all = self.0.transaction()?;
        all.execute("UPDATE passkey SET live = 1 WHERE handle = ?1", [handle])?;
        let used = "UPDATE invitation SET used = 1
                    WHERE entity = (SELECT invitation FROM passkey WHERE handle = ?1)";
        all.execute(used, [handle])?;
        all.commit()
    }

    /// Its registering was refused: it never was.
    pub fn forget(&mut self, handle: &str) -> Result<()> {
        let forget = "DELETE FROM passkey WHERE handle = ?1 AND live = 0";
        self.0.execute(forget, [handle]).map(|_| ())
    }

    /// The passkeys a login logs in with, in the order they were made.
    pub fn held(&self, login: &str) -> Result<Vec<Held>> {
        let find = "SELECT handle, entity, made, used FROM passkey WHERE login = ?1 AND live = 1
                    AND handle NOT IN (SELECT handle FROM revoking) ORDER BY rowid";
        let mut find = self.0.prepare(find)?;
        let read = |r: &Row<'_>| {
            Ok(Held {
                handle: r.get(0)?,
                entity: r.get(1)?,
                made: r.get(2)?,
                used: r.get(3)?,
            })
        };
        find.query_map([login], read)?.collect()
    }

    /// Whose passkey an entity of the kernel is; `None` also of one revoked.
    pub fn holder(&self, passkey: &str) -> Result<Option<String>> {
        let find = "SELECT login FROM passkey WHERE entity = ?1 AND live = 1";
        let found = self.0.query_row(find, [passkey], |r| r.get(0));
        found.optional()
    }

    /// Before their revoking is submitted, all or none (D-344): from now on
    /// they open nothing, nor does any session of their login there is, nor
    /// a token of its agents, nor a code; and no allowing begun leads to one
    /// (F-74, point 4).
    pub fn revoke(&mut self, all: &[Revoking]) -> Result<()> {
        let keep = "INSERT INTO revoking
                    (handle, request_key, actor, reason, invitation, invitation_key)
                    VALUES (?1, ?2, ?3, ?4, ?5, ?6)";
        let tx = self.0.transaction()?;
        for of in all {
            let (invitation, its_key) = of.invitation.clone().unzip();
            let kept = params![
                of.handle,
                of.request_key,
                of.actor,
                of.reason,
                invitation,
                its_key
            ];
            tx.execute(keep, kept)?;
            for (table, whose) in OPENED {
                let close = format!("UPDATE {table} SET closed = 1 WHERE {whose} = ?1");
                tx.execute(&close, [&of.login])?;
            }
            for table in LEADS {
                let close = "SET closed = 1 WHERE closed = 0 AND login = ?1";
                tx.execute(&format!("UPDATE {table} {close}"), [&of.login])?;
            }
        }
        tx.commit()
    }

    pub fn revoking(&self) -> Result<Vec<Revoking>> {
        let mut find = self.0.prepare(
            "SELECT handle, login, entity, r.request_key, actor, reason, r.invitation, invitation_key
             FROM revoking r JOIN passkey USING (handle) ORDER BY r.rowid",
        )?;
        let read = |r: &Row<'_>| {
            Ok(Revoking {
                handle: r.get(0)?,
                login: r.get(1)?,
                entity: r.get(2)?,
                request_key: r.get(3)?,
                actor: r.get(4)?,
                reason: r.get(5)?,
                invitation: r
                    .get::<_, Option<String>>(6)?
                    .zip(r.get::<_, Option<String>>(7)?),
            })
        };
        find.query_map([], read)?.collect()
    }

    /// Its revoking is recorded: nothing is kept of it, and **every session
    /// its login had then ends**, and every code and token of its agents:
    /// which began on the device lost is not known. Twice changes nothing.
    pub fn revoked(&mut self, handle: &str) -> Result<()> {
        let all = self.0.transaction()?;
        for (table, whose) in OPENED {
            let end = format!(
                "DELETE FROM {table} WHERE closed = 1
                 AND {whose} = (SELECT login FROM passkey WHERE handle = ?1)"
            );
            all.execute(&end, [handle])?;
        }
        for table in LEADS {
            let end = "SET closed = 2 WHERE closed = 1
                       AND login = (SELECT login FROM passkey WHERE handle = ?1)";
            all.execute(&format!("UPDATE {table} {end}"), [handle])?;
        }
        all.execute("DELETE FROM passkey WHERE handle = ?1", [handle])?;
        all.commit()
    }

    /// Its revoking was refused: it logs in as before, and with the last of
    /// them what there was of sessions, codes, and tokens opens again.
    pub fn stays(&mut self, handle: &str) -> Result<()> {
        let all = self.0.transaction()?;
        all.execute("DELETE FROM revoking WHERE handle = ?1", [handle])?;
        let leads = LEADS.map(|table| (table, "login"));
        for (table, whose) in OPENED.into_iter().chain(leads) {
            // What an earlier revoking closed for good stays closed.
            let open = format!(
                "UPDATE {table} SET closed = 0
                 WHERE closed = 1 AND {whose} = (SELECT login FROM passkey WHERE handle = ?1)
                 AND {whose} NOT IN (SELECT login FROM revoking JOIN passkey USING (handle))"
            );
            all.execute(&open, [handle])?;
        }
        all.commit()
    }

    /// The passkeys of a login, as devices name them.
    pub fn credentials(&self, login: &str) -> Result<Vec<String>> {
        let find = "SELECT credential FROM passkey WHERE login = ?1 AND live = 1
                    AND handle NOT IN (SELECT handle FROM revoking)";
        let mut find = self.0.prepare(find)?;
        find.query_map([login], |r| r.get(0))?.collect()
    }

    /// Whose a passkey is, by what its device says of its owner: also of one
    /// that waits.
    pub fn owner(&self, owner: &str) -> Result<Option<String>> {
        let find = "SELECT login FROM passkey WHERE owner = ?1";
        let found = self.0.query_row(find, [owner], |r| r.get(0));
        found.optional()
    }

    /// The key kept of a passkey that logs in.
    pub fn key(&self, owner: &str, credential: &str) -> Result<Option<String>> {
        let find = "SELECT key FROM passkey WHERE owner = ?1 AND credential = ?2 AND live = 1
                    AND handle NOT IN (SELECT handle FROM revoking)";
        let found = self.0.query_row(find, [owner, credential], |r| r.get(0));
        found.optional()
    }

    /// It was shown, at `now`; `key`: what that changed of it, if anything.
    pub fn used(&mut self, credential: &str, key: Option<&str>, now: i64) -> Result<()> {
        let keep = "UPDATE passkey SET key = coalesce(?2, key), used = ?3 WHERE credential = ?1";
        self.0
            .execute(keep, params![credential, key, now])
            .map(|_| ())
    }

    /// The seconds a login still waits after failed passkeys: never locked,
    /// only slowed (D-199, D-391).
    pub fn held_back(&self, login: &str, now: i64) -> Result<Option<i64>> {
        let back = "UPDATE login SET wait_until = ?2 + wait_until - wait_from, wait_from = ?2
                    WHERE id = ?1 AND wait_from > ?2";
        self.0.execute(back, params![login, now])?;
        let find = "SELECT wait_until - ?2 FROM login WHERE id = ?1 AND wait_until > ?2";
        let found = self.0.query_row(find, params![login, now], |r| r.get(0));
        found.optional()
    }

    /// From the third failure in a row a second, doubled at each more.
    pub fn failed(&mut self, login: &str, now: i64) -> Result<()> {
        let count = "UPDATE login SET failures = failures + 1 WHERE id = ?1 RETURNING failures";
        let failures: Option<i64> = self.0.query_row(count, [login], |r| r.get(0)).optional()?;
        if let Some(more) = failures.map(|f| f - 3).filter(|m| *m >= 0) {
            let wait = 1_i64 << more.min(20);
            let keep = "UPDATE login SET wait_from = ?2, wait_until = ?3 WHERE id = ?1";
            let until = now + wait.min(LONGEST_WAIT);
            self.0.execute(keep, params![login, now, until])?;
        }
        Ok(())
    }

    /// A passkey proved: failures are counted anew (D-391).
    pub fn proved(&mut self, login: &str) -> Result<()> {
        let clear = "UPDATE login SET failures = 0, wait_from = 0, wait_until = 0 WHERE id = ?1";
        self.0.execute(clear, [login]).map(|_| ())
    }

    /// A session begins. Its value is told once.
    pub fn begin(&mut self, login: &str, now: i64) -> Result<String> {
        let value = secret()?;
        let all = self.0.transaction()?;
        // Those that ended are not kept.
        let ended = "DELETE FROM session WHERE used <= ?1 OR since <= ?2";
        all.execute(ended, params![now - IDLE, now - SESSION])?;
        let begin = "INSERT INTO session (login, value, made, since, used)
                     VALUES (?1, ?2, ?3, ?3, ?3)";
        all.execute(begin, params![login, fingerprint(&value), now])?;
        all.commit()?;
        Ok(value)
    }

    /// Whose session a value opens; `None` where it opens none.
    pub fn session(&mut self, value: &str, now: i64) -> Result<Option<Session>> {
        let of = fingerprint(value);
        let find =
            "SELECT id, login, made, since, used, NULL FROM session WHERE value = ?1 AND closed = 0
                    UNION ALL
                    SELECT s.id, s.login, s.made, s.since, s.used, e.until
                    FROM earlier e JOIN session s ON s.id = e.session
                    WHERE e.value = ?1 AND s.closed = 0";
        let found = self.0.query_row(find, [&of], |r| {
            let one: (i64, String, i64, i64, i64, Option<i64>) = (
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
            );
            Ok(one)
        });
        let Some((id, login, made, since, used, until)) = found.optional()? else {
            return Ok(None);
        };
        // The one before is judged by its distance from now, either way: a clock
        // set back opens it no longer.
        let late = until.is_some_and(|until| (now - (until - LATE)).abs() > LATE);
        if late || now >= used + IDLE || now >= since + SESSION {
            self.0.execute("DELETE FROM session WHERE id = ?1", [id])?;
            return Ok(None);
        }
        if now <= used - IDLE || now <= since - SESSION {
            return Ok(None);
        }
        // Once a minute is enough to know when it was last used.
        if now >= used + MINUTE {
            let seen = "UPDATE session SET used = ?2 WHERE id = ?1";
            self.0.execute(seen, params![id, now])?;
        }
        if until.is_some() || (now - made).abs() < VALUE {
            let renewed = None;
            return Ok(Some(Session { login, renewed }));
        }
        let next = secret()?;
        let all = self.0.transaction()?;
        let keep = "INSERT INTO earlier (value, session, until) VALUES (?1, ?2, ?3)";
        all.execute(keep, params![of, id, now + LATE])?;
        let renew = "UPDATE session SET value = ?2, made = ?3 WHERE id = ?1";
        all.execute(renew, params![id, fingerprint(&next), now])?;
        all.commit()?;
        let renewed = Some(next);
        Ok(Some(Session { login, renewed }))
    }

    /// Logging out: from this moment none of its values opens anything.
    pub fn end(&mut self, value: &str) -> Result<()> {
        let end = "DELETE FROM session WHERE value = ?1
                   OR id = (SELECT session FROM earlier WHERE value = ?1)";
        self.0.execute(end, [fingerprint(value)]).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn logins(name: &str) -> (Logins, String) {
        let at = std::env::temp_dir().join(format!("uniti-logins-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("a folder");
        let mut logins = Logins::open(&at).expect("open");
        let sari = logins.login("main", "sari").expect("a login");
        assert_eq!(logins.login("main", "sari"), Ok(sari.clone()));
        (logins, sari)
    }

    pub(crate) fn passkey(login: &str, n: &str, invitation: Option<&str>) -> Waiting {
        Waiting {
            handle: format!("handle {n}"),
            login: login.into(),
            owner: format!("owner {n}"),
            credential: format!("credential {n}"),
            key: "{}".into(),
            request_key: format!("key {n}"),
            invitation: invitation.map(Into::into),
            entity: format!("entity {n}"),
            made: 0,
        }
    }

    #[test]
    fn an_invitation_is_used_once_and_lives_72_hours() {
        let (mut l, sari) = logins("invitation");
        let secret = l.invite(&sari, "invitation 1", 1000).expect("invited");
        let for_sari = Some(Invited {
            login: sari.clone(),
            invitation: "invitation 1".into(),
        });
        assert_eq!(l.invited(&secret, 1000 + INVITATION - 1), Ok(for_sari));
        assert_eq!(l.invited(&secret, 1000 + INVITATION), Ok(None));
        assert_eq!(l.invited("another", 1000), Ok(None));

        // A passkey logs in only once its registering is recorded.
        let of = passkey(&sari, "1", Some("invitation 1"));
        l.wait(&of).expect("kept");
        assert_eq!(l.waiting(), Ok(vec![of]));
        assert_eq!(l.key("owner 1", "credential 1"), Ok(None));
        for _ in 0..2 {
            l.live("handle 1").expect("live");
        }
        assert_eq!(l.key("owner 1", "credential 1"), Ok(Some("{}".into())));
        assert_eq!(l.key("another", "credential 1"), Ok(None));
        assert_eq!(l.waiting(), Ok(vec![]));
        assert_eq!(l.invited(&secret, 1001), Ok(None));

        // One refused never was; one that logs in is not forgotten so.
        l.wait(&passkey(&sari, "2", None)).expect("kept");
        l.forget("handle 2").expect("forgotten");
        l.forget("handle 1").expect("asked");
        assert_eq!(l.credentials(&sari), Ok(vec!["credential 1".into()]));
    }

    #[test]
    fn a_link_opens_no_login_in_use_and_is_replaced_by_the_next() {
        let (mut l, sari) = logins("in-use");
        let open = |l: &Logins, s: &str| l.invited(s, 1).expect("read").is_some();
        let first = l.invite(&sari, "invitation 1", 0).expect("invited");
        let again = l.invite(&sari, "invitation 1", 0).expect("invited");
        assert_eq!((open(&l, &first), open(&l, &again)), (false, true));
        l.uninvite("invitation 1").expect("forgotten");
        assert!(!open(&l, &again));

        // The older of two opens nothing from when the newer is made; also
        // not once the newer is used, and what was made with it is revoked.
        let one = l.invite(&sari, "invitation 2", 0).expect("invited");
        assert!(open(&l, &one));
        let other = l.invite(&sari, "invitation 3", 0).expect("invited");
        assert!(!open(&l, &one) && open(&l, &other));
        l.uninvite("invitation 3").expect("refused");
        assert!(open(&l, &one), "the newer never was");
        let other = l.invite(&sari, "invitation 3", 0).expect("invited");
        l.wait(&passkey(&sari, "1", Some("invitation 3")))
            .expect("kept");
        assert!(open(&l, &other));
        l.live("handle 1").expect("live");
        l.revoked("handle 1").expect("revoked");
        assert!(!open(&l, &one) && !open(&l, &other));
    }

    #[test]
    fn a_passkey_revoked_opens_nothing_and_ends_every_session() {
        let (mut l, sari) = logins("revoked");
        for n in ["1", "2"] {
            l.wait(&passkey(&sari, n, None)).expect("kept");
            l.live(&format!("handle {n}")).expect("live");
        }
        l.used("credential 2", None, 70).expect("kept");
        let held = |l: &Logins| -> Vec<(String, i64)> {
            let all = l.held(&sari).expect("read").into_iter();
            all.map(|h| (h.entity, h.used)).collect()
        };
        assert_eq!(held(&l), [("entity 1".into(), 0), ("entity 2".into(), 70)]);
        let session = l.begin(&sari, 0).expect("a session");
        let invited = l.invite(&sari, "invitation 1", 0).expect("invited");

        let of = Revoking {
            handle: "handle 1".into(),
            login: sari.clone(),
            entity: "entity 1".into(),
            request_key: "key".into(),
            actor: "sari".into(),
            reason: None,
            invitation: Some(("invitation 1".into(), "key 1".into())),
        };
        // Not known to be recorded: it opens nothing already, and is not lost.
        l.revoke(std::slice::from_ref(&of)).expect("kept");
        assert_eq!(l.revoking(), Ok(vec![of.clone()]));
        assert_eq!(l.key("owner 1", "credential 1"), Ok(None));
        assert_eq!(held(&l), [("entity 2".into(), 70)]);
        assert_eq!(l.session(&session, 1), Ok(None), "nor a session there was");
        l.stays("handle 1").expect("refused");
        assert_eq!(l.key("owner 1", "credential 1"), Ok(Some("{}".into())));
        assert!(l.session(&session, 1).expect("read").is_some());

        l.revoke(&[of]).expect("kept");
        let since = l.begin(&sari, 1).expect("a session");
        for _ in 0..2 {
            l.revoked("handle 1").expect("carried out");
        }
        assert_eq!((l.revoking(), l.owner("owner 1")), (Ok(vec![]), Ok(None)));
        assert_eq!(l.holder("entity 1"), Ok(None));
        assert_eq!(l.session(&session, 1), Ok(None));
        let since = l.session(&since, 1).expect("read");
        assert!(since.is_some(), "begun since, with the other");
        assert_eq!(l.invited(&invited, 1), Ok(None), "one is left");
    }

    #[test]
    fn failed_passkeys_are_slowed_and_never_locked() {
        let (mut l, sari) = logins("slowed");
        let mut waits = Vec::new();
        for _ in 0..14 {
            l.failed(&sari, 1000).expect("counted");
            waits.push(l.held_back(&sari, 1000).expect("read").unwrap_or(0));
        }
        let doubled = [0, 0, 1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 900, 900];
        assert_eq!(waits, doubled);
        assert_eq!(l.held_back(&sari, 1900), Ok(None));
        // A clock set back a day: she waits no longer than she would have.
        l.failed(&sari, 100_000).expect("counted");
        assert_eq!(l.held_back(&sari, 13_600), Ok(Some(900)));
        assert_eq!(l.held_back(&sari, 14_499), Ok(Some(1)));
        assert_eq!(l.held_back(&sari, 14_500), Ok(None));
        l.proved(&sari).expect("cleared");
        l.failed(&sari, 1900).expect("counted");
        assert_eq!(l.held_back(&sari, 1900), Ok(None), "cleared by a success");
    }

    #[test]
    fn a_session_ends_when_unused_after_seven_days_and_when_logged_out() {
        let (mut l, sari) = logins("session");
        let value = l.begin(&sari, 0).expect("a session");
        assert_eq!(l.session("another", 1), Ok(None));
        assert_eq!(l.session(&value, IDLE), Ok(None), "12 hours unused");
        assert_eq!(l.session(&value, 1), Ok(None), "ended for good");

        let mut value = l.begin(&sari, 0).expect("a session");
        let mut now = 0;
        while now + 10 * HOUR < SESSION {
            now += 10 * HOUR;
            let s = l.session(&value, now).expect("read").expect("open");
            value = s.renewed.expect("a new value");
        }
        assert_eq!(l.session(&value, SESSION), Ok(None), "7 days");

        let value = l.begin(&sari, 0).expect("a session");
        l.end(&value).expect("ended");
        assert_eq!(l.session(&value, 1), Ok(None));
    }

    #[test]
    fn a_value_is_renewed_and_two_who_hold_one_session_lose_it() {
        let (mut l, sari) = logins("renewed");
        let open = |l: &mut Logins, value: &str, now| l.session(value, now).expect("read");
        let first = l.begin(&sari, 0).expect("a session");
        let s = open(&mut l, &first, VALUE - 1).expect("open");
        assert_eq!(s.renewed, None);
        let second = open(&mut l, &first, VALUE).and_then(|s| s.renewed);
        let second = second.expect("a new value");

        // On its way beside it, the first still opens, and gives nothing.
        let beside = open(&mut l, &first, VALUE + LATE).expect("open");
        assert_eq!(beside.renewed, None);
        // Used on, however often renewed since, by one who took it: when the
        // first is shown again, it ends for both.
        let third = open(&mut l, &second, 2 * VALUE).and_then(|s| s.renewed);
        let third = third.expect("a new value");
        assert!(open(&mut l, &third, 2 * VALUE + LATE + 1).is_some());
        assert!(open(&mut l, &first, 2 * VALUE + LATE + 2).is_none());
        assert!(open(&mut l, &third, 2 * VALUE + LATE + 3).is_none());
    }

    #[test]
    fn a_clock_set_back_opens_no_value_of_before() {
        let (mut l, sari) = logins("back");
        let first = l.begin(&sari, DAY).expect("a session");
        let second = l.session(&first, DAY + VALUE).expect("read");
        let second = second.and_then(|s| s.renewed).expect("a new value");
        let back = DAY + VALUE - 11 * 60 * 60;
        assert_eq!(l.session(&first, back), Ok(None));
        assert_eq!(l.session(&second, back), Ok(None), "two hold it");
    }

    #[test]
    fn a_clock_behind_for_a_moment_ends_nothing() {
        let (mut l, sari) = logins("clock");
        let now = 50 * 365 * DAY;
        let secret = l.invite(&sari, "invitation 1", now).expect("invited");
        let value = l.begin(&sari, now).expect("a session");
        // The server starts in 1970, and is asked with a guess and with both.
        for guess in [secret.as_str(), "a guess"] {
            assert_eq!(l.invited(guess, 0), Ok(None));
        }
        assert_eq!(l.session(&value, 0), Ok(None));
        assert!(l.invited(&secret, now + 1).expect("read").is_some());
        assert!(l.session(&value, now + 1).expect("read").is_some());
        // Made while the clock ran ahead, neither outlives it for long.
        assert_eq!(l.invited(&secret, now - INVITATION), Ok(None));
        assert_eq!(l.session(&value, now - IDLE), Ok(None));
    }

    #[test]
    fn a_link_never_used_is_made_again_while_nobody_can_log_in() {
        let (mut l, sari) = logins("again");
        let first = l.invite(&sari, "invitation 1", 0).expect("invited");
        let again = l.invite_again().expect("made").expect("a link");
        assert_eq!(l.invited(&first, 1), Ok(None));
        assert!(l.invited(&again, 1).expect("read").is_some());
        assert_eq!(
            l.invited(&again, INVITATION),
            Ok(None),
            "no longer than the first"
        );
        l.wait(&passkey(&sari, "1", Some("invitation 1")))
            .expect("kept");
        assert_eq!(l.invite_again(), Ok(None));
    }

    #[test]
    fn a_file_of_another_form_is_not_opened() {
        let at = std::env::temp_dir().join(format!("uniti-logins-form-{}", std::process::id()));
        std::fs::create_dir_all(&at).expect("a folder");
        let l = Logins::open(&at).expect("open");
        // Nor is one with no number, of before it was given.
        for form in [FORM + 1, BEFORE - 1, 0] {
            l.0.pragma_update(None, "user_version", form).expect("set");
            assert!(Logins::open(&at).is_err());
        }
    }

    #[test]
    fn what_is_shown_to_come_in_is_not_in_the_file() {
        let (mut l, sari) = logins("file");
        let secret = l.invite(&sari, "invitation 1", 0).expect("invited");
        let value = l.begin(&sari, 0).expect("a session");
        let all: String = [
            "SELECT group_concat(secret) FROM invitation",
            "SELECT group_concat(value) FROM session",
        ]
        .iter()
        .map(|q| {
            l.0.query_row(q, [], |r| r.get::<_, String>(0))
                .expect("read")
        })
        .collect();
        assert!(!all.contains(&secret) && !all.contains(&value));
        assert_eq!(all.matches("sha256:").count(), 2);
    }
}
