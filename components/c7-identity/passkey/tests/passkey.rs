//! A passkey made and shown, and every way it is not proved.

mod device;

use device::Device;
use identity_passkey::{Error, Kept, Site, Whose};

const HERE: &str = "http://localhost:8081";
const SARI: [u8; 16] = [7; 16];

fn made(site: &Site, device: &mut Device) -> Result<Kept, Error> {
    let whose = Whose {
        login: SARI,
        name: "Sari",
        has: &[],
    };
    let (ask, making) = site.make(&whose).expect("asked");
    site.made(&device.make(&ask), &making)
}

#[test]
fn a_passkey_made_here_is_proved_here() {
    let site = Site::new(HERE).expect("a site");
    let mut phone = Device::new(1, HERE);
    let kept = made(&site, &mut phone).expect("made");
    let (ask, showing) = site.show().expect("asked");
    let answer = phone.show(&ask);
    assert_eq!(site.whose(&answer), Ok((SARI, kept.credential.clone())));
    assert!(site.shown(&answer, showing, &kept.key).is_ok());
}

#[test]
fn what_is_not_proved() {
    let site = Site::new(HERE).expect("a site");
    let mut phone = Device::new(1, HERE);
    let key = made(&site, &mut phone).expect("made").key;
    let shown = |of: &Device, key: &str| {
        let (ask, showing) = site.show().expect("asked");
        site.shown(&of.show(&ask), showing, key).map(|_| ())
    };
    assert_eq!(shown(&phone, &key), Ok(()));

    // Another question, asked before: an answer overheard is of no use.
    let (before, _) = site.show().expect("asked");
    let (_, showing) = site.show().expect("asked");
    let of = phone.show(&before);
    assert_eq!(site.shown(&of, showing, &key), Err(Error::NotProved));
    // Another key under the same name.
    let mut other = Device::new(2, HERE);
    let others = made(&site, &mut other).expect("made").key;
    assert_eq!(shown(&phone, &others), Err(Error::NotProved));
    // Another site; and a device that did not ask for its person.
    phone.origin = "http://evil.example".into();
    assert_eq!(shown(&phone, &key), Err(Error::NotProved));
    assert_eq!(made(&site, &mut phone), Err(Error::NotProved));
    phone.origin = HERE.into();
    phone.asks_for_its_person = false;
    assert_eq!(shown(&phone, &key), Err(Error::NotProved));
    assert_eq!(made(&site, &mut phone), Err(Error::NotProved));

    let (_, showing) = site.show().expect("asked");
    assert_eq!(site.shown("{}", showing, &key), Err(Error::NotReadable));
    assert!(matches!(
        Site::new("http://127.0.0.1"),
        Err(Error::Address(_))
    ));
}
