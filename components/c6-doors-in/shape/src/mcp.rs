//! **How MCP is spoken** (F-84; B-36): what a client of an agent sends,
//! read, and what it is told, written. **Only the shape**: who comes, the
//! limits, and every gate are those of the other doors.
//!
//! MCP: [2026-07-28](https://modelcontextprotocol.io/specification/2026-07-28/)
//! and [2025-11-25](https://modelcontextprotocol.io/specification/2025-11-25/);
//! every rule it makes a must for a server is in `MCP.md`, with its test.
//!
//! No session, no stream, nothing kept: each message is one request, and has
//! one answer, or none.

use shared::canonical::canonical;
use shared::json::Json;

use crate::Refusal;
use crate::envelope::{message, ours, schemas, text, whole};

/// What an agent is told before anything else.
const FIRST: &str = "Uniti OS holds what an organisation knows, in its own words. Ask `my-task` \
                     first: for whom you work, until when, and what you may do. You record nothing \
                     yourself: an action is a proposal, and its answer holds the link where your \
                     person approves it, which you give them. An answer says \
                     what is closed to you or cannot be computed, and it is never empty or 0 \
                     instead: tell your person so too.";

/// The revision of 28 July 2026, whose every request says all of itself.
pub const NEWEST: &str = "2026-07-28";
/// And the one before it, which begins with `initialize`.
pub const BEFORE: &str = "2025-11-25";

const VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const CAPABILITIES: &str = "io.modelcontextprotocol/clientCapabilities";
const SERVER: &str = "io.modelcontextprotocol/serverInfo";
/// Where a tool's whole address stands among what it tells (F-81).
const ADDRESS: &str = "uniti/address";
/// How long a client may keep a list, in thousandths of a second: what is
/// allowed since is seen a minute later, and what is closed is closed at
/// once, for every call is judged.
const HOLDS: &str = "60000";

// Of JSON-RPC, and of MCP.
const NOT_JSON: i32 = -32700;
const NO_REQUEST: i32 = -32600;
const NO_METHOD: i32 = -32601;
const WRONG_PARAMS: i32 = -32602;
const FAULT: i32 = -32603;
const HEADER_MISMATCH: i32 = -32020;
const UNSUPPORTED: i32 = -32022;

/// A header of a request.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Said {
    #[default]
    Nothing,
    Once(String),
    /// Said twice, or in signs a header does not hold.
    Wrong,
}

/// The headers MCP asks for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Heard {
    /// `MCP-Protocol-Version`.
    pub version: Said,
    /// `Mcp-Method`.
    pub method: Said,
    /// `Mcp-Name`.
    pub name: Said,
}

/// What is told: the status, the body if there is one, and how long to wait.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Told {
    pub status: u16,
    pub body: Option<String>,
    pub wait: Option<String>,
}

/// One request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// As it is written, a text or a number.
    id: String,
    newest: bool,
    pub what: What,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    /// What is spoken here: `server/discover`, `initialize`.
    Speaks,
    Ping,
    List,
    Call {
        name: String,
        /// In our writing, or why not.
        arguments: Result<Json, Refusal>,
    },
}

/// A tool, as it is listed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tool {
    pub name: String,
    pub title: String,
    pub description: String,
    /// A schema of JSON, of an object.
    pub input: Json,
    /// The whole address, of what has one.
    pub address: Option<String>,
    /// It proposes an action, or records one; every other reads.
    pub acts: bool,
}

