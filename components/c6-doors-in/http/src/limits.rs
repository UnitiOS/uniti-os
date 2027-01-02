//! **The limits of mechanism** (D-199; their exact writing F-57): how the
//! doors keep the machine safe from too much, without judging meaning.
//!
//! Counted per person once they are known, per address of origin before, and
//! for the whole organisation. **A person's agents are counted together and
//! apart from the person** (F-83). **Nothing here is kept**: a restart sets every
//! count to zero, and one that counts nothing any more is forgotten (D-230).
//!
//! *Not yet:* the load of questions, counted in the evaluator's work, with
//! free questions (stage 2); the operator changing a limit for one client;
//! the summary told to administrators (D-220), with "my list" (stage 3).

use std::collections::{HashMap, VecDeque};
use std::hash::{BuildHasher, RandomState};
use std::net::{IpAddr, Ipv6Addr};
use std::time::Duration;

use doors_in_shape::{Code, Refusal};

/// So many a second, and so many at once.
#[derive(Clone, Copy)]
struct Rate {
    a_second: u32,
    at_once: u32,
}

/// Of the specification, all assumptions until the load test.
const PERSON: Rate = Rate {
    a_second: 20,
    at_once: 100,
};
const WRITING: Rate = Rate {
    a_second: 10,
    at_once: 10,
};
const REJECTED: usize = 100;
const REJECTED_WITHIN: Duration = Duration::from_secs(10 * 60);
const HELD: Duration = Duration::from_secs(10 * 60);

/// Ours (F-57). Many people may share one address: an office, a mobile
/// network.
const ORIGIN: Rate = Rate {
    a_second: 50,
    at_once: 300,
};
/// About what one machine composes: a page takes 4 to 10 ms.
const ORGANISATION: Rate = Rate {
    a_second: 100,
    at_once: 500,
};
/// All agents of the organisation together: half, so that people always come
/// in (F-83).
const AGENTS: Rate = Rate {
    a_second: 50,
    at_once: 250,
};
/// Requests of one caller not answered yet, and of all, behind the doors,
/// which take one at a time.
const WAITING: usize = 8;
const WAITING_IN_ALL: usize = 64;
/// Of these, at most so many of those not known.
const WAITING_UNKNOWN: usize = 32;
/// Of agents as many; and of both together, so that what is left is people's.
const WAITING_AGENTS: usize = 32;
const WAITING_NO_PERSON: usize = 48;
/// Connections open at once; a server is given 1,024 files by default.
const CONNECTIONS: usize = 100;
const CONNECTIONS_IN_ALL: usize = 500;
/// A passkey, an invitation, or a link not recognised: from this one on the
/// address waits a second, doubled at each more, as a login does (D-391).
const FAILURES: u32 = 10;
const LONGEST: Duration = Duration::from_secs(15 * 60);
/// Addresses and sessions remembered: addresses beyond it are counted as one,
/// and a session is asked of identity again.
const REMEMBERED: usize = 10_000;
/// The log is told of one limit once in this time, at most.
pub const TOLD_EVERY: Duration = Duration::from_secs(60);

/// Who is counted.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Caller {
    /// Known by a session: their entity, and the hash of the session. One
    /// client serves them yet, the shell; so the count per client and login
    /// is one per person. **Only what is not recognised is counted per
    /// session**: so whoever guesses in one of a person's sessions does not
    /// slow their others.
    Person(String, u64),
    /// Known by a token: the person an agent acts for. The count of a task's
    /// client and person has the limits of that of all agents of the person,
    /// which is always full first: so one count is kept, of these (F-83).
    Agent(String),
    /// Not known: where they come from.
    Origin(IpAddr),
}

/// An address as it is counted: of the sixth version, the network a home or
/// an office is given whole, or one caller has as many as they like.
pub fn origin(of: IpAddr) -> IpAddr {
    match of.to_canonical() {
        IpAddr::V6(ip) => {
            let [a, b, c, d, ..] = ip.segments();
            Ipv6Addr::new(a, b, c, d, 0, 0, 0, 0).into()
        }
        ip => ip,
    }
}

/// How full a rate is: until when what was taken fills it.
#[derive(Clone, Copy, Default)]
struct Filled(Duration);

