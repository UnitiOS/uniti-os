//! C6 — Doors in: **the shape of what comes in and of what goes out**, over
//! HTTP with JSON.
//!
//! Specification (v1.0.6): `specification/spec/3-components/c6-doors-in.md`,
//! "Writing in", points 1 – 4, and "Reading out", points 1 and 2; its exact
//! writing is F-50 (`docs/findings.md`).
//!
//! **Shape is changed, content never** (D-194, point 3): what can be read is
//! carried on as written, for its judge to accept or refuse; what cannot be
//! read as a request at all is refused here, `not_readable`, and never
//! guessed. Nothing of who acts is read from a request.

pub mod agents;
mod answer;
mod call;
mod drafts;
mod envelope;
mod login;
pub mod mcp;
mod modules;
pub mod openapi;
pub mod reading;
pub mod tools;
mod value;

pub use answer::{answer, closed, mentions, proposed, refused, rejected, warned, warnings_told};
pub use call::{Asked, FACTS, FACTS_OF_AGENT, action, approval, given, page, proposal};
pub use drafts::{Drafting, discarded, draft, draft_of, drafting, drafts, not_made};
pub use login::{Answered, act, answered, asked, asks, invitation, linked, logged, shown};
pub use login::{added, done, link, link_made, passkeys, question};
pub use modules::{installed, modules, not_installed, wanted};

/// A refusal at the door (D-194, point 3): for a mechanism, never for
/// content; nothing is recorded, and no request key used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: Code,
    /// For a person, in English. It never repeats what was sent.
    pub why: String,
}

/// The codes of the doors' own refusals, of the one catalogue (§4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    NotRecognised,
    /// What was shown failed too often: tried again after so many seconds
    /// (D-199).
    Slowed(i64),
    /// A count over its limit, for so many seconds (D-199).
    RateLimit(i64),
    /// Writing held back after too many rejections (D-199).
    HeldBack(i64),
    NotReadable,
    TooLarge,
    /// Asked as known after the present (D-101).
    TimeInFuture,
    /// A part of what is confirmed is closed to the person (D-178).
    ConfirmationClosed,
    /// What is confirmed is no longer what was shown (F-52).
    ConfirmationChanged,
    /// A fault of the system; nothing recorded.
    SystemError,
    /// A fault, and it is not known whether it was recorded (F-32).
    RecordingUnknown,
}

impl Code {
    pub fn word(self) -> &'static str {
        match self {
            Code::NotRecognised => "not_recognised",
            Code::Slowed(_) => "slowed",
            Code::RateLimit(_) => "rate_limit",
            Code::HeldBack(_) => "held_back",
            Code::NotReadable => "not_readable",
            Code::TooLarge => "too_large",
            Code::TimeInFuture => "time_in_future",
            Code::ConfirmationClosed => "confirmation_closed",
            Code::ConfirmationChanged => "confirmation_changed",
            Code::SystemError => "system_error",
            Code::RecordingUnknown => "recording_unknown",
        }
    }

    /// Whether it may be tried again, as the catalogue marks it.
    pub fn again(self) -> &'static str {
        match self {
            Code::NotRecognised | Code::ConfirmationClosed => "person_needed",
            Code::NotReadable | Code::TooLarge | Code::TimeInFuture | Code::ConfirmationChanged => {
                "after_change"
            }
            Code::SystemError => "as_is",
            Code::Slowed(_) | Code::RateLimit(_) | Code::HeldBack(_) | Code::RecordingUnknown => {
                "after_wait"
            }
        }
    }

    /// The seconds to wait, where they are known.
    pub fn wait(self) -> Option<i64> {
        match self {
            Code::Slowed(wait) | Code::RateLimit(wait) | Code::HeldBack(wait) => Some(wait),
            _ => None,
        }
    }

    pub fn status(self) -> u16 {
        match self {
            Code::NotRecognised => 401,
            Code::Slowed(_) | Code::RateLimit(_) | Code::HeldBack(_) => 429,
            Code::NotReadable | Code::TimeInFuture => 400,
            Code::TooLarge => 413,
            Code::ConfirmationClosed => 403,
            Code::ConfirmationChanged => 409,
            Code::SystemError | Code::RecordingUnknown => 503,
        }
    }
}

pub(crate) fn unread(why: impl Into<String>) -> Refusal {
    Refusal {
        code: Code::NotReadable,
        why: why.into(),
    }
}