/// One message. `Ok(None)`: it asks for no answer.
///
/// # Errors
/// It is no message of MCP: what is told.
pub fn read(heard: &Heard, body: &[u8]) -> Result<Option<Asked>, Told> {
    let json = message(body).ok_or_else(|| {
        let why = "the body is not one JSON document in UTF-8, or a key is in it twice";
        error((400, NOT_JSON), None, why, &[])
    })?;
    let wrong = |id: Option<&str>, why: &str| error((400, NO_REQUEST), id, why, &[]);
    if json.as_object().is_none() {
        return Err(wrong(None, "one message is sent at a time, an object"));
    }
    let id = match json.get("id") {
        None => None,
        Some(id) => match (text(id), whole(id)) {
            (Some(_), _) => Some(written(id)),
            (_, Some(number)) => Some(number.to_owned()),
            _ => return Err(wrong(None, "`id` is a text or a whole number")),
        },
    };
    let id = id.as_deref();
    if json.get("jsonrpc").and_then(text) != Some("2.0") {
        return Err(wrong(id, "`jsonrpc` is \"2.0\""));
    }
    let params = match json.get("params") {
        Some(p) if p.as_object().is_none() => return Err(wrong(id, "`params` is an object")),
        params => params,
    };
    let param = |name: &str| params.and_then(|p| p.get(name));
    let meta = |name: &str| param("_meta").and_then(|m| m.get(name));
    let method = json.get("method");
    let Some(method) = method.and_then(text) else {
        // Nothing is ever asked of a client, so an answer of one is of
        // nothing; the newest revision has them no more.
        let answer =
            method.is_none() && (json.get("result").is_some() || json.get("error").is_some());
        return match version(heard, id, None, false)? {
            false if answer => Ok(None),
            _ => Err(wrong(id, "`method` says what is asked")),
        };
    };
    let newest = version(heard, id, meta(VERSION), method == "initialize")?;
    let params_wrong = |status, why: &str| error((status, WRONG_PARAMS), id, why, &[]);
    if newest {
        said_alike(id, "Mcp-Method", &heard.method, method)?;
    }
    let Some(id) = id else {
        return Ok(None);
    };
    if newest {
        for (name, there) in [
            (VERSION, meta(VERSION).and_then(text).is_some()),
            (
                CAPABILITIES,
                meta(CAPABILITIES).and_then(Json::as_object).is_some(),
            ),
        ] {
            if !there {
                return Err(params_wrong(400, &format!("`_meta` says `{name}`")));
            }
        }
    }
    let what = match (method, newest) {
        ("server/discover", true) | ("initialize", false) => What::Speaks,
        ("ping", false) => What::Ping,
        ("tools/list", _) if param("cursor").is_none() => What::List,
        ("tools/list", _) => {
            return Err(params_wrong(
                200,
                "the list is one page: there is no such cursor",
            ));
        }
        ("tools/call", _) => {
            let Some(name) = param("name").and_then(text) else {
                return Err(params_wrong(200, "`name` says which tool"));
            };
            if newest {
                said_alike(Some(id), "Mcp-Name", &heard.name, name)?;
            }
            let arguments = match param("arguments") {
                None => Ok(Json::Object(Vec::new())),
                Some(a) if a.as_object().is_none() => {
                    return Err(params_wrong(200, "`arguments` is an object"));
                }
                Some(a) => ours(a),
            };
            What::Call {
                name: name.to_owned(),
                arguments,
            }
        }
        _ => {
            // In the revision before, a 404 would send a client to an older
            // way of speaking.
            let status = if newest { 404 } else { 200 };
            let why = "there is no such method here";
            return Err(error((status, NO_METHOD), Some(id), why, &[]));
        }
    };
    Ok(Some(Asked {
        id: id.to_owned(),
        newest,
        what,
    }))
}

