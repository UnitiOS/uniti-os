//! The one writing of a value and its fingerprint — the module text format,
//! "One writing, and the fingerprint" (D-61, D-369), used for the kernel's
//! journal too (F-2).
//!
//! RFC 8785 (JCS): no space between tokens, the keys of every object sorted,
//! text as it is, UTF-8. Its two hard parts never arise here — the system
//! writes no JSON number, and keys are plain ASCII, so sorting by UTF-16
//! code units is sorting by bytes. The fingerprint is SHA-256 over this
//! writing.

use crate::json::Json;
use sha2::{Digest, Sha256};

/// The canonical writing of a value.
pub fn canonical(value: &Json) -> Vec<u8> {
    let mut out = Vec::new();
    write(value, &mut out);
    out
}

/// `sha256:` and the hex digest of the canonical writing.
pub fn fingerprint(value: &Json) -> String {
    sha256(&canonical(value))
}

/// `sha256:` and the hex digest of some bytes, in small letters.
pub fn sha256(bytes: &[u8]) -> String {
    let mut h = Hasher::new();
    h.update(bytes);
    h.finish()
}

/// SHA-256 over bytes that come in parts — a file read piece by piece —,
/// written as [`sha256`] writes it.
#[derive(Clone, Default)]
pub struct Hasher(Sha256);

impl std::fmt::Debug for Hasher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Hasher(sha256)")
    }
}

impl Hasher {
    pub fn new() -> Hasher {
        Hasher(Sha256::new())
    }

    pub fn update(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    /// `sha256:` and the hex digest.
    pub fn finish(self) -> String {
        let digest = self.0.finalize();
        let mut out = String::with_capacity(7 + 64);
        out.push_str("sha256:");
        for byte in digest {
            out.push(char::from(b"0123456789abcdef"[usize::from(byte >> 4)]));
            out.push(char::from(b"0123456789abcdef"[usize::from(byte & 0xf)]));
        }
        out
    }
}

fn write(value: &Json, out: &mut Vec<u8>) {
    match value {
        Json::Text(t) => text(t, out),
        Json::YesNo(true) => out.extend_from_slice(b"true"),
        Json::YesNo(false) => out.extend_from_slice(b"false"),
        Json::List(members) => {
            out.push(b'[');
            for (n, m) in members.iter().enumerate() {
                if n > 0 {
                    out.push(b',');
                }
                write(m, out);
            }
            out.push(b']');
        }
        Json::Object(parts) => {
            let mut sorted: Vec<&(String, Json)> = parts.iter().collect();
            sorted.sort_by(|a, b| utf16_order(&a.0, &b.0));
            out.push(b'{');
            for (n, (k, v)) in sorted.into_iter().enumerate() {
                if n > 0 {
                    out.push(b',');
                }
                text(k, out);
                out.push(b':');
                write(v, out);
            }
            out.push(b'}');
        }
    }
}

/// RFC 8785 sorts keys by their UTF-16 code units. For the plain ASCII keys
/// of the format this is the order of bytes; it is kept exact for any key.
fn utf16_order(a: &str, b: &str) -> std::cmp::Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

/// A text as RFC 8785 writes it: `"` and `\` escaped, the control characters
/// below U+0020 as their short escape or `\u00xx` in small hex digits,
/// everything else as it is.
fn text(t: &str, out: &mut Vec<u8>) {
    out.push(b'"');
    for c in t.chars() {
        match c {
            '"' => out.extend_from_slice(b"\\\""),
            '\\' => out.extend_from_slice(b"\\\\"),
            '\u{8}' => out.extend_from_slice(b"\\b"),
            '\u{c}' => out.extend_from_slice(b"\\f"),
            '\n' => out.extend_from_slice(b"\\n"),
            '\r' => out.extend_from_slice(b"\\r"),
            '\t' => out.extend_from_slice(b"\\t"),
            c if u32::from(c) < 0x20 => {
                out.extend_from_slice(format!("\\u{:04x}", u32::from(c)).as_bytes());
            }
            c => {
                let mut buf = [0u8; 4];
                out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
            }
        }
    }
    out.push(b'"');
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::read;

    #[test]
    fn one_writing_whatever_the_order_and_spacing() {
        let a = read(r#"{"b": ["x", "y"], "a": {"d": true, "c": "é\n\u0001"}}"#).unwrap();
        let b =
            read("{\"a\":{\"c\":\"\\u00e9\\n\\u0001\",\"d\":true},\"b\":[\"x\",\"y\"]}").unwrap();
        assert_eq!(canonical(&a), canonical(&b));
        assert_eq!(
            String::from_utf8(canonical(&a)).unwrap(),
            "{\"a\":{\"c\":\"é\\n\\u0001\",\"d\":true},\"b\":[\"x\",\"y\"]}"
        );
        assert_eq!(fingerprint(&a), fingerprint(&b));
    }

    #[test]
    fn the_order_of_a_list_counts() {
        let a = read(r#"["x", "y"]"#).unwrap();
        let b = read(r#"["y", "x"]"#).unwrap();
        assert_ne!(fingerprint(&a), fingerprint(&b));
    }

    #[test]
    fn the_fingerprint_is_sha256_of_the_writing() {
        // SHA-256 of `{}` is fixed.
        assert_eq!(
            fingerprint(&read("{ }").unwrap()),
            "sha256:44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a"
        );
    }
}
