//! **A person's device, for tests alone**: it makes a passkey and shows it,
//! as a browser hands them on, with a signature of the library `p256`. Used
//! by the tests of those who meet one, by its path.

#![allow(dead_code)]

use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use serde_json::{Value, json};
use shared::canonical::sha256;

pub struct Device {
    key: SigningKey,
    id: Vec<u8>,
    /// The handle it was given for its owner.
    pub user: String,
    /// Where it believes to be: a device is not fooled, its browser says it.
    pub origin: String,
    /// Whether it asks for a finger, a face, or its lock.
    pub asks_for_its_person: bool,
}

impl Device {
    /// `n` makes one different from another.
    pub fn new(n: u8, origin: &str) -> Device {
        Device {
            key: SigningKey::from_slice(&[n; 32]).expect("a key"),
            id: vec![n; 20],
            user: String::new(),
            origin: origin.to_owned(),
            asks_for_its_person: true,
        }
    }

    fn told(&self, kind: &str, ask: &Value, flags: u8) -> (Vec<u8>, String) {
        let site = ask["rp"]["id"].as_str().or(ask["rpId"].as_str());
        let mut data = hash(site.expect("a site").as_bytes());
        let present = if self.asks_for_its_person { 0x05 } else { 0x01 };
        data.push(present | flags);
        data.extend([0; 4]);
        let client = json!({
            "type": kind, "challenge": ask["challenge"], "origin": self.origin, "crossOrigin": false
        });
        (data, client.to_string())
    }

    /// The answer to a question to make a passkey.
    pub fn make(&mut self, ask: &str) -> String {
        let ask: Value = serde_json::from_str(ask).expect("a question");
        assert_eq!(ask["authenticatorSelection"]["residentKey"], "required");
        assert_eq!(
            ask["authenticatorSelection"]["userVerification"],
            "required"
        );
        self.user = ask["user"]["id"].as_str().expect("a handle").to_owned();
        let (mut data, client) = self.told("webauthn.create", &ask, 0x40);
        data.extend([0; 16]);
        data.extend([0, 20]);
        data.extend(&self.id);
        let point = self.key.verifying_key().to_sec1_point(false);
        data.extend([0xa5, 1, 2, 3, 0x26, 0x20, 1, 0x21, 0x58, 32]);
        data.extend(&point.as_bytes()[1..33]);
        data.extend([0x22, 0x58, 32]);
        data.extend(&point.as_bytes()[33..]);
        let mut all = b"\xa3\x63fmt\x64none\x67attStmt\xa0\x68authData\x58".to_vec();
        all.push(u8::try_from(data.len()).expect("short"));
        all.extend(data);
        let response = json!({
            "attestationObject": base64(&all), "clientDataJSON": base64(client.as_bytes())
        });
        self.answer(&response)
    }

    /// The answer to a question to show one.
    pub fn show(&self, ask: &str) -> String {
        let ask: Value = serde_json::from_str(ask).expect("a question");
        let (data, client) = self.told("webauthn.get", &ask, 0);
        let signed = [data.clone(), hash(client.as_bytes())].concat();
        let signature: Signature = self.key.sign(&signed);
        let response = json!({
            "authenticatorData": base64(&data), "clientDataJSON": base64(client.as_bytes()),
            "signature": base64(signature.to_der().as_bytes()), "userHandle": self.user
        });
        self.answer(&response)
    }

    fn answer(&self, response: &Value) -> String {
        let id = base64(&self.id);
        let answer = json!({
            "id": id, "rawId": id, "type": "public-key", "response": response,
            "authenticatorAttachment": "platform", "clientExtensionResults": {}
        });
        answer.to_string()
    }
}

fn hash(bytes: &[u8]) -> Vec<u8> {
    let hex = sha256(bytes);
    let hex = hex.trim_start_matches("sha256:").as_bytes();
    let byte = |p: &[u8]| u8::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok();
    hex.chunks(2).map(|p| byte(p).expect("a byte")).collect()
}

/// As browsers write it: base64url, with nothing at its end.
fn base64(bytes: &[u8]) -> String {
    const SIGNS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for three in bytes.chunks(3) {
        let n = three.iter().fold(0_u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - three.len()));
        for i in 0..=three.len() {
            out.push(char::from(SIGNS[(n >> (18 - 6 * i)) as usize & 63]));
        }
    }
    out
}
