//! C7 — Identity: **a passkey made, and a passkey shown**, checked by
//! `webauthn-rs` alone (D-300): nothing of the protocol is judged here.
//!
//! Specification (v1.0.6): `specification/spec/3-components/c7-identity.md`,
//! "A person's own door", point 2, and "The life of an identity", point 1.
//!
//! What goes to the browser and comes from it is JSON as the library writes
//! and reads it; what is kept of a passkey is its public half.

use webauthn_rs::prelude::{
    CredentialID, DiscoverableAuthentication, Passkey, PasskeyRegistration, PublicKeyCredential,
    RegisterPublicKeyCredential, Url, Uuid, Webauthn, WebauthnBuilder,
};

/// Why there is no answer.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// The address is none a passkey can be bound to.
    Address(String),
    /// Not a passkey's answer as a browser gives it.
    NotReadable,
    /// The check failed: another question, another site, another key, or no
    /// touch or face of the person.
    NotProved,
}

/// The one address passkeys are bound to: the organisation's.
pub struct Site(Webauthn);

/// A question asked of a browser, until it is answered: once.
pub struct Making(PasskeyRegistration);
pub struct Showing(DiscoverableAuthentication);

/// A passkey made: what is kept of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    /// How the device names it, in hexadecimal.
    pub credential: String,
    /// Its public half, as the library writes it.
    pub key: String,
}

/// Whose passkey a person's device is asked to make.
pub struct Whose<'a> {
    /// An opaque handle, new for each passkey; what the device returns.
    pub owner: [u8; 16],
    /// What the device shows; never kept here (D-343).
    pub name: &'a str,
    /// The passkeys the person has: a device does not make a second.
    pub has: &'a [String],
}

impl Site {
    /// `address`: as `http://localhost:8081`.
    pub fn new(address: &str) -> Result<Site, Error> {
        let wrong = |e: &dyn std::fmt::Display| Error::Address(e.to_string());
        let origin = Url::parse(address).map_err(|e| wrong(&e))?;
        let host = origin.domain().ok_or_else(|| wrong(&"it has no name"))?;
        let built = WebauthnBuilder::new(host, &origin)
            .and_then(|b| b.rp_name("Uniti OS").build())
            .map_err(|e| wrong(&e))?;
        Ok(Site(built))
    }

    /// Asks a device to make a passkey. It must be one the device can offer
    /// by itself, since the login page asks nobody who they are.
    pub fn make(&self, of: &Whose<'_>) -> Result<(String, Making), Error> {
        let has: Vec<CredentialID> = of.has.iter().filter_map(|c| bytes(c)).collect();
        let owner = Uuid::from_bytes(of.owner);
        let (ask, making) = self
            .0
            .start_passkey_registration(owner, of.name, of.name, Some(has))
            .map_err(|_| Error::NotProved)?;
        let mut ask = serde_json::to_value(&ask).map_err(|_| Error::NotReadable)?;
        let how = &mut ask["publicKey"]["authenticatorSelection"];
        how["residentKey"] = "required".into();
        how["requireResidentKey"] = true.into();
        Ok((ask["publicKey"].to_string(), Making(making)))
    }

    pub fn made(&self, answer: &str, asked: &Making) -> Result<Kept, Error> {
        let answer: RegisterPublicKeyCredential =
            serde_json::from_str(answer).map_err(|_| Error::NotReadable)?;
        let made = self.0.finish_passkey_registration(&answer, &asked.0);
        kept(&made.map_err(|_| Error::NotProved)?)
    }

    /// Asks for any passkey of this address.
    pub fn show(&self) -> Result<(String, Showing), Error> {
        let asked = self.0.start_discoverable_authentication();
        let (ask, showing) = asked.map_err(|_| Error::NotProved)?;
        let ask = serde_json::to_value(&ask).map_err(|_| Error::NotReadable)?;
        Ok((ask["publicKey"].to_string(), Showing(showing)))
    }

    /// The owner's handle, and the passkey, an answer says it is of. **Not proved**:
    /// only [`shown`](Site::shown) proves it.
    pub fn whose(&self, answer: &str) -> Result<([u8; 16], String), Error> {
        let answer = read(answer)?;
        let said = self.0.identify_discoverable_authentication(&answer);
        let (owner, credential) = said.map_err(|_| Error::NotReadable)?;
        Ok((*owner.as_bytes(), hex(credential)))
    }

    /// Proved: the holder of this passkey was there, and answered this
    /// question. What is kept of it, where the use changed it.
    pub fn shown(&self, answer: &str, asked: Showing, key: &str) -> Result<Option<Kept>, Error> {
        let answer = read(answer)?;
        let mut key: Passkey = serde_json::from_str(key).map_err(|_| Error::NotReadable)?;
        let proved = self
            .0
            .finish_discoverable_authentication_v2(&answer, asked.0, &key)
            .map_err(|_| Error::NotProved)?;
        if !proved.user_verified() {
            return Err(Error::NotProved);
        }
        match key.update_credential(&proved) {
            Some(true) => kept(&key).map(Some),
            _ => Ok(None),
        }
    }
}

fn read(answer: &str) -> Result<PublicKeyCredential, Error> {
    serde_json::from_str(answer).map_err(|_| Error::NotReadable)
}

fn kept(key: &Passkey) -> Result<Kept, Error> {
    Ok(Kept {
        credential: hex(key.cred_id().as_ref()),
        key: serde_json::to_string(key).map_err(|_| Error::NotReadable)?,
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn bytes(hex: &str) -> Option<Vec<u8>> {
    let pairs = hex.as_bytes().chunks(2);
    pairs
        .map(|p| u8::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok())
        .collect()
}
