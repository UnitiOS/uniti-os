//! **A stand-in for an agent, in a trial alone**: a client made up here, so
//! that a person can meet the page "allow this client" (F-74) before a real
//! one is known (F-75). It sends them there, listens on this machine for
//! where they come back, exchanges its code for a token (F-73) as any client
//! does, and says how it went. Where agents are let in (F-84), it reads a
//! little over MCP, proposes a boat (F-62), hands on the link to where the
//! person approves it, and reads again when they come back; its token it keeps
//! in memory alone. *Goes away when real agents log in.*

use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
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
/// What it reads and proposes, of the modules a trial holds.
const BOATS: &str = "demo_boat-hire_Boat-list";
const NAME: &str = "demo/boat-hire/boat_name";
const RECORD: &str = "demo_boat-hire_record_boat";
const PROPOSED: &str = "Cucut";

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
        // The token of who came last, while agents are let in.
        let mut held = None;
        for stream in listener.incoming().flatten() {
            let _ = answer(stream, (port, &back, &again), &mut held);
        }
    });
    Ok(link)
}

/// What it says, and where one goes from there: to approve what it proposed,
/// or back to it, to read again.
#[derive(Default)]
struct Said {
    words: String,
    approve: Option<String>,
    reads: bool,
}

impl From<&str> for Said {
    fn from(words: &str) -> Said {
        Said {
            words: words.to_owned(),
            ..Said::default()
        }
    }
}