impl Filled {
    fn take(&mut self, of: Rate, now: Duration) -> Result<(), Duration> {
        let one = Duration::from_secs(1) / of.a_second;
        let then = self.0.max(now) + one;
        let room = now + one * of.at_once;
        if then > room {
            return Err(then - room);
        }
        self.0 = then;
        Ok(())
    }
}

/// What was shown and not recognised.
#[derive(Clone, Copy, Default)]
struct Failed {
    times: u32,
    /// Whoever fails here waits until then.
    slowed: Duration,
}

impl Failed {
    fn counts(&self, now: Duration) -> bool {
        self.times > 0 && self.slowed + LONGEST > now
    }

    fn passed(&self, why: &str, now: Duration) -> Result<(), Refusal> {
        match self.slowed.checked_sub(now) {
            Some(wait) if !wait.is_zero() => Err(over(Code::Slowed, wait, why)),
            _ => Ok(()),
        }
    }

    fn again(&mut self, now: Duration) {
        if !self.counts(now) {
            self.times = 0;
        }
        self.times += 1;
        let more = self.times.saturating_sub(FAILURES);
        self.slowed = match self.times >= FAILURES {
            true => now + Duration::from_secs(1 << more.min(20)).min(LONGEST),
            // Remembered from here, and not waited for.
            false => now,
        };
    }
}

#[derive(Default)]
struct Count {
    requests: Filled,
    writing: Filled,
    rejected: VecDeque<Duration>,
    /// Writing is held back until then.
    held: Duration,
    failed: Failed,
    waiting: usize,
    connections: usize,
}

impl Count {
    fn not_held(&self, now: Duration) -> Result<(), Refusal> {
        match self.held.checked_sub(now) {
            Some(wait) if !wait.is_zero() => {
                let why = "too many actions were rejected, so recording is held back";
                Err(over(Code::HeldBack, wait, why))
            }
            _ => Ok(()),
        }
    }

    /// One more action of theirs.
    fn writes(&mut self, now: Duration) -> Result<(), Refusal> {
        let why = "too many actions in a short time";
        let taken = self.writing.take(WRITING, now);
        taken.map_err(|wait| over(Code::RateLimit, wait, why))
    }

    /// Whether anything of it is still counted.
    fn counts(&self, now: Duration) -> bool {
        let forgotten = |t: Duration, after: Duration| t + after <= now;
        self.waiting > 0
            || self.connections > 0
            || self.requests.0 > now
            || self.writing.0 > now
            || self.held > now
            || self.failed.counts(now)
            || (self.rejected.back()).is_some_and(|t| !forgotten(*t, REJECTED_WITHIN))
    }
}

/// What a request asks beside being answered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Asks {
    /// An action is submitted.
    pub writes: bool,
    /// It may be what nobody is held back from, revoking one's own passkey.
    /// Only those behind the doors can tell, and ask [`Limits::held`] then.
    pub may_revoke: bool,
    /// A passkey, an invitation, or a link is shown.
    pub proves: bool,
    /// It is shown to log in: nobody needs to who is logged in, so they too
    /// wait for the address, or a new login would be a way to guess on.
    pub logs_in: bool,
}

#[derive(Default)]
pub struct Limits {
    /// Never one with another, however many addresses are counted.
    persons: HashMap<String, Count>,
    /// All agents of one person, by the person.
    agents: HashMap<String, Count>,
    origins: HashMap<IpAddr, Count>,
    /// What failed in a session, by its hash.
    sessions: HashMap<u64, Failed>,
    /// Every address beyond those remembered.
    others: Count,
    organisation: Filled,
    of_agents: Filled,
    waiting: usize,
    waiting_unknown: usize,
    waiting_agents: usize,
    connections: usize,
    /// Whose a session is, by its hash: so that a person is counted as
    /// themselves before anything behind the doors is asked. The session
    /// itself is not kept, and opens nothing here.
    known: HashMap<u64, String>,
    /// The same of a token: whom its agent acts for.
    tokens: HashMap<u64, String>,
    hashed: RandomState,
    /// When the log was told of each limit, and how often it was met since.
    told: HashMap<&'static str, (Option<Duration>, u64)>,
}

