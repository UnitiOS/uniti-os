//! The door crate of **C7 — Identity** — the only part of the component that
//! other components may use (D-323).
//!
//! Keeps the credentials between the organisation and every party outside it, recognising who comes.
//!
//! Specification: `specification/spec/3-components/c7-identity.md`, "Its doors".
//! Each door is a public module `door_<number>`, numbered as in that table,
//! and listed in `component.toml` (D-324, D-394).

pub use identity_people::{Pages, Question, Refused, With};

/// Those who come to one organisation.
pub struct People(identity_people::People);

/// **The program's alone**, when it starts (B-4).
pub mod start {
    use std::path::Path;

    pub use identity_people::NotFit;

    use crate::{Pages, People, Refused, With};

    /// The logins kept in the organisation's `folder`, for the address its
    /// people reach it at, as `http://localhost:8081`: the one their passkeys
    /// are bound to.
    pub fn open(folder: &Path, address: &str, pages: Pages) -> Result<People, String> {
        identity_people::People::open(folder, address, pages).map(People)
    }

    /// A client known in advance, by its identifier and its document, each
    /// time the people are opened. *A trial gives its own stand-in, and no
    /// program a real one yet* (F-75, proposed); without one, no agent can be
    /// allowed.
    pub fn knows(people: &mut People, identifier: &str, document: &str) -> Result<(), NotFit> {
        people.0.knows(identifier, document)
    }

    /// Before anyone comes: what a crash broke off is carried out (D-344).
    pub fn catch_up(people: &mut People, with: &mut With<'_>) -> Result<(), Refused> {
        people.0.catch_up(with)
    }
}

/// **Door 1 — recognise a request** (D-172, D-343), as far as slice 4 of
/// stage 1: a person's session, from the browser → the person, in the kernel
/// asked; an agent's token, at the address it came to → its client, the
/// agent, on whose behalf, and its task (F-73). `now`: the instant the
/// request came. Called by the doors in (C6).
pub mod door_1 {
    pub use identity_people::{Address, Agent, Recognised};

    use crate::{People, Refused};

    pub fn recognise(people: &mut People, session: &str, now: i64) -> Result<Recognised, Refused> {
        people.0.recognise(session, now)
    }

    pub fn agent(people: &People, token: &str, at: Address, now: i64) -> Result<Agent, Refused> {
        people.0.agent(token, at, now)
    }
}

/// **Door 7 — the authorisation server** (D-200, D-343; F-73): the metadata
/// OAuth requires, the same for whoever asks; and a client's code → a token
/// for its agent. *Not yet:* a person's own application. Carried by the doors
/// in (C6).
pub mod door_7 {
    pub use identity_people::{NotGiven, OAuthError, Published, SCOPE, Token};

    use crate::People;

    /// `form`: what the client posts.
    pub fn exchange(people: &mut People, form: &str, now: i64) -> Result<Token, NotGiven> {
        people.0.exchange(form, now)
    }

    pub fn published(people: &People) -> Published {
        people.0.published()
    }
}

/// **Door 8 — the login page** (D-174, D-199): its files; a passkey asked
/// for, and shown → a session, its value told once; and logging out. Carried
/// by the doors in (C6).
pub mod door_8 {
    use crate::{Pages, People, Question, Refused, With};

    pub fn pages(people: &People) -> &Pages {
        people.0.pages()
    }

    pub fn ask(people: &mut People, now: i64) -> Result<Question, Refused> {
        people.0.ask(now)
    }

    /// `answered`: the question's number, and what the browser gave.
    pub fn answer(
        people: &mut People,
        with: &mut With<'_>,
        answered: (&str, &str),
        now: i64,
    ) -> Result<String, Refused> {
        people.0.answer(with, answered, now)
    }

    pub fn out(people: &mut People, session: &str) -> Result<(), Refused> {
        people.0.out(session)
    }
}

/// **Door 9 — the page "allow this client"** (D-175, D-178; F-74): what a
/// client asks a person, shown with them as reader; then the touch of their
/// passkey, bound to what was shown and to the end they chose → the client
/// allowed, and an address to go to, with a code. *Not yet:* a workflow, an
/// advance approval. Carried by the doors in (C6).
pub mod door_9 {
    pub use identity_people::{Allowed, Comes, Goes, OAuthError, Until, Wants, Wrong};

    use kernel::Id;

    use crate::{People, Question, Refused, With};

    /// `of`: who is logged in, and the query the client sent them with.
    pub fn shown(
        people: &mut People,
        with: &mut With<'_>,
        of: (&Id, &str),
        now: i64,
    ) -> Result<Comes, Refused> {
        people.0.to_allow(with, of, now)
    }