fn answer(
    mut stream: TcpStream,
    of: (u16, &str, &str),
    held: &mut Option<String>,
) -> std::io::Result<()> {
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
    let asks = first.strip_prefix("GET /");
    let asks = asks.and_then(|r| r.split(' ').next());
    let said = match asks.map(|a| a.split_once('?').unwrap_or((a, ""))) {
        Some(("back", query)) => Some(came_back(query, of, held)),
        Some(("again", "")) => Some(again(of.0, held.as_deref())),
        _ => None,
    };
    let (status, body) = match said {
        Some(said) => ("200 OK", page(&said, of.2)),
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
fn came_back(query: &str, (port, back, _): (u16, &str, &str), held: &mut Option<String>) -> Said {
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
        Ok(Some((token, seconds))) => {
            let within = format!(
                "I am in: I was given a token that opens for {} hours and {} minutes.",
                seconds / 3600,
                seconds % 3600 / 60
            );
            let said = works(port, |tool, given| asked(port, &token, (tool, given)));
            // Of no use where agents are not let in.
            let end = match said.reads {
                true => "",
                false => " I throw it away now.",
            };
            *held = said.reads.then_some(token);
            Said {
                words: format!("{within} {}{end}", said.words),
                ..said
            }
        }
        // As where one goes back to this page.
        Ok(None) => Said {
            words: "My code was refused: it is used once, within a minute.".into(),
            approve: None,
            reads: held.is_some(),
        },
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
fn asked(port: u16, token: &str, (tool, given): (&str, &str)) -> Option<Json> {
    let body = format!(
        r#"{{"jsonrpc":"2.0","id":"1","method":"tools/call","params":{{"name":"{tool}","arguments":{given}}}}}"#
    );
    let more = format!(
        "content-type: application/json\r\nmcp-protocol-version: 2025-11-25\r\n\
         authorization: Bearer {token}\r\n"
    );
    let told = posted(port, ("/mcp", &more), &body).ok()??;
    let told = shared::json::read(&told).ok()?;
    told.get("result")?.get("structuredContent").cloned()
}

/// Its task, the boats it finds, and one it proposes: what an agent is told,
/// as it is told.
fn works(port: u16, asks: impl Fn(&str, &str) -> Option<Json>) -> Said {
    let until = asks("my-task", "{}").and_then(|told| {
        let at = told.get("ends")?.get("at")?.as_text()?;
        Some(at.to_owned())
    });
    let Some(until) = until else {
        return "The door where agents read is closed here, so I read nothing.".into();
    };
    let boats = boats(asks(BOATS, "{}").as_ref());
    let key = request_key();
    let given = format!(
        r#"{{"request_key": "{key}",
            "reason": "You allowed the stand-in agent, which shows how an agent proposes.",
            "entities": {{"boat": [{{"given": {{"name": {{"text": "{PROPOSED}"}},
            "berth": {{"text": "Dermaga 7"}}, "seats": {{"number": "8"}}}}}}]}}}}"#
    );
    let link = asks(RECORD, &given).and_then(|told| {
        let link = told.get("approve")?.get("link")?.as_text()?;
        let page = format!("http://localhost:{port}/confirm#act=");
        link.starts_with(&page).then(|| link.to_owned())
    });
    let proposed = match link {
        Some(_) => "nothing of it is there until you approve it.",
        None => "it was not taken.",
    };
    Said {
        words: format!(
            "I asked for my task: I work for you until {until}. {boats} \
             I proposed to record a boat, {PROPOSED}: {proposed}"
        ),
        approve: link,
        reads: true,
    }
}

/// With the token of before, once the person comes back.
fn again(port: u16, held: Option<&str>) -> Said {
    let Some(token) = held else {
        return "I hold no token, so I read nothing.".into();
    };
    match asked(port, token, (BOATS, "{}")) {
        Some(told) => Said {
            words: format!("I read again. {}", boats(Some(&told))),
            approve: None,
            reads: true,
        },
        None => "I read nothing now: my time is over, or you ended it.".into(),
    }
}

fn boats(told: Option<&Json>) -> String {
    let named = |boat: &Json| {
        let of = boat.get("properties")?.get(NAME)?.get("values")?;
        let Json::List(of) = of else { return None };
        Some(of.first()?.get("text")?.as_text()?.to_owned())
    };
    let boats: Vec<String> = match told.and_then(|told| told.get("entities")) {
        Some(Json::List(boats)) => boats.iter().filter_map(named).collect(),
        _ => Vec::new(),
    };
    match boats.is_empty() {
        true => "I looked for boats and found none.".into(),
        false => format!("I found these boats: {}.", boats.join(", ")),
    }
}

/// A UUID of version 4. It need only be new here, not hard to guess.
fn request_key() -> String {
    let [a, b] = [0, 1].map(|n: u8| RandomState::new().hash_one(n));
    let hex = format!("{a:016x}{b:016x}");
    let [one, two, three, four, five] = [0..8, 8..12, 13..16, 17..20, 20..32].map(|r| &hex[r]);
    format!("{one}-{two}-4{three}-8{four}-{five}")
}

fn page(said: &Said, first: &str) -> String {
    let plain = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('"', "&quot;")
    };
    let link = |to: &str, words: &str| format!("<p><a href=\"{}\">{words}</a></p>", plain(to));
    let approve = said.approve.as_deref();
    let approve = approve.map(|to| link(to, "Approve it on the system's page"));
    let again = said.reads.then(|| link("/again", "Read again"));
    let links = [approve, again, Some(link(first, "Send me there again"))];
    let links: String = links.into_iter().flatten().collect();
    format!(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>The stand-in agent</title>\
         <style>body{{font:1rem/1.5 sans-serif;max-width:27rem;margin:3rem auto;padding:0 1rem}}</style>\
         <h1>The stand-in agent</h1><p>{}</p>\
         <p>This is no page of the system: it stands in the place of an agent's own, in a trial \
         only.</p>{links}",
        plain(&said.words)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_what_it_read_and_that_a_door_is_closed() {
        let act = "http://localhost:8081/confirm#act=a1";
        let told = |link: &str, tool: &str, given: &str| {
            assert!(shared::json::read(given).is_ok(), "{given}");
            let told = match tool {
                "my-task" => r#"{"ends": {"at": "2026-12-31T17:00:00+00:00"}}"#.to_owned(),
                RECORD => format!(r#"{{"approve": {{"link": "{link}"}}}}"#),
                _ => {
                    r#"{"entities": [
                        {"properties": {"demo/boat-hire/boat_name": {"values": [{"text": "Camar"}]}}},
                        {"properties": {"demo/boat-hire/boat_name": {"signal": {"code": "closed"}}}},
                        {"properties": {"demo/boat-hire/boat_name": {"values": [{"text": "<b>"}]}}}]}"#
                        .to_owned()
                }
            };
            shared::json::read(&told).ok()
        };
        let said = works(8081, |tool, given| told(act, tool, given));
        let words = &said.words;
        assert!(words.contains("until 2026-12-31T17:00:00+00:00"), "{words}");
        assert!(
            words.contains("I found these boats: Camar, <b>."),
            "{words}"
        );
        // What another wrote is shown as it is written, and does nothing.
        let shown = page(&said, "");
        assert!(shown.contains("Camar, &lt;b>."));
        assert!(shown.contains(&format!("href=\"{act}\"")) && shown.contains("/again"));
        // It leads nowhere but to the system.
        let evil = works(8081, |tool, given| {
            told("https://evil.example/", tool, given)
        });
        assert!(evil.approve.is_none() && evil.words.contains("was not taken"));

        let closed = works(8081, |_, _| None);
        assert!(closed.words.contains("closed here") && !closed.reads);
        assert!(again(8081, None).words.contains("no token"));
        let key = request_key();
        assert!(key.len() == 36 && &key[14..15] == "4" && key != request_key());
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
                came_back(&query, of, &mut None)
                    .words
                    .starts_with("I did not ask"),
                "{query}"
            );
        }
        let denied = format!("error=access_denied&state=stand-in&{from}");
        assert!(
            came_back(&denied, of, &mut None)
                .words
                .starts_with("You did not allow")
        );
        let evil = format!("error=<b>&state=stand-in&{from}");
        assert!(!came_back(&evil, of, &mut None).words.contains('<'));
    }
}
