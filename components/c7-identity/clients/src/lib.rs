//! C7 — Identity: **what OAuth asks of a request**, and what is published of
//! this server, for the agents that people allow. Nothing is kept or
//! recorded here, and nothing fetched: a request, a client's document, and
//! this server's address are read, and judged.
//!
//! Specification (v1.0.6): `specification/spec/3-components/c7-identity.md`,
//! "Who comes", points 1, 5, 6, 9; its exact writing is F-73
//! (`docs/findings.md`). From outside: OAuth 2.1 (its draft 18), with RFC
//! 7636, 8414, 8707, 9207, and 9728; Client ID Metadata Documents (its draft
//! 3); and MCP's authorization.
//!
//! - [`Server`]: the addresses a token may be for, and the metadata.
//! - [`Client`]: a client as its document says it is, and where it returns.
//! - [`asked`]: a request to allow one. **What is wrong with the client, or
//!   with where it returns, is told here and leads nowhere** ([`Refused`]).
//! - [`Exchange`]: a request to exchange a code for a token.
//!
//! *Not yet:* a person's own application; a client that authenticates.

mod client;
mod document;
mod exchange;
mod params;
mod request;
mod server;

pub use client::{Client, Goes, NotFit};
pub use exchange::{Bound, Exchange};
pub use request::{Asked, Refused, Wrong, asked};
pub use server::{Address, SCOPE, Server};

/// What is told to a client, in OAuth's own words (F-73, point 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidRequest,
    InvalidClient,
    /// A code not known, used, too old, or shown by whoever may not.
    InvalidGrant,
    /// Of an address that is not this server's, or not the code's.
    InvalidTarget,
    UnsupportedGrantType,
    UnsupportedResponseType,
}

impl Error {
    pub fn word(self) -> &'static str {
        match self {
            Error::InvalidRequest => "invalid_request",
            Error::InvalidClient => "invalid_client",
            Error::InvalidGrant => "invalid_grant",
            Error::InvalidTarget => "invalid_target",
            Error::UnsupportedGrantType => "unsupported_grant_type",
            Error::UnsupportedResponseType => "unsupported_response_type",
        }
    }
}
