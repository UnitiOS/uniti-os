//! The door crate of **C2 — Model store** — the only part of the component that
//! other components may use (D-323).
//!
//! Holds what it means: the store of frozen module versions, the one compiler, and the compiled models.
//!
//! Specification: `specification/spec/3-components/c2-model-store/README.md`, "Its doors".
//! Each door is a public module `door_<number>`, numbered as in that table,
//! and listed in `component.toml` (D-324, D-394).

/// **Door 1 — which module set a kernel uses** at a time, or at an order
/// number (D-63, D-65). *Offered by the module lifecycle (C10)*, which
/// installs versions and so owns what "installed" means: the graph never
/// reads a kernel.
///
/// **Here is only the question's form, [`SetResolver`]; the module lifecycle
/// gives the answer** (B-7). The evaluator, the clock, and the two gates ask
/// it, and the module lifecycle calls each of them, so none of them can be
/// built on it; all of them are built on the graph. Each is handed the
/// resolver by its caller, and the program makes the one there is.
///
/// The kernel is a type `K` that the graph does not know, and cannot read.
pub mod door_1 {
    /// When the set is asked for.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum At {
        /// The set in use now: the pointer moved at the cut.
        Current,
        /// As known at *R*, in seconds since 1970 UTC.
        Known(i64),
        /// After the action of this order number.
        Position(u64),
    }

    /// The fingerprint of a module set, as every question to the graph names
    /// it and every answer of it carries it.
    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct SetFingerprint(String);

    impl SetFingerprint {
        /// `sha256:` and 64 small hex digits; `None` if it is not so written.
        pub fn parse(s: &str) -> Option<SetFingerprint> {
            let digits = s.strip_prefix("sha256:")?;
            let hex = |b: u8| matches!(b, b'0'..=b'9' | b'a'..=b'f');
            (digits.len() == 64 && digits.bytes().all(hex)).then(|| SetFingerprint(s.to_owned()))
        }

        pub fn as_str(&self) -> &str {
            &self.0
        }
    }

    /// Answers which module set the kernel `K` uses.
    pub trait SetResolver<K> {
        /// Why the kernel could not be read: never taken for "no set".
        type Error;

        /// `None` before the kernel's birth installed its first set.
        fn set(&self, kernel: &K, at: At) -> Result<Option<SetFingerprint>, Self::Error>;
    }
}
