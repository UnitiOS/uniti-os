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

pub use doors_in_http::{Error, Opened, Shell, Trial};

/// **The program's alone**, when it starts (B-4).
pub mod start {
    use std::net::TcpListener;

    use crate::{Error, Opened, Trial};

    /// Founds a trial organisation in the test kernel opened (B-13), and
    /// serves its doors to this machine alone until the program ends: there
    /// is no login yet, so a listener on any other address is refused.
    pub fn trial(
        listener: TcpListener,
        build: &'static str,
        opened: Opened,
        of: &Trial,
    ) -> Result<(), Error> {
        doors_in_http::trial(listener, build, opened, of)
    }
}
