//! **A stand-in for an agent, in a trial alone**: a client made up here, so
//! that a person can meet the page "allow this client" (F-74) before a real
//! one is known (F-75). It sends them there, listens on this machine for
//! where they come back, exchanges its code for a token (F-73) as any client
//! does, reads a little over MCP where agents are let in (F-84), says how it
//! went, and throws the token away. *Goes away when real agents log in.*

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::time::Duration;

use shared::json::Json;

/// Its identifier: an address nobody can have (RFC 2606). A test looks for
/// it in the program as it is released, where it must not be.
pub const CLIENT: &str = "https://stand-in.example/client";
/// It keeps nothing secret: the values RFC 7636 gives in its appendix B.
const VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
const CHALLENGE: &str = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
const STATE: &str = "stand-in";

const WAITS: Duration = Duration::from_secs(10);
/// The most read of a request, and of an answer.
const MOST: u64 = 16 * 1024;
const MOST_TOLD: u64 = 1024 * 1024;
/// What it reads, of the modules a trial holds.
const BOATS: &str = "demo_boat-hire_Boat-list";
const NAME: &str = "demo/boat-hire/boat_name";

/// The document a real client publishes at its address.
pub fn document() -> String {
    format!(
        r#"{{"client_id": "{CLIENT}", "client_name": "Stand-in agent",
            "redirect_uris": ["http://127.0.0.1/back"]}}"#
    )
}

/// Listens until the program ends; the link by which it sends a person to
/// the system, which serves at `port`.
pub fn listen(port: u16) -> std::io::Result<String> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let back = format!("http://127.0.0.1:{}/back", listener.local_addr()?.port());
    let link = format!(
        "http://localhost:{port}/authorize?response_type=code&client_id={CLIENT}\
         &redirect_uri={back}&state={STATE}&resource={}\
         &code_challenge={CHALLENGE}&code_challenge_method=S256",
        resource(port)
    );
    let again = link.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = answer(stream, (port, &back, &again));
        }
    });
    Ok(link)
}

fn answer(mut stream: TcpStream, of: (u16, &str, &str)) -> std::io::Result<()> {
    stream.set_read_timeout(Some(WAITS))?;
    stream.set_write_timeout(Some(WAITS))?;
    let mut first = Vec::new();
    let mut byte = [0];
    while !first.ends_with(b"\r\n\r\n") && (first.len() as u64) < MOST {
        if stream.read(&mut byte)? == 0 {
            break;
        }
        first.push(byte[0]);
    }
    let first = String::from_utf8_lossy(&first);
    let asks = first.strip_prefix("GET /back?");
    let (status, body) = match asks.and_then(|r| r.split(' ').next()) {
        Some(query) => ("200 OK", page(&came_back(query, of), of.2)),
        None => ("404 Not Found", String::new()),
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: text/html; charset=utf-8\r\n\
         content-length: {}\r\ncache-control: no-store\r\nreferrer-policy: no-referrer\r\n\
         content-security-policy: default-src 'none'; style-src 'unsafe-inline'\r\n\
         connection: close\r\n\r\n{body}",
        body.len()
    )
}

/// Where agents read, as a client names it: what its token is for.
fn resource(port: u16) -> String {
    format!("http%3A%2F%2Flocalhost%3A{port}%2Fmcp")
}

/// What the stand-in says: nothing of what its link was sent, but in its own
/// words.
fn came_back(query: &str, (port, back, _): (u16, &str, &str)) -> String {
    let one = |name: &str| {
        let mut all = query.split('&').filter_map(|p| p.split_once('='));
        all.find(|(k, _)| *k == name).map(|(_, v)| v)
    };
    let from = format!("http%3A%2F%2Flocalhost%3A{port}");
    if one("state") != Some(STATE) || one("iss") != Some(&from) {
        return "I did not ask for this, so I do nothing with it.".into();
    }
    if one("error") == Some("access_denied") {
        return "You did not allow me, so I have nothing, and nothing was recorded.".into();
    }
    let Some(code) = one("code") else {
        return "I was told that I asked in a wrong way.".into();
    };
    match exchanged(port, back, code) {
        Ok(Some((token, seconds))) => format!(
            "I am in: I was given a token that opens for {} hours and {} minutes. {} \
             I throw it away now.",
            seconds / 3600,
            seconds % 3600 / 60,
            reads(|tool| asked(port, &token, tool))
        ),
        Ok(None) => "My code was refused: it is used once, within a minute.".into(),
        Err(_) => "The system did not answer me.".into(),
    }
}

