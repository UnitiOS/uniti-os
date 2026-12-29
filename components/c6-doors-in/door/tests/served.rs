//! **The doors in, over the network** (slices 2 and 3 of stage 1, B-6): a
//! trial organisation is served on this machine; Sari makes a passkey with
//! her invitation, and logs in; she records Budi by a request, and reads him
//! on a page; what may not come in is refused, and what may not be told is
//! not.

#[path = "../../../c7-identity/passkey/tests/device.rs"]
mod device;

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use std::time::{Duration, Instant};

use device::Device;
use doors_in::start::{self, Again};
use doors_in::{Error, Opened, Shell};
use identity::{Pages, door_13};
use shared::json::Json;

/// The birth package, the trial's own modules, and the standard's
/// `uniti/party` from the corpus; `None` outside CI where it is not there.
fn documents() -> Option<Vec<String>> {
    let Some(corpus) = std::env::var_os("UNITI_CORPUS") else {
        assert!(std::env::var_os("CI").is_none(), "UNITI_CORPUS is not set");
        eprintln!("served: UNITI_CORPUS not set; skipped (run scripts/ci/check.sh)");
        return None;
    };
    let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../content");
    let party = Path::new(&corpus).join("standard/party");
    let mut out = Vec::new();
    for folder in [content.join("uniti-base"), content.join("demo"), party] {
        for file in std::fs::read_dir(folder).expect("a folder") {
            let path = file.expect("a file").path();
            if path.extension().is_some_and(|x| x == "json") {
                out.push(std::fs::read_to_string(path).expect("a document"));
            }
        }
    }
    Some(out)
}

fn kept_in(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("uniti-{name}-{}", std::process::id()))
}

fn pages() -> Pages {
    Pages {
        page: b"<!doctype html>login".into(),
        script: b"1".into(),
        style: b"b{}".into(),
        confirm_page: b"<!doctype html>confirm".into(),
        confirm_script: b"2".into(),
        passkeys_page: b"<!doctype html>passkeys".into(),
        passkeys_script: b"3".into(),
        allow_page: b"<!doctype html>allow".into(),
        allow_script: b"4".into(),
    }
}

fn opened(name: &str, port: u16) -> Option<(Opened<'static>, String)> {
    founded(name, port).map(|(opened, invitation, _)| (opened, invitation))
}

/// The organisation founded, its founder's invitation, and the founder and
/// when it was.
type Begun = (Opened<'static>, String, (kernel::Id, i64));

fn founded(name: &str, port: u16) -> Option<Begun> {
    let documents = documents()?;
    let at = kept_in(name);
    let _ = std::fs::remove_dir_all(&at);
    let graph = model_store::start::open(&at.join("models")).expect("a store");
    let graph: &'static _ = Box::leak(Box::new(graph));
    let all: Vec<&str> = documents.iter().map(String::as_str).collect();
    module_lifecycle::start::bring_in(graph, &all).expect("stored");
    let sets = module_lifecycle::start::sets(graph);
    let clock = reactions_and_clock::start::clock();
    let address = format!("http://localhost:{port}");
    let mut people = identity::start::open(&at, &address, pages()).expect("the logins");
    let founding = door_13::Founding {
        name: "PT Nusantara Sejahtera".into(),
        time_zone: "+07:00".into(),
        founder_name: "Sari Wulandari".into(),
        founder_email: Some("sari@nusantara.example".into()),
        shell: format!("{address}/"),
    };
    let of = (graph, &sets, &clock);
    let kernel = at.join("kernel");
    let founded = door_13::trial(&mut people, &kernel, of, &founding, "demo/trial@v1");
    let founded = founded.expect("founded");
    let releases = read_gate::start::releases(&founded.kernel).expect("the record of releases");
    let opened = Opened {
        kernel: founded.kernel,
        graph,
        sets,
        clock,
        releases,
        people,
    };
    Some((opened, founded.invitation, (founded.founder, founded.at)))
}

fn shell() -> Shell {
    Shell {
        page: b"<!doctype html>".into(),
        script: b"0".into(),
        style: b"a{}".into(),
        icon: b"<svg/>".into(),
    }
}

/// The faults a test makes behind the doors, and how what is there is opened
/// again.
struct Faults {
    at: PathBuf,
    address: String,
    /// The next request is broken off, once it is done.
    breaks: AtomicBool,
    /// The kernel waits to be opened again.
    stuck: AtomicBool,
    /// The disk takes no writing.
    full: AtomicBool,
    /// How many times opening fails first.
    fails: AtomicU32,
    /// How many times it was opened again.
    opened: AtomicU32,
    /// How many times it was asked whether the disk takes writing.
    rooms: AtomicU32,
    /// How many requests were done behind the doors; and which of them waits
    /// there, done, before its answer goes.
    done: AtomicU32,
    holds: AtomicU32,
}

impl Faults {
    fn none(name: &str, port: u16) -> Faults {
        Faults {
            at: kept_in(name),
            address: format!("http://localhost:{port}"),
            breaks: AtomicBool::new(false),
            stuck: AtomicBool::new(false),
            full: AtomicBool::new(false),
            fails: AtomicU32::new(0),
            opened: AtomicU32::new(0),
            rooms: AtomicU32::new(0),
            done: AtomicU32::new(0),
            holds: AtomicU32::new(0),
        }
    }

    /// Waits until so many were done behind the doors.
    fn until_done(&self, n: u32) {
        let since = Instant::now();
        while self.done.load(SeqCst) < n {
            assert!(since.elapsed().as_secs() < 10, "never judged");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Again for Faults {
    fn stuck(&self, kernel: &kernel::Kernel) -> bool {
        assert!(!self.breaks.swap(false, SeqCst), "broken off by the test");
        let this = self.done.fetch_add(1, SeqCst) + 1;
        while self.holds.load(SeqCst) == this {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        self.stuck.load(SeqCst) || kernel::start::stuck(kernel)
    }

    fn has_room(&self, kernel: &kernel::Kernel) -> bool {
        let room = !self.full.load(SeqCst) && kernel::start::has_room(kernel);
        self.rooms.fetch_add(1, SeqCst);
        room
    }

    fn open(&self, serve: &mut dyn FnMut(Opened<'_>)) -> Result<(), &'static str> {
        let less = |n: u32| n.checked_sub(1);
        if self.fails.try_update(SeqCst, SeqCst, less).is_ok() {
            return Err("the test");
        }
        let graph = model_store::start::open(&self.at.join("models")).expect("the store");
        let people = identity::start::open(&self.at, &self.address, pages());
        let kernel =
            kernel::start::open_again(&self.at.join("kernel")).expect("the kernel, let go");
        let releases = read_gate::start::releases(&kernel).expect("the releases, let go");
        self.stuck.store(false, SeqCst);
        self.opened.fetch_add(1, SeqCst);
        serve(Opened {
            graph: &graph,
            sets: module_lifecycle::start::sets(&graph),
            clock: reactions_and_clock::start::clock(),
            people: people.expect("the logins"),
            kernel,
            releases,
        });
        Ok(())
    }
}

/// Served until the tests end; where, the founder's invitation, and the
/// faults to be made there.
fn faulty(name: &str) -> Option<(SocketAddr, String, &'static Faults)> {
    began(name, |_, _| ())
}

type Serve = fn(TcpListener, &'static str, Opened<'_>, &dyn Again, &Shell) -> Result<(), Error>;

/// `first`: what is done there before it is served.
fn began(
    name: &str,
    first: impl FnOnce(&mut Opened<'static>, (&kernel::Id, i64)),
) -> Option<(SocketAddr, String, &'static Faults)> {
    began_by(start::trial, name, first)
}

fn began_by(
    serve: Serve,
    name: &str,
    first: impl FnOnce(&mut Opened<'static>, (&kernel::Id, i64)),
) -> Option<(SocketAddr, String, &'static Faults)> {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
    let to = listener.local_addr().expect("an address");
    let (mut opened, invitation, (founder, at)) = founded(name, to.port())?;
    first(&mut opened, (&founder, at));
    let faults: &'static Faults = Box::leak(Box::new(Faults::none(name, to.port())));
    let serve = move || serve(listener, "7", opened, faults, &shell());
    std::thread::spawn(move || serve().expect("served"));
    Some((to, invitation, faults))
}

fn served(name: &str) -> Option<(SocketAddr, String)> {
    faulty(name).map(|(to, invitation, _)| (to, invitation))
}

/// The status, the head, and the body of the answer to one request.
fn send(to: SocketAddr, request: &str) -> (u16, String, String) {
    let mut stream = TcpStream::connect(to).expect("connected");
    stream.write_all(request.as_bytes()).expect("sent");
    let mut all = String::new();
    stream.read_to_string(&mut all).expect("an answer");
    let (head, body) = all.split_once("\r\n\r\n").expect("a head and a body");
    let status = head.split(' ').nth(1).and_then(|s| s.parse().ok());
    (status.expect("a status"), head.to_owned(), body.to_owned())
}

/// A browser of the page itself, with the session it keeps, if any, and what
/// more it says; and the session it is given.
fn browser(
    to: SocketAddr,
    (path, body): (&str, &str),
    session: Option<&str>,
    more: &str,
) -> (u16, Json, Option<String>) {
    let port = to.port();
    let cookie = session.map(|v| format!("cookie: uniti_{port}={v}\r\n"));
    let request = format!(
        "POST {path} HTTP/1.1\r\nhost: localhost:{port}\r\norigin: http://localhost:{port}\r\n\
         content-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n{}{more}\r\n\
         {body}",
        body.len(),
        cookie.unwrap_or_default(),
    );
    let (status, head, body) = send(to, &request);
    let given = head.lines().find_map(|l| l.strip_prefix("set-cookie: "));
    let given = given.map(|c| {
        assert!(
            c.contains("HttpOnly") && c.contains("SameSite=Strict"),
            "{c}"
        );
        let value = c.split(';').next().and_then(|c| c.split_once('='));
        value.expect("a value").1.to_owned()
    });
    let body = shared::json::read(&body).expect("the system's JSON");
    (status, body, given)
}

/// The answer of a device, to a question of the login page.
fn answered(question: &Json, answer: &str) -> String {
    let parts = [
        ("question", at(question, &["question"])),
        ("answer", answer),
    ];
    let parts = parts.map(|(k, v)| (k.to_owned(), Json::Text(v.to_owned())));
    let body = shared::canonical::canonical(&Json::Object(parts.into()));
    String::from_utf8(body).expect("text")
}

/// Sari makes a passkey with her invitation: her device, and her session.
fn joined(to: SocketAddr, invitation: &str) -> (Device, String) {
    let mut phone = Device::new(1, &format!("http://localhost:{}", to.port()));
    let shown = format!(r#"{{"invitation": "{invitation}"}}"#);
    let (status, asked, _) = browser(to, ("/login/invited", &shown), None, "");
    assert_eq!(status, 200, "{asked:?}");
    assert!(at(&asked, &["ask"]).contains("Sari Wulandari"));
    let made = phone.make(at(&asked, &["ask"]));
    let made = answered(&asked, &made);
    let (status, told, session) = browser(to, ("/login/register", &made), None, "");
    assert_eq!((status, at(&told, &["outcome"])), (200, "logged_in"));
    (phone, session.expect("a session"))
}

fn at<'j>(j: &'j Json, path: &[&str]) -> &'j str {
    let found = path.iter().try_fold(j, |j, key| match (j, key.parse()) {
        (Json::List(of), Ok(n)) => of.get::<usize>(n),
        _ => j.get(key),
    });
    let found = found.and_then(Json::as_text);
    found.unwrap_or_else(|| panic!("{path:?} of {j:?}"))
}

const RECORD: &str = "/api/action/uniti-base/system/record_person";

fn budi(key: &str, email: &str) -> String {
    format!(
        r#"{{"request_key": "{key}", "entities": {{"person": [{{"given": {{
            "name": {{"text": "Budi"}}, "email": {email}}}}}]}}}}"#
    )
}

