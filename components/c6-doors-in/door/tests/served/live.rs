//! **An organisation at its own address** (B-14), behind a proxy on its
//! machine that ends HTTPS: what the proxy sends is written here by hand. And
//! **one whose membership has ended comes in no more** (B-25).

use super::*;

const HOST: &str = "uniti.example";

/// Served as the program serves it; where, and the founder's invitation.
fn live(name: &str) -> Option<(SocketAddr, String)> {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
    let to = listener.local_addr().expect("an address");
    let address = format!("https://{HOST}");
    let (opened, invitation, _) = founded_at(documents()?, name, &address);
    let faults: &'static Faults = Box::leak(Box::new(Faults::none(name, to.port())));
    let serve = move || {
        let shell = (&shell(), &*format!("https://{HOST}"));
        start::organisation(listener, "7", opened, faults, shell)
    };
    std::thread::spawn(move || serve().expect("served"));
    Some((to, invitation))
}

/// What the proxy hands on of a visitor at `from`, and what it gives back.
fn through(
    to: SocketAddr,
    from: &str,
    (path, body): (&str, &str),
    more: &str,
) -> (u16, String, Json) {
    let request = format!(
        "POST {path} HTTP/1.1\r\nhost: {HOST}\r\norigin: https://{HOST}\r\n\
         x-forwarded-for: {from}\r\nx-forwarded-proto: https\r\n{more}\
         content-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    let (status, head, body) = send(to, &request);
    (status, head, shared::json::read(&body).expect("JSON"))
}

fn get(to: SocketAddr, path: &str, host: &str) -> (u16, String, String) {
    let head = format!("GET {path} HTTP/1.1\r\nhost: {host}\r\nconnection: close\r\n\r\n");
    send(to, &head)
}

#[test]
fn an_organisation_is_reached_at_its_own_address_over_https() {
    let Some((to, invitation)) = live("live") else {
        return;
    };
    // Sari makes a passkey bound to the address, and logs in.
    let mut phone = Device::new(1, &format!("https://{HOST}"));
    let shown = format!(r#"{{"invitation": "{invitation}"}}"#);
    let (status, _, asked) = through(to, "192.0.2.7", ("/login/invited", &shown), "");
    assert_eq!(status, 200, "{asked:?}");
    let made = answered(&asked, &phone.make(at(&asked, &["ask"])));
    let (status, head, _) = through(to, "192.0.2.7", ("/login/register", &made), "");
    assert_eq!(status, 200, "{head}");
    let kept = head.lines().find_map(|l| l.strip_prefix("set-cookie: "));
    let kept = kept.expect("a session");
    assert!(
        kept.starts_with("__Host-uniti=") && kept.ends_with("; Secure"),
        "only over HTTPS, and of this host alone"
    );
    assert!(head.contains("strict-transport-security: max-age="));
    let cookie = kept.split(';').next().expect("its value");
    let session = format!("cookie: {cookie}\r\n");
    let (status, _, page) = through(to, "192.0.2.7", ("/api/page", "{}"), &session);
    let who = ["frame", "reader", "title"];
    assert_eq!((status, at(&page, &who)), (200, "Sari Wulandari"));

    // What she records says where it came from, and not that it was a trial.
    let email = r#"{"text": "budi@nusantara.example"}"#;
    let sent = budi("8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11", email);
    let (_, _, told) = through(to, "192.0.2.7", (RECORD, &sent), &session);
    assert_eq!(at(&told, &["outcome"]), "recorded");

    // Under another name nothing is told; but for the health of the build, by
    // the machine's number. A page is given at the right address.
    for host in ["localhost", "127.0.0.1:8080", "192.0.2.1", "evil.example"] {
        assert_eq!(get(to, "/api/openapi.json", host).0, 401, "{host}");
        let (status, _, body) = get(to, "/health", host);
        assert_eq!((status, body.as_str()), (200, "ok 7\n"), "{host}");
        let (status, head, _) = get(to, "/login", host);
        let there = format!("location: https://{HOST}/login\r\n");
        assert!(status == 307 && head.contains(&there), "{head}");
    }
    assert_eq!(get(to, "/login", HOST).0, 200);
    // No agent comes in, nor is told of a way, allowed, or given a token that
    // would open a later door (B-25).
    for path in ["/mcp", "/authorize/show", "/authorize/answer", "/token"] {
        let (status, _, told) = through(to, "192.0.2.7", (path, "{}"), &session);
        let told = (status, at(&told, &["message", "text"]));
        assert_eq!(told, (400, "there is no such door"), "{path}");
    }
    let known = "/.well-known/oauth-";
    for path in [
        "/authorize",
        &format!("{known}authorization-server"),
        &format!("{known}protected-resource"),
        &format!("{known}protected-resource/mcp"),
    ] {
        assert_eq!(get(to, path, HOST).0, 400, "{path}");
    }
}

#[test]
fn a_visitor_is_slowed_by_their_own_address_and_not_by_one_they_say() {
    let Some((to, _)) = live("visitors") else {
        return;
    };
    let guess = |from: &str| {
        let body = r#"{"invitation": "guessed"}"#;
        let (status, _, told) = through(to, from, ("/login/invited", body), "");
        (status, at(&told, &["code"]).to_owned())
    };
    let not_recognised = (401, "not_recognised".to_owned());
    // The proxy writes who asks last: what they write before it is not read.
    for n in 0..9 {
        let from = format!("198.51.100.{n}, 192.0.2.7");
        assert_eq!(guess(&from), not_recognised);
    }
    let tenth = Instant::now();
    assert_eq!(guess("192.0.2.7"), not_recognised);
    slowed(tenth, 1, || guess("203.0.113.1, 192.0.2.7"));
    // Nobody else waits for them.
    assert_eq!(guess("192.0.2.8"), not_recognised);
}

#[test]
fn an_address_without_https_is_none_of_an_organisation() {
    let listener = || TcpListener::bind("127.0.0.1:0").expect("a port");
    for (n, address) in ["http://localhost:8080", "https://uniti.example/"]
        .into_iter()
        .enumerate()
    {
        let name = format!("no-https-{n}");
        let Some((of, _)) = opened(&name, 8080) else {
            return;
        };
        let again = Faults::none(&name, 8080);
        let served = start::organisation(listener(), "7", of, &again, (&shell(), address));
        assert!(matches!(served, Err(Error::NotAnAddress)), "{served:?}");
    }
    let Some((of, _)) = opened("live-network", 8080) else {
        return;
    };
    let everyone = TcpListener::bind("0.0.0.0:0").expect("a port");
    let again = Faults::none("live-network", 8080);
    let served = start::organisation(everyone, "7", of, &again, (&shell(), "https://a.example"));
    assert!(matches!(served, Err(Error::NotThisMachine)), "{served:?}");
}

#[test]
fn one_whose_membership_has_ended_comes_in_no_more() {
    let Some((sari, _)) = agents::with_sari("no-member") else {
        return;
    };
    let budi = budi_too(&sari);
    let theirs = readings::Agent::of(&budi);
    assert!(theirs.has("my-task"));
    let (phone, his) = (&budi.phone, budi.is());

    let all = r#"{"page": {"model": "uniti-base/system/Organisation"}}"#;
    let (_, page) = sari.say("/api/page", all);
    let organisation = at(&page, &["regions", "rows", "0", "entity"]);
    let act = |key: u8, kind: &str| {
        let body = format!(
            r#"{{"request_key": "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c{key:02}", "entities": {{
                "organisation": [{{"id": "{organisation}"}}], "person": [{{"id": "{his}"}}]}}}}"#
        );
        let path = format!("/api/action/uniti-base/permissions/{kind}");
        let (_, told) = sari.say(&path, &body);
        assert_eq!(at(&told, &["outcome"]), "recorded", "{told:?}");
    };
    // A membership begun and ended in one second would leave nothing to end.
    std::thread::sleep(Duration::from_millis(1100));
    act(51, "end_membership");

    // At the next request, whatever it asks; and for good.
    let nobody = (401, "not_recognised".to_owned());
    assert_eq!(budi.code("/passkeys/list", "{}"), nobody);
    assert_eq!(budi.code("/api/page", "{}"), nobody);
    let (status, told) = theirs.sends("my-task", "{}");
    assert_eq!(status, 401, "{told}");
    // His passkey is good, and lets him in no more.
    assert_eq!(budi.logs_in(phone), None);
    // Nobody else is touched; a member again, he comes in, by logging in.
    assert!(!sari.is().is_empty());
    std::thread::sleep(Duration::from_millis(1100));
    act(52, "add_member");
    assert_eq!(budi.code("/api/page", "{}"), nobody);
    assert!(budi.logs_in(phone).is_some());
}