/// What a visitor is told who has too much open at once.
pub fn too_many_open() -> Refusal {
    over(Code::RateLimit, Duration::ZERO, "too much is asked at once")
}

fn over(code: fn(i64) -> Code, wait: Duration, why: &str) -> Refusal {
    // Whole seconds, never fewer than are needed.
    let wait = i64::try_from(wait.as_secs()).unwrap_or(i64::MAX - 1) + 1;
    Refusal {
        code: code(wait),
        why: format!("{why}; try again in {wait} s"),
    }
}

/// The count of a person, or of their agents.
fn named<'c>(all: &'c mut HashMap<String, Count>, person: &str, now: Duration) -> &'c mut Count {
    if !all.contains_key(person) && all.len() >= REMEMBERED {
        all.retain(|_, c| c.counts(now));
    }
    all.entry(person.to_owned()).or_default()
}

/// What is shown is whose, as far as is remembered.
fn learn(known: &mut HashMap<u64, String>, shown: u64, of: Option<&str>) {
    match of {
        Some(person) => {
            if known.len() >= REMEMBERED {
                known.clear();
            }
            known.insert(shown, person.to_owned());
        }
        None => {
            known.remove(&shown);
        }
    }
}

impl Limits {
    fn of(&mut self, caller: &Caller, now: Duration) -> &mut Count {
        match caller {
            Caller::Person(person, _) => named(&mut self.persons, person, now),
            Caller::Agent(person) => named(&mut self.agents, person, now),
            Caller::Origin(from) => {
                if !self.origins.contains_key(from) && self.origins.len() >= REMEMBERED {
                    self.origins.retain(|_, c| c.counts(now));
                }
                if self.origins.len() >= REMEMBERED && !self.origins.contains_key(from) {
                    return &mut self.others;
                }
                self.origins.entry(*from).or_default()
            }
        }
    }

    /// Where what this caller took is given back: one counted among the
    /// others is not found under its own address.
    fn taken(&mut self, caller: &Caller, has: fn(&Count) -> bool) -> Option<&mut Count> {
        let own = match caller {
            Caller::Person(person, _) => self.persons.get_mut(person),
            Caller::Agent(person) => self.agents.get_mut(person),
            Caller::Origin(from) => self.origins.get_mut(from),
        };
        own.filter(|c| has(c))
            .or(Some(&mut self.others).filter(|c| has(c)))
    }

    /// A connection from there, unless there are too many. `None`: of the
    /// proxy, which hands on everybody's; of each, [`Limits::opens`] counts.
    pub fn connects(&mut self, from: Option<IpAddr>, now: Duration) -> bool {
        let room = self.connections < CONNECTIONS_IN_ALL;
        let taken = room && from.is_none_or(|from| self.opens(from, now));
        self.connections += usize::from(taken);
        taken
    }

    pub fn disconnects(&mut self, from: Option<IpAddr>) {
        self.connections -= 1;
        if let Some(from) = from {
            self.closes(from);
        }
    }

    /// One more of what one address has open: a connection, or a request
    /// handed on by the proxy.
    pub fn opens(&mut self, from: IpAddr, now: Duration) -> bool {
        let of = self.of(&Caller::Origin(from), now);
        let room = of.connections < CONNECTIONS;
        of.connections += usize::from(room);
        room
    }

    pub fn closes(&mut self, from: IpAddr) {
        if let Some(of) = self.taken(&Caller::Origin(from), |c| c.connections > 0) {
            of.connections -= 1;
        }
    }

    /// Who shows this session, as far as it is known here. Of more than one,
    /// identity says which is meant, if any.
    pub fn who(&self, sessions: &[String], from: IpAddr) -> Caller {
        if let [one] = sessions
            && let Some(person) = self.known.get(&self.hashed.hash_one(one))
        {
            return self.person(person, one);
        }
        Caller::Origin(from)
    }

    /// This person, in this session.
    pub fn person(&self, person: &str, session: &String) -> Caller {
        Caller::Person(person.to_owned(), self.hashed.hash_one(session))
    }

