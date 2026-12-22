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
//! **A session's value is short-lived** (D-391: 15 minutes): the first
//! request after that gets a new one. The one before still opens until the
//! new one has been used, for an answer may be lost on its way; used later
//! than that, two hold what one was given, and the session ends.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, Row, params};
use shared::canonical::sha256;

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
/// Requests already on their way when a new value was first used.
const LATE: i64 = MINUTE;

const TABLES: &str = "
CREATE TABLE IF NOT EXISTS login (
    id TEXT PRIMARY KEY, failures INTEGER NOT NULL DEFAULT 0, wait_until INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE TABLE IF NOT EXISTS mapped (
    login TEXT NOT NULL REFERENCES login(id), kernel TEXT NOT NULL, entity TEXT NOT NULL,
    PRIMARY KEY (login, kernel), UNIQUE (kernel, entity)
) STRICT;
CREATE TABLE IF NOT EXISTS invitation (
    secret TEXT PRIMARY KEY, entity TEXT NOT NULL UNIQUE, login TEXT NOT NULL REFERENCES login(id),
    until INTEGER NOT NULL, used INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE TABLE IF NOT EXISTS passkey (
    handle TEXT PRIMARY KEY, login TEXT NOT NULL REFERENCES login(id),
    credential TEXT NOT NULL UNIQUE, key TEXT NOT NULL,
    request_key TEXT NOT NULL, invitation TEXT, live INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE TABLE IF NOT EXISTS session (
    id INTEGER PRIMARY KEY, login TEXT NOT NULL REFERENCES login(id),
    value TEXT NOT NULL UNIQUE, made INTEGER NOT NULL, first_used INTEGER,
    before TEXT UNIQUE, since INTEGER NOT NULL, used INTEGER NOT NULL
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
    pub credential: String,
    pub key: String,
    /// Under which it is submitted, again after a crash.
    pub request_key: String,
    pub invitation: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub login: String,
    /// The value to show from now on, where it is a new one.
    pub renewed: Option<String>,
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
        let db = Connection::open(folder.join("logins.sqlite"))?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "FULL")?;
        db.pragma_update(None, "secure_delete", "ON")?;
        db.pragma_update(None, "foreign_keys", "ON")?;
        db.execute_batch(TABLES)?;
        Ok(Logins(db))
    }

    /// A login for an entity of a kernel, or the one it has.
    pub fn login(&mut self, kernel: &str, entity: &str) -> Result<String> {
        let find = "SELECT login FROM mapped WHERE kernel = ?1 AND entity = ?2";
        let found = self.0.query_row(find, [kernel, entity], |r| r.get(0));
        if let Some(login) = found.optional()? {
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

    /// The secret of the link that lets its holder register a passkey.
    pub fn invite(&mut self, login: &str, invitation: &str, now: i64) -> Result<String> {
        let secret = secret()?;
        let keep = "INSERT INTO invitation (secret, entity, login, until) VALUES (?1, ?2, ?3, ?4)";
        let of = params![fingerprint(&secret), invitation, login, now + INVITATION];
        self.0.execute(keep, of)?;
        Ok(secret)
    }

    /// `None`: no such invitation, one used, or one past its 72 hours —
    /// never said which.
    pub fn invited(&self, secret: &str, now: i64) -> Result<Option<Invited>> {
        let find = "SELECT login, entity FROM invitation
                    WHERE secret = ?1 AND used = 0 AND until > ?2";
        let of = params![fingerprint(secret), now];
        let found = self.0.query_row(find, of, |r| {
            Ok(Invited {
                login: r.get(0)?,
                invitation: r.get(1)?,
            })
        });
        found.optional()
    }

    /// Before its registering is submitted, so that after a crash it is
    /// carried out, not lost (D-344).
    pub fn wait(&mut self, of: &Waiting) -> Result<()> {
        let keep = "INSERT INTO passkey (handle, login, credential, key, request_key, invitation)
                    VALUES (?1, ?2, ?3, ?4, ?5, ?6)";
        let Waiting {
            handle,
            login,
            credential,
            key,
            request_key,
            invitation,
        } = of;
        let of = params![handle, login, credential, key, request_key, invitation];
        self.0.execute(keep, of).map(|_| ())
    }

    pub fn waiting(&self) -> Result<Vec<Waiting>> {
        let mut find = self.0.prepare(
            "SELECT handle, login, credential, key, request_key, invitation
             FROM passkey WHERE live = 0 ORDER BY rowid",
        )?;
        let read = |r: &Row<'_>| {
            Ok(Waiting {
                handle: r.get(0)?,
                login: r.get(1)?,
                credential: r.get(2)?,
                key: r.get(3)?,
                request_key: r.get(4)?,
                invitation: r.get(5)?,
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

    /// The passkeys of a login, as devices name them.
    pub fn credentials(&self, login: &str) -> Result<Vec<String>> {
        let find = "SELECT credential FROM passkey WHERE login = ?1 AND live = 1";
        let mut find = self.0.prepare(find)?;
        find.query_map([login], |r| r.get(0))?.collect()
    }

    /// The key kept of a passkey that logs in to this login.
    pub fn key(&self, login: &str, credential: &str) -> Result<Option<String>> {
        let find = "SELECT key FROM passkey WHERE login = ?1 AND credential = ?2 AND live = 1";
        let found = self.0.query_row(find, [login, credential], |r| r.get(0));
        found.optional()
    }

    /// What its use changed of it.
    pub fn used(&mut self, credential: &str, key: &str) -> Result<()> {
        let keep = "UPDATE passkey SET key = ?2 WHERE credential = ?1";
        self.0.execute(keep, [credential, key]).map(|_| ())
    }

    /// The seconds a login still waits after failed passkeys: never locked,
    /// only slowed (D-199, D-391).
    pub fn held_back(&self, login: &str, now: i64) -> Result<Option<i64>> {
        let find = "SELECT wait_until - ?2 FROM login WHERE id = ?1 AND wait_until > ?2";
        let found = self.0.query_row(find, params![login, now], |r| r.get(0));
        let left: Option<i64> = found.optional()?;
        // A clock set back never makes the wait longer than the longest.
        Ok(left.map(|left| left.min(LONGEST_WAIT)))
    }

    /// From the third failure in a row a second, doubled at each more.
    pub fn failed(&mut self, login: &str, now: i64) -> Result<()> {
        let count = "UPDATE login SET failures = failures + 1 WHERE id = ?1 RETURNING failures";
        let failures: Option<i64> = self.0.query_row(count, [login], |r| r.get(0)).optional()?;
        if let Some(more) = failures.map(|f| f - 3).filter(|m| *m >= 0) {
            let wait = 1_i64 << more.min(20);
            let keep = "UPDATE login SET wait_until = ?2 WHERE id = ?1";
            let until = now + wait.min(LONGEST_WAIT);
            self.0.execute(keep, params![login, until])?;
        }
        Ok(())
    }

    /// A passkey proved: the count is cleared, and a session begins. Its
    /// value is told once.
    pub fn begin(&mut self, login: &str, now: i64) -> Result<String> {
        let value = secret()?;
        let all = self.0.transaction()?;
        let clear = "UPDATE login SET failures = 0, wait_until = 0 WHERE id = ?1";
        all.execute(clear, [login])?;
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
        let find = "SELECT id, login, value = ?1, made, first_used, since, used
                    FROM session WHERE value = ?1 OR before = ?1";
        let found = self.0.query_row(find, [&of], |r| {
            let one: (i64, String, bool, i64, Option<i64>, i64, i64) = (
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
            );
            Ok(one)
        });
        let Some((id, login, newest, made, first_used, since, used)) = found.optional()? else {
            return Ok(None);
        };
        let late = !newest && first_used.is_some_and(|at| now > at + LATE);
        if now >= used + IDLE || now >= since + SESSION || late {
            self.0.execute("DELETE FROM session WHERE id = ?1", [id])?;
            return Ok(None);
        }
        if newest && first_used.is_none() {
            let seen = "UPDATE session SET first_used = ?2 WHERE id = ?1";
            self.0.execute(seen, params![id, now])?;
        }
        // Once a minute is enough to know when it was last used.
        if now >= used + MINUTE {
            let seen = "UPDATE session SET used = ?2 WHERE id = ?1";
            self.0.execute(seen, params![id, now])?;
        }
        // One whose new value never arrived is given another.
        let lost = !newest && first_used.is_none() && now >= made + LATE;
        let renewed = if (newest && now >= made + VALUE) || lost {
            let next = secret()?;
            let renew = "UPDATE session SET before = ?2, value = ?3, made = ?4, first_used = NULL
                         WHERE id = ?1";
            let with = params![id, of, fingerprint(&next), now];
            self.0.execute(renew, with)?;
            Some(next)
        } else {
            None
        };
        Ok(Some(Session { login, renewed }))
    }

    /// Logging out: from this moment none of its values opens anything.
    pub fn end(&mut self, value: &str) -> Result<()> {
        let end = "DELETE FROM session WHERE value = ?1 OR before = ?1";
        self.0.execute(end, [fingerprint(value)]).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn logins(name: &str) -> (Logins, String) {
        let at = std::env::temp_dir().join(format!("uniti-logins-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("a folder");
        let mut logins = Logins::open(&at).expect("open");
        let sari = logins.login("main", "sari").expect("a login");
        assert_eq!(logins.login("main", "sari"), Ok(sari.clone()));
        (logins, sari)
    }

    fn passkey(login: &str, n: &str, invitation: Option<&str>) -> Waiting {
        Waiting {
            handle: format!("handle {n}"),
            login: login.into(),
            credential: format!("credential {n}"),
            key: "{}".into(),
            request_key: format!("key {n}"),
            invitation: invitation.map(Into::into),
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
        assert_eq!(l.key(&sari, "credential 1"), Ok(None));
        for _ in 0..2 {
            l.live("handle 1").expect("live");
        }
        assert_eq!(l.key(&sari, "credential 1"), Ok(Some("{}".into())));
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
        assert_eq!(l.held_back(&sari, 0), Ok(Some(900)), "a clock set back");
        l.begin(&sari, 1900).expect("a session");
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
    fn a_value_is_renewed_and_the_one_before_does_not_live_on() {
        let (mut l, sari) = logins("renewed");
        let open = |l: &mut Logins, value: &str, now| l.session(value, now).expect("read");
        let first = l.begin(&sari, 0).expect("a session");
        let s = open(&mut l, &first, VALUE - 1).expect("open");
        assert_eq!(s.renewed, None);
        let second = open(&mut l, &first, VALUE).and_then(|s| s.renewed);
        let second = second.expect("a new value");

        // Sent beside it, the first still opens; where the second never
        // arrived, another is given.
        assert_eq!(open(&mut l, &first, VALUE + 1).expect("open").renewed, None);
        let third = open(&mut l, &first, VALUE + LATE).and_then(|s| s.renewed);
        let third = third.expect("another");
        assert!(open(&mut l, &second, VALUE + LATE).is_none(), "never used");

        // Once the third is used, the first is late, then stolen.
        let now = VALUE + LATE + 1;
        assert!(open(&mut l, &third, now).is_some());
        assert!(open(&mut l, &first, now + LATE).is_some());
        assert!(open(&mut l, &first, now + LATE + 1).is_none());
        assert!(open(&mut l, &third, now + LATE + 1).is_none(), "both ended");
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