/// The token given for a code, and how many seconds it opens; `None`: there
/// is none.
fn exchanged(port: u16, back: &str, code: &str) -> std::io::Result<Option<(String, u64)>> {
    let form = format!(
        "grant_type=authorization_code&code={code}&client_id={CLIENT}\
         &redirect_uri={back}&code_verifier={VERIFIER}&resource={}",
        resource(port)
    );
    let kind = "content-type: application/x-www-form-urlencoded\r\n";
    let Some(told) = posted(port, ("/token", kind), &form)? else {
        return Ok(None);
    };
    let token = told.split(r#""access_token":""#).nth(1);
    let token = token.and_then(|t| t.split('"').next());
    let lives = told.split(r#""expires_in":"#).nth(1);
    let digits = lives.and_then(|l| l.split(|c: char| !c.is_ascii_digit()).next());
    let lives = digits.and_then(|d| d.parse().ok());
    Ok(token.map(str::to_owned).zip(lives))
}

/// What the system answers; `None`: it refused.
fn posted(port: u16, (path, more): (&str, &str), body: &str) -> std::io::Result<Option<String>> {
    let mut system = TcpStream::connect((Ipv4Addr::LOCALHOST, port))?;
    system.set_read_timeout(Some(WAITS))?;
    system.set_write_timeout(Some(WAITS))?;
    write!(
        system,
        "POST {path} HTTP/1.1\r\nhost: localhost:{port}\r\n{more}content-length: {}\r\n\
         connection: close\r\n\r\n{body}",
        body.len()
    )?;
    let mut told = String::new();
    system.take(MOST_TOLD).read_to_string(&mut told)?;
    let body = told.split_once("\r\n\r\n").map(|(_, body)| body.to_owned());
    Ok(body.filter(|_| told.starts_with("HTTP/1.1 200 ")))
}

/// What a tool told, over MCP; `None`: the door is closed to it.
fn asked(port: u16, token: &str, tool: &str) -> Option<Json> {
    let body = format!(
        r#"{{"jsonrpc":"2.0","id":"1","method":"tools/call","params":{{"name":"{tool}","arguments":{{}}}}}}"#
    );
    let more = format!(
        "content-type: application/json\r\nmcp-protocol-version: 2025-11-25\r\n\
         authorization: Bearer {token}\r\n"
    );
    let told = posted(port, ("/mcp", &more), &body).ok()??;
    let told = shared::json::read(&told).ok()?;
    told.get("result")?.get("structuredContent").cloned()
}

/// Its task, and the boats it finds: what an agent is told, as it is told.
fn reads(asks: impl Fn(&str) -> Option<Json>) -> String {
    let until = asks("my-task").and_then(|told| {
        let at = told.get("ends")?.get("at")?.as_text()?;
        Some(at.to_owned())
    });
    let Some(until) = until else {
        return "The door where agents read is closed here, so I read nothing.".into();
    };
    let told = asks(BOATS);
    let named = |boat: &Json| {
        let of = boat.get("properties")?.get(NAME)?.get("values")?;
        let Json::List(of) = of else { return None };
        Some(of.first()?.get("text")?.as_text()?.to_owned())
    };
    let boats = match told.as_ref().and_then(|told| told.get("entities")) {
        Some(Json::List(boats)) => boats.iter().filter_map(named).collect(),
        _ => Vec::new(),
    };
    let boats = match boats.is_empty() {
        true => "I looked for boats and found none.".into(),
        false => format!("I found these boats: {}.", boats.join(", ")),
    };
    format!("I asked for my task: I work for you until {until}. {boats}")
}

fn page(words: &str, again: &str) -> String {
    let plain = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('"', "&quot;")
    };
    let [words, again] = [words, again].map(plain);
    format!(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>The stand-in agent</title>\
         <style>body{{font:1rem/1.5 sans-serif;max-width:27rem;margin:3rem auto;padding:0 1rem}}</style>\
         <h1>The stand-in agent</h1><p>{words}</p>\
         <p>This is no page of the system: it stands in the place of an agent's own, in a trial \
         only.</p><p><a href=\"{again}\">Send me there again</a></p>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_what_it_read_and_that_a_door_is_closed() {
        let told = |tool: &str| {
            let told = match tool {
                "my-task" => r#"{"ends": {"at": "2026-12-31T17:00:00+00:00"}}"#,
                _ => {
                    r#"{"entities": [
                        {"properties": {"demo/boat-hire/boat_name": {"values": [{"text": "Camar"}]}}},
                        {"properties": {"demo/boat-hire/boat_name": {"signal": {"code": "closed"}}}},
                        {"properties": {"demo/boat-hire/boat_name": {"values": [{"text": "<b>"}]}}}]}"#
                }
            };
            shared::json::read(told).ok()
        };
        let said = reads(told);
        assert!(said.contains("until 2026-12-31T17:00:00+00:00"), "{said}");
        assert!(said.contains("I found these boats: Camar, <b>."), "{said}");
        // What another wrote is shown as it is written, and does nothing.
        assert!(page(&said, "").contains("Camar, &lt;b>."));
        assert!(reads(|_| None).contains("closed here"));
    }

    #[test]
    fn what_it_did_not_ask_for_it_leaves_alone() {
        let of = (8081, "http://127.0.0.1:1/back", "");
        let from = "iss=http%3A%2F%2Flocalhost%3A8081";
        for query in [
            "code=a".to_owned(),
            format!("code=a&state=other&{from}"),
            "code=a&state=stand-in&iss=https%3A%2F%2Fevil.example".to_owned(),
        ] {
            assert!(
                came_back(&query, of).starts_with("I did not ask"),
                "{query}"
            );
        }
        let denied = format!("error=access_denied&state=stand-in&{from}");
        assert!(came_back(&denied, of).starts_with("You did not allow"));
        let evil = format!("error=<b>&state=stand-in&{from}");
        assert!(!came_back(&evil, of).contains('<'));
    }
}