    /// These sessions are this person's; or nobody's, any more.
    pub fn learn<'s>(&mut self, sessions: impl Iterator<Item = &'s String>, of: Option<&str>) {
        for session in sessions {
            learn(&mut self.known, self.hashed.hash_one(session), of);
        }
    }

    /// Who comes with this token, as far as it is known here: a stranger
    /// until identity has said whose it is.
    pub fn agent(&self, token: Option<&String>, from: IpAddr) -> Caller {
        let person = token.and_then(|t| self.tokens.get(&self.hashed.hash_one(t)));
        person.map_or(Caller::Origin(from), |p| Caller::Agent(p.clone()))
    }

    /// This token is of an agent of this person; or of nobody's, any more.
    pub fn learn_token(&mut self, token: &String, of: Option<&str>) {
        learn(&mut self.tokens, self.hashed.hash_one(token), of);
    }

    /// A session has a new value: what failed in it stays counted.
    pub fn renewed(&mut self, before: &String, after: &String) {
        let [before, after] = [before, after].map(|s| self.hashed.hash_one(s));
        if let Some(failed) = self.sessions.get(&before).copied() {
            self.sessions.insert(after, failed);
        }
    }

    /// Every request, whatever it asks. **One whose caller is not known takes
    /// nothing of the organisation's share**: a flood would close it to those
    /// who are.
    pub fn asked(&mut self, caller: &Caller, now: Duration) -> Result<(), Refusal> {
        let known = !matches!(caller, Caller::Origin(_));
        let rate = if known { PERSON } else { ORIGIN };
        let why = "too many requests in a short time";
        let taken = self.of(caller, now).requests.take(rate, now);
        taken.map_err(|wait| over(Code::RateLimit, wait, why))?;
        if matches!(caller, Caller::Agent(_)) {
            let taken = self.of_agents.take(AGENTS, now);
            let why = "too many requests from the agents of this organisation in a short time";
            taken.map_err(|wait| over(Code::RateLimit, wait, why))?;
        }
        if known {
            let taken = self.organisation.take(ORGANISATION, now);
            let why = "too many requests from this organisation in a short time";
            taken.map_err(|wait| over(Code::RateLimit, wait, why))?;
        }
        Ok(())
    }

    /// One more of this caller's is waited for, until it [`leaves`].
    ///
    /// [`leaves`]: Limits::leaves
    pub fn enters(
        &mut self,
        (caller, from): (&Caller, IpAddr),
        asks: Asks,
        now: Duration,
    ) -> Result<(), Refusal> {
        if let Caller::Person(_, session) = caller
            && asks.proves
            && let Some(failed) = self.sessions.get(session)
        {
            failed.passed("it failed too often", now)?;
        }
        if asks.proves && (asks.logs_in || matches!(caller, Caller::Origin(_))) {
            let failed = self.of(&Caller::Origin(from), now).failed;
            failed.passed("it failed too often from where you are", now)?;
        }
        let of = self.of(caller, now);
        if of.waiting >= WAITING {
            let why = "too many requests of yours are not answered yet";
            return Err(over(Code::RateLimit, Duration::ZERO, why));
        }
        if asks.writes {
            if !asks.may_revoke {
                of.not_held(now)?;
            }
            of.writes(now)?;
        }
        of.waiting += 1;
        Ok(())
    }

    /// One more action of an agent's: only once what it sent is read is it
    /// known that it acts, and it is inside then.
    pub fn writes(&mut self, caller: &Caller, now: Duration) -> Result<(), Refusal> {
        let of = self.of(caller, now);
        of.not_held(now)?;
        of.writes(now)
    }

    /// Whether this person's recording is held back.
    pub fn held(&self, person: &str, now: Duration) -> Result<(), Refusal> {
        self.persons.get(person).map_or(Ok(()), |c| c.not_held(now))
    }

    pub fn leaves(&mut self, caller: &Caller) {
        if let Some(of) = self.taken(caller, |c| c.waiting > 0) {
            of.waiting -= 1;
        }
    }

    /// One more in the line of those behind the doors. Strangers and agents
    /// never fill it whole, nor both together.
    pub fn queues(&mut self, caller: &Caller) -> Result<(), Refusal> {
        let unknown = matches!(caller, Caller::Origin(_));
        let agent = matches!(caller, Caller::Agent(_));
        let no_person = self.waiting_unknown + self.waiting_agents >= WAITING_NO_PERSON;
        if self.waiting >= WAITING_IN_ALL
            || unknown && (no_person || self.waiting_unknown >= WAITING_UNKNOWN)
            || agent && (no_person || self.waiting_agents >= WAITING_AGENTS)
        {
            let why = "too many wait to be answered";
            return Err(over(Code::RateLimit, Duration::ZERO, why));
        }
        self.waiting += 1;
        self.waiting_unknown += usize::from(unknown);
        self.waiting_agents += usize::from(agent);
        Ok(())
    }

    pub fn answered(&mut self, caller: &Caller) {
        self.waiting -= 1;
        self.waiting_unknown -= usize::from(matches!(caller, Caller::Origin(_)));
        self.waiting_agents -= usize::from(matches!(caller, Caller::Agent(_)));
    }

    /// The write gate rejected an action of theirs.
    pub fn rejected(&mut self, caller: &Caller, now: Duration) {
        let of = self.of(caller, now);
        of.rejected.push_back(now);
        while (of.rejected.front()).is_some_and(|t| *t + REJECTED_WITHIN <= now) {
            of.rejected.pop_front();
        }
        if of.rejected.len() >= REJECTED {
            of.rejected.clear();
            of.held = now + HELD;
        }
    }

    /// What was shown from there was not recognised, in this session if they
    /// are logged in. **Slowed, never locked**; and a success clears nothing.
    /// It is counted for the session and for the address, for which wait those
    /// not logged in, and whoever logs in.
    pub fn failed(&mut self, caller: &Caller, from: IpAddr, now: Duration) {
        self.of(&Caller::Origin(from), now).failed.again(now);
        if let Caller::Person(_, session) = caller {
            if self.sessions.len() >= REMEMBERED {
                self.sessions.retain(|_, f| f.counts(now));
            }
            self.sessions.entry(*session).or_default().again(now);
        }
    }

    /// A limit is met. The line for the operator's log, at the first time in a
    /// while (D-220): which limit, and nothing of whom.
    pub fn met(&mut self, limit: &'static str, now: Duration) -> Option<String> {
        let (told, more) = self.told.entry(limit).or_default();
        if told.is_some_and(|t| now < t + TOLD_EVERY) {
            *more += 1;
            return None;
        }
        *told = Some(now);
        Some(format!("limits: `{limit}` is met"))
    }

    /// How often each was met since the log was told of it, once a minute.
    pub fn due(&mut self, now: Duration) -> Vec<String> {
        let mut lines = Vec::new();
        for (limit, (told, more)) in &mut self.told {
            if *more > 0 && told.is_none_or(|t| now >= t + TOLD_EVERY) {
                lines.push(format!("limits: `{limit}` is met {more} times more"));
                (*told, *more) = (Some(now), 0);
            }
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(192, 0, 2, 1));
    const THERE: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(192, 0, 2, 2));
    const WRITES: Asks = Asks {
        writes: true,
        may_revoke: false,
        proves: false,
        logs_in: false,
    };
    const PROVES: Asks = Asks {
        writes: false,
        may_revoke: false,
        proves: true,
        logs_in: false,
    };

    fn s(seconds: u64) -> Duration {
        Duration::from_secs(seconds)
    }

    fn sari() -> Caller {
        Caller::Person("sari".into(), 1)
    }

    /// How many of so many are let by.
    fn passed(times: usize, mut one: impl FnMut() -> Result<(), Refusal>) -> usize {
        (0..times).filter(|_| one().is_ok()).count()
    }

    fn writes(l: &mut Limits, of: &Caller, now: Duration) -> Result<(), Refusal> {
        l.enters((of, HERE), WRITES, now)?;
        l.leaves(of);
        Ok(())
    }

    #[test]
    fn requests_are_counted_per_person_and_per_address_before_that() {
        let mut l = Limits::default();
        assert_eq!(passed(150, || l.asked(&sari(), s(1))), 100);
        let told = l.asked(&sari(), s(1)).expect_err("over");
        assert_eq!(told.code, Code::RateLimit(1));
        // Twenty more in a second; nobody else is held back by hers.
        assert_eq!(passed(50, || l.asked(&sari(), s(2))), 20);
        assert_eq!(l.asked(&Caller::Person("budi".into(), 2), s(2)), Ok(()));
        let here = Caller::Origin(HERE);
        assert_eq!(passed(400, || l.asked(&here, s(2))), 300);
        assert_eq!(l.asked(&Caller::Origin(THERE), s(2)), Ok(()));
        // A flood of nobody known takes nothing of the organisation's.
        assert_eq!(l.asked(&sari(), s(60)), Ok(()));
        let mut l = Limits::default();
        let many = (0..20).map(|n| Caller::Person(n.to_string(), n));
        let all: usize = many.map(|p| passed(100, || l.asked(&p, s(1)))).sum();
        assert_eq!(all, 500);
    }

    #[test]
    fn a_person_is_known_by_their_session_and_forgotten_with_it() {
        let mut l = Limits::default();
        let one = ["a".to_owned(), "b".to_owned()];
        assert_eq!(l.who(&one[1..], HERE), Caller::Origin(HERE));
        l.learn(one[1..].iter(), Some("sari"));
        assert_eq!(l.who(&one[1..], HERE), l.person("sari", &one[1]));
        // Beside another it is not said here who is meant.
        assert_eq!(l.who(&one, HERE), Caller::Origin(HERE));
        l.learn(one.iter(), None);
        assert_eq!(l.who(&one[1..], HERE), Caller::Origin(HERE));
    }

    #[test]
    fn writing_is_held_back_after_a_hundred_rejections_and_reading_is_not() {
        let mut l = Limits::default();
        assert_eq!(passed(15, || writes(&mut l, &sari(), s(1))), 10);
        // Ninety-nine, long ago, and then one: nothing.
        (0..99).for_each(|_| l.rejected(&sari(), s(1)));
        l.rejected(&sari(), s(700));
        assert_eq!(writes(&mut l, &sari(), s(700)), Ok(()));
        (0..99).for_each(|_| l.rejected(&sari(), s(701)));
        let told = writes(&mut l, &sari(), s(711)).expect_err("held back");
        assert_eq!(told.code, Code::HeldBack(591));
        // What may be revoking their own passkey is judged behind the doors.
        let revokes = Asks {
            may_revoke: true,
            ..WRITES
        };
        assert_eq!(l.enters((&sari(), HERE), revokes, s(711)), Ok(()));
        assert_eq!(l.held("sari", s(711)), Err(told));
        assert_eq!(l.held("sari", s(1301)), Ok(()));
        assert_eq!(l.held("budi", s(711)), Ok(()));
        assert_eq!(l.enters((&sari(), HERE), Asks::default(), s(711)), Ok(()));
        assert_eq!(writes(&mut l, &sari(), s(1301)), Ok(()));
    }

    #[test]
    fn the_agents_of_a_person_are_counted_together_and_apart_from_them() {
        let mut l = Limits::default();
        let agent = |of: &str| Caller::Agent(of.to_owned());
        // Two tokens of hers, of two clients, are one count; hers is another.
        let tokens = ["a".to_owned(), "b".to_owned()];
        assert_eq!(l.agent(Some(&tokens[0]), HERE), Caller::Origin(HERE));
        assert_eq!(l.agent(None, HERE), Caller::Origin(HERE));
        tokens.iter().for_each(|t| l.learn_token(t, Some("sari")));
        let both = [0, 1].map(|n| l.agent(Some(&tokens[n]), HERE));
        assert_eq!(both, [agent("sari"), agent("sari")]);
        // A session is no token, nor a token a session.
        assert_eq!(l.who(&tokens[..1], HERE), Caller::Origin(HERE));
        let all: usize = (both.iter()).map(|c| passed(80, || l.asked(c, s(1)))).sum();
        assert_eq!(all, 100);
        assert_eq!(l.asked(&sari(), s(1)), Ok(()));
        l.learn_token(&tokens[0], None);
        assert_eq!(l.agent(Some(&tokens[0]), HERE), Caller::Origin(HERE));

        // Held back together after a hundred rejections, and she is not; nor
        // is another person's agent, though of the same client.
        (0..100).for_each(|_| l.rejected(&both[0], s(1)));
        let told = writes(&mut l, &both[1], s(1)).expect_err("held back");
        assert_eq!(told.code, Code::HeldBack(601));
        assert_eq!(writes(&mut l, &sari(), s(1)), Ok(()));
        assert_eq!(l.held("sari", s(1)), Ok(()));
        assert_eq!(writes(&mut l, &agent("budi"), s(1)), Ok(()));
        assert_eq!(passed(15, || writes(&mut l, &agent("budi"), s(1))), 9);
        let mut enter = |of: &Caller| l.enters((of, HERE), Asks::default(), s(1));
        assert_eq!(passed(20, || enter(&both[1])), 8);
        assert_eq!(enter(&sari()), Ok(()));
    }

    #[test]
    fn agents_take_at_most_half_and_people_always_come_in() {
        let mut l = Limits::default();
        let agents = (0..20).map(|n| Caller::Agent(n.to_string()));
        let all: usize = agents.map(|a| passed(100, || l.asked(&a, s(1)))).sum();
        assert_eq!(all, 250);
        let people = (0..20).map(|n| Caller::Person(n.to_string(), n));
        let all: usize = people.map(|p| passed(100, || l.asked(&p, s(1)))).sum();
        assert_eq!(all, 250);

        let (agent, here) = (Caller::Agent("sari".into()), Caller::Origin(HERE));
        assert_eq!(passed(100, || l.queues(&agent)), 32);
        assert_eq!(passed(100, || l.queues(&here)), 16);
        assert_eq!(passed(100, || l.queues(&sari())), 16);
        l.answered(&agent);
        assert_eq!(l.queues(&here), Ok(()));
        assert!(l.queues(&agent).is_err());
    }

    #[test]
    fn whoever_fails_is_slowed_by_address_never_locked() {
        let mut l = Limits::default();
        let (here, there) = (Caller::Origin(HERE), Caller::Origin(THERE));
        let shows = |l: &mut Limits, of: &Caller, now| {
            let from = if *of == there { THERE } else { HERE };
            l.enters((of, from), PROVES, now)?;
            l.leaves(of);
            Ok::<(), Refusal>(())
        };
        (0..9).for_each(|_| l.failed(&here, HERE, s(10)));
        assert_eq!(shows(&mut l, &here, s(10)), Ok(()));
        l.failed(&here, HERE, s(10));
        l.failed(&here, HERE, s(10));
        let told = shows(&mut l, &here, s(10)).expect_err("slowed");
        assert_eq!(told.code, Code::Slowed(3));
        assert_eq!(shows(&mut l, &there, s(10)), Ok(()));
        // Who is logged in there goes on, and slows only themselves.
        assert_eq!(shows(&mut l, &sari(), s(10)), Ok(()));
        (0..10).for_each(|_| l.failed(&sari(), THERE, s(10)));
        assert!(shows(&mut l, &sari(), s(10)).is_err());
        // Her other session goes on; a new login from there waits.
        let other = Caller::Person("sari".into(), 3);
        assert_eq!(shows(&mut l, &other, s(10)), Ok(()));
        assert!(shows(&mut l, &there, s(10)).is_err());
        // So does whoever logs in there, though logged in already.
        let logs_in = Asks {
            logs_in: true,
            ..PROVES
        };
        assert!(l.enters((&other, THERE), logs_in, s(10)).is_err());
        assert_eq!(shows(&mut l, &here, s(12)), Ok(()));
        // A new value of a session keeps what failed in it.
        let (old, new) = ("old".to_owned(), "new".to_owned());
        let [before, after] = [&old, &new].map(|v| l.person("sari", v));
        (0..10).for_each(|_| l.failed(&before, HERE, s(12)));
        l.renewed(&old, &new);
        assert!(shows(&mut l, &after, s(12)).is_err());
        // At most fifteen minutes, and forgotten after as long again.
        (0..60).for_each(|_| l.failed(&here, HERE, s(20)));
        assert!(shows(&mut l, &here, s(919)).is_err());
        assert_eq!(shows(&mut l, &here, s(920)), Ok(()));
        l.failed(&here, HERE, s(1820));
        assert_eq!(shows(&mut l, &here, s(1820)), Ok(()));
    }

    #[test]
    fn what_waits_and_what_is_open_has_an_end() {
        let mut l = Limits::default();
        let here = Caller::Origin(HERE);
        let mut enter = || l.enters((&here, HERE), Asks::default(), s(1));
        assert_eq!(passed(20, &mut enter), 8);
        l.leaves(&here);
        assert_eq!(l.enters((&here, HERE), Asks::default(), s(1)), Ok(()));
        // Strangers fill half the line at most.
        assert_eq!(passed(100, || l.queues(&here)), 32);
        assert_eq!(passed(100, || l.queues(&sari())), 32);
        l.answered(&here);
        assert_eq!(l.queues(&sari()), Ok(()));
        l.answered(&sari());
        assert_eq!(l.queues(&here), Ok(()));

        let opened = (0..200).filter(|_| l.connects(Some(HERE), s(1))).count();
        assert_eq!(opened, 100);
        l.disconnects(Some(HERE));
        assert!(l.connects(Some(HERE), s(1)) && !l.connects(Some(HERE), s(1)));
        let at = |n: u8| IpAddr::from([198, 51, 100, n]);
        let others = (0..=255).flat_map(|n| [at(n), at(n)]);
        assert_eq!(others.filter(|a| l.connects(Some(*a), s(1))).count(), 400);

        // A proxy's are everybody's: what one visitor has open is counted
        // beside them, and keeps no other out.
        let mut l = Limits::default();
        let opened = (0..200).filter(|_| l.connects(None, s(1))).count();
        assert_eq!(opened, 200);
        assert_eq!((0..200).filter(|_| l.opens(at(1), s(1))).count(), 100);
        assert!(l.opens(at(2), s(1)));
        l.closes(at(1));
        assert!(l.opens(at(1), s(1)) && !l.opens(at(1), s(1)));
    }

    #[test]
    fn a_home_is_one_address_and_what_counts_nothing_is_forgotten() {
        let of = |a: &str| origin(a.parse().expect("an address"));
        assert_eq!(of("2001:db8:1:2:3::4"), of("2001:db8:1:2:ffff::1"));
        assert_ne!(of("2001:db8:1:2::1"), of("2001:db8:1:3::1"));
        assert_eq!(of("::ffff:192.0.2.1"), HERE);

        let mut l = Limits::default();
        let at = |n: u32| Caller::Origin(IpAddr::from(n.to_be_bytes()));
        for n in 0..20_000 {
            assert!(l.asked(&at(n), s(1)).is_ok() || n >= 10_000, "{n}");
        }
        // Full: those beyond are counted as one, and those there as before.
        assert!(l.asked(&at(30_000), s(1)).is_err() && l.asked(&at(1), s(1)).is_ok());
        // Persons are never counted with them, nor with each other.
        (0..100).for_each(|_| l.rejected(&sari(), s(1)));
        assert!(writes(&mut l, &sari(), s(1)).is_err());
        let budi = Caller::Person("budi".into(), 2);
        assert_eq!(l.asked(&budi, s(1)), Ok(()));
        assert_eq!(writes(&mut l, &budi, s(1)), Ok(()));
        // What was taken as one of the others is given back there.
        assert!(l.connects(Some(HERE), s(1)));
        l.disconnects(Some(HERE));
        assert_eq!(l.others.connections, 0);
        assert_eq!(l.origins.len(), REMEMBERED);
        assert_eq!(l.asked(&at(30_000), s(100)), Ok(()));
        assert_eq!(l.origins.len(), 1);
    }

    #[test]
    fn the_log_is_told_once_a_minute_of_each_limit() {
        let mut l = Limits::default();
        let of = "rate_limit";
        assert!(l.met(of, s(0)).is_some());
        assert!((1..60).all(|t| l.met(of, s(t)).is_none()));
        assert!(l.met("slowed", s(5)).is_some());
        assert!(l.due(s(59)).is_empty());
        // Told though it is never met again.
        let told = ["limits: `rate_limit` is met 59 times more"];
        assert_eq!(l.due(s(60)), told);
        assert!(l.due(s(600)).is_empty());
    }
}
