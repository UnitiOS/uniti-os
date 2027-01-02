//! The door crate of **C6 — Doors in** — the only part of the component that
//! other components may use (D-323).
//!
//! Opens the system to outside parties.
//!
//! Specification: `specification/spec/3-components/c6-doors-in.md`, "Its doors".
//! Each door is a public module `door_<number>`, numbered as in that table,
//! and listed in `component.toml` (D-324, D-394): none is built yet, both
//! being for messages from outside (stage 4). The doors to outside parties
//! are not numbered: [`start`] serves them over the network.

pub use doors_in_http::{Error, Opened, Shell};

/// **The program's alone**, when it starts (B-4).
pub mod start {
    use std::net::TcpListener;

    pub use doors_in_http::Again;

    use crate::{Error, Opened, Shell};

    /// Serves a trial organisation (B-13) to this machine alone until the
    /// program ends: a listener on any other address is refused. `again`:
    /// how it is opened again after a fault (F-59).
    pub fn trial(
        listener: TcpListener,
        build: &'static str,
        opened: Opened<'_>,
        again: &dyn Again,
        shell: &Shell,
    ) -> Result<(), Error> {
        let shell = (shell, doors_in_http::Agents::NoDoor);
        doors_in_http::trial(listener, build, opened, again, shell)
    }

    /// Serves an organisation itself, at its `address`, `https://` and a
    /// name, where a proxy on this machine hands on what it is asked; the
    /// listener is this machine's alone, as of a trial. No agent is let in.
    pub fn organisation(
        listener: TcpListener,
        build: &'static str,
        opened: Opened<'_>,
        again: &dyn Again,
        shell: (&Shell, &str),
    ) -> Result<(), Error> {
        doors_in_http::organisation(listener, build, opened, again, shell)
    }

    /// The same of a trial, and agents are let in at `/mcp`. **For the tests alone**:
    /// the program opens it to nobody, until what an agent may ask there is
    /// built and judged.
    pub fn trial_with_agents(
        listener: TcpListener,
        build: &'static str,
        opened: Opened<'_>,
        again: &dyn Again,
        shell: &Shell,
    ) -> Result<(), Error> {
        let shell = (shell, doors_in_http::Agents::AtMcp);
        doors_in_http::trial(listener, build, opened, again, shell)
    }
}