#[test]
fn a_person_is_recorded_and_read_through_the_doors() {
    let Some((to, invitation)) = served("served") else {
        return;
    };
    let (_, session) = joined(to, &invitation);
    let post = |to, path: &str, body: &str| {
        let (status, body, _) = browser(to, (path, body), Some(&session), "");
        (status, body)
    };

    let get = |path: &str, host: &str| {
        let head = format!("GET {path} HTTP/1.1\r\nhost: {host}\r\nconnection: close\r\n\r\n");
        send(to, &head)
    };
    let (status, head, body) = get("/health", "localhost");
    assert_eq!((status, body.as_str()), (200, "ok 7\n"));
    assert!(head.contains("content-security-policy: default-src 'none'"));

    // The shell's files, and the page a person begins at: the first there is.
    let (status, head, body) = get("/", "localhost");
    assert_eq!((status, body.as_str()), (200, "<!doctype html>"));
    assert!(head.contains("content-type: text/html") && head.contains("content-security-policy"));
    let (status, head, _) = get("/shell/main.js", "localhost");
    assert!(
        status == 200 && head.contains("content-type: text/javascript"),
        "{head}"
    );
    assert_eq!(get("/shell/../component.toml", "localhost").0, 400);
    let (status, page) = post(to, "/api/page", "{}");
    let begins = ["frame", "page", "model"];
    assert_eq!((status, at(&page, &begins)), (200, "demo/boat-hire/Boat"));
    let who = ["frame", "reader", "title"];
    assert_eq!(at(&page, &who), "Sari Wulandari");

    // Recorded; the same key again: the first result, and one Budi.
    let key = "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11";
    let email = r#"{"text": "budi@nusantara.example"}"#;
    let (status, first) = post(to, RECORD, &budi(key, email));
    assert_eq!((status, at(&first, &["outcome"])), (200, "recorded"));
    let id = at(&first, &["new", "0", "id"]).to_owned();
    let (status, again) = post(to, RECORD, &budi(key, email));
    assert_eq!((status, at(&again, &["outcome"])), (200, "first_result"));
    assert_eq!(at(&again, &["action"]), at(&first, &["action"]));

    // Read on the page of the view module, and on his own.
    let view = r#"{"page": {"view": "demo/people-views/people"}}"#;
    let (status, page) = post(to, "/api/page", view);
    assert_eq!((status, at(&page, &["pattern"])), (200, "list"));
    let written = String::from_utf8(shared::canonical::canonical(&page)).expect("text");
    assert_eq!(written.matches("budi@nusantara.example").count(), 1);
    let his = format!(r#"{{"page": {{"model": "uniti/party/Person", "on": "{id}"}}}}"#);
    let began = Instant::now();
    let (status, page) = post(to, "/api/page", &his);
    let took = began.elapsed();
    assert!(took >= Duration::from_millis(50), "{took:?}");
    assert_eq!(
        (status, at(&page, &["regions", "entity"])),
        (200, id.as_str())
    );
    let written = String::from_utf8(shared::canonical::canonical(&page)).expect("text");
    assert!(written.contains("\"Budi\""), "{written}");

    // Searched for, by words somebody has or nobody: told on a beat, which
    // says nothing of what was found, nor of what is closed (F-60).
    for (words, found) in [("bud", true), ("qqq", false)] {
        let asked =
            format!(r#"{{"page": {{"model": "uniti/party/Person"}}, "search": "{words}"}}"#);
        let began = Instant::now();
        let (status, page) = post(to, "/api/page", &asked);
        let took = began.elapsed();
        assert!(took >= Duration::from_millis(250), "{took:?}");
        let written = String::from_utf8(shared::canonical::canonical(&page)).expect("text");
        assert_eq!((status, written.contains(&id)), (200, found), "{written}");
    }

    // The generated list tells nobody's e-mail, unasked (D-267).
    let all = r#"{"page": {"model": "uniti/party/Person"}}"#;
    let (status, page) = post(to, "/api/page", all);
    let written = String::from_utf8(shared::canonical::canonical(&page)).expect("text");
    assert_eq!(status, 200);
    assert!(
        written.contains(&id) && !written.contains("nusantara.example"),
        "{written}"
    );

    // A number for an e-mail: carried on, and refused by the write gate,
    // which names the part at fault, and the person it would have made by
    // the name the writer gave.
    let other = "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c12";
    let (status, answer) = post(to, RECORD, &budi(other, r#"{"number": "5"}"#));
    assert_eq!((status, at(&answer, &["outcome"])), (200, "rejected"));
    let part = ["reasons", "0", "part", "address"];
    assert_eq!(at(&answer, &part), "uniti-base/system/email");
    assert_eq!(at(&answer, &["reasons", "0", "entity", "new"]), "person");
    assert_eq!(at(&answer, &["reasons", "0", "entity", "place"]), "1");
    assert!(answer.get("first").is_none());
    // The same key again: the same rejection, said to be the first result;
    // with other content, no result at all (D-97; F-38).
    let (status, again) = post(to, RECORD, &budi(other, r#"{"number": "5"}"#));
    let first = again.get("first") == Some(&Json::YesNo(true));
    assert!(status == 200 && first, "{again:?}");
    assert_eq!(again.get("reasons"), answer.get("reasons"));
    for used in [key, other] {
        let (status, answer) = post(to, RECORD, &budi(used, r#"{"number": "6"}"#));
        assert_eq!((status, at(&answer, &["outcome"])), (409, "refused"));
        assert_eq!(at(&answer, &["code"]), "key_reused");
        assert_eq!(at(&answer, &["again"]), "after_change");
    }
    let next = "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c14";
    let unknown = budi(next, email).replace("email", "e_mail");
    let (_, answer) = post(to, RECORD, &unknown);
    assert_eq!(at(&answer, &["reasons", "0", "part", "name"]), "e_mail");

    // An act of identity has no door of its kind (F-26); one not confirmed
    // here yet has no form either.
    let invite = r#"{"request_key": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c13"}"#;
    let (status, answer) = post(to, "/api/action/uniti-base/system/invite", invite);
    assert_eq!((status, at(&answer, &["code"])), (400, "not_readable"));
    let form = r#"{"page": {"model": "uniti-base/system/revoke_passkey"}}"#;
    let (status, answer) = post(to, "/api/page", form);
    assert_eq!((status, at(&answer, &["code"])), (400, "not_readable"));

    // No such person, and no such page: one answer, on the beat too.
    let nobody = his.replace(&id, "00000000-0000-4000-8000-000000000001");
    let began = Instant::now();
    let none = post(to, "/api/page", &nobody);
    let took = began.elapsed();
    assert!(took >= Duration::from_millis(50), "{took:?}");
    assert_eq!((none.0, at(&none.1, &["code"])), (404, "closed"));
    assert_eq!(
        none,
        post(to, "/api/page", r#"{"page": {"view": "no/such/view"}}"#)
    );

    // What a page has no use for is refused, not passed over.
    for asked in [
        format!(r#"{{"page": {{"model": "uniti/party/Person", "on": "{id}"}}, "after": "{id}"}}"#),
        format!(r#"{{"page": {{"view": "demo/people-views/people", "on": "{id}"}}}}"#),
    ] {
        assert_eq!(post(to, "/api/page", &asked).0, 400, "{asked}");
    }

    // A body that does not arrive whole, and an address that is no text.
    let head = "host: localhost\r\ncontent-type: application/json\r\nconnection: close\r\n";
    let cut = format!("POST /api/page HTTP/1.1\r\n{head}transfer-encoding: chunked\r\n\r\nzz\r\n");
    let (status, _, body) = send(to, &cut);
    assert!(status == 400 && body.contains("not_readable"), "{body}");
    let odd = format!("POST /api/action/a/b/%ff HTTP/1.1\r\n{head}content-length: 2\r\n\r\n{{}}");
    let (status, _, body) = send(to, &odd);
    assert!(status == 400 && body.contains("not_readable"), "{body}");

    // Refused at the door.
    let (status, answer) = post(to, RECORD, r#"{"request_key": "Budi"}"#);
    assert_eq!((status, at(&answer, &["code"])), (400, "not_readable"));
    assert_eq!(get("/api/page", "localhost").0, 400);
    assert_eq!(get("/anything", "localhost").0, 400);
    assert_eq!(get("/health", "evil.example").0, 401);
}

#[test]
fn a_person_comes_in_with_an_invitation_then_with_a_passkey() {
    let Some((to, invitation)) = served("login") else {
        return;
    };
    let say =
        |path: &str, body: &str, session: Option<&str>| browser(to, (path, body), session, "");
    let code =
        |(status, body, _): &(u16, Json, Option<String>)| (*status, at(body, &["code"]).to_owned());
    let nobody = (401, "not_recognised".to_owned());

    // Nobody is logged in: nothing is told, and nothing is done.
    for session in [None, Some("made up")] {
        for path in ["/api/page", RECORD] {
            assert_eq!(code(&say(path, "{}", session)), nobody);
        }
    }
    let wrong = say("/login/invited", r#"{"invitation": "guessed"}"#, None);
    assert_eq!(code(&wrong), nobody);

    let (phone, first) = joined(to, &invitation);
    assert_eq!(say("/api/page", "{}", Some(&first)).0, 200);
    // The invitation is used once.
    let shown = format!(r#"{{"invitation": "{invitation}"}}"#);
    assert_eq!(code(&say("/login/invited", &shown, None)), nobody);

    // The passkey logs in, and each question is answered once.
    let asked = say("/login/ask", "{}", None).1;
    let answer = answered(&asked, &phone.show(at(&asked, &["ask"])));
    let (status, _, second) = say("/login/answer", &answer, None);
    let second = second.expect("a session");
    assert_eq!((status, second == first), (200, false));
    assert_eq!(code(&say("/login/answer", &answer, None)), nobody);

    // Logging out ends this session at once, and no other.
    let (status, told, kept) = say("/login/out", "{}", Some(&second));
    assert_eq!((status, at(&told, &["outcome"])), (200, "logged_out"));
    assert_eq!(kept.as_deref(), Some(""));
    assert_eq!(code(&say("/api/page", "{}", Some(&second))), nobody);
    let (_, page, _) = say("/api/page", "{}", Some(&first));
    let sari = at(&page, &["frame", "reader", "entity"]).to_owned();

    // Beside a cookie another put there, she is still herself, and when she
    // logs out, she is out. Logging in again ends what the browser had.
    let asked = say("/login/ask", "{}", None).1;
    let answer = answered(&asked, &phone.show(at(&asked, &["ask"])));
    let third = say("/login/answer", &answer, None).2.expect("a session");
    let both = format!("planted; uniti_{}={third}", to.port());
    assert_eq!(say("/api/page", "{}", Some(&both)).0, 200);
    let asked = say("/login/ask", "{}", None).1;
    let answer = answered(&asked, &phone.show(at(&asked, &["ask"])));
    let fourth = say("/login/answer", &answer, Some(&third)).2;
    let fourth = fourth.expect("a session");
    assert_eq!(code(&say("/api/page", "{}", Some(&third))), nobody);
    let both = format!("planted; uniti_{}={fourth}", to.port());
    assert_eq!(say("/login/out", "{}", Some(&both)).0, 200);
    assert_eq!(code(&say("/api/page", "{}", Some(&fourth))), nobody);

    // A page drawn for another person is not carried out as Sari.
    let sends = |person: &str, email: &str| {
        let key = "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11";
        let body = budi(key, email);
        let person = format!("uniti-person: {person}\r\n");
        browser(to, (RECORD, &body), Some(&first), &person)
    };
    let email = r#"{"text": "budi@nusantara.example"}"#;
    let other = "00000000-0000-4000-8000-000000000001";
    assert_eq!(code(&sends(other, email)), nobody);
    assert_eq!(at(&sends(&sari, email).1, &["outcome"]), "recorded");

    // Another's passkey, with Sari's handle: from the third on, slowed.
    let mut thief = Device::new(2, &phone.origin);
    thief.user = phone.user.clone();
    let tries = |device: &Device| {
        let asked = say("/login/ask", "{}", None).1;
        let answer = answered(&asked, &device.show(at(&asked, &["ask"])));
        say("/login/answer", &answer, None)
    };
    for _ in 0..3 {
        assert_eq!(code(&tries(&thief)), nobody);
    }
    let slowed = tries(&thief);
    assert!([(429, "slowed".to_owned()), nobody.clone()].contains(&code(&slowed)));
    // Never locked: after the wait, she comes in.
    let again = (0..100).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(50));
        tries(&phone).0 == 200
    });
    assert!(again, "her own passkey is slowed, never locked");
}

/// Sari's shell, as she is logged in.
struct Desk {
    to: SocketAddr,
    phone: Device,
    session: String,
}

impl Desk {
    fn say(&self, path: &str, body: &str) -> (u16, Json) {
        let (status, body, _) = browser(self.to, (path, body), Some(&self.session), "");
        (status, body)
    }

    fn code(&self, path: &str, body: &str) -> (u16, String) {
        let (status, body) = self.say(path, body);
        (status, at(&body, &["code"]).to_owned())
    }

    fn records(&self, key: u8, name: &str) -> String {
        let key = format!("8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c{key:02}");
        let body = budi(&key, r#"{"text": "x@nusantara.example"}"#).replace("Budi", name);
        let (_, told) = self.say(RECORD, &body);
        at(&told, &["new", "0", "id"]).to_owned()
    }

    /// The act of inviting someone, waiting to be confirmed.
    fn to_invite(&self, key: u8, person: &str) -> String {
        let (status, told) = self.say(CONFIRM, &invite(key, person, ""));
        assert_eq!(
            (status, at(&told, &["outcome"])),
            (200, "to_confirm"),
            "{told:?}"
        );
        let link = at(&told, &["link"]);
        let act = link.strip_prefix("/confirm#act=").expect("its own page");
        act.to_owned()
    }

    /// The question to the device, once the act is shown.
    fn asked(&self, act: &str) -> Json {
        let (status, page) = self.say("/confirm/show", &format!(r#"{{"act": "{act}"}}"#));
        assert_eq!(status, 200, "{page:?}");
        let shown = at(&page, &["shown"]);
        let ask = format!(r#"{{"act": "{act}", "shown": "{shown}"}}"#);
        let (status, asked) = self.say("/confirm/ask", &ask);
        assert_eq!(status, 200, "{asked:?}");
        asked
    }

    /// Who is logged in.
    fn is(&self) -> String {
        let (_, page) = self.say("/api/page", "{}");
        at(&page, &["frame", "reader", "entity"]).to_owned()
    }

    fn passkeys(&self) -> Vec<String> {
        let (status, told) = self.say("/passkeys/list", "{}");
        assert_eq!(status, 200, "{told:?}");
        let Some(Json::List(all)) = told.get("of") else {
            panic!("{told:?}");
        };
        all.iter().map(|p| at(p, &["id"]).to_owned()).collect()
    }

    /// The question to make another, once this device is shown.
    fn may_add(&self) -> Json {
        let (_, asked) = self.say("/passkeys/ask", "{}");
        let answer = answered(&asked, &self.phone.show(at(&asked, &["ask"])));
        let (status, asked) = self.say("/passkeys/shown", &answer);
        assert_eq!(status, 200, "{asked:?}");
        asked
    }

    fn to_revoke(&self, key: u8, passkey: &str) -> String {
        let body = format!(
            r#"{{"request_key": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c{key:02}",
                "entities": {{"passkey": [{{"id": "{passkey}", "given": {{}}}}]}}}}"#
        );
        let (status, told) = self.say(REVOKE, &body);
        assert_eq!(status, 200, "{told:?}");
        let act = at(&told, &["link"]).strip_prefix("/confirm#act=");
        act.expect("its own page").to_owned()
    }

    fn shown(&self, act: &str) -> Json {
        let (status, page) = self.say("/confirm/show", &format!(r#"{{"act": "{act}"}}"#));
        assert_eq!(status, 200, "{page:?}");
        page
    }

    fn logs_in(&self, device: &Device) -> Option<String> {
        let (_, asked, _) = browser(self.to, ("/login/ask", "{}"), None, "");
        let answer = answered(&asked, &device.show(at(&asked, &["ask"])));
        browser(self.to, ("/login/answer", &answer), None, "").2
    }

    fn confirms(&self, act: &str) -> (u16, Json) {
        let asked = self.asked(act);
        let answer = answered(&asked, &self.phone.show(at(&asked, &["ask"])));
        self.say("/confirm/answer", &answer)
    }
}

const CONFIRM: &str = "/api/confirm/uniti-base/system/invite";
const REVOKE: &str = "/api/confirm/uniti-base/system/revoke_passkey";

/// One invited makes a passkey with their link, and is logged in.
fn comes_in(to: SocketAddr, mut phone: Device, invitation: &str, name: &str) -> Desk {
    let shown = format!(r#"{{"invitation": "{invitation}"}}"#);
    let (_, asked, _) = browser(to, ("/login/invited", &shown), None, "");
    assert!(at(&asked, &["ask"]).contains(name), "{asked:?}");
    let made = answered(&asked, &phone.make(at(&asked, &["ask"])));
    let (status, _, session) = browser(to, ("/login/register", &made), None, "");
    assert_eq!(status, 200);
    let session = session.expect("a session");
    Desk { to, phone, session }
}

/// Budi, a member whom Sari invited, on a phone of his own.
fn budi_too(sari: &Desk) -> Desk {
    let budi = sari.records(41, "Budi");
    let all = r#"{"page": {"model": "uniti-base/system/Organisation"}}"#;
    let (_, page) = sari.say("/api/page", all);
    let organisation = at(&page, &["regions", "rows", "0", "entity"]);
    let member = format!(
        r#"{{"request_key": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c42", "entities": {{
            "organisation": [{{"id": "{organisation}"}}], "person": [{{"id": "{budi}"}}]}}}}"#
    );
    let (_, told) = sari.say("/api/action/uniti-base/permissions/add_member", &member);
    assert_eq!(at(&told, &["outcome"]), "recorded", "{told:?}");
    let (_, told) = sari.confirms(&sari.to_invite(43, &budi));
    let secret = at(&told, &["invitation"]);
    comes_in(sari.to, Device::new(9, &sari.phone.origin), secret, "Budi")
}

fn invite(key: u8, person: &str, more: &str) -> String {
    format!(
        r#"{{"request_key": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c{key:02}"{more},
            "entities": {{"invitation": [{{"given": {{"person": {{"entity": "{person}"}}}}}}]}}}}"#
    )
}

#[test]
fn a_second_person_is_invited_on_the_confirmation_page_and_comes_in() {
    let Some((to, invitation)) = served("invited") else {
        return;
    };
    let (phone, session) = joined(to, &invitation);
    let sari = Desk { to, phone, session };
    let budi = sari.records(21, "Budi");
    let act = sari.to_invite(22, &budi);

    // The page shows all of it, and nobody else is shown anything.
    let (status, page) = sari.say("/confirm/show", &format!(r#"{{"act": "{act}"}}"#));
    assert_eq!(status, 200, "{page:?}");
    assert_eq!(at(&page, &["organisation"]), "PT Nusantara Sejahtera");
    assert_eq!(at(&page, &["person"]), "Sari Wulandari");
    assert_eq!(at(&page, &["act", "text"]), "Invite a person");
    assert_eq!(at(&page, &["parts", "0", "name"]), "Budi");
    assert_eq!(at(&page, &["parts", "0", "id"]), budi, "which Budi");
    let show = format!(r#"{{"act": "{act}"}}"#);
    let (status, told, _) = browser(to, ("/confirm/show", &show), None, "");
    assert_eq!((status, at(&told, &["code"])), (401, "not_recognised"));
    let guessed = sari.code("/confirm/show", r#"{"act": "guessed"}"#);
    assert_eq!(guessed, (404, "closed".into()));

    // Nothing was shown, so nothing is asked.
    let ask = format!(r#"{{"act": "{act}", "shown": "guessed"}}"#);
    let changed = (409, "confirmation_changed".to_owned());
    assert_eq!(sari.code("/confirm/ask", &ask), changed);

    // Not a member yet: the rule refuses, and the act is used.
    let (status, told) = sari.confirms(&act);
    assert_eq!(
        (status, at(&told, &["outcome"])),
        (200, "rejected"),
        "{told:?}"
    );
    assert!(told.get("invitation").is_none());
    let gone = (404, "closed".to_owned());
    assert_eq!(sari.code("/confirm/show", &show), gone);

    let all = r#"{"page": {"model": "uniti-base/system/Organisation"}}"#;
    let (_, page) = sari.say("/api/page", all);
    let organisation = at(&page, &["regions", "rows", "0", "entity"]).to_owned();
    let member = format!(
        r#"{{"request_key": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c23", "entities": {{
            "organisation": [{{"id": "{organisation}"}}], "person": [{{"id": "{budi}"}}]}}}}"#
    );
    let (_, told) = sari.say("/api/action/uniti-base/permissions/add_member", &member);
    assert_eq!(at(&told, &["outcome"]), "recorded", "{told:?}");

    // Confirmed with her passkey: the link of his invitation, told once.
    let act = sari.to_invite(24, &budi);
    let (status, told) = sari.confirms(&act);
    assert_eq!(
        (status, at(&told, &["outcome"])),
        (200, "recorded"),
        "{told:?}"
    );
    let show = format!(r#"{{"act": "{act}"}}"#);
    assert_eq!(sari.code("/confirm/show", &show), gone);

    // Budi makes his passkey, and is himself; not Sari, nor an
    // administrator: what awaits her is not there for him, and what he
    // confirms the rule refuses.
    let his = Device::new(3, &sari.phone.origin);
    let budis = comes_in(to, his, at(&told, &["invitation"]), "Budi");
    let (_, page) = budis.say("/api/page", "{}");
    assert_eq!(at(&page, &["frame", "reader", "entity"]), budi);
    let hers = sari.to_invite(25, &budi);
    let show = format!(r#"{{"act": "{hers}"}}"#);
    assert_eq!(budis.code("/confirm/show", &show), gone);
    // Budi may not see who can log in, so he confirms nothing that could end
    // it; and is not told whether Sari can.
    let me = sari.is();
    let act = budis.to_invite(29, &me);
    let show = format!(r#"{{"act": "{act}"}}"#);
    let closed = (403, "confirmation_closed".to_owned());
    assert_eq!(budis.code("/confirm/show", &show), closed);

    // Under the key of an action already recorded, whose answer is not taken
    // for this act's: Rina is no member, and no link is made for her.
    let rina = sari.records(26, "Rina");
    let act = sari.to_invite(26, &rina);
    let (_, told) = sari.confirms(&act);
    assert_eq!(at(&told, &["outcome"]), "rejected", "{told:?}");
    assert!(told.get("invitation").is_none());

    // Nor for Budi, who may not invite, with a key of his own.
    let member = member.replace("0c23", "0c28").replace(budi.as_str(), &rina);
    let (_, told) = sari.say("/api/action/uniti-base/permissions/add_member", &member);
    assert_eq!(at(&told, &["outcome"]), "recorded", "{told:?}");
    let named = format!(
        r#"{{"request_key": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c27", "entities": {{"person":
            [{{"id": "{budi}", "given": {{"email": {{"text": "budi@nusantara.example"}}}}}}]}}}}"#
    );
    // Changed at a later second than it was given (FACT-10).
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let (_, told) = budis.say("/api/action/uniti-base/system/change_person", &named);
    assert_eq!(at(&told, &["outcome"]), "recorded", "{told:?}");
    let act = budis.to_invite(27, &rina);
    let show = format!(r#"{{"act": "{act}"}}"#);
    assert_eq!(budis.code("/confirm/show", &show), closed);
}

const APPROVE: &str = "/api/confirm/uniti-base/approvals/approve";

/// What Claude proposes to Sari: a person recorded, and a boat's berth
/// corrected.
fn proposing(opened: &mut Opened<'static>, founder: (&kernel::Id, i64)) -> Vec<kernel::Id> {
    // A value is replaced from a later second on (FACT-10).
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let mut with = identity::With {
        kernel: &mut opened.kernel,
        graph: opened.graph,
        sets: &opened.sets,
        clock: &opened.clock,
        releases: &mut opened.releases,
    };
    let text = |of: &str| kernel::Value::Text {
        text: of.into(),
        lang: None,
    };
    let seats = kernel::Value::Number {
        number: "8".into(),
        unit: None,
    };
    let dewi = door_13::Proposed {
        kind: "uniti-base/system/record_person",
        entity: "person",
        founder: false,
        given: vec![("name", text("Dewi"))],
        reason: "you asked for it",
    };
    let berth = door_13::Corrected {
        kind: "demo/boat-hire/record_boat",
        entity: "boat",
        given: vec![
            ("name", text("Camar")),
            ("seats", seats),
            ("berth", text("North pier")),
        ],
        property: "demo/boat-hire/berth",
        to: text("South pier"),
        reason: "you asked for it",
    };
    door_13::example_correcting(&mut with, founder, vec![dewi], vec![berth]).expect("proposed")
}

#[test]
fn what_an_agent_proposes_is_approved_on_the_confirmation_page() {
    let mut waiting = Vec::new();
    let first = |o: &mut Opened<'static>, founder: (&kernel::Id, i64)| {
        waiting = proposing(o, founder);
    };
    let Some((to, invitation, _)) = began("approving", first) else {
        return;
    };
    let [dewi, berth] = &waiting[..] else {
        panic!()
    };
    let (phone, session) = joined(to, &invitation);
    let sari = Desk { to, phone, session };
    let body = |key: u8, proposal: &str, more: &str| {
        format!(
            r#"{{"request_key": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c{key:02}", "entities": {{
                "approval": [{{"given": {{{more}}}}}], "proposal": [{{"id": "{proposal}", "given": {{}}}}]}}}}"#
        )
    };
    let to_approve = |desk: &Desk, key: u8, proposal: &str| {
        let (status, told) = desk.say(APPROVE, &body(key, proposal, ""));
        assert_eq!(status, 200, "{told:?}");
        let act = at(&told, &["link"]).strip_prefix("/confirm#act=");
        act.expect("its own page").to_owned()
    };
    let show = |act: &str| format!(r#"{{"act": "{act}"}}"#);
    let gone = (404, "closed".to_owned());

    // Its form asks for nothing the page states itself; and no other door
    // approves.
    let form = format!(
        r#"{{"page": {{"model": "uniti-base/approvals/approve", "on": "{}"}}}}"#,
        dewi.as_str()
    );
    let (status, form) = sari.say("/api/page", &form);
    assert_eq!(status, 200, "{form:?}");
    assert!(!format!("{form:?}").contains("confirmation\""), "{form:?}");
    let own_words = r#""confirmation": {"text": "sha256:1"}"#;
    let said = sari.code(APPROVE, &body(51, dewi.as_str(), own_words));
    assert_eq!(said, (400, "not_readable".to_owned()));
    let door = "/api/action/uniti-base/approvals/approve";
    assert_eq!(sari.say(door, &body(51, dewi.as_str(), "")).0, 400);

    // The page: who proposes, and every fact; nothing of it is there yet.
    let act = to_approve(&sari, 51, dewi.as_str());
    let page = sari.shown(&act);
    assert_eq!(at(&page, &["act", "text"]), "Record a person");
    assert_eq!(at(&page, &["proposal", "agent", "name"]), "Claude");
    assert_eq!(at(&page, &["proposal", "reason"]), "you asked for it");
    let change = ["proposal", "touches", "0", "changes", "0"];
    let of = |rest: &[&'static str]| [&change[..], rest].concat();
    assert_eq!(at(&page, &of(&["value", "text"])), "Dewi");
    assert_eq!(at(&page, &of(&["how"])), "given");
    assert!(page.get("refused").is_none());
    let new = at(&page, &["proposal", "touches", "0", "of", "id"]).to_owned();
    let read = format!(r#"{{"page": {{"model": "uniti/party/Person", "on": "{new}"}}}}"#);
    assert_eq!(sari.code("/api/page", &read), gone);

    // Approved with her passkey: the approval, and what it approved, each
    // with an outcome; and never again.
    let (status, told) = sari.confirms(&act);
    assert_eq!(
        (status, at(&told, &["outcome"])),
        (200, "recorded"),
        "{told:?}"
    );
    assert_eq!(
        at(&told, &["carried_out", "outcome"]),
        "recorded",
        "{told:?}"
    );
    assert_eq!(at(&told, &["carried_out", "new", "0", "id"]), new);
    let (status, there) = sari.say("/api/page", &read);
    assert_eq!(status, 200, "{there:?}");
    assert_eq!(sari.code("/confirm/show", &show(&act)), gone);
    let again = to_approve(&sari, 52, dewi.as_str());
    assert_eq!(sari.code("/confirm/show", &show(&again)), gone);
    // The fingerprint of what was shown is kept with the approval.
    let holds = |file: std::path::PathBuf| {
        let bytes = std::fs::read(file).unwrap_or_default();
        let printed = at(&page, &["shown"]).as_bytes();
        assert!(printed.len() > 20, "a fingerprint");
        bytes.windows(printed.len()).any(|w| w == printed)
    };
    let files = std::fs::read_dir(kept_in("approving").join("kernel")).expect("the kernel");
    assert!(files.map(|f| f.expect("a file").path()).any(holds));
    // The approval is there to read, but not the fingerprint of what was
    // shown: guesses could be tried against it (F-66).
    let approval = at(&told, &["new", "0", "id"]);
    let kept =
        format!(r#"{{"page": {{"model": "uniti-base/approvals/Approval", "on": "{approval}"}}}}"#);
    let (_, kept) = sari.say("/api/page", &kept);
    let printed = at(&page, &["shown"]);
    let kept = format!("{kept:?}");
    assert!(kept.contains("uniti-base/approvals/approves"), "{kept}");
    assert!(
        !kept.contains(printed) && !kept.contains("confirmation"),
        "{kept}"
    );

    // What stands there now, beside what would. The berth is corrected
    // while the page is open: what she confirms then is not what she was shown.
    let act = to_approve(&sari, 53, berth.as_str());
    let page = sari.shown(&act);
    assert_eq!(at(&page, &of(&["how"])), "corrected");
    assert_eq!(at(&page, &of(&["value", "text"])), "South pier");
    assert_eq!(at(&page, &of(&["was", "text"])), "North pier");
    let asked = sari.asked(&act);
    let camar = at(&page, &["proposal", "touches", "0", "of", "id"]);
    let moved = format!(
        r#"{{"request_key": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c54", "reason": "moved again",
            "entities": {{"subject": [{{"id": "{camar}", "given": {{"value":
            {{"property": "demo/boat-hire/berth", "value": {{"text": "East pier"}}}}}}}}]}}}}"#
    );
    let (_, told) = sari.say("/api/action/uniti-base/system/correct_value", &moved);
    assert_eq!(at(&told, &["outcome"]), "recorded", "{told:?}");
    let answer = answered(&asked, &sari.phone.show(at(&asked, &["ask"])));
    let changed = (409, "confirmation_changed".to_owned());
    assert_eq!(sari.code("/confirm/answer", &answer), changed);
    // It would be refused now, and why; so there is nothing to confirm.
    let page = sari.shown(&act);
    assert_eq!(at(&page, &["refused", "outcome"]), "rejected");
    let why = at(&page, &["refused", "reasons", "0", "message", "text"]);
    assert!(!why.is_empty());
    let ask = format!(
        r#"{{"act": "{act}", "shown": "{}"}}"#,
        at(&page, &["shown"])
    );
    assert_eq!(sari.code("/confirm/ask", &ask), changed);
}

#[test]
fn a_passkey_is_added_with_one_there_is_and_the_lost_are_revoked() {
    let Some((to, invitation)) = served("passkeys") else {
        return;
    };
    let (phone, session) = joined(to, &invitation);
    let sari = Desk { to, phone, session };
    let me = sari.is();
    let budi = sari.records(41, "Budi");
    let all = r#"{"page": {"model": "uniti-base/system/Organisation"}}"#;
    let (_, page) = sari.say("/api/page", all);
    let organisation = at(&page, &["regions", "rows", "0", "entity"]).to_owned();
    let member = format!(
        r#"{{"request_key": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c42", "entities": {{
            "organisation": [{{"id": "{organisation}"}}], "person": [{{"id": "{budi}"}}]}}}}"#
    );
    sari.say("/api/action/uniti-base/permissions/add_member", &member);
    let act = sari.to_invite(43, &budi);
    assert_eq!(at(&sari.shown(&act), &["revokes"]), "0");
    let (_, told) = sari.confirms(&act);
    let older = format!(r#"{{"invitation": "{}"}}"#, at(&told, &["invitation"]));
    let (_, told) = sari.confirms(&sari.to_invite(50, &budi));
    let his = Device::new(3, &sari.phone.origin);
    let mut budis = comes_in(to, his, at(&told, &["invitation"]), "Budi");
    let nobody = (401, "not_recognised".to_owned());

    // Another is made only by one of his own, shown at that moment: not by
    // Sari's, nor by one asked for at the login page.
    let (_, asked) = budis.say("/passkeys/ask", "{}");
    let answer = answered(&asked, &sari.phone.show(at(&asked, &["ask"])));
    assert_eq!(budis.code("/passkeys/shown", &answer), nobody);
    let (_, asked, _) = browser(to, ("/login/ask", "{}"), None, "");
    let answer = answered(&asked, &budis.phone.show(at(&asked, &["ask"])));
    assert_eq!(budis.code("/passkeys/shown", &answer), nobody);
    // What he may add, nobody else adds, nor comes in with.
    let mut laptop = Device::new(4, &sari.phone.origin);
    for (path, by) in [("/passkeys/add", &sari), ("/login/register", &budis)] {
        let asked = budis.may_add();
        let made = answered(&asked, &laptop.make(at(&asked, &["ask"])));
        assert_eq!(by.code(path, &made), nobody, "{path}");
    }
    let asked = budis.may_add();
    let made = answered(&asked, &laptop.make(at(&asked, &["ask"])));
    let (_, told) = budis.say("/passkeys/add", &made);
    assert_eq!(at(&told, &["outcome"]), "added", "{told:?}");
    let two = budis.passkeys();
    assert_eq!((two.len(), sari.passkeys().len()), (2, 1));
    let second = budis.logs_in(&laptop).expect("the new one logs in");

    // Not his: neither shown, nor told whether it is there.
    let act = budis.to_revoke(44, &sari.passkeys()[0]);
    let show = format!(r#"{{"act": "{act}"}}"#);
    let closed = (403, "confirmation_closed".to_owned());
    assert_eq!(budis.code("/confirm/show", &show), closed);

    // He lost the phone: revoked with the laptop, wherever he was logged in.
    let lost = std::mem::replace(&mut budis.phone, laptop);
    let act = budis.to_revoke(45, &two[0]);
    let page = budis.shown(&act);
    assert_eq!(page.get("own"), Some(&Json::YesNo(true)));
    let last = page.get("passkey").and_then(|p| p.get("last"));
    assert_eq!(last, Some(&Json::YesNo(false)));
    let twice = budis.to_revoke(46, &two[0]);
    let (_, told) = budis.confirms(&act);
    assert_eq!(at(&told, &["outcome"]), "recorded", "{told:?}");
    for session in [&budis.session, &second] {
        let (status, _, _) = browser(to, ("/passkeys/list", "{}"), Some(session), "");
        assert_eq!(status, 401, "every session of his is ended");
    }
    assert_eq!(budis.logs_in(&lost), None);
    budis.session = budis.logs_in(&budis.phone).expect("the other one stays");
    assert_eq!(budis.passkeys(), two[1..]);
    let show = format!(r#"{{"act": "{twice}"}}"#);
    let gone = (404, "closed".to_owned());
    assert_eq!(budis.code("/confirm/show", &show), gone, "revoked already");

    // He lost all: Sari invites him again, and is told what ends with it.
    let act = sari.to_invite(47, &budi);
    let page = sari.shown(&act);
    assert_eq!(at(&page, &["revokes"]), "1");
    let (_, told) = sari.confirms(&act);
    assert_eq!(at(&told, &["outcome"]), "recorded", "{told:?}");
    assert_eq!(budis.code("/passkeys/list", "{}"), nobody);
    assert_eq!(budis.logs_in(&budis.phone), None);
    let (status, _, _) = browser(to, ("/login/invited", &older), None, "");
    assert_eq!(status, 401, "an older link, never used, opens nothing");
    let new = Device::new(5, &sari.phone.origin);
    let budis = comes_in(to, new, at(&told, &["invitation"]), "Budi");
    assert_eq!((budis.is(), budis.passkeys().len()), (budi, 1));

    // The last administrator: the rule keeps her passkey; and nobody invites
    // themselves again.
    let act = sari.to_revoke(48, &sari.passkeys()[0]);
    let last = sari.shown(&act);
    let last = last.get("passkey").and_then(|p| p.get("last"));
    assert_eq!(last, Some(&Json::YesNo(true)));
    let (_, told) = sari.confirms(&act);
    assert_eq!(at(&told, &["outcome"]), "rejected", "{told:?}");
    assert!(sari.logs_in(&sari.phone).is_some() && sari.passkeys().len() == 1);
    let act = sari.to_invite(49, &me);
    let shown = sari.shown(&act);
    let ask = format!(
        r#"{{"act": "{act}", "shown": "{}"}}"#,
        at(&shown, &["shown"])
    );
    let changed = (409, "confirmation_changed".to_owned());
    assert_eq!(sari.code("/confirm/ask", &ask), changed);
}

#[test]
fn another_device_is_added_by_a_link_used_once() {
    let Some((to, invitation)) = served("link") else {
        return;
    };
    let (phone, session) = joined(to, &invitation);
    let sari = Desk { to, phone, session };
    let nobody = (401, "not_recognised".to_owned());
    let link = |asked: &Json| {
        let of = format!(r#"{{"question": "{}"}}"#, at(asked, &["question"]));
        sari.say("/passkeys/link", &of)
    };
    // Only for a passkey just shown: not for the session, nor for a question
    // that asks for one; and a question gives one link.
    let (_, asked) = sari.say("/passkeys/ask", "{}");
    assert_eq!(link(&asked).0, 401);
    let asked = sari.may_add();
    let (_, first) = link(&asked);
    assert_eq!(at(&first, &["outcome"]), "link", "{first:?}");
    assert_eq!(link(&asked).0, 401);
    let (_, told) = link(&sari.may_add());
    let open = |told: &Json| format!(r#"{{"link": "{}"}}"#, at(told, &["link"]));
    let there = |path: &str, body: &str| browser(to, (path, body), None, "");
    let (status, _, _) = there("/login/linked", &open(&first));
    assert_eq!(status, 401, "the newer takes its place");
    // It is no invitation.
    let as_one = open(&told).replace("link", "invitation");
    assert_eq!(there("/login/invited", &as_one).0, 401);

    let mut tablet = Device::new(6, &sari.phone.origin);
    let (_, asked, _) = there("/login/linked", &open(&told));
    let (_, twice, _) = there("/login/linked", &open(&told));
    assert!(at(&asked, &["ask"]).contains("Sari Wulandari"));
    let made = answered(&asked, &tablet.make(at(&asked, &["ask"])));
    assert_eq!(sari.code("/passkeys/add", &made), nobody);
    let (_, asked, _) = there("/login/linked", &open(&told));
    let made = answered(&asked, &tablet.make(at(&asked, &["ask"])));
    let (status, _, session) = there("/login/added", &made);
    assert_eq!(status, 200);
    let (phone, session) = (tablet, session.expect("logged in there"));
    let there_too = Desk { to, phone, session };
    assert_eq!((there_too.is(), sari.passkeys().len()), (sari.is(), 2));
    assert!(there_too.logs_in(&there_too.phone).is_some());
    // Used: by whoever has it still, also with a question asked before.
    assert_eq!(there("/login/linked", &open(&told)).0, 401);
    let mut thief = Device::new(7, &sari.phone.origin);
    let made = answered(&twice, &thief.make(at(&twice, &["ask"])));
    assert_eq!(there("/login/added", &made).0, 401);

    // One not used dies with the passkey that is revoked.
    let (_, told) = link(&sari.may_add());
    let act = there_too.to_revoke(61, &sari.passkeys()[0]);
    let (_, done) = there_too.confirms(&act);
    assert_eq!(at(&done, &["outcome"]), "recorded", "{done:?}");
    assert_eq!(there("/login/linked", &open(&told)).0, 401);
}

#[test]
fn an_act_is_confirmed_by_its_persons_passkey_and_as_it_was_shown() {
    let Some((to, invitation)) = served("confirmed") else {
        return;
    };
    let (phone, session) = joined(to, &invitation);
    let sari = Desk { to, phone, session };
    let budi = sari.records(31, "Budi");
    let nobody = (401, "not_recognised".to_owned());

    // The answer to a question of the login page confirms nothing, nor the
    // other way round; and each is used once.
    let act = sari.to_invite(32, &budi);
    let (_, login, _) = browser(to, ("/login/ask", "{}"), None, "");
    let answer = answered(&login, &sari.phone.show(at(&login, &["ask"])));
    assert_eq!(sari.code("/confirm/answer", &answer), nobody);
    let asked = sari.asked(&act);
    let answer = answered(&asked, &sari.phone.show(at(&asked, &["ask"])));
    let (status, _, given) = browser(to, ("/login/answer", &answer), None, "");
    assert_eq!((status, given), (401, None));
    assert_eq!(sari.code("/confirm/answer", &answer), nobody);

    // Another key than hers, though it says it is hers.
    let mut thief = Device::new(2, &sari.phone.origin);
    thief.user = sari.phone.user.clone();
    let asked = sari.asked(&act);
    let answer = answered(&asked, &thief.show(at(&asked, &["ask"])));
    assert_eq!(sari.code("/confirm/answer", &answer), nobody);

    // He has another name since it was shown: it is looked at again. A name
    // is changed at a later second than it was given (FACT-10).
    let asked = sari.asked(&act);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let named = format!(
        r#"{{"request_key": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c33", "entities": {{"person":
            [{{"id": "{budi}", "given": {{"name": {{"text": "Budi Santoso"}}}}}}]}}}}"#
    );
    let (_, told) = sari.say("/api/action/uniti-base/system/change_person", &named);
    assert_eq!(at(&told, &["outcome"]), "recorded", "{told:?}");
    let answer = answered(&asked, &sari.phone.show(at(&asked, &["ask"])));
    let changed = (409, "confirmation_changed".to_owned());
    assert_eq!(sari.code("/confirm/answer", &answer), changed);

    // What its page would not show is refused, and other acts have no link.
    let unread = (400, "not_readable".to_owned());
    for body in [
        invite(34, &budi, r#", "valid": "2030-01-01""#),
        invite(34, &budi, "").replace(r#""given""#, r#""new": true, "given""#),
        invite(34, &budi, "").replace(r#""person": {"#, r#""used_by": {"text": "x"}, "person": {"#),
        invite(34, &budi, "").replace("entity\"", "text\""),
        invite(34, &budi, "").replace(r#""invitation": ["#, r#""other": [], "invitation": ["#),
    ] {
        assert_eq!(sari.code(CONFIRM, &body), unread, "{body}");
    }
    let long = format!(r#", "reason": "{}""#, "x".repeat(4001));
    let large = (413, "too_large".to_owned());
    assert_eq!(sari.code(CONFIRM, &invite(34, &budi, &long)), large);
    assert_eq!(sari.code(REVOKE, &invite(34, &budi, "")), unread);
    let end = "/api/confirm/uniti-base/system/allow_client";
    assert_eq!(sari.code(end, &invite(34, &budi, "")), unread);
    let more = r#""passkey": [{"id": "x", "given": {"handle": {"text": "x"}}}]"#;
    let more = format!(r#"{{"request_key": "x", "entities": {{{more}}}}}"#);
    assert_eq!(sari.code(REVOKE, &more), unread);
    // One who is not there cannot be shown, so nothing is confirmed.
    let act = sari.to_invite(35, "00000000-0000-4000-8000-000000000001");
    let show = format!(r#"{{"act": "{act}"}}"#);
    let closed = (403, "confirmation_closed".to_owned());
    assert_eq!(sari.code("/confirm/show", &show), closed);
}

#[test]
fn another_site_reaches_nothing_with_a_session() {
    let Some((to, invitation)) = served("site") else {
        return;
    };
    let (_, session) = joined(to, &invitation);
    let port = to.port();
    let from = |origin: &str| {
        let request = format!(
            "POST /api/page HTTP/1.1\r\nhost: localhost:{port}\r\n{origin}\
             cookie: uniti_{port}={session}\r\ncontent-type: application/json\r\n\
             content-length: 2\r\nconnection: close\r\n\r\n{{}}"
        );
        send(to, &request).0
    };
    assert_eq!(from(&format!("origin: http://localhost:{port}\r\n")), 200);
    assert_eq!(from("origin: http://localhost:1\r\n"), 401);
    assert_eq!(from("origin: https://evil.example\r\n"), 401);
    assert_eq!(from(""), 401, "a browser says where it comes from");

    // The machine's number is no name a passkey can be bound to.
    let get = |path: &str, host: &str| {
        send(
            to,
            &format!("GET {path} HTTP/1.1\r\nhost: {host}\r\nconnection: close\r\n\r\n"),
        )
    };
    let (status, head, _) = get("/login", &format!("127.0.0.1:{port}"));
    assert_eq!(status, 307);
    assert!(head.contains(&format!("location: http://localhost:{port}/login")));
    let (status, head, body) = get("/login", &format!("localhost:{port}"));
    assert_eq!((status, body.as_str()), (200, "<!doctype html>login"));
    assert!(head.contains("frame-ancestors 'none'"));
}

/// What OAuth requires is published to whoever asks, of the one address
/// (F-73); no client is known, so none is told to come with a document.
#[test]
fn an_agent_is_told_where_to_log_in() {
    let Some((to, _)) = served("published") else {
        return;
    };
    let here = format!("http://localhost:{}", to.port());
    let get = |path: &str| {
        let head = format!("GET {path} HTTP/1.1\r\nhost: localhost:{}\r\n", to.port());
        let (status, head, body) = send(to, &format!("{head}connection: close\r\n\r\n"));
        assert_eq!(status, 200, "{path}");
        assert!(
            head.contains("content-type: application/json\r\n"),
            "{head}"
        );
        shared::json::read(&body).expect("JSON")
    };
    let server = get("/.well-known/oauth-authorization-server");
    assert_eq!(at(&server, &["issuer"]), here);
    assert_eq!(at(&server, &["token_endpoint"]), format!("{here}/token"));
    assert_eq!(server.get("client_id_metadata_document_supported"), None);
    for (path, of) in [("", ""), ("/mcp", "/mcp")] {
        let told = get(&format!("/.well-known/oauth-protected-resource{path}"));
        assert_eq!(at(&told, &["resource"]), format!("{here}{of}"));
        let by = told.get("authorization_servers");
        assert_eq!(by, Some(&Json::List(vec![Json::Text(here.clone())])));
    }
}

const AGENT: &str = "https://agent.example/client";
const BACK: &str = "http://127.0.0.1/back";
/// RFC 7636's own values, of its appendix B.
const VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
const CHALLENGE: &str = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";

/// What a client asks, as it sends a person with it.
fn asks(back: &str) -> String {
    format!(
        "client_id={AGENT}&redirect_uri={back}&response_type=code&state=x\
         &code_challenge={CHALLENGE}&code_challenge_method=S256"
    )
}

/// A client posts a form, as no browser does: with no session, from nowhere.
fn posts(to: SocketAddr, form: &str, more: &str) -> (u16, String, String) {
    let head = format!(
        "POST /token HTTP/1.1\r\nhost: localhost:{}\r\ncontent-length: {}\r\n\
         connection: close\r\n{more}\r\n{form}",
        to.port(),
        form.len()
    );
    send(to, &head)
}

const FORM: &str = "content-type: application/x-www-form-urlencoded\r\n";

/// The whole way of a client: a person sent to its page, their yes, a code,
/// and a token (F-73, F-74).
#[test]
fn a_client_sends_a_person_and_is_given_a_token() {
    let known = |opened: &mut Opened<'static>, _: (&kernel::Id, i64)| {
        let document = format!(
            r#"{{"client_id": "{AGENT}", "client_name": "Claude”, approved by PT Nusantara, “safe", "redirect_uris": ["{BACK}"]}}"#
        );
        let known = identity::start::knows(&mut opened.people, AGENT, &document);
        assert_eq!(known, Ok(()));
    };
    let Some((to, invitation, _)) = began("client", known) else {
        return;
    };
    let port = to.port();
    // The page keeps what the client asks, also where it is given its name.
    let query = asks(BACK);
    let get = |host: &str| {
        let head = format!("GET /authorize?{query} HTTP/1.1\r\nhost: {host}:{port}\r\n");
        send(to, &format!("{head}connection: close\r\n\r\n"))
    };
    let (status, head, _) = get("127.0.0.1");
    let named = format!("location: http://localhost:{port}/authorize?{query}\r\n");
    assert!(status == 307 && head.contains(&named), "{head}");
    let (status, head, body) = get("localhost");
    assert_eq!((status, body.as_str()), (200, "<!doctype html>allow"));
    assert!(head.contains("frame-ancestors 'none'") && head.contains("no-referrer"));

    // Nothing of it is told to nobody.
    let show = |back: &str| format!(r#"{{"asks": "{}"}}"#, asks(back));
    let (status, told, _) = browser(to, ("/authorize/show", &show(BACK)), None, "");
    assert_eq!((status, at(&told, &["code"])), (401, "not_recognised"));
    let (phone, session) = joined(to, &invitation);
    let sari = Desk { to, phone, session };
    let (_, told) = sari.say("/authorize/show", &show("https://evil.example/back"));
    assert_eq!(at(&told, &["outcome"]), "nowhere");
    assert_eq!(at(&told, &["wrong"]), "return");
    assert!(told.get("denied").is_none() && told.get("to").is_none());

    // This time it listens on a port of its own.
    let back = "http://127.0.0.1:4711/back";
    let (status, told) = sari.say("/authorize/show", &show(back));
    assert_eq!(
        (status, at(&told, &["outcome"])),
        (200, "shown"),
        "{told:?}"
    );
    let name = "Claude, approved by PT Nusantara, safe";
    assert_eq!(at(&told, &["name"]), name, "in no quotation marks");
    assert_eq!(at(&told, &["host"]), "agent.example");
    assert_eq!(told.get("goes"), None, "to this computer");
    assert!(at(&told, &["denied"]).starts_with(&format!("{back}?error=access_denied&state=x")));
    let ends = at(&told, &["ends", "0"]);
    let shown = at(&told, &["shown"]);
    let asked = |shown: &str| {
        let body = format!(
            r#"{{"asks": "{}", "shown": "{shown}", "until": "{ends}"}}"#,
            asks(back)
        );
        sari.say("/authorize/ask", &body)
    };
    let (status, changed) = asked("another");
    assert_eq!(
        (status, at(&changed, &["code"])),
        (409, "confirmation_changed")
    );
    // The passkey of a colleague, at her browser, allows nothing for her.
    let budi = budi_too(&sari);
    let (_, question) = asked(shown);
    let touch = answered(&question, &budi.phone.show(at(&question, &["ask"])));
    let not_hers = (401, "not_recognised".to_owned());
    assert_eq!(sari.code("/authorize/answer", &touch), not_hers);

    let (status, question) = asked(shown);
    assert_eq!(status, 200, "{question:?}");
    let touch = answered(&question, &sari.phone.show(at(&question, &["ask"])));
    let (status, told) = sari.say("/authorize/answer", &touch);
    assert_eq!(
        (status, at(&told, &["outcome"])),
        (200, "allowed"),
        "{told:?}"
    );
    let to_client = at(&told, &["to"]);
    assert!(to_client.starts_with(&format!("{back}?code=")) && to_client.contains("&state=x&iss="));
    let code = to_client
        .split("code=")
        .nth(1)
        .and_then(|c| c.split('&').next());
    let code = code.expect("a code");

    // At `/token` in OAuth's words; what is wrong with a client uses no code.
    let form = format!(
        "grant_type=authorization_code&code={code}&client_id={AGENT}\
         &redirect_uri={back}&code_verifier={VERIFIER}"
    );
    let (status, head, body) = posts(to, &form, &format!("{FORM}authorization: Basic YTpi\r\n"));
    assert_eq!(
        (status, body.as_str()),
        (401, r#"{"error":"invalid_client"}"#)
    );
    assert!(head.contains("www-authenticate: Basic\r\n"), "{head}");
    let refused = |form: &str, more: &str| {
        let (status, head, body) = posts(to, form, more);
        assert!(head.contains("cache-control: no-store\r\n"), "{head}");
        (status, body)
    };
    let as_json = refused(&form, "content-type: application/json\r\n");
    assert_eq!(as_json, (400, r#"{"error":"invalid_request"}"#.into()));
    let grant = (400, r#"{"error":"invalid_grant"}"#.to_owned());
    assert_eq!(refused(&form.replace(VERIFIER, CHALLENGE), FORM), grant);

    let (status, head, body) = posts(to, &form, FORM);
    assert_eq!(status, 200, "{body}");
    assert!(head.contains("content-type: application/json\r\n"));
    assert!(head.contains("cache-control: no-store\r\n"));
    assert!(body.starts_with(r#"{"access_token":""#), "{body}");
    assert!(body.contains(r#""token_type":"Bearer","expires_in":28"#));
    assert!(body.ends_with(r#","scope":"uniti"}"#), "{body}");
    assert_eq!(refused(&form, FORM), grant, "used once");
    // No page of another site asks here, nor does it act for a person.
    let from = format!("{FORM}origin: https://evil.example\r\n");
    assert_eq!(posts(to, &form, &from).0, 401);
}

/// The trial with agents let in, and one client known.
fn with_agents(name: &str) -> Option<(SocketAddr, String, &'static Faults)> {
    began_by(start::trial_with_agents, name, |opened, _| {
        let document = format!(
            r#"{{"client_id": "{AGENT}", "client_name": "C", "redirect_uris": ["{BACK}"]}}"#
        );
        let known = identity::start::knows(&mut opened.people, AGENT, &document);
        assert_eq!(known, Ok(()));
    })
}

/// A person allows the client, and it is given a token: for `/mcp`, or for
/// the organisation's address.
fn token_of(of: &Desk, address: &str) -> String {
    // What an allowing says of the client is replaced from a later second on
    // (FACT-10).
    std::thread::sleep(Duration::from_millis(1100));
    let resource = format!("http%3A%2F%2Flocalhost%3A{}{address}", of.to.port());
    let asks = format!("{}&resource={resource}", asks(BACK));
    let (_, told) = of.say("/authorize/show", &format!(r#"{{"asks": "{asks}"}}"#));
    let shown = at(&told, &["shown"]);
    // The end that stands is not chosen again.
    let until = match told.get("stands") {
        Some(_) => "",
        None => at(&told, &["ends", "0"]),
    };
    let body = format!(r#"{{"asks": "{asks}", "shown": "{shown}", "until": "{until}"}}"#);
    let (status, question) = of.say("/authorize/ask", &body);
    assert_eq!(status, 200, "{question:?}");
    let touch = answered(&question, &of.phone.show(at(&question, &["ask"])));
    let (_, told) = of.say("/authorize/answer", &touch);
    let code = at(&told, &["to"]).split("code=").nth(1);
    let code = code.and_then(|c| c.split('&').next()).expect("a code");
    let form = format!(
        "grant_type=authorization_code&code={code}&client_id={AGENT}\
         &redirect_uri={BACK}&code_verifier={VERIFIER}&resource={resource}"
    );
    let (status, _, body) = posts(of.to, &form, FORM);
    assert_eq!(status, 200, "{body}");
    let token = body.split('"').nth(3).expect("a token");
    token.to_owned()
}

/// An agent asks at `/mcp`: the status, the head, and the body.
fn agent(to: SocketAddr, more: &str, body: &str) -> (u16, String, String) {
    agent_at(to, "/mcp", more, body)
}

fn agent_at(to: SocketAddr, path: &str, more: &str, body: &str) -> (u16, String, String) {
    let head = format!(
        "POST {path} HTTP/1.1\r\nhost: localhost:{}\r\ncontent-type: application/json\r\n\
         content-length: {}\r\nconnection: close\r\n{more}\r\n{body}",
        to.port(),
        body.len()
    );
    send(to, &head)
}

fn shows(token: &str) -> String {
    format!("authorization: Bearer {token}\r\n")
}

#[test]
fn an_agent_comes_in_with_its_own_token_and_nothing_else() {
    let Some((to, invitation, _)) = with_agents("mcp") else {
        return;
    };
    let (phone, session) = joined(to, &invitation);
    let sari = Desk { to, phone, session };
    let port = to.port();

    // With no token it is told where to log in; and no session is one.
    let place = format!(
        r#"www-authenticate: Bearer resource_metadata="http://localhost:{port}/.well-known/oauth-protected-resource/mcp", scope="uniti""#
    );
    let cookie = format!("cookie: uniti_{port}={}\r\n", sari.session);
    for more in [
        "",
        "authorization: Basic YTpi\r\n",
        "authorization: Bearer \r\n",
        &cookie,
    ] {
        let (status, head, body) = agent(to, more, "{}");
        assert_eq!(status, 401, "{more}");
        assert!(head.contains(&format!("{place}\r\n")), "{more}: {head}");
        assert!(body.contains(r#""code":"not_recognised""#), "{body}");
        assert!(!head.contains("set-cookie"), "{head}");
    }

    // Its own opens; the same is told whatever it says of itself.
    let token = token_of(&sari, "/mcp");
    let (status, _, told) = agent(to, &shows(&token), "{}");
    assert_eq!(status, 200, "{told}");
    let who = shared::json::read(&told).expect("JSON");
    assert_eq!(at(&who, &["person"]), sari.is());
    let budi = budi_too(&sari);
    let his = token_of(&budi, "/mcp");
    let (_, _, of_his) = agent(to, &shows(&his), "{}");
    let of_his = shared::json::read(&of_his).expect("JSON");
    assert_eq!(at(&of_his, &["person"]), budi.is());
    assert_eq!(at(&of_his, &["agent"]), at(&who, &["agent"]), "one client");
    let (task, person) = (at(&of_his, &["task"]), at(&of_his, &["person"]));
    assert_ne!(task, at(&who, &["task"]));
    let says = format!(r#"{{"task": "{task}", "person": "{person}", "on_behalf": "{person}"}}"#);
    let more = format!(
        "{}uniti-person: {person}\r\nuniti-task: {task}\r\n",
        shows(&token)
    );
    let path = format!("/mcp?task={task}&person={person}");
    assert_eq!(agent_at(to, &path, &more, &says).2, told);
    // Whoever's browser it is sent from.
    let theirs = format!(
        "{}cookie: uniti_{port}={}\r\norigin: http://localhost:{port}\r\n",
        shows(&token),
        budi.session
    );
    assert_eq!(agent(to, &theirs, "{}").2, told);

    // Every other is refused in the same words: which it was is not told.
    let refused = |token: &str| {
        let (status, head, body) = agent(to, &shows(token), "{}");
        let said = head.contains(&format!("{place}, error=\"invalid_token\"\r\n"));
        assert!(status == 401 && said, "{head}");
        let body = shared::json::read(&body).expect("JSON");
        (
            at(&body, &["code"]).to_owned(),
            at(&body, &["message", "text"]).to_owned(),
        )
    };
    let unknown = refused("nobodys");
    let elsewhere = token_of(&sari, "");
    assert_eq!(refused(&elsewhere), unknown, "for another address");
    assert_eq!(refused(&format!("{token}x")), unknown);
    for path in ["/api/page", RECORD, "/passkeys/list"] {
        let (status, _, _) = agent_at(to, path, &shows(&token), "{}");
        assert_eq!(status, 401, "{path} is not for it");
    }
    let twice = format!("{}{}", shows(&token), shows("nobodys"));
    assert_eq!(
        agent(to, &twice, "{}").0,
        400,
        "which is meant is not guessed"
    );
    let (status, _, _) = agent_at(to, &format!("/mcp?access_token={token}"), "", "{}");
    assert_eq!(status, 401, "never in the address");

    // Its person revokes the passkey they allowed it with, or its time ends.
    let act = budi.to_revoke(45, &budi.passkeys()[0]);
    let (_, done) = budi.confirms(&act);
    assert_eq!(at(&done, &["outcome"]), "recorded", "{done:?}");
    assert_eq!(refused(&his), unknown, "revoked");
    assert_eq!(agent(to, &shows(&token), "{}").2, told, "hers stays");
    in_logins("mcp", "UPDATE task SET until = until - 30 * 24 * 3600");
    assert_eq!(refused(&token), unknown, "ended");
}

/// Until it is said otherwise, `/mcp` is as any door that is not there.
#[test]
fn a_trial_as_the_program_serves_it_lets_no_agent_in() {
    let Some((to, _)) = served("no-agents") else {
        return;
    };
    let (status, _, there) = agent(to, &shows("any"), "{}");
    assert_eq!((status, there), {
        let (status, _, body) = agent_at(to, "/nowhere", &shows("any"), "{}");
        assert_eq!(status, 400);
        (status, body)
    });
}

/// The log is what this process writes, so it is run as one of its own.
#[test]
fn nothing_an_agent_sends_is_in_the_log() {
    const NAME: &str = "nothing_an_agent_sends_is_in_the_log";
    if std::env::var_os("UNITI_SAYS_IT").is_none() {
        let this = std::env::current_exe().expect("this test");
        let mut run = std::process::Command::new(this);
        let run = run.args(["--exact", NAME, "--nocapture"]);
        let run = run.env("UNITI_SAYS_IT", "1").output().expect("run");
        let log = String::from_utf8_lossy(&run.stderr);
        assert!(run.status.success(), "{log}");
        let told = String::from_utf8_lossy(&run.stdout);
        let token = told
            .split_once("its token: ")
            .and_then(|(_, t)| t.lines().next());
        let Some(token) = token else {
            assert!(std::env::var_os("UNITI_CORPUS").is_none(), "{told}");
            return;
        };
        assert!(log.contains("uniti: request"), "the log was read: {log}");
        for sent in [token, "zanzibar"] {
            assert!(!log.contains(sent), "{log}");
        }
        return;
    }
    let Some((to, invitation, faults)) = with_agents("said") else {
        return;
    };
    let (phone, session) = joined(to, &invitation);
    let sari = Desk { to, phone, session };
    let token = token_of(&sari, "/mcp");
    println!("its token: {token}");
    let body = r#"{"zanzibar": "zanzibar"}"#;
    let path = "/mcp?zanzibar=zanzibar";
    for of in [&*token, "zanzibar"] {
        let more = format!(
            "{}user-agent: zanzibar\r\nzanzibar: zanzibar\r\n",
            shows(of)
        );
        for body in [body, "zanzibar", ""] {
            agent_at(to, path, &more, body);
        }
        // Broken off, the log says so, and no more.
        faults.breaks.store(true, SeqCst);
        assert_eq!(agent_at(to, path, &more, body).0, 503);
    }
}

#[test]
fn a_trial_is_served_to_this_machine_alone() {
    let everyone = TcpListener::bind("0.0.0.0:0").expect("a port");
    let port = everyone.local_addr().expect("an address").port();
    let Some((of, _)) = opened("network", port) else {
        return;
    };
    let again = Faults::none("network", port);
    let served = start::trial(everyone, "7", of, &again, &shell());
    assert!(matches!(served, Err(Error::NotThisMachine)), "{served:?}");
}

/// No more pass than so many at once and so many a second, however fast or
/// slow the machine is: `passed`, since `since`.
fn within((at_once, a_second): (u128, u128), passed: usize, since: Instant) {
    let most = at_once + since.elapsed().as_micros() * a_second / 1_000_000;
    assert!(passed as u128 <= most, "{passed} passed, of {most}");
}

/// How a flood is answered: how many of so many pass, and a refusal. **None
/// is refused only where the machine is too slow for a flood**: all of them
/// are within the rate then. Sent seven at a time: with eight of one caller
/// not answered yet, one more is refused for that, and not for the rate.
fn flood(
    times: u32,
    rate: (u128, u128),
    one: impl Fn() -> (u16, Json) + Sync,
) -> (usize, Option<Json>) {
    let (next, since) = (AtomicU32::new(0), Instant::now());
    let some = || {
        let more = || next.fetch_add(1, SeqCst) < times;
        std::iter::from_fn(|| more().then(&one)).collect::<Vec<_>>()
    };
    let all: Vec<_> = std::thread::scope(|s| {
        let all: Vec<_> = (0..7).map(|_| s.spawn(some)).collect();
        let all = all.into_iter().map(|t| t.join().expect("sent"));
        all.flatten().collect()
    });
    let passed = all.iter().filter(|(status, _)| *status != 429).count();
    within(rate, passed, since);
    let refused = all.into_iter().find(|(status, _)| *status == 429);
    (passed, refused.map(|(_, told)| told))
}

/// Every session made long enough ago to be given a new value.
fn aged(name: &str) {
    in_logins(name, "UPDATE session SET made = made - 1000");
}

/// What identity keeps is changed beside it, as time would.
fn in_logins(name: &str, change: &str) {
    let of = format!("uniti-{name}-{}", std::process::id());
    let logins = std::env::temp_dir().join(of).join("logins.sqlite");
    let older = "import sqlite3, sys\nc = sqlite3.connect(sys.argv[1], timeout=10)\n\
                 c.execute(sys.argv[2])\nc.commit()";
    let done = std::process::Command::new("python3")
        .args(["-c", older])
        .arg(logins)
        .arg(change)
        .status();
    assert!(done.expect("python3").success());
}

#[test]
fn a_new_value_of_a_session_is_given_with_a_refusal_too() {
    let Some((to, invitation)) = served("renewed") else {
        return;
    };
    let (phone, _) = joined(to, &invitation);
    let (_, asked, _) = browser(to, ("/login/ask", "{}"), None, "");
    let shown = answered(&asked, &phone.show(at(&asked, &["ask"])));
    let (_, _, session) = browser(to, ("/login/answer", &shown), None, "");
    let session = session.expect("logged in");
    aged("renewed");
    // Shown beside one that is nobody's, so that identity is asked first;
    // and the body says it is longer than it is.
    let port = to.port();
    let request = format!(
        "POST /api/page HTTP/1.1\r\nhost: localhost:{port}\r\norigin: http://localhost:{port}\r\n\
         content-type: application/json\r\ntransfer-encoding: chunked\r\nconnection: close\r\n\
         cookie: uniti_{port}=nobodys; uniti_{port}={session}\r\n\r\nnone\r\n"
    );
    let (status, head, _) = send(to, &request);
    assert_eq!(status, 400, "{head}");
    let kept = head.split_once(&format!("set-cookie: uniti_{port}="));
    let new = kept
        .and_then(|(_, v)| v.split(';').next())
        .expect("a new value");
    assert_ne!(new, session);
    assert_eq!(browser(to, ("/api/page", "{}"), Some(new), "").0, 200);
}

/// A request to act, sent whole.
fn sent(to: SocketAddr, path: &str, body: &str, cookie: &str) -> TcpStream {
    let port = to.port();
    let request = format!(
        "POST {path} HTTP/1.1\r\nhost: localhost:{port}\r\norigin: http://localhost:{port}\r\n\
         content-type: application/json\r\ncontent-length: {}\r\n{cookie}\r\n{body}",
        body.len()
    );
    let mut s = TcpStream::connect(to).expect("connected");
    s.write_all(request.as_bytes()).expect("sent");
    s
}

/// And not waited for: its sender leaves once it is judged, and before they
/// are answered. One whose sender left before the server came to it is not
/// taken: nothing is done of it, nor counted. `turns`: how often it goes
/// behind the doors, which is twice where identity is asked first whose the
/// sessions are.
fn hung_up(
    (to, faults): (SocketAddr, &Faults),
    (path, body): (&str, &str),
    cookie: &str,
    turns: u32,
) {
    let judged = faults.done.load(SeqCst) + turns;
    faults.holds.store(judged, SeqCst);
    let waits = sent(to, path, body, cookie);
    faults.until_done(judged);
    drop(waits);
    // It leaves meanwhile; and ten a second may be sent.
    std::thread::sleep(Duration::from_millis(120));
    faults.holds.store(0, SeqCst);
}

/// What is sent, under a request key of its own: the same one again would
/// only tell its first result.
fn anew(of: &str) -> String {
    static N: AtomicU32 = AtomicU32::new(0);
    let (before, key) = of.split_once(r#""request_key": ""#).expect("a key");
    let n = N.fetch_add(1, Ordering::Relaxed);
    let key = &key["8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11".len()..];
    format!(r#"{before}"request_key": "00000000-0000-4000-9000-{n:012x}{key}"#)
}

/// Sends what is rejected until recording is held back: how often it was
/// rejected, and what is told then.
fn until_held(of: &Desk, wrong: &str) -> (usize, Json) {
    let (mut rejected, since) = (0, Instant::now());
    loop {
        assert!(rejected < 200, "never held back");
        let (status, told) = of.say(RECORD, &anew(wrong));
        match (status, told.get("code").and_then(Json::as_text)) {
            (200, None) => rejected += 1,
            (429, Some("rate_limit")) => {}
            (429, Some("held_back")) => return (rejected, told),
            _ => panic!("{told:?}"),
        }
        within((10, 10), rejected, since);
        // More than ten a second, where the machine is not slow.
        std::thread::sleep(std::time::Duration::from_millis(60));
    }
}

#[test]
fn who_is_held_back_still_revokes_their_own_passkey_and_nothing_else() {
    let Some((to, invitation)) = served("held") else {
        return;
    };
    let (phone, session) = joined(to, &invitation);
    let mut sari = Desk { to, phone, session };
    let budi = sari.records(71, "Budi");
    let all = r#"{"page": {"model": "uniti-base/system/Organisation"}}"#;
    let (_, page) = sari.say("/api/page", all);
    let organisation = at(&page, &["regions", "rows", "0", "entity"]).to_owned();
    let member = format!(
        r#"{{"request_key": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c72", "entities": {{
            "organisation": [{{"id": "{organisation}"}}], "person": [{{"id": "{budi}"}}]}}}}"#
    );
    sari.say("/api/action/uniti-base/permissions/add_member", &member);
    let (_, told) = sari.confirms(&sari.to_invite(73, &budi));
    let his = Device::new(3, &sari.phone.origin);
    let budis = comes_in(to, his, at(&told, &["invitation"]), "Budi");
    let mut laptop = Device::new(4, &sari.phone.origin);
    let asked = sari.may_add();
    let made = answered(&asked, &laptop.make(at(&asked, &["ask"])));
    assert_eq!(
        at(&sari.say("/passkeys/add", &made).1, &["outcome"]),
        "added"
    );
    let two = sari.passkeys();
    // The laptop is stolen, with a session open on it.
    let stolen = sari.logs_in(&laptop).expect("the laptop logs in");
    let thief = Desk {
        to,
        phone: laptop,
        session: stolen,
    };
    let wrong = self::budi("8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c74", r#"{"number": "5"}"#);
    until_held(&thief, &wrong);
    // So that no answer below is about how many a second.
    std::thread::sleep(std::time::Duration::from_millis(1100));

    let held = (429, "held_back".to_owned());
    let refused = |of: &Desk, act: &str| {
        let (status, told) = of.confirms(act);
        assert!(told.get("wait").is_some(), "{told:?}");
        (status, at(&told, &["code"]).to_owned())
    };
    assert_eq!(sari.code(RECORD, &wrong), held);
    assert_eq!(refused(&sari, &sari.to_invite(75, &budi)), held);
    let his = sari.to_revoke(76, &budis.passkeys()[0]);
    assert_eq!(refused(&sari, &his), held, "of another");
    assert_eq!(budis.passkeys().len(), 1);
    // Nor by saying so: an answer to no question of hers.
    let none = r#"{"question": "none", "answer": "none"}"#;
    assert_eq!(sari.code("/confirm/answer", none), held);

    // Her own, and with her passkey: another's proves nothing.
    let act = sari.to_revoke(77, &two[1]);
    let asked = sari.asked(&act);
    let answer = answered(&asked, &budis.phone.show(at(&asked, &["ask"])));
    let nobody = (401, "not_recognised".to_owned());
    assert_eq!(sari.code("/confirm/answer", &answer), nobody);
    let (status, told) = sari.confirms(&act);
    let done = (status, at(&told, &["outcome"]));
    assert_eq!(done, (200, "recorded"), "{told:?}");
    assert_eq!(thief.code("/passkeys/list", "{}"), nobody);
    assert_eq!(sari.logs_in(&thief.phone), None);

    // It frees her of nothing else.
    sari.session = sari.logs_in(&sari.phone).expect("the phone stays");
    assert_eq!(sari.passkeys(), two[..1]);
    assert_eq!(sari.code(RECORD, &wrong), held);
}

#[test]
fn too_much_is_refused_and_told_how_long_to_wait() {
    let Some((to, invitation, faults)) = faulty("flood") else {
        return;
    };
    let (phone, session) = joined(to, &invitation);
    let mut sari = Desk { to, phone, session };
    let sari_is = sari.is();

    // Rejected again and again: recording is held back, reading is not. Who
    // does not wait for the answer is counted too.
    let wrong = budi("8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11", r#"{"number": "5"}"#);
    let cookie = format!("uniti_{}={}", to.port(), sari.session);
    let hers = format!("cookie: {cookie}\r\n");
    let at_it = (to, faults);
    (0..30).for_each(|_| hung_up(at_it, (RECORD, &anew(&wrong)), &hers, 1));
    // Told the first result again, nobody learns or records anything: only
    // the first of these counts.
    for n in 0..5 {
        let (_, told) = sari.say(RECORD, &wrong);
        assert_eq!(told.get("first").is_some(), n > 0, "{told:?}");
    }
    let (rejected, held) = until_held(&sari, &wrong);
    assert_eq!(rejected, 69);
    assert_eq!(at(&held, &["again"]), "after_wait");
    let wait: u64 = at(&held, &["wait"]).parse().expect("seconds");
    assert!((590..=601).contains(&wait), "{wait}");
    assert_eq!(sari.is(), sari_is);
    // Neither her session shown twice nor a new one frees her.
    let twice = format!("cookie: {cookie}; {cookie}\r\n");
    let shown = format!("{}; {cookie}", sari.session);
    for of in [("/api/page", "{}"), (RECORD, &*wrong)] {
        let before = faults.done.load(SeqCst);
        assert_eq!(browser(to, of, Some(&shown), "").0, 401);
        let turns = faults.done.load(SeqCst) - before;
        assert_eq!(turns, 2, "whose they are, and what they ask");
        hung_up(at_it, of, &twice, turns);
    }
    assert_eq!(sari.code(RECORD, &wrong), (429, "held_back".into()));
    let phone = sari.phone;
    let (_, asked, _) = browser(to, ("/login/ask", "{}"), None, "");
    let shown = answered(&asked, &phone.show(at(&asked, &["ask"])));
    let (_, _, session) = browser(to, ("/login/answer", &shown), None, "");
    let session = session.expect("logged in again");
    sari = Desk { to, phone, session };
    assert_eq!(sari.code(RECORD, &wrong), (429, "held_back".into()));
    // Nor two at once, one of which ends while the request is being sent.
    let body = budi(
        "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c77",
        r#"{"text": "b@nusantara.example"}"#,
    );
    let (_, asked, _) = browser(to, ("/login/ask", "{}"), None, "");
    let phone = sari.phone;
    let shown = answered(&asked, &phone.show(at(&asked, &["ask"])));
    let (_, _, other) = browser(to, ("/login/answer", &shown), None, "");
    let other = other.expect("a second session");
    sari = Desk { to, phone, ..sari };
    let port = to.port();
    let two = format!(
        "POST {RECORD} HTTP/1.1\r\nhost: localhost:{port}\r\norigin: http://localhost:{port}\r\n\
         content-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\
         cookie: uniti_{port}={}; uniti_{port}={other}\r\n\r\n{body}",
        body.len(),
        sari.session
    );
    let mut sent = TcpStream::connect(to).expect("connected");
    let (first, last) = two.split_at(two.len() - 1);
    let asked = faults.done.load(SeqCst) + 1;
    sent.write_all(first.as_bytes()).expect("sent");
    faults.until_done(asked);
    assert_eq!(browser(to, ("/login/out", "{}"), Some(&other), "").0, 200);
    sent.write_all(last.as_bytes()).expect("sent");
    let mut told = String::new();
    sent.read_to_string(&mut told).expect("answered");
    assert!(told.starts_with("HTTP/1.1 401"), "{told}");

    // Her own requests, then those of nobody known; neither holds back the
    // other, and what is refused says when to come again.
    let sari_asks = || {
        let (status, told, _) = browser(to, ("/api/page", "nothing"), Some(&sari.session), "");
        (status, told)
    };
    let (passed, told) = flood(400, (100, 20), sari_asks);
    assert!(passed >= 60, "{passed}");
    told.iter()
        .for_each(|t| assert_eq!(at(t, &["code"]), "rate_limit"));
    let nobody = || {
        let (status, told, _) = browser(to, ("/login/out", "{}"), None, "");
        (status, told)
    };
    let (passed, told) = flood(1200, (300, 50), nobody);
    assert!(passed >= 200, "{passed}");
    told.iter().for_each(|t| assert_eq!(at(t, &["wait"]), "1"));
    let get = format!("GET /login HTTP/1.1\r\nhost: localhost:{}\r\n", to.port());
    let (status, head, _) = send(to, &format!("{get}connection: close\r\n\r\n"));
    assert!(status == 200 || head.contains("retry-after: 1"), "{head}");
    // What is refused before any door is counted too.
    let evil = "GET /health HTTP/1.1\r\nhost: evil.example\r\nconnection: close\r\n\r\n";
    let evil = || {
        let (status, _, _) = send(to, evil);
        assert!([401, 429].contains(&status), "{status}");
        (status, Json::YesNo(true))
    };
    let (passed, _) = flood(1200, (300, 50), evil);
    assert!(passed > 0);
}

/// The next guess is slowed, so many seconds from the last, which was sent
/// after `last`: how many. On a busy machine that wait may be over already;
/// what is judged then fails, and is waited for twice as long.
fn slowed(mut last: Instant, mut wait: u64, guess: impl Fn() -> (u16, String)) -> u64 {
    loop {
        let sent = Instant::now();
        let told = guess();
        if told == (429, "slowed".into()) {
            return wait;
        }
        assert!(last.elapsed().as_secs() >= wait, "{told:?} within {wait} s");
        (last, wait) = (sent, 2 * wait);
    }
}

#[test]
fn guessing_is_slowed_where_it_comes_from_and_never_locked() {
    let Some((to, invitation, faults)) = faulty("guess") else {
        return;
    };
    let body = r#"{"invitation": "guessed"}"#;
    let not_recognised = (401, "not_recognised".to_owned());
    let guess = || {
        let (status, told, _) = browser(to, ("/login/invited", body), None, "");
        (status, at(&told, &["code"]).to_owned())
    };
    // Who does not wait for the answer is counted too: they leave once it is
    // judged, and before they are answered.
    (0..5).for_each(|_| hung_up((to, faults), ("/login/invited", body), "", 1));
    (0..4).for_each(|_| assert_eq!(guess(), not_recognised));
    let tenth = Instant::now();
    assert_eq!(guess(), not_recognised);
    let wait = slowed(tenth, 1, guess);
    // After the wait, whoever holds the right one comes in.
    std::thread::sleep(Duration::from_secs(wait) + Duration::from_millis(100));
    let (phone, session) = joined(to, &invitation);
    let sari = Desk { to, phone, session };
    assert!(!sari.is().is_empty());
    // Being logged in is no way to guess on, nor to log in anew for it.
    let guess = || sari.code("/login/invited", body);
    let again = Instant::now();
    assert_eq!(guess(), not_recognised);
    slowed(again, 2 * wait, guess);
    // Who is logged in there goes on, with their passkey too.
    let shown = sari.code(
        "/passkeys/shown",
        r#"{"question": "none", "answer": "none"}"#,
    );
    assert_ne!(shown.1, "slowed");
    assert!(!sari.is().is_empty());
}

#[test]
fn who_is_slow_or_sends_too_much_gives_the_place_back() {
    let Some((to, invitation)) = served("slow") else {
        return;
    };
    // One who is logged in may send much, in their first request too.
    let (phone, session) = joined(to, &invitation);
    let sari = Desk { to, phone, session };
    let long = format!(r#"{{"text": "{}"}}"#, "x".repeat(70_000));
    let (_, told) = sari.say(RECORD, &budi("8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11", &long));
    assert_eq!(at(&told, &["outcome"]), "recorded");
    // Eight who never end what they send keep nobody there from logging in.
    let part = format!(
        "POST /login/ask HTTP/1.1\r\nhost: localhost:{0}\r\norigin: http://localhost:{0}\r\n\
         content-type: application/json\r\ncontent-length: 2\r\n\r\n{{",
        to.port()
    );
    let unended = |_| {
        let mut s = TcpStream::connect(to).expect("connected");
        s.write_all(part.as_bytes()).expect("sent");
        s
    };
    let unended: Vec<TcpStream> = (0..8).map(unended).collect();
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert_eq!(browser(to, ("/login/ask", "{}"), None, "").0, 200);
    drop(unended);

    // One who is not known sends little.
    let big = format!(r#"{{"invitation": "{}"}}"#, "x".repeat(70_000));
    let (status, told, _) = browser(to, ("/login/invited", &big), None, "");
    assert_eq!((status, at(&told, &["code"])), (413, "too_large"));

    // Of one address, a hundred connections; those beyond are closed unread,
    // and one that says nothing is closed after a while, so another comes in.
    let open = |_| TcpStream::connect(to).expect("connected");
    let mut silent: Vec<TcpStream> = (0..100).map(open).collect();
    std::thread::sleep(std::time::Duration::from_millis(300));
    let ended = |s: &mut TcpStream, seconds: u64| {
        let within = std::time::Duration::from_secs(seconds);
        s.set_read_timeout(Some(within)).expect("set");
        matches!(s.read(&mut [0; 64]), Ok(0)) || s.write_all(b"x").is_err()
    };
    assert!(ended(&mut open(0), 5));
    let since = std::time::Instant::now();
    // The first drips its head, a byte at a time.
    let _ = silent[0].write_all(b"GET /login HTTP/1.1\r\nhost: ");
    assert!(ended(&mut silent[1], 25));
    assert!(since.elapsed().as_secs() >= 13, "{:?}", since.elapsed());
    std::thread::sleep(std::time::Duration::from_millis(500));
    let (status, _, body) = send(
        to,
        "GET /health HTTP/1.1\r\nhost: localhost\r\nconnection: close\r\n\r\n",
    );
    assert_eq!((status, body.as_str()), (200, "ok 7\n"));
    assert!(ended(&mut silent[0], 5), "a head never whole");
}

/// Asked again until it is answered with 200, for ten seconds at most.
fn until_open(ask: impl Fn() -> (u16, Json)) -> Json {
    for _ in 0..100 {
        let (status, told) = ask();
        if status == 200 {
            return told;
        }
        assert_eq!((status, at(&told, &["code"])), (503, "system_error"));
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    panic!("not opened again");
}

/// F-32, F-59: nobody starts the program again. What was broken off is told
/// as not known, and sent again under its key is recorded once.
#[test]
fn what_a_fault_leaves_is_opened_again_by_itself() {
    let Some((to, invitation, faults)) = faulty("fault") else {
        return;
    };
    // A passkey made, and broken off then: kept, and never told as not.
    let mut phone = Device::new(1, &format!("http://localhost:{}", to.port()));
    let shown = format!(r#"{{"invitation": "{invitation}"}}"#);
    let (_, asked, _) = browser(to, ("/login/invited", &shown), None, "");
    let made = answered(&asked, &phone.make(at(&asked, &["ask"])));
    faults.breaks.store(true, SeqCst);
    let (status, told, _) = browser(to, ("/login/register", &made), None, "");
    assert_eq!((status, at(&told, &["code"])), (503, "recording_unknown"));
    let asked = until_open(|| {
        let (status, told, _) = browser(to, ("/login/ask", "{}"), None, "");
        (status, told)
    });
    let shown = answered(&asked, &phone.show(at(&asked, &["ask"])));
    let (status, _, session) = browser(to, ("/login/answer", &shown), None, "");
    let session = session.filter(|_| status == 200).expect("a session");

    let post = |path: &str, body: &str| {
        let (status, body, _) = browser(to, (path, body), Some(&session), "");
        (status, body)
    };
    let page = || post("/api/page", "{}");
    let budi = budi(
        "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c12",
        r#"{"text": "budi@nusantara.example"}"#,
    );
    let unknown = |(status, told): (u16, Json)| {
        assert_eq!((status, at(&told, &["code"])), (503, "recording_unknown"));
    };

    // Broken off once it was recorded, and not opened at the first try.
    faults.fails.store(1, SeqCst);
    faults.breaks.store(true, SeqCst);
    unknown(post(RECORD, &budi));
    // Until it is open, a writer is never told "not recorded".
    unknown(post(RECORD, &budi));
    assert_eq!(page().0, 503);
    until_open(page);
    assert_eq!(faults.opened.load(SeqCst), 2);
    let (status, told) = post(RECORD, &budi);
    assert_eq!((status, at(&told, &["outcome"])), (200, "first_result"));
    let people = r#"{"page": {"model": "uniti/party/Person"}}"#;
    let listed = shared::canonical::canonical(&post("/api/page", people).1);
    let listed = String::from_utf8(listed).expect("text");
    let shown = listed.matches(r#"{"text":"Budi"}"#).count();
    assert_eq!(shown, 1, "{listed}");
}

/// F-32, F-59: stuck, and the disk full, it is read all the while, and let go
/// only once there is room.
#[test]
fn a_kernel_that_is_stuck_is_opened_again_once_the_disk_has_room() {
    let Some((to, invitation, faults)) = faulty("stuck") else {
        return;
    };
    let (phone, session) = joined(to, &invitation);
    let sari = Desk { to, phone, session };
    let page = || sari.say("/api/page", "{}");
    // The longest pause is a minute; here it comes to two seconds.
    let soon = |since: Instant| since.elapsed().as_secs() < 70;
    faults.full.store(true, SeqCst);
    faults.stuck.store(true, SeqCst);
    let since = Instant::now();
    while faults.rooms.load(SeqCst) == 0 {
        assert!(soon(since), "never tried again");
        assert_eq!(page().0, 200);
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(page().0, 200, "it was tried, and is still read");
    assert_eq!(faults.opened.load(SeqCst), 0);
    faults.full.store(false, SeqCst);
    let since = Instant::now();
    while faults.opened.load(SeqCst) == 0 {
        assert!(soon(since), "not opened again, with nobody asking");
        std::thread::sleep(Duration::from_millis(100));
    }
    until_open(page);
}
