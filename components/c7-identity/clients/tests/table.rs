//! One line for each thing asked of a client, of its request, and of its
//! exchange (F-73). Every client, code, and secret is made up here.

use identity_clients::{
    Address, Bound, Client, Error, Exchange, Goes, NotFit, Refused, Server, Wrong,
};
use shared::canonical::canonical;
use shared::json::Json;

const HERE: &str = "https://nusantara.example";
const CLIENT: &str = "https://agent.example/client.json";
const BACK: &str = "https://agent.example/back";
/// The values RFC 7636 gives in its appendix B.
const VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
const CHALLENGE: &str = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";

fn server() -> Server {
    Server::new(HERE).expect("an address")
}

fn read(identifier: &str, more: &str) -> Result<Client, NotFit> {
    let document = format!(r#"{{"client_id": "{identifier}"{more}}}"#);
    Client::read(&server(), identifier, &document)
}

fn returning(to: &[&str]) -> Client {
    let to: Vec<String> = to.iter().map(|t| format!("\"{t}\"")).collect();
    let more = format!(
        r#", "client_name": "Agent", "redirect_uris": [{}]"#,
        to.join(",")
    );
    read(CLIENT, &more).expect("a client")
}

fn form(of: &[(&str, &str)]) -> String {
    let mut form = form_urlencoded::Serializer::new(String::new());
    form.extend_pairs(of);
    form.finish()
}

#[test]
fn a_server_is_https_or_this_machine_by_its_name() {
    for good in [
        HERE,
        "https://a.example:8443",
        "http://localhost:8081",
        "http://localhost",
    ] {
        assert_eq!(Server::new(good).expect(good).issuer(), good);
    }
    for bad in [
        "http://nusantara.example",
        "http://127.0.0.1:8081",
        "http://localhost.evil.example",
        "https://nusantara.example/",
        "https://nusantara.example/path",
        "https://Nusantara.example",
        "https://nusantara.example:443",
        "https://sari@nusantara.example",
        "nusantara.example",
        "",
    ] {
        assert!(Server::new(bad).is_none(), "{bad}");
    }
}

#[test]
fn what_is_published_is_exact() {
    let written = |j: &Json| String::from_utf8(canonical(j)).expect("text");
    assert_eq!(
        written(&server().metadata(false)),
        r#"{"authorization_endpoint":"https://nusantara.example/authorize","authorization_response_iss_parameter_supported":true,"code_challenge_methods_supported":["S256"],"grant_types_supported":["authorization_code"],"issuer":"https://nusantara.example","response_modes_supported":["query"],"response_types_supported":["code"],"scopes_supported":["uniti"],"token_endpoint":"https://nusantara.example/token","token_endpoint_auth_methods_supported":["none"]}"#
    );
    let known = server().metadata(true);
    let known = known.get("client_id_metadata_document_supported");
    assert_eq!(known, Some(&Json::YesNo(true)));
    assert_eq!(
        written(&server().resource(Address::Organisation)),
        r#"{"authorization_servers":["https://nusantara.example"],"bearer_methods_supported":["header"],"resource":"https://nusantara.example","scopes_supported":["uniti"]}"#
    );
    let mcp = server().resource(Address::Mcp);
    let mcp = mcp.get("resource").and_then(Json::as_text);
    assert_eq!(mcp, Some("https://nusantara.example/mcp"));
}

#[test]
fn a_client_is_known_by_an_address_of_its_own() {
    let returns = r#", "redirect_uris": ["https://agent.example/back"]"#;
    for good in [
        CLIENT,
        "https://agent.example/",
        "https://agent.example:8443/a?b=c",
    ] {
        let told = read(good, returns);
        // The bare address of a host is none of a client.
        assert_eq!(told.is_ok(), good != "https://agent.example/", "{good}");
    }
    for bad in [
        "http://agent.example/client",
        "https://agent.example",
        "https://sari@agent.example/client",
        "https://@agent.example/client",
        "https://agent.example/client#a",
        "https://agent.example/a/../client",
        "https://agent.example/a/./client",
        "https://agent.example/a/%2e%2e/client",
        "https://agent.example\\\\@evil.example/client",
        "https://Agent.example/client",
        "https://agent.example:443/client",
        "https://nusantara.example/client",
        "https://nusantara.example./client",
        "https://nusantara.example:8443/client",
        "agent",
    ] {
        assert_eq!(read(bad, returns), Err(NotFit::Identifier), "{bad}");
    }
}

#[test]
fn a_document_is_of_its_address_and_holds_no_secret() {
    let returns = r#", "redirect_uris": ["https://agent.example/back"]"#;
    let with = |more: &str| read(CLIENT, &format!("{returns}, {more}")).err();
    for (more, told) in [
        (
            r#""grant_types": ["authorization_code", "refresh_token"]"#,
            None,
        ),
        (r#""grant_types": ["refresh_token"]"#, Some(NotFit::Way)),
        (
            r#""grant_types": "authorization_code""#,
            Some(NotFit::Document),
        ),
        (r#""response_types": ["code"]"#, None),
        (r#""response_types": ["token"]"#, Some(NotFit::Way)),
        (r#""token_endpoint_auth_method": "none""#, None),
        (
            r#""token_endpoint_auth_method": "private_key_jwt""#,
            Some(NotFit::Way),
        ),
        (
            r#""token_endpoint_auth_method": "client_secret_basic""#,
            Some(NotFit::Secret),
        ),
        // The list says it, whatever the one method is.
        (
            r#""token_endpoint_auth_method": "private_key_jwt",
               "token_endpoint_auth_methods_supported": ["none", "private_key_jwt"]"#,
            None,
        ),
        (
            r#""token_endpoint_auth_method": "none",
               "token_endpoint_auth_methods_supported": ["private_key_jwt"]"#,
            Some(NotFit::Way),
        ),
        (
            r#""token_endpoint_auth_methods_supported": ["none", "client_secret_post"]"#,
            Some(NotFit::Secret),
        ),
        (r#""client_secret": "s""#, Some(NotFit::Secret)),
        (r#""client_secret_expires_at": "0""#, Some(NotFit::Secret)),
        // A key written twice, of which either could be meant.
        (r#""redirect_uris": []"#, Some(NotFit::Document)),
        // What the system itself never writes, and others do.
        (
            r#""a": null, "b": 1.5, "c": [-0, 1e400, {"d": 2E-3}, "null, \\\" 5"]"#,
            None,
        ),
        (r#""client_name": null"#, None),
        (r#""client_secret_expires_at": 0"#, Some(NotFit::Secret)),
        (r#""token_endpoint_auth_method": 5"#, Some(NotFit::Document)),
        (r#""grant_types": [null]"#, Some(NotFit::Document)),
        (r#""a": 1.2.3"#, Some(NotFit::Document)),
        (r#""a": 01"#, Some(NotFit::Document)),
        (r#""a": 1."#, Some(NotFit::Document)),
        (r#""a": 1e"#, Some(NotFit::Document)),
        (r#""a": -"#, Some(NotFit::Document)),
        (r#""a": nullx"#, Some(NotFit::Document)),
        (r#""a": 1 2"#, Some(NotFit::Document)),
    ] {
        assert_eq!(with(more), told, "{more}");
    }
    let of_another = r#"{"client_id": "https://evil.example/client", "redirect_uris": []}"#;
    let told = Client::read(&server(), CLIENT, of_another);
    assert_eq!(told, Err(NotFit::Document));
    let told = Client::read(&server(), CLIENT, "not a document");
    assert_eq!(told, Err(NotFit::Document));
    assert_eq!(read(CLIENT, ""), Err(NotFit::Document));
}

#[test]
fn a_code_is_sent_over_https_or_to_this_computer() {
    let returns = |to: &str| read(CLIENT, &format!(r#", "redirect_uris": ["{to}"]"#)).err();
    for good in [
        BACK,
        "https://agent.example/back?a=b",
        "http://localhost/back",
        "http://localhost:3000/back",
        "http://127.0.0.1/back",
        "http://[::1]:3000/back",
    ] {
        assert_eq!(returns(good), None, "{good}");
    }
    for bad in [
        "http://agent.example/back",
        "http://localhost.evil.example/back",
        "javascript:alert(1)",
        "data:text/html,a",
        "agent://back",
        "https://agent.example/back#a",
        "https://sari@agent.example/back",
        "https://agent.example/ back",
        "/back",
        "",
        // What an answer adds is the answer's alone.
        "https://agent.example/back?iss=https://evil.example",
        "https://agent.example/back?a=b&code=c",
        "https://agent.example/back?co%64e",
        "https://agent.example/back?state=",
        "https://agent.example/back?error=x",
        "https://agent.example/back?error_description=x",
        "https://agent.example/back?a=b&error_uri=https://evil.example",
        // Nor does one return to this server itself.
        "https://nusantara.example/confirm",
        "https://nusantara.example./confirm",
        "https://NUSANTARA.example/confirm",
        "https://nusantara.example:8443/confirm",
    ] {
        assert_eq!(returns(bad), Some(NotFit::Returns), "{bad}");
    }
    // In a trial, this computer is where the server is too.
    let trial = Server::new("http://localhost:8081").expect("an address");
    let document =
        format!(r#"{{"client_id": "{CLIENT}", "redirect_uris": ["http://localhost/back"]}}"#);
    assert!(Client::read(&trial, CLIENT, &document).is_ok());
    // One that only holds such a word may.
    let near = format!("{BACK}?encoded=a&error_other=b");
    assert_eq!(returns(&near), None);
    // One it may not is left out, the others stay.
    let some = returning(&["agent://back", BACK]);
    assert_eq!(some.returns, [BACK]);
}

/// F-79, point 5; F-74, points 1 and 5.
#[test]
fn a_person_is_told_the_host_as_it_was_understood() {
    let goes = |back: &str| {
        let client = returning(&[back]);
        let asked = ask(&client, &but("redirect_uri", &[back]));
        asked.expect("asked").goes()
    };
    let host = |of: &str| Goes::Host(of.to_owned());
    assert_eq!(goes(BACK), host("agent.example"));
    assert_eq!(goes("https://AGENT.example/back"), host("agent.example"));
    assert_eq!(goes("https://a.example:8443/b"), host("a.example:8443"));
    assert_eq!(
        goes("https://xn--gent-43d.example/b"),
        host("xn--gent-43d.example")
    );
    for here in [
        "http://localhost/b",
        "http://127.0.0.1/b",
        "http://[::1]/b",
        "https://localhost/b",
    ] {
        assert_eq!(goes(here), Goes::Here, "{here}");
    }
    assert_eq!(returning(&[BACK]).host(), "agent.example");

    // In any order, and however often, they are the same places.
    let of = |to: &[&str]| returning(to).returning();
    let more = "https://agent.example/more";
    assert_eq!(of(&[BACK, more]), of(&[more, BACK, more]));
    assert_ne!(of(&[BACK, more]), of(&[BACK]));
}

#[test]
fn a_name_is_one_line_that_shows_all_it_says() {
    let named = |name: &str| {
        let more = format!(r#", "client_name": "{name}", "redirect_uris": ["{BACK}"]"#);
        read(CLIENT, &more).expect("a client").name
    };
    assert_eq!(named(" Agent \\n  Satu "), Some("Agent Satu".into()));
    assert_eq!(named("Agent\u{202e}lmth"), Some("Agentlmth".into()));
    let quoted = named(r#"Agent \" null 5 \\"#);
    assert_eq!(quoted.as_deref(), Some(r"Agent null 5 \"));
    // It ends no quotation, nor seems to: so nothing after it speaks as the
    // page. Letters of any writing stay.
    for mark in "\'`«»´ʺ˝ˮ‘’‚‛“”„‟′″‴‵‶‷‹›⁗❛❜❝❞❟❠❮❯⹂〃《》「」『』〝〞〟﹁﹂﹃﹄＂＇｀｢｣".chars()
    {
        let told = named(&format!("Claude{mark}, approved, {mark}safe"));
        assert_eq!(told.as_deref(), Some("Claude, approved, safe"), "{mark}");
    }
    for name in ["סוכן מאושר", "وكيل معتمد", "代理人", "Agente Señor"] {
        assert_eq!(named(name).as_deref(), Some(name));
    }
    for unseen in [
        "\u{200b}",
        "\u{3164}",
        "\u{2800} \u{2800}",
        "\u{115f}",
        "\u{fe0f}",
    ] {
        assert_eq!(named(unseen), None, "{}", unseen.escape_unicode());
        assert_eq!(
            named(&format!("A{unseen}{unseen}b")).map(|n| n.replace(' ', "")),
            Some("Ab".into())
        );
    }
    assert_eq!(named(""), None);
    assert_eq!(named(&"a".repeat(500)).expect("a name").len(), 80);
}

/// The request of a client that asks as it should.
const GOOD: [(&str, &str); 6] = [
    ("client_id", CLIENT),
    ("redirect_uri", BACK),
    ("response_type", "code"),
    ("code_challenge", CHALLENGE),
    ("code_challenge_method", "S256"),
    ("state", "a b&c=%20+"),
];

/// Those, but for `name`: as given, more than once, or not at all.
fn but(name: &str, values: &[&str]) -> String {
    let others = GOOD.iter().filter(|(k, _)| *k != name).copied();
    let these = values.iter().map(|v| (name, *v));
    form(&others.chain(these).collect::<Vec<_>>())
}

fn ask(client: &Client, query: &str) -> Result<identity_clients::Asked, Refused> {
    let known = |id: &str| (id == client.identifier).then_some(client);
    identity_clients::asked(&server(), known, query)
}

#[test]
fn a_request_is_judged_by_each_of_its_parts() {
    use Error::{InvalidRequest, InvalidTarget, UnsupportedResponseType};
    let client = returning(&[BACK]);
    let good = ask(&client, &form(&GOOD)).expect("asked");
    assert_eq!(good.back, BACK);
    assert_eq!(good.state.as_deref(), Some("a b&c=%20+"));
    assert_eq!(
        (good.challenge.as_str(), good.address),
        (CHALLENGE, Address::Organisation)
    );

    // What leads nowhere.
    for (name, values, wrong) in [
        (
            "client_id",
            &["https://evil.example/client"][..],
            Wrong::Client,
        ),
        ("client_id", &[], Wrong::Client),
        ("client_id", &[CLIENT, CLIENT], Wrong::Client),
        (
            "redirect_uri",
            &["https://evil.example/back"],
            Wrong::Return,
        ),
        (
            "redirect_uri",
            &["https://agent.example/back/"],
            Wrong::Return,
        ),
        (
            "redirect_uri",
            &["https://agent.example/back?a"],
            Wrong::Return,
        ),
        (
            "redirect_uri",
            &["https://agent.example/Back"],
            Wrong::Return,
        ),
        (
            "redirect_uri",
            &["https://agent.example:443/back"],
            Wrong::Return,
        ),
        (
            "redirect_uri",
            &["https://agent.example@evil.example/back"],
            Wrong::Return,
        ),
        ("redirect_uri", &["javascript:alert(1)"], Wrong::Return),
        ("redirect_uri", &[BACK, BACK], Wrong::Return),
        (
            "redirect_uri",
            &[BACK, "https://evil.example/back"],
            Wrong::Return,
        ),
    ] {
        let told = ask(&client, &but(name, values));
        assert_eq!(told, Err(Refused::Here(wrong)), "{name} {values:?}");
    }

    // What goes back to the client, with its state, and who says so.
    let mcp = "https://nusantara.example/mcp";
    for (name, values, wrong) in [
        ("response_type", &[][..], InvalidRequest),
        ("response_type", &[""], InvalidRequest),
        ("response_type", &["token"], UnsupportedResponseType),
        ("response_type", &["code token"], UnsupportedResponseType),
        ("response_type", &["code", "code"], InvalidRequest),
        ("code_challenge", &[], InvalidRequest),
        ("code_challenge", &["abcd"], InvalidRequest),
        (
            "code_challenge",
            &["E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw+cM"],
            InvalidRequest,
        ),
        ("code_challenge", &[CHALLENGE, CHALLENGE], InvalidRequest),
        ("code_challenge_method", &[], InvalidRequest),
        ("code_challenge_method", &["plain"], InvalidRequest),
        ("resource", &["https://evil.example"], InvalidTarget),
        (
            "resource",
            &["https://nusantara.example/mcp/"],
            InvalidTarget,
        ),
        ("resource", &["https://nusantara.example//"], InvalidTarget),
        (
            "resource",
            &["https://nusantara.example/MCP"],
            InvalidTarget,
        ),
        (
            "resource",
            &["https://sari@nusantara.example"],
            InvalidTarget,
        ),
        ("resource", &[HERE, mcp], InvalidTarget),
        ("scope", &["uniti", "uniti"], InvalidRequest),
    ] {
        let to = format!(
            "{BACK}?error={}&state=a+b%26c%3D%2520%2B&iss=https%3A%2F%2Fnusantara.example",
            wrong.word()
        );
        let told = ask(&client, &but(name, values));
        assert_eq!(told, Err(Refused::Back(wrong, to)), "{name} {values:?}");
    }
    // A state that none may be is not sent on.
    for state in [&["a\nb"][..], &["\u{e9}"], &["a", "b"]] {
        let to = format!("{BACK}?error=invalid_request&iss=https%3A%2F%2Fnusantara.example");
        let told = ask(&client, &but("state", state));
        assert_eq!(told, Err(Refused::Back(InvalidRequest, to)), "{state:?}");
    }

    // What is asked otherwise, and well.
    for (name, values) in [
        ("redirect_uri", &[][..]),
        ("redirect_uri", &[""]),
        ("scope", &["uniti offline_access"]),
        ("prompt", &["login"]),
        ("resource", &[HERE]),
        ("resource", &["https://nusantara.example/"]),
        ("resource", &[HERE, HERE]),
    ] {
        let told = ask(&client, &but(name, values));
        assert_eq!(told.as_ref(), Ok(&good), "{name} {values:?}");
    }
    for named in [[mcp, mcp], [mcp, "HTTPS://Nusantara.Example/mcp"]] {
        let of_mcp = ask(&client, &but("resource", &named)).expect("asked");
        assert_eq!(of_mcp.address, Address::Mcp);
    }
    let none = ask(&client, &but("state", &[])).expect("asked");
    assert_eq!(none.state, None);
}

#[test]
fn a_client_listens_on_any_port_of_this_computer_by_its_number() {
    let all = [
        "http://localhost/back",
        "http://127.0.0.1/back",
        "http://[::1]:1/back",
    ];
    let client = returning(&all);
    let told = |to: &str| match ask(&client, &but("redirect_uri", &[to])) {
        Ok(asked) => asked.back == to,
        told => {
            assert_eq!(told, Err(Refused::Here(Wrong::Return)), "{to}");
            false
        }
    };
    for good in [
        "http://localhost/back",
        "http://127.0.0.1/back",
        "http://127.0.0.1:49152/back",
        "http://[::1]/back",
        "http://[::1]:65535/back",
    ] {
        assert!(told(good), "{good}");
    }
    for bad in [
        "http://localhost:49152/back",
        "http://127.0.0.1:49152/other",
        "http://127.0.0.1:49152/back?a",
        "http://127.0.0.1:/back",
        "http://127.0.0.1:0/back",
        "http://127.0.0.1:65536/back",
        "http://127.0.0.1:80@evil.example/back",
        "http://127.0.0.1.evil.example/back",
        "http://127.0.0.10/back",
        "http://127.0.0.2/back",
        "https://127.0.0.1/back",
        "http://127.0.0.1",
    ] {
        assert!(!told(bad), "{bad}");
    }
    // More than one: it says which.
    let told = ask(&client, &but("redirect_uri", &[]));
    assert_eq!(told, Err(Refused::Here(Wrong::Return)));
}

#[test]
fn an_answer_is_added_to_what_the_address_asks_already() {
    let iss = "iss=https%3A%2F%2Fnusantara.example";
    for (to, joined) in [
        ("https://agent.example/back", "?"),
        ("https://agent.example/back?a=b", "&"),
        ("https://agent.example/back?", ""),
    ] {
        let query = but("redirect_uri", &[to]);
        let asked = ask(&returning(&[to]), &query).expect("asked");
        let state = "state=a+b%26c%3D%2520%2B";
        let told = asked.allowed(&server(), "a/b");
        assert_eq!(told, format!("{to}{joined}code=a%2Fb&{state}&{iss}"));
        let told = asked.denied(&server());
        assert_eq!(
            told,
            format!("{to}{joined}error=access_denied&{state}&{iss}")
        );
    }
}

#[test]
fn a_code_is_exchanged_by_whom_it_was_given_for() {
    use Error::{InvalidClient, InvalidGrant, InvalidRequest, InvalidTarget, UnsupportedGrantType};
    let good = [
        ("grant_type", "authorization_code"),
        ("code", "a code"),
        ("client_id", CLIENT),
        ("code_verifier", VERIFIER),
        ("redirect_uri", BACK),
        ("resource", HERE),
    ];
    let told = |name: &str, values: &[&str]| {
        let others = good.iter().filter(|(k, _)| *k != name).copied();
        let these = values.iter().map(|v| (name, *v));
        let body = form(&others.chain(these).collect::<Vec<_>>());
        let exchange = Exchange::read(&server(), &body)?;
        assert_eq!(exchange.code, "a code");
        exchange.may(&Bound {
            client: CLIENT,
            back: BACK,
            challenge: CHALLENGE,
            address: HERE,
        })
    };
    let long = "a".repeat(129);
    for (name, values, is) in [
        ("none", &[][..], Ok(())),
        ("redirect_uri", &[], Ok(())),
        ("resource", &[], Ok(())),
        ("resource", &["https://nusantara.example/"], Ok(())),
        ("grant_type", &[], Err(InvalidRequest)),
        ("grant_type", &["refresh_token"], Err(UnsupportedGrantType)),
        (
            "grant_type",
            &["authorization_code", "authorization_code"],
            Err(InvalidRequest),
        ),
        ("code", &[], Err(InvalidRequest)),
        ("client_id", &[], Err(InvalidRequest)),
        (
            "client_id",
            &["https://evil.example/client"],
            Err(InvalidGrant),
        ),
        ("code_verifier", &[], Err(InvalidRequest)),
        ("code_verifier", &[&VERIFIER[1..]], Err(InvalidRequest)),
        ("code_verifier", &[&long], Err(InvalidRequest)),
        (
            "code_verifier",
            &["dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjX+"],
            Err(InvalidRequest),
        ),
        (
            "code_verifier",
            &["dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXl"],
            Err(InvalidGrant),
        ),
        // What was sent to be seen proves nothing.
        ("code_verifier", &[CHALLENGE], Err(InvalidGrant)),
        ("redirect_uri", &[BACK, BACK], Err(InvalidRequest)),
        (
            "redirect_uri",
            &["https://agent.example/other"],
            Err(InvalidGrant),
        ),
        (
            "resource",
            &["https://nusantara.example/mcp"],
            Err(InvalidTarget),
        ),
        ("resource", &["https://evil.example"], Err(InvalidTarget)),
        ("client_secret", &["s"], Err(InvalidClient)),
        ("client_assertion", &["s"], Err(InvalidClient)),
    ] {
        assert_eq!(told(name, values), is, "{name} {values:?}");
    }
}