    /// `shown`: the fingerprint of what the page showed, and the end chosen,
    /// where none stands.
    pub fn ask(
        people: &mut People,
        with: &mut With<'_>,
        of: (&Id, &str),
        shown: (&str, Option<i64>),
        now: i64,
    ) -> Result<Question, Refused> {
        people.0.ask_to_allow(with, of, shown, now)
    }

    /// `answered`: the question's number, and what the browser gave.
    pub fn allow(
        people: &mut People,
        with: &mut With<'_>,
        person: &Id,
        answered: (&str, &str),
        now: i64,
    ) -> Result<Allowed, Refused> {
        people.0.allow(with, person, answered, now)
    }
}

/// **Door 10 — registering a passkey** (D-176, D-343), from an invitation →
/// a question to the browser; its answer → the passkey registered, and a
/// session begun; or adding one: a passkey they have, shown, and then another made.
/// With it the page of a person's own passkeys (F-55). Carried by the doors
/// in (C6).
pub mod door_10 {
    pub use identity_people::Held;

    use kernel::Id;

    use crate::{People, Question, Refused, With};

    /// Those `person` logs in with, for themselves alone.
    pub fn passkeys(people: &People, person: &Id) -> Result<Vec<Held>, Refused> {
        people.0.passkeys(person)
    }

    /// Asks for one they have.
    pub fn ask(people: &mut People, person: &Id, now: i64) -> Result<Question, Refused> {
        people.0.ask_to_add(person, now)
    }

    /// One they have, shown → a question to make another.
    pub fn may_add(
        people: &mut People,
        with: &mut With<'_>,
        person: &Id,
        answered: (&str, &str),
        now: i64,
    ) -> Result<Question, Refused> {
        people.0.may_add(with, person, answered, now)
    }

    pub fn add(
        people: &mut People,
        with: &mut With<'_>,
        person: &Id,
        answered: (&str, &str),
        now: i64,
    ) -> Result<(), Refused> {
        people.0.add(with, person, answered, now)
    }

    /// In place of `add`: a link for another device, its secret told once.
    /// `question`: the one `may_add` gave.
    pub fn link(
        people: &mut People,
        person: &Id,
        question: &str,
        now: i64,
    ) -> Result<String, Refused> {
        people.0.link_to_add(person, question, now)
    }

    /// That link, opened there by whoever holds it → a question to make one.
    pub fn linked(
        people: &mut People,
        with: &mut With<'_>,
        secret: &str,
        now: i64,
    ) -> Result<Question, Refused> {
        people.0.ask_by_link(with, secret, now)
    }

    /// The one made there → registered, and a session begun.
    pub fn add_there(
        people: &mut People,
        with: &mut With<'_>,
        answered: (&str, &str),
        now: i64,
    ) -> Result<String, Refused> {
        people.0.add_by_link(with, answered, now)
    }

    pub fn invited(
        people: &mut People,
        with: &mut With<'_>,
        invitation: &str,
        now: i64,
    ) -> Result<Question, Refused> {
        people.0.invited(with, invitation, now)
    }

    /// `answered`: the question's number, and what the browser gave.
    pub fn register(
        people: &mut People,
        with: &mut With<'_>,
        answered: (&str, &str),
        now: i64,
    ) -> Result<String, Refused> {
        people.0.register(with, answered, now)
    }
}

/// **Door 11 — a link to confirm** (D-173, D-354): made by identity at the
/// request of the client, through the doors in, naming the act that awaits;
/// it holds no secret. *Not yet:* any act but inviting,
/// revoking a passkey, and approving one proposal; a list.
pub mod door_11 {
    use write_gate::door_1::Sent;

    use crate::{People, Refused};

    /// What the page states itself of the acts confirmed: each kind of
    /// action, and the part of it that nobody is asked for.
    pub use identity_people::STATED;

    /// Whether acts of this kind are confirmed here.
    pub fn confirms(kind: &str) -> bool {
        identity_people::confirms(kind)
    }

    /// `sent`: the act as its person's client gave it, its actor the person.
    pub fn link(people: &mut People, sent: Sent, now: i64) -> Result<String, Refused> {
        people.0.link(sent, now)
    }

    /// The same, for the client of an agent, which proposed what is approved
    /// and hands the link on. `sent`: as if its person asked, who alone can
    /// open it. These are counted apart, so that no agent takes the place of
    /// what its person began; and one that waits for the same proposal is
    /// given again.
    pub fn handed(people: &mut People, sent: Sent, now: i64) -> Result<String, Refused> {
        people.0.handed(sent, now)
    }
}

/// **Door 12 — the confirmation page** (D-173, D-178, D-354), for one act:
/// what is shown, released with the person as reader; then the touch of
/// their passkey, bound to the fingerprint of what was shown → the act
/// recorded, and carried out. `person`: who is logged in. Carried by the
/// doors in (C6).
pub mod door_12 {
    pub use identity_people::{Done, Drafted, Installs, Module, Shown, Stands, Words};