/// Whether it is of the newest revision, or of the one before. `body`: the
/// version it says of itself.
fn version(
    heard: &Heard,
    id: Option<&str>,
    body: Option<&Json>,
    first: bool,
) -> Result<bool, Told> {
    let differ = |why: &str| error((400, HEADER_MISMATCH), id, why, &[]);
    let supported = ("supported", format!(r#"["{NEWEST}","{BEFORE}"]"#));
    let of = match (&heard.version, body) {
        (Said::Wrong, _) => return Err(differ("`MCP-Protocol-Version` is said once, readably")),
        (Said::Nothing, Some(_)) => return Err(differ("`MCP-Protocol-Version` is missing")),
        (Said::Once(header), Some(body)) if text(body).is_some_and(|b| b != header) => {
            let why = "`MCP-Protocol-Version` and the version in `_meta` differ";
            return Err(differ(why));
        }
        (Said::Once(header), _) => header.as_str(),
        (Said::Nothing, None) if first => BEFORE,
        // Older clients, which knew no such header, are not spoken with.
        (Said::Nothing, None) => {
            let why = "`MCP-Protocol-Version` is missing";
            return Err(error((400, HEADER_MISMATCH), id, why, &[supported]));
        }
    };
    match of {
        NEWEST => Ok(true),
        BEFORE => Ok(false),
        other => {
            let data = [supported, ("requested", quoted(other))];
            let why = "this version of MCP is not spoken here";
            Err(error((400, UNSUPPORTED), id, why, &data))
        }
    }
}

/// What a header says is what the body says.
fn said_alike(id: Option<&str>, header: &str, said: &Said, body: &str) -> Result<(), Told> {
    let encoded = |s: &str| {
        s.strip_prefix("=?base64?")?
            .strip_suffix("?=")
            .map(str::to_owned)
    };
    let why = match said {
        Said::Once(said) => match encoded(said) {
            Some(said) if header == "Mcp-Name" && said == base64(body.as_bytes()) => return Ok(()),
            None if said == body => return Ok(()),
            _ => format!("`{header}` and the body differ"),
        },
        Said::Nothing => format!("`{header}` is missing"),
        Said::Wrong => format!("`{header}` is said once, readably"),
    };
    Err(error((400, HEADER_MISMATCH), id, &why, &[]))
}

/// RFC 4648, section 4.
fn base64(of: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(of.len().div_ceil(3) * 4);
    for three in of.chunks(3) {
        let at = |n: usize| u32::from(three.get(n).copied().unwrap_or_default());
        let bits = at(0) << 16 | at(1) << 8 | at(2);
        for n in 0..4 {
            let sign = SIGNS[(bits >> (18 - 6 * n) & 63) as usize];
            out.push(if n > three.len() {
                '='
            } else {
                char::from(sign)
            });
        }
    }
    out
}

fn written(of: &Json) -> String {
    String::from_utf8_lossy(&canonical(of)).into_owned()
}

fn quoted(of: &str) -> String {
    written(&Json::Text(of.to_owned()))
}

/// An object, of parts that are written already.
fn parts(of: &[(&str, String)]) -> String {
    let of: Vec<_> = of
        .iter()
        .map(|(k, v)| format!("{}:{v}", quoted(k)))
        .collect();
    format!("{{{}}}", of.join(","))
}

fn envelope(id: Option<&str>, holds: (&str, String)) -> String {
    let mut of = vec![("jsonrpc", quoted("2.0"))];
    of.extend(id.map(|id| ("id", id.to_owned())));
    of.push(holds);
    parts(&of)
}

/// Beside MCP's code stands the word of our catalogue (F-84, point 2).
fn error((status, code): (u16, i32), id: Option<&str>, why: &str, more: &[(&str, String)]) -> Told {
    let mut data = vec![("code", quoted(crate::Code::NotReadable.word()))];
    data.extend_from_slice(more);
    failed((status, code), id, why, &data)
}

fn failed(
    (status, code): (u16, i32),
    id: Option<&str>,
    why: &str,
    data: &[(&str, String)],
) -> Told {
    let error = [
        ("code", code.to_string()),
        ("message", quoted(why)),
        ("data", parts(data)),
    ];
    Told {
        status,
        body: Some(envelope(id, ("error", parts(&error)))),
        wait: None,
    }
}

/// What a door told, as an error of MCP. Its code is ours, outside those kept
/// for others: the status HTTP has for it.
fn turned(id: Option<&str>, status: u16, told: &Json) -> Told {
    let part = |k: &str| told.get(k).map(|v| (k.to_owned(), written(v)));
    let data = ["code", "again", "wait", "request"]
        .iter()
        .filter_map(|k| part(k));
    let data: Vec<_> = data.collect();
    let data: Vec<_> = data.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
    let why = told.get("message").and_then(|m| m.get("text"));
    let code = || told.get("code").and_then(Json::as_text);
    let why = why
        .and_then(Json::as_text)
        .or_else(code)
        .unwrap_or_default();
    let code = if status >= 500 {
        FAULT
    } else {
        i32::from(status)
    };
    Told {
        wait: told.get("wait").and_then(Json::as_text).map(str::to_owned),
        ..failed((status, code), id, why, &data)
    }
}

/// What is refused before the message is read: `status` is HTTP's.
pub fn unread(status: u16, told: &Json) -> Told {
    turned(None, status, told)
}

/// What is refused at the door though the message is there: of a tool, the
/// tool's own answer, so that the model sees it; but a fault is an error of
/// MCP's (C6, *writing in*, point 4).
pub fn refused(heard: &Heard, body: &[u8], (status, told): &(u16, Json), build: &str) -> Told {
    match read(heard, body) {
        Ok(Some(asked)) if matches!(asked.what, What::Call { .. }) => {
            asked.told((*status, told), build)
        }
        Ok(Some(asked)) => asked.refused(*status, told),
        _ => turned(None, *status, told),
    }
}

/// Nothing is told: there was nothing to answer.
pub fn nothing() -> Told {
    Told {
        status: 202,
        body: None,
        wait: None,
    }
}

impl Asked {
    /// `lists`: a client may keep it, for itself alone.
    fn result(&self, mut of: Vec<(&str, String)>, lists: bool, build: &str) -> Told {
        if self.newest {
            of.push(("resultType", quoted("complete")));
            of.push(("_meta", parts(&[(SERVER, server(build))])));
            if lists {
                of.push(("ttlMs", HOLDS.to_owned()));
                of.push(("cacheScope", quoted("private")));
            }
        }
        Told {
            status: 200,
            body: Some(envelope(Some(&self.id), ("result", parts(&of)))),
            wait: None,
        }
    }

    /// What is spoken here, and what is offered: tools, and not that their
    /// list changes (F-84, point 4).
    pub fn speaks(&self, build: &str) -> Told {
        let offers = ("capabilities", parts(&[("tools", parts(&[]))]));
        let first = ("instructions", quoted(FIRST));
        let of = if self.newest {
            let versions = format!(r#"["{NEWEST}","{BEFORE}"]"#);
            vec![("supportedVersions", versions), offers, first]
        } else {
            let version = ("protocolVersion", quoted(BEFORE));
            vec![version, offers, ("serverInfo", server(build)), first]
        };
        self.result(of, true, build)
    }

    /// Refused by a door, though it is no answer of a tool.
    pub fn refused(&self, status: u16, told: &Json) -> Told {
        turned(Some(&self.id), status, told)
    }

    pub fn pong(&self, build: &str) -> Told {
        self.result(Vec::new(), false, build)
    }

    /// The tools, in the order given, which is the same each time.
    pub fn listed(&self, tools: &[Tool], build: &str) -> Told {
        let tools: Vec<_> = tools.iter().map(tool).collect();
        let tools = format!("[{}]", tools.join(","));
        self.result(vec![("tools", tools)], true, build)
    }

    /// What a door answered a tool: **the same answer as over HTTP**, whole.
    /// One that refuses, or does not record, is marked as an error; a fault
    /// is no answer of a tool.
    pub fn told(&self, (status, told): (u16, &Json), build: &str) -> Told {
        if status >= 500 {
            return self.refused(status, told);
        }
        let outcome = told.get("outcome").and_then(Json::as_text);
        let wrong = status >= 400 || outcome == Some("rejected");
        self.answered((wrong, written(told)), build)
    }

    /// The same, of tools found, with their schemas.
    pub fn found(&self, told: &Json, build: &str) -> Told {
        self.answered((false, schemas(told)), build)
    }

    fn answered(&self, (wrong, told): (bool, String), build: &str) -> Told {
        let words = parts(&[("type", quoted("text")), ("text", quoted(&told))]);
        let mut of = vec![("content", format!("[{words}]"))];
        if !wrong {
            of.push(("structuredContent", told));
        }
        of.push(("isError", wrong.to_string()));
        self.result(of, false, build)
    }

    /// The same for a tool that is not there and one that is closed.
    pub fn no_tool(&self) -> Told {
        let why = "there is no such tool, or it is closed to you";
        error((200, WRONG_PARAMS), Some(&self.id), why, &[])
    }
}

fn server(build: &str) -> String {
    let of = [("name", "uniti"), ("title", "Uniti OS"), ("version", build)];
    parts(&of.map(|(k, v)| (k, quoted(v))))
}

fn tool(of: &Tool) -> String {
    let mut all = vec![
        ("name", quoted(&of.name)),
        ("title", quoted(&of.title)),
        ("description", quoted(&of.description)),
        ("inputSchema", schemas(&of.input)),
        // All of this organisation alone. Of one that reads, a client may ask
        // its person less; one that acts ends nothing by itself, for it is
        // approved first, and is not done twice for one request key.
        (
            "annotations",
            match of.acts {
                false => r#"{"openWorldHint":false,"readOnlyHint":true}"#,
                true => {
                    r#"{"destructiveHint":false,"idempotentHint":true,"openWorldHint":false,"readOnlyHint":false}"#
                }
            }
            .to_owned(),
        ),
    ];
    let address = of.address.as_deref();
    all.extend(address.map(|a| ("_meta", parts(&[(ADDRESS, quoted(a))]))));
    parts(&all)
}

#[cfg(test)]
mod tests;
