//! **The doors in, over the network** (slice 2 of stage 1, B-6): a trial
//! organisation is served on this machine; Sari records Budi by a request,
//! and reads him on a page; what may not come in is refused, and what may
//! not be told is not.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::Path;

use doors_in::{Error, Opened, Shell, Trial, start};
use kernel::door_9;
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

fn opened(name: &str, kind: door_9::Kind) -> Option<Opened> {
    let documents = documents()?;
    let at = std::env::temp_dir().join(format!("uniti-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let graph = model_store::start::open(&at.join("models")).expect("a store");
    let graph: &'static _ = Box::leak(Box::new(graph));
    let all: Vec<&str> = documents.iter().map(String::as_str).collect();
    module_lifecycle::start::bring_in(graph, &all).expect("stored");
    let kernel = door_9::birth(&at.join("kernel"), kind, "+00:00").expect("a kernel");
    let releases = read_gate::start::releases(&kernel).expect("the record of releases");
    Some(Opened {
        kernel,
        graph,
        sets: module_lifecycle::start::sets(graph),
        clock: reactions_and_clock::start::clock(),
        releases,
    })
}

fn nusantara() -> Trial {
    Trial {
        organisation: "PT Nusantara Sejahtera".into(),
        time_zone: "+07:00".into(),
        founder: "Sari Wulandari".into(),
        email: Some("sari@nusantara.example".into()),
        application: "demo/trial@v1".into(),
        shell: Shell {
            page: b"<!doctype html>".into(),
            script: b"0".into(),
            style: b"a{}".into(),
            icon: b"<svg/>".into(),
        },
    }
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

fn post(to: SocketAddr, path: &str, body: &str) -> (u16, Json) {
    let request = format!(
        "POST {path} HTTP/1.1\r\nhost: localhost:{}\r\ncontent-type: application/json\r\n\
         content-length: {}\r\nconnection: close\r\n\r\n{body}",
        to.port(),
        body.len()
    );
    let (status, _, body) = send(to, &request);
    (
        status,
        shared::json::read(&body).expect("the system's JSON"),
    )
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
    let Some(opened) = opened("served", door_9::Kind::Test) else {
        return;
    };
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
    let to = listener.local_addr().expect("an address");
    std::thread::spawn(move || {
        start::trial(listener, "7", opened, &nusantara()).expect("served");
    });

    let get = |path: &str, host: &str| {
        let head = format!("GET {path} HTTP/1.1\r\nhost: {host}\r\nconnection: close\r\n\r\n");
        send(to, &head)
    };
    let (status, head, body) = get("/health", "localhost");
    assert_eq!((status, body.as_str()), (200, "ok 7\n"));
    assert!(head.contains("content-security-policy: default-src 'none'"));

    // The shell's files, and the page a person begins at.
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
    assert_eq!((status, at(&page, &begins)), (200, "uniti/party/Person"));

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
    let (status, page) = post(to, "/api/page", &his);
    assert_eq!(
        (status, at(&page, &["regions", "entity"])),
        (200, id.as_str())
    );
    let written = String::from_utf8(shared::canonical::canonical(&page)).expect("text");
    assert!(written.contains("\"Budi\""), "{written}");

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
    let unknown = budi(other, email).replace("email", "e_mail");
    let (_, answer) = post(to, RECORD, &unknown);
    assert_eq!(at(&answer, &["reasons", "0", "part", "name"]), "e_mail");

    // An act of identity has no door, and no form (F-26).
    let invite = r#"{"request_key": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c13"}"#;
    let (status, answer) = post(to, "/api/action/uniti-base/system/invite", invite);
    assert_eq!((status, at(&answer, &["code"])), (400, "not_readable"));
    let form = r#"{"page": {"model": "uniti-base/system/invite"}}"#;
    let (status, answer) = post(to, "/api/page", form);
    assert_eq!((status, at(&answer, &["code"])), (400, "not_readable"));

    // No such person, and no such page: one answer.
    let nobody = his.replace(&id, "00000000-0000-4000-8000-000000000001");
    let none = post(to, "/api/page", &nobody);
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
fn a_trial_is_served_to_this_machine_and_in_a_test_kernel_alone() {
    let Some(of) = opened("network", door_9::Kind::Test) else {
        return;
    };
    let everyone = TcpListener::bind("0.0.0.0:0").expect("a port");
    let served = start::trial(everyone, "7", of, &nusantara());
    assert!(matches!(served, Err(Error::NotThisMachine)), "{served:?}");

    let of = opened("main", door_9::Kind::Main).expect("the documents are there");
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
    let served = start::trial(listener, "7", of, &nusantara());
    assert!(matches!(served, Err(Error::NotBorn(_))), "{served:?}");
}