    use kernel::Id;

    use crate::{People, Question, Refused, With};

    pub fn shown(
        people: &mut People,
        with: &mut With<'_>,
        of: (&Id, &str),
        now: i64,
    ) -> Result<Shown, Refused> {
        people.0.shown(with, of, now)
    }

    /// `of`: the act, and the fingerprint of what the page showed.
    pub fn ask(
        people: &mut People,
        with: &mut With<'_>,
        person: &Id,
        of: (&str, &str),
        now: i64,
    ) -> Result<Question, Refused> {
        people.0.ask_to_confirm(with, person, of, now)
    }

    /// Whether the act this question confirms revokes a passkey of the person
    /// it was put to. The question stays open.
    pub fn revokes_own(people: &People, person: &Id, question: &str, now: i64) -> bool {
        people.0.revokes_own(person, question, now)
    }

    /// `answered`: the question's number, and what the browser gave.
    pub fn confirm(
        people: &mut People,
        with: &mut With<'_>,
        person: &Id,
        answered: (&str, &str),
        now: i64,
    ) -> Result<Done, Refused> {
        people.0.confirm(with, person, answered, now)
    }

    /// The modules there are, and which are installed (F-98).
    pub fn modules(people: &People, with: &With<'_>, person: &Id) -> Result<Vec<Module>, Refused> {
        people.0.modules(with, person)
    }

    /// `of`: a module, and its version, as the page showed it.
    pub fn ask_to_install(
        people: &mut People,
        with: &With<'_>,
        person: &Id,
        of: (&str, &str),
        now: i64,
    ) -> Result<Question, Refused> {
        people.0.ask_to_install(with, person, of, now)
    }

    /// Their passkey shown: installed, or why not.
    pub fn install(
        people: &mut People,
        with: &mut With<'_>,
        person: &Id,
        answered: (&str, &str),
        now: i64,
    ) -> Result<Installs, Refused> {
        people.0.install(with, person, answered, now)
    }
}

/// **Door 13 — found an organisation** (D-345, D-354, D-364): by the
/// operator, who starts the program on the server. *In a trial alone* (B-13),
/// and in no release: a trial, the founder's link once more, and an agent let
/// in on the founder's word; all but the first refused of any kernel but a
/// test kernel.
pub mod door_13 {
    pub use identity_people::{Founded, Founding, NotFounded};
    #[cfg(feature = "trial")]
    pub use tried::*;

    use std::path::Path;

    use model_store::ModelStore;
    use module_lifecycle::Sets;
    use reactions_and_clock::Clock;

    use crate::People;

    /// The organisation, its main kernel made in `at`.
    pub fn found(
        people: &mut People,
        at: &Path,
        of: (&ModelStore, &Sets<'_>, &Clock),
        founding: &Founding,
    ) -> Result<Founded, NotFounded> {
        identity_people::found(&mut people.0, at, of, founding)
    }

    /// Apart, so that a release holds not even the names of it.
    #[cfg(feature = "trial")]
    mod tried {
        pub use identity_people::{Corrected, Proposed};

        use std::path::Path;

        use kernel::{Id, Kernel};
        use model_store::ModelStore;
        use module_lifecycle::Sets;
        use reactions_and_clock::Clock;

        use super::{Founded, Founding, NotFounded};
        use crate::{People, With};

        /// The founder's link once more, for a trial stopped before it was
        /// used; it ends when the first would have. `None` once someone can
        /// log in.
        pub fn invite_again(people: &mut People, of: &Kernel) -> Result<Option<String>, String> {
            people.0.invite_again(of)
        }

        /// In a trial: an agent the founder allowed, and what it proposes,
        /// each waiting for the founder's yes (B-32). Called at a later
        /// second than the founding; `of`: the founder, and when it was.
        pub fn example(
            with: &mut With<'_>,
            of: (&Id, i64),
            all: Vec<Proposed>,
        ) -> Result<Vec<Id>, String> {
            example_correcting(with, of, all, Vec::new())
        }

        /// The same, and corrections it proposes of what the founder recorded.
        pub fn example_correcting(
            with: &mut With<'_>,
            of: (&Id, i64),
            all: Vec<Proposed>,
            corrected: Vec<Corrected>,
        ) -> Result<Vec<Id>, String> {
            identity_people::example(with, of, all, corrected)
        }

        /// A trial organisation, its test kernel made in `at`.
        pub fn trial(
            people: &mut People,
            at: &Path,
            of: (&ModelStore, &Sets<'_>, &Clock),
            founding: &Founding,
            application: &str,
        ) -> Result<Founded, NotFounded> {
            identity_people::trial(&mut people.0, at, of, founding, application)
        }
    }
}
