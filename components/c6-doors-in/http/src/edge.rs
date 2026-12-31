//! The network's side: which door a request names, who may reach it, and
//! what every answer carries. No meaning is read here, and none is kept.

use std::net::IpAddr;
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::rejection::PathRejection;
use axum::extract::{DefaultBodyLimit, FromRequest, Path, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::{MethodRouter, get, post};
use doors_in_shape::mcp::{self, Heard, Said, Told};
use doors_in_shape::tools::What;
use doors_in_shape::{Code, Refusal, refused};
use identity::door_7::{OAuthError, Published, SCOPE};
use identity::{Pages, Refused};
use shared::canonical::canonical;
use shared::json::Json;
use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::agents::{Allow, no_token};
use crate::connection::{self, Origin};
use crate::limits::{Asks, Caller, Limits};
use crate::line::Job;
use crate::readings::{Door, Reader};
use crate::session::{self, Reply, Session, Shown, Who};
use crate::{Agents, Answered, Behind, Confirm, Login, Own, Shell};

/// The body of a request (D-199).
const MOST: usize = 10 * 1024 * 1024;
/// And of one whose sender is not known yet: what a page of identity sends,
/// many times over.
const MOST_UNKNOWN: usize = 64 * 1024;
/// What an agent sends is read where everybody waits, and it sends no file
/// yet: a body of 10 MB there made the pages of all wait for seconds (F-92, 8).
const MOST_OF_AGENT: usize = 256 * 1024;

pub struct Edge {
    build: &'static str,
    /// Those behind the doors, one after another.
    line: mpsc::Sender<Job>,
    /// Of the cookie that keeps a session.
    cookie: String,
    /// The number of each request, told with a fault (D-240).
    requests: AtomicU64,
    limits: Mutex<Limits>,
    /// What the limits count their time from: no clock set back moves it.
    began: Instant,
    /// Where an agent is given its token, as one that has none is told.
    /// `None`: agents are not let in.
    challenge: Option<String>,
}

impl Edge {
    /// The counts mean the same after a panic: at worst one is off by one.
    pub fn limits(&self) -> MutexGuard<'_, Limits> {
        self.limits.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn now(&self) -> Duration {
        self.began.elapsed()
    }

    /// A limit is met: the operator's log says so, once a minute (D-220).
    pub fn met(&self, limit: &'static str) {
        let told = self.limits().met(limit, self.now());
        told.iter().for_each(|line| eprintln!("uniti: {line}"));
    }

    /// How often limits were met since the log said so.
    pub fn tell(&self) {
        let due = self.limits().due(self.now());
        due.iter().for_each(|line| eprintln!("uniti: {line}"));
    }

    fn over(&self, of: &Refusal, request: u64) -> Response {
        self.met(of.code.word());
        respond(refused(of, request))
    }

    /// Whether this is asked at the door of agents: what is refused there is
    /// told in MCP's words.
    fn is_mcp(&self, request: &Request) -> bool {
        self.challenge.is_some() && request.uri().path() == MCP
    }
}

/// Who sent a request, as it is counted, and where from.
#[derive(Clone)]
struct Sender(Caller, IpAddr);

/// An agent over a limit: it is told so once its message is read, for the
/// answer says which it answers.
#[derive(Clone)]
struct Over(Refusal);

/// One of a caller's that is not answered yet.
struct Inside(Arc<Edge>, Caller);

impl Inside {
    fn new(edge: &Arc<Edge>, of: (&Caller, IpAddr), asks: Asks) -> Result<Inside, Refusal> {
        let caller = of.0;
        edge.limits().enters(of, asks, edge.now())?;
        Ok(Inside(edge.clone(), caller.clone()))
    }
}

impl Drop for Inside {
    fn drop(&mut self) {
        self.0.limits().leaves(&self.1);
    }
}

/// One of those in line behind the doors.
struct Queued(Arc<Edge>, Caller);

impl Drop for Queued {
    fn drop(&mut self) {
        self.0.limits().answered(&self.1);
    }
}

pub fn serve(
    listener: TcpListener,
    build: &'static str,
    line: mpsc::Sender<Job>,
    (shell, login, published): (&Shell, &Pages, &Published),
    agents: Agents,
) -> std::io::Result<()> {
    let port = listener.local_addr()?.port();
    let ask = |door| post(move |s, r| login_door(s, door, r));
    let confirm = |door| post(move |s, r| confirm_door(s, door, r));
    let own = |door| post(move |s, r| own_door(s, door, r));
    let allow = |door| post(move |s, r| allow_door(s, door, r));
    let of = |what| post(move |s, concept, r| reads_concept(s, concept, what, r));
    let told = |of| file("application/json", &canonical(of));
    let edge = Arc::new(Edge {
        build,
        line,
        cookie: session::name(port),
        requests: AtomicU64::new(0),
        limits: Mutex::new(Limits::default()),
        began: Instant::now(),
        challenge: (agents == Agents::AtMcp).then(|| challenge(&published.mcp)),
    });
    let doors = match agents {
        Agents::NoDoor => Router::new(),
        Agents::AtMcp => Router::new().route(MCP, post(agent).fallback(post_alone)),
    };
    let doors = doors
        .route("/health", get(health))
        .route("/", file("text/html; charset=utf-8", &shell.page))
        .route("/shell/main.js", file("text/javascript", &shell.script))
        .route("/shell/shell.css", file("text/css", &shell.style))
        .route("/shell/icon.svg", file("image/svg+xml", &shell.icon))
        .route("/login", file("text/html; charset=utf-8", &login.page))
        .route("/login/login.js", file("text/javascript", &login.script))
        .route("/login/login.css", file("text/css", &login.style))
        .route("/login/ask", ask(Login::Ask))
        .route("/login/answer", ask(Login::Answer))
        .route("/login/invited", ask(Login::Invited))
        .route("/login/register", ask(Login::Register))
        .route("/login/linked", ask(Login::Linked))
        .route("/login/added", ask(Login::Added))
        .route("/login/out", post(out))
        .route(
            "/confirm",
            file("text/html; charset=utf-8", &login.confirm_page),
        )
        .route(
            "/confirm/confirm.js",
            file("text/javascript", &login.confirm_script),
        )
        .route(
            "/.well-known/oauth-authorization-server",
            told(&published.server),
        )
        .route(
            "/.well-known/oauth-protected-resource",
            told(&published.organisation),
        )
        .route(
            "/.well-known/oauth-protected-resource/mcp",
            told(&published.mcp),
        )
        .route("/confirm/show", confirm(Confirm::Show))
        .route("/confirm/ask", confirm(Confirm::Ask))
        .route("/confirm/answer", confirm(Confirm::Answer))
        .route(
            "/authorize",
            file("text/html; charset=utf-8", &login.allow_page),
        )
        .route(
            "/authorize/allow.js",
            file("text/javascript", &login.allow_script),
        )
        .route("/authorize/show", allow(Allow::Show))
        .route("/authorize/ask", allow(Allow::Ask))
        .route("/authorize/answer", allow(Allow::Answer))
        .route(TOKEN, post(token))
        .route(
            "/passkeys",
            file("text/html; charset=utf-8", &login.passkeys_page),
        )
        .route(
            "/passkeys/passkeys.js",
            file("text/javascript", &login.passkeys_script),
        )
        .route("/passkeys/list", own(Own::List))
        .route("/passkeys/ask", own(Own::Ask))
        .route("/passkeys/shown", own(Own::Shown))
        .route("/passkeys/add", own(Own::Add))
        .route("/passkeys/link", own(Own::Link))
        .route("/api/confirm/{owner}/{module}/{kind}", post(to_confirm))
        .route("/api/page", post(page))
        .route("/api/openapi.json", get(described))
        .route("/api/search", post(|s, r| reads(s, Door::Search, r)))
        .route("/api/read/{owner}/{module}/{concept}", of(What::Read))
        .route("/api/list/{owner}/{module}/{concept}", of(What::List))
        .route(
            "/api/referring/{owner}/{module}/{concept}",
            of(What::Referring),
        )
        .route("/api/action/{owner}/{module}/{kind}", post(action))
        .fallback(no_door)
        .method_not_allowed_fallback(no_door)
        .layer(DefaultBodyLimit::max(MOST))
        .layer(middleware::from_fn_with_state(edge.clone(), guard))
        .layer(middleware::from_fn(move |r, n| one_name(port, r, n)))
        .layer(middleware::from_fn_with_state(edge.clone(), counted))
        .layer(middleware::from_fn(dressed))
        .with_state(edge.clone());
    listener.set_nonblocking(true)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()?;
    runtime.block_on(async {
        let listener = tokio::net::TcpListener::from_std(listener)?;
        connection::serve(listener, edge, doors).await;
        Ok(())
    })
}

/// The one door that is asked by a form, and answers in OAuth's words.
const TOKEN: &str = "/token";

/// Where agents come (F-73, point 4).
const MCP: &str = "/mcp";

/// What a 401 at [`MCP`] says of where to log in (RFC 9728, 5.1), from the
/// metadata of that address: beside it, at the same host.
fn challenge(of: &Json) -> String {
    let resource = of.get("resource").and_then(Json::as_text);
    let here = resource.and_then(|r| r.strip_suffix(MCP));
    let here = here.unwrap_or_default();
    format!(
        r#"Bearer resource_metadata="{here}/.well-known/oauth-protected-resource{MCP}", scope="{SCOPE}""#
    )
}

/// A passkey is bound to a name, and `127.0.0.1` is none: a page asked for
/// by the machine's number is given by its name, with what a client asks.
async fn one_name(port: u16, request: Request, next: Next) -> Response {
    let host = request.headers().get(header::HOST);
    let host = host.and_then(|h| h.to_str().ok()).unwrap_or_default();
    let path = request.uri().path();
    let page = ["/", "/login", "/confirm", "/passkeys", "/authorize"].contains(&path);
    if request.method() != Method::GET || !page || !this_machine(host) || named(host) {
        return next.run(request).await;
    }
    let mut response = Response::new(Body::empty());
    *response.status_mut() = StatusCode::TEMPORARY_REDIRECT;
    let asks = match request.uri().query() {
        Some(query) if path == "/authorize" => format!("?{query}"),
        _ => String::new(),
    };
    let to = format!("http://localhost:{port}{path}{asks}");
    if let Ok(to) = HeaderValue::from_str(&to) {
        response.headers_mut().insert(header::LOCATION, to);
    }
    response
}

/// Before any door: the caller is on this machine, and is no page of another
/// site.
async fn guard(State(edge): Asked, request: Request, next: Next) -> Response {
    let form = request.uri().path() == TOKEN;
    match refusal(request.method(), request.headers(), form) {
        // MCP's own status for a page of another site (F-84, point 2).
        Some(r) if edge.is_mcp(&request) => {
            let (status, told) = refused(&r, 0);
            let status = if status == 401 { 403 } else { status };
            spoken(mcp::unread(status, &told))
        }
        Some(r) => respond(refused(&r, 0)),
        None => next.run(request).await,
    }
}

/// What every answer carries, whoever gave it.
async fn dressed(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    let mut set = |name, value| headers.insert(name, HeaderValue::from_static(value));
    set(header::X_CONTENT_TYPE_OPTIONS, "nosniff");
    set(header::REFERRER_POLICY, "no-referrer");
    set(header::CACHE_CONTROL, "no-store");
    // Scripts only from the core, data sent only to the core (D-309).
    set(
        header::CONTENT_SECURITY_POLICY,
        "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; \
         img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; \
         frame-ancestors 'none'",
    );
    response
}

/// Every request is counted before anything else is asked of it, one that is
/// refused at once too.
async fn counted(State(edge): Asked, mut request: Request, next: Next) -> Response {
    let nowhere = Origin(std::net::Ipv4Addr::UNSPECIFIED.into());
    let Origin(from) = *request.extensions().get().unwrap_or(&nowhere);
    let is_mcp = edge.is_mcp(&request);
    let now = edge.now();
    let (caller, asked) = if is_mcp {
        // An agent shows a token and nothing else: a person's session opens
        // nothing there, nor is anything counted as theirs.
        request.headers_mut().remove(header::COOKIE);
        let token = bearer(request.headers()).ok().flatten();
        let mut limits = edge.limits();
        let caller = limits.agent(token.as_ref(), from);
        let asked = limits.asked(&caller, now);
        (caller, asked)
    } else {
        let shown = session::shown(&edge.cookie, request.headers());
        let mut limits = edge.limits();
        let caller = limits.who(&shown.sessions, from);
        let asked = limits.asked(&caller, now);
        (caller, asked)
    };
    match asked {
        Ok(()) => {}
        Err(over) if matches!(caller, Caller::Agent(_)) => {
            request.extensions_mut().insert(Over(over));
        }
        Err(over) if is_mcp => {
            edge.met(over.code.word());
            return unread(&over, 0);
        }
        Err(over) => return edge.over(&over, 0),
    }
    request.extensions_mut().insert(Sender(caller, from));
    next.run(request).await
}

/// `form`: the door says itself what it is sent.
fn refusal(method: &Method, headers: &HeaderMap, form: bool) -> Option<Refusal> {
    let said = |name| headers.get(name).map(|v: &HeaderValue| v.to_str().ok());
    let stranger = |why: &str| {
        Some(Refusal {
            code: Code::NotRecognised,
            why: why.into(),
        })
    };
    // Said twice, which of the two is judged and which is meant may differ.
    for name in [header::HOST, header::ORIGIN, header::CONTENT_TYPE] {
        if headers.get_all(&name).iter().count() > 1 {
            return Some(Refusal {
                code: Code::NotReadable,
                why: format!("`{name}` is said once"),
            });
        }
    }
    // A name of another site made to point at this machine is not ours.
    let host = said(header::HOST).flatten().unwrap_or_default();
    if !this_machine(host) {
        return stranger("a trial answers to the name of this machine only");
    }
    if let Some(origin) = said(header::ORIGIN)
        && origin.and_then(|o| o.strip_prefix("http://")) != Some(host)
    {
        return stranger("a trial answers no page of another site");
    }
    // A browser says where every request that acts comes from; one that shows
    // a session and does not say it is not trusted.
    if method == Method::POST
        && headers.contains_key(header::COOKIE)
        && !headers.contains_key(header::ORIGIN)
    {
        return stranger("a request with a session says its origin");
    }
    // A form of another site can send text, and never says it is JSON.
    let kind = said(header::CONTENT_TYPE).flatten().unwrap_or_default();
    let kind = kind.split(';').next().unwrap_or_default().trim();
    if method == Method::POST && !form && !kind.eq_ignore_ascii_case("application/json") {
        return Some(Refusal {
            code: Code::NotReadable,
            why: "the body is sent as application/json".into(),
        });
    }
    None
}

/// A host without its port.
fn host_name(host: &str) -> &str {
    match host.rsplit_once(':') {
        Some((name, port)) if port.bytes().all(|b| b.is_ascii_digit()) => name,
        _ => host,
    }
}

fn this_machine(host: &str) -> bool {
    named(host) || ["127.0.0.1", "[::1]"].contains(&host_name(host))
}

fn named(host: &str) -> bool {
    host_name(host) == "localhost"
}

fn respond(answer: (u16, Json)) -> Response {
    respond_as(answer, None)
}

/// `written`: the body in its place, where it is in no writing of ours.
fn respond_as((status, body): (u16, Json), written: Option<String>) -> Response {
    let wait = body.get("wait").and_then(Json::as_text);
    let wait = wait.and_then(|s| HeaderValue::from_str(s).ok());
    let written = written.map_or_else(|| canonical(&body), String::into_bytes);
    let mut response = Response::new(Body::from(written));
    if let Some(wait) = wait {
        response.headers_mut().insert(header::RETRY_AFTER, wait);
    }
    *response.status_mut() =
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let kind = HeaderValue::from_static("application/json");
    response.headers_mut().insert(header::CONTENT_TYPE, kind);
    response
}

/// A file of the shell, as it was built.
fn file(kind: &'static str, content: &[u8]) -> MethodRouter<Arc<Edge>> {
    let content = Bytes::copy_from_slice(content);
    get(move || async move {
        let mut response = Response::new(Body::from(content));
        let kind = HeaderValue::from_static(kind);
        response.headers_mut().insert(header::CONTENT_TYPE, kind);
        response
    })
}

async fn health(State(edge): State<Arc<Edge>>) -> String {
    format!("ok {}\n", edge.build)
}

/// A door that is not there is a request not readable (D-194, point 3).
async fn no_door() -> Response {
    let r = Refusal {
        code: Code::NotReadable,
        why: "there is no such door".into(),
    };
    respond(refused(&r, 0))
}

type Asked = State<Arc<Edge>>;

type Kind = Result<Path<(String, String, String)>, PathRejection>;

async fn page(State(edge): Asked, request: Request) -> Response {
    let broken = |n| crate::fault("page: broken off, or not open, behind the doors", n);
    let ask = |b: &mut Behind<'_>, shown: &Shown, body: &[u8], n| {
        b.person(shown, n, |b, who| b.page(who, body, n))
    };
    behind(edge, Asks::default(), request, ask, broken).await
}

/// What an agent reads by a tool, a person reads here (D-195, point 1).
async fn reads(State(edge): Asked, door: Door, request: Request) -> Response {
    let broken = |n| crate::fault("reading: broken off, or not open, behind the doors", n);
    let ask = move |b: &mut Behind<'_>, shown: &Shown, body: &[u8], n| {
        b.person(shown, n, |b, who| {
            let by = Reader::person(who, b.now());
            b.reads(&by, &door, body, n)
        })
    };
    behind(edge, Asks::default(), request, ask, broken).await
}

async fn reads_concept(s: Asked, of: Kind, what: What, request: Request) -> Response {
    let Ok(Path((owner, module, concept))) = of else {
        return no_door().await;
    };
    let door = Door::Concept(format!("{owner}/{module}/{concept}"), what);
    reads(s, door, request).await
}

async fn described(State(edge): Asked, request: Request) -> Response {
    let broken = |n| crate::fault("the document: broken off, or not open, behind the doors", n);
    let (build, session) = (edge.build, edge.cookie.clone());
    let ask = move |b: &mut Behind<'_>, shown: &Shown, _: &[u8], n| {
        b.person(shown, n, |b, who| {
            let by = Reader::person(who, b.now());
            b.described(&by, (build, &session), n)
        })
    };
    behind(edge, Asks::default(), request, ask, broken).await
}

async fn action(State(edge): Asked, kind: Kind, request: Request) -> Response {
    let Ok(Path((owner, module, kind))) = kind else {
        return no_door().await;
    };
    let kind = format!("{owner}/{module}/{kind}");
    let ask = move |b: &mut Behind<'_>, shown: &Shown, body: &[u8], n| {
        b.person(shown, n, |b, who| b.action(who, &kind, body, n))
    };
    let asks = Asks {
        writes: true,
        ..Asks::default()
    };
    behind(edge, asks, request, ask, crate::unknown).await
}

async fn to_confirm(State(edge): Asked, kind: Kind, request: Request) -> Response {
    let Ok(Path((owner, module, kind))) = kind else {
        return no_door().await;
    };
    let kind = format!("{owner}/{module}/{kind}");
    let broken = |n| {
        crate::fault(
            "a link to confirm: broken off, or not open, behind the doors",
            n,
        )
    };
    let ask = move |b: &mut Behind<'_>, shown: &Shown, body: &[u8], n| {
        b.person(shown, n, |b, who| b.confirm_at(who, &kind, body, n))
    };
    behind(edge, Asks::default(), request, ask, broken).await
}

async fn confirm_door(State(edge): Asked, door: Confirm, request: Request) -> Response {
    let answers = matches!(door, Confirm::Answer);
    let at = edge.clone();
    let ask = move |b: &mut Behind<'_>, shown: &Shown, body: &[u8], n| {
        b.person(shown, n, |b, who| {
            // Read before it is judged: the counts are not kept from others,
            // nor from the log, meanwhile.
            let held = at.limits().held(who.as_str(), at.now());
            if answers
                && let Err(held) = held
                && !b.revokes_own(who, body)
            {
                at.met(held.code.word());
                return (refused(&held, n), None);
            }
            b.confirm(who, door, body, n)
        })
    };
    let asks = Asks {
        writes: answers,
        may_revoke: answers,
        proves: answers,
        logs_in: false,
    };
    let broken = match door {
        Confirm::Answer => crate::unknown_act,
        _ => |n| crate::fault("confirming: broken off, or not open, behind the doors", n),
    };
    behind(edge, asks, request, ask, broken).await
}

async fn own_door(State(edge): Asked, door: Own, request: Request) -> Response {
    let ask = move |b: &mut Behind<'_>, shown: &Shown, body: &[u8], n| {
        b.person(shown, n, |b, who| b.passkeys(who, door, body, n))
    };
    let asks = Asks {
        writes: matches!(door, Own::Add),
        proves: matches!(door, Own::Shown | Own::Add),
        ..Asks::default()
    };
    let broken = match door {
        Own::Add => crate::unknown_act,
        _ => |n| crate::fault("passkeys: broken off, or not open, behind the doors", n),
    };
    behind(edge, asks, request, ask, broken).await
}

async fn allow_door(State(edge): Asked, door: Allow, request: Request) -> Response {
    let answers = matches!(door, Allow::Answer);
    let ask = move |b: &mut Behind<'_>, shown: &Shown, body: &[u8], n| {
        b.person(shown, n, |b, who| b.allow(who, door, body, n))
    };
    let asks = Asks {
        writes: answers,
        proves: answers,
        ..Asks::default()
    };
    let broken = match door {
        Allow::Answer => crate::unknown_act,
        _ => |n| crate::fault("allowing: broken off, or not open, behind the doors", n),
    };
    behind(edge, asks, request, ask, broken).await
}

/// A client shows no secret, for it has none: one shown is refused before
/// its code is looked at (F-79, point 6).
async fn token(State(edge): Asked, request: Request) -> Response {
    let headers = request.headers();
    if let Some(shown) = headers.get(header::AUTHORIZATION) {
        let bearer = shown.as_bytes().to_ascii_lowercase().starts_with(b"bearer");
        let mut response = respond(no_token(OAuthError::InvalidClient).0);
        let ask = HeaderValue::from_static(if bearer { "Bearer" } else { "Basic" });
        let headers = response.headers_mut();
        headers.insert(header::WWW_AUTHENTICATE, ask);
        return response;
    }
    let kind = headers.get(header::CONTENT_TYPE);
    let kind = kind.and_then(|k| k.to_str().ok()).unwrap_or_default();
    let kind = kind.split(';').next().unwrap_or_default().trim();
    if !kind.eq_ignore_ascii_case("application/x-www-form-urlencoded") {
        return respond(no_token(OAuthError::InvalidRequest).0);
    }
    let broken = |n| crate::fault("a token: broken off, or not open, behind the doors", n);
    let ask = |b: &mut Behind<'_>, _: &Shown, body: &[u8], n| b.token(body, n);
    behind(edge, Asks::default(), request, ask, broken).await
}

/// The token of a request's `Authorization` (RFC 6750, 2.1), the one place
/// it is read from: never the address asked, which others keep. `None`: there
/// is none, or it is shown in another way.
fn bearer(headers: &HeaderMap) -> Result<Option<String>, Refusal> {
    let mut all = headers.get_all(header::AUTHORIZATION).iter();
    let shown = all.next();
    if all.next().is_some() {
        return Err(Refusal {
            code: Code::NotReadable,
            why: "`authorization` is said once".into(),
        });
    }
    let shown = shown.and_then(|v| v.to_str().ok()?.split_once(' '));
    let shown = shown.filter(|(way, _)| way.eq_ignore_ascii_case("bearer"));
    let token = shown.map(|(_, token)| token.trim().to_owned());
    Ok(token.filter(|t| !t.is_empty()))
}

/// In MCP's words, before its message is read.
fn unread(of: &Refusal, request: u64) -> Response {
    let (status, told) = refused(of, request);
    spoken(mcp::unread(status, &told))
}

fn spoken(told: Told) -> Response {
    let Some(body) = told.body else {
        let mut response = Response::new(Body::empty());
        *response.status_mut() = StatusCode::ACCEPTED;
        return response;
    };
    let wait = told.wait.map(|w| ("wait".to_owned(), Json::Text(w)));
    let wait = Json::Object(wait.into_iter().collect());
    respond_as((told.status, wait), Some(body))
}

/// No stream is given, and no session is ended.
async fn post_alone() -> Response {
    let r = Refusal {
        code: Code::NotReadable,
        why: "this address is asked by POST alone".into(),
    };
    let (_, told) = refused(&r, 0);
    let mut response = spoken(mcp::unread(405, &told));
    let allow = HeaderValue::from_static("POST");
    response.headers_mut().insert(header::ALLOW, allow);
    response
}

/// The headers MCP asks for.
fn heard(headers: &HeaderMap) -> Heard {
    let said = |name| {
        let mut all = headers.get_all(name).iter();
        match (all.next().map(HeaderValue::to_str), all.next()) {
            (None, _) => Said::Nothing,
            (Some(Ok(said)), None) => Said::Once(said.to_owned()),
            _ => Said::Wrong,
        }
    };
    Heard {
        version: said("mcp-protocol-version"),
        method: said("mcp-method"),
        name: said("mcp-name"),
    }
}

/// An agent that is not let in is told where to log in; `shown`: it showed a
/// token, and one that shows none is told of no error (RFC 6750, 3.1).
fn not_let_in(edge: &Edge, shown: bool, request: u64) -> Response {
    let why = if shown {
        "this is not recognised, or no longer"
    } else {
        "an agent shows its token here"
    };
    let r = Refusal {
        code: Code::NotRecognised,
        why: why.into(),
    };
    let mut response = unread(&r, request);
    let error = if shown {
        r#", error="invalid_token""#
    } else {
        ""
    };
    let challenge = edge.challenge.as_deref().unwrap_or_default();
    if let Ok(challenge) = HeaderValue::from_str(&format!("{challenge}{error}")) {
        let headers = response.headers_mut();
        headers.insert(header::WWW_AUTHENTICATE, challenge);
    }
    response
}

/// Whose agent shows a token that is not known here yet: asked of identity
/// first, so that it is counted as theirs, and what it sends is not read
/// before. `Ok(None)`: it was broken off; `Ok(Some(false))`: nobody's.
async fn known_agent(
    edge: &Arc<Edge>,
    (caller, from): (&mut Caller, IpAddr),
    token: &String,
) -> Result<Option<bool>, Refusal> {
    let inside = Inside::new(edge, (caller, from), Asks::default())?;
    let of = token.clone();
    let found = in_line(edge, inside, move |_, b| b.acts_for(&of)).await?;
    let person = match found {
        Some(Ok(Some(person))) => person,
        Some(Ok(None)) => return Ok(Some(false)),
        Some(Err(_)) | None => return Ok(None),
    };
    let mut limits = edge.limits();
    limits.learn_token(token, Some(&person));
    *caller = Caller::Agent(person);
    Ok(Some(true))
}

/// An agent, with its token, in MCP's words (F-84). Who comes, the limits,
/// and what is behind the doors are those of every other door.
async fn agent(State(edge): Asked, mut request: Request) -> Response {
    let n = edge.requests.fetch_add(1, Ordering::Relaxed) + 1;
    let broken = || {
        let (told, failed) = crate::fault("an agent: broken off, or not open, behind the doors", n);
        failed
            .iter()
            .for_each(|f| eprintln!("uniti: request {n}: {f}"));
        told
    };
    let token = match bearer(request.headers()) {
        Ok(Some(token)) => token,
        Ok(None) => return not_let_in(&edge, false, n),
        Err(r) => return unread(&r, n),
    };
    // Every request passes [`counted`] first.
    let Some(Sender(mut caller, from)) = request.extensions().get().cloned() else {
        let (status, told) = broken();
        return spoken(mcp::unread(status, &told));
    };
    let mut let_by = match request.extensions_mut().remove() {
        Some(Over(over)) => Err(over),
        None => Ok(()),
    };
    if matches!(caller, Caller::Origin(_)) {
        match known_agent(&edge, (&mut caller, from), &token).await {
            Ok(Some(true)) => let_by = edge.limits().asked(&caller, edge.now()),
            Ok(Some(false)) => return not_let_in(&edge, true, n),
            Ok(None) => {
                let (status, told) = broken();
                return spoken(mcp::unread(status, &told));
            }
            Err(over) => {
                edge.met(over.code.word());
                return unread(&over, n);
            }
        }
    }
    let inside = let_by.and_then(|()| Inside::new(&edge, (&caller, from), Asks::default()));
    let most = match inside {
        Ok(_) => MOST_OF_AGENT,
        Err(_) => MOST_UNKNOWN,
    };
    DefaultBodyLimit::max(most).apply(&mut request);
    let heard = heard(request.headers());
    let body = match whole(request, connection::BODY).await {
        Ok(body) => body,
        Err(r) => return unread(&r, n),
    };
    // Broken off after it was submitted, an action may be recorded (F-32).
    let acted = Arc::new(AtomicBool::new(false));
    let asked = match inside {
        Ok(inside) => {
            let (heard, body, acted) = (heard.clone(), body.clone(), acted.clone());
            let ask = move |edge: &Edge, b: &mut Behind<'_>| {
                let message = (&heard, &body[..]);
                let may = || {
                    let within = edge.limits().writes(&caller, edge.now());
                    within.inspect_err(|over| edge.met(over.code.word()))?;
                    acted.store(true, Ordering::Relaxed);
                    Ok(())
                };
                let told = b.agent(&token, |b, agent| {
                    b.mcp(agent, message, edge.build, (&may, n))
                });
                let told = told.and_then(|told| told);
                let (told, failed, held) = match told {
                    Ok(of) => {
                        if of.rejected {
                            edge.limits().rejected(&caller, edge.now());
                        }
                        (Some(of.told), of.failed, of.held)
                    }
                    Err(Refused::NotRecognised) => {
                        edge.limits().learn_token(&token, None);
                        (None, None, None)
                    }
                    Err(why) => {
                        let (told, failed) = crate::stranger(why, n);
                        let told = mcp::refused(message.0, message.1, &told, edge.build);
                        (Some(told), failed, None)
                    }
                };
                failed
                    .iter()
                    .for_each(|f| eprintln!("uniti: request {n}: {f}"));
                (told, held)
            };
            in_line(&edge, inside, ask).await
        }
        Err(over) => Err(over),
    };
    let told = match asked {
        Ok(Some((Some(told), held))) => {
            if let Some(until) = held {
                tokio::time::sleep_until(until.into()).await;
            }
            return spoken(told);
        }
        Ok(Some((None, _))) => return not_let_in(&edge, true, n),
        Ok(None) if acted.load(Ordering::Relaxed) => {
            let (told, failed) = crate::unknown(n);
            let of = failed.unwrap_or_default();
            eprintln!("uniti: request {n}: an agent: {of}");
            told
        }
        Ok(None) => broken(),
        Err(over) => {
            edge.met(over.code.word());
            refused(&over, n)
        }
    };
    spoken(mcp::refused(&heard, &body, &told, edge.build))
}

async fn login_door(State(edge): Asked, door: Login, request: Request) -> Response {
    // A passkey may be kept already.
    let broken = match door {
        Login::Register | Login::Added => crate::unknown_act,
        _ => |n| crate::fault("login: broken off, or not open, behind the doors", n),
    };
    let ask =
        move |b: &mut Behind<'_>, shown: &Shown, body: &[u8], n| b.login(door, shown, body, n);
    let asks = Asks {
        writes: matches!(door, Login::Register | Login::Added),
        proves: !matches!(door, Login::Ask),
        logs_in: true,
        may_revoke: false,
    };
    behind(edge, asks, request, ask, broken).await
}

async fn out(State(edge): Asked, request: Request) -> Response {
    let broken = |n| crate::fault("logging out: broken off, or not open, behind the doors", n);
    let ask = |b: &mut Behind<'_>, shown: &Shown, _: &[u8], n| b.out(shown, n);
    behind(edge, Asks::default(), request, ask, broken).await
}

/// The body, whole and in time.
async fn whole(request: Request, within: Duration) -> Result<Bytes, Refusal> {
    let refused = |code, why: &str| {
        Err(Refusal {
            code,
            why: why.into(),
        })
    };
    match timeout(within, Bytes::from_request(request, &())).await {
        Ok(Ok(body)) => Ok(body),
        Ok(Err(e)) if e.status() == StatusCode::PAYLOAD_TOO_LARGE => refused(
            Code::TooLarge,
            "a request holds at most 10 MB, an agent's 256 kB, and 64 kB before you are known here",
        ),
        Ok(Err(_)) => refused(Code::NotReadable, "the body did not arrive whole"),
        Err(_) => refused(Code::NotReadable, "the body took too long to arrive"),
    }
}

/// One request, in the line of those behind the doors ([`crate::line`]), off
/// the network's thread. `None`: it was broken off, or nothing is open there.
///
/// **What is done there is done whether the caller waits or not**, so what is
/// counted and logged of it is done there too. **One whose caller has left
/// is not begun** (F-92, 9), so that who leaves keeps nobody waiting.
async fn in_line<T: Send + 'static>(
    edge: &Arc<Edge>,
    inside: Inside,
    ask: impl FnOnce(&Edge, &mut Behind<'_>) -> T + Send + 'static,
) -> Result<Option<T>, Refusal> {
    edge.limits().queues(&inside.1)?;
    let queued = Queued(edge.clone(), inside.1.clone());
    let counted = (inside, queued);
    let (tell, told) = oneshot::channel();
    let at = edge.clone();
    let job: Job = Box::new(move |behind| {
        if tell.is_closed() {
            return;
        }
        let answer = ask(&at, behind);
        behind.look();
        drop(counted);
        // A caller who left is told nothing.
        let _ = tell.send(answer);
    });
    // The line ends with the doors: not taken there, it is broken off.
    let _ = edge.line.send(job);
    Ok(told.await.ok())
}

/// Who shows sessions that are not known here yet: asked of identity first,
/// so that nobody is counted as a stranger, or as another. The session they
/// go on with, if it is somebody's, is then the only one shown. `false`:
/// it was broken off, or nothing is open behind the doors.
async fn known(
    edge: &Arc<Edge>,
    (caller, from): (&mut Caller, IpAddr),
    shown: &mut Shown,
    renewed: &mut Option<Session>,
) -> Result<bool, Refusal> {
    let inside = Inside::new(edge, (caller, from), Asks::default())?;
    let sessions = shown.clone();
    let found = in_line(edge, inside, move |_, b| b.whose(&sessions)).await?;
    let Some(found) = found else {
        return Ok(false);
    };
    let Some((person, session, new)) = found else {
        return Ok(true);
    };
    let mut limits = edge.limits();
    let both = [Some(&session), new.as_ref()];
    limits.learn(both.into_iter().flatten(), Some(&person));
    if let Some(new) = &new {
        limits.renewed(&session, new);
        *renewed = Some(Session::Is(new.clone()));
    }
    let session = new.unwrap_or(session);
    *caller = limits.person(&person, &session);
    shown.sessions = vec![session];
    limits.asked(caller, edge.now()).map(|()| true)
}

/// One request, to those behind the doors. `broken`: what is told where it
/// was broken off.
async fn behind<F>(
    edge: Arc<Edge>,
    asks: Asks,
    request: Request,
    ask: F,
    broken: fn(u64) -> Answered,
) -> Response
where
    F: FnOnce(&mut Behind<'_>, &Shown, &[u8], u64) -> Reply + Send + 'static,
{
    let n = edge.requests.fetch_add(1, Ordering::Relaxed) + 1;
    let mut renewed = None;
    let (mut response, kept) = match passed(&edge, asks, request, ask, n, &mut renewed).await {
        Ok(Some(reply)) => {
            if let Some(until) = reply.held {
                tokio::time::sleep_until(until.into()).await;
            }
            // It ended meanwhile: the browser may have another by now.
            if reply.who == Who::Nobody {
                renewed = None;
            }
            (respond_as(reply.answered.0, reply.written), reply.session)
        }
        Ok(None) => {
            let (told, failed) = broken(n);
            if let Some(failed) = failed {
                eprintln!("uniti: request {n}: {failed}");
            }
            (respond(told), None)
        }
        Err(r) if r.code.wait().is_some() => (edge.over(&r, n), None),
        Err(r) => (respond(refused(&r, n)), None),
    };
    // A new value of a session is given with every answer, a refusal too: the
    // one before ends soon.
    let kept = kept.or(renewed);
    if let Some(kept) = kept.and_then(|s| session::kept(&edge.cookie, &s)) {
        response.headers_mut().insert(header::SET_COOKIE, kept);
    }
    response
}

/// Past the limits, one after another. `None`: it was broken off.
async fn passed<F>(
    edge: &Arc<Edge>,
    asks: Asks,
    mut request: Request,
    ask: F,
    n: u64,
    renewed: &mut Option<Session>,
) -> Result<Option<Reply>, Refusal>
where
    F: FnOnce(&mut Behind<'_>, &Shown, &[u8], u64) -> Reply + Send + 'static,
{
    // Every request passes [`counted`] first.
    let Some(Sender(mut caller, from)) = request.extensions().get().cloned() else {
        return Ok(None);
    };
    let mut shown = session::shown(&edge.cookie, request.headers());
    if matches!(caller, Caller::Origin(_)) && !shown.sessions.is_empty() {
        // Not asked, nobody is told that they are not known.
        if !known(edge, (&mut caller, from), &mut shown, renewed).await? {
            return Ok(None);
        }
    }
    // One who is known holds a place while they send, which may be much; of
    // strangers at one address, none keeps the others waiting by sending
    // slowly.
    let (inside, body) = if let Caller::Person(person, _) = &caller {
        shown.counted = Some(person.clone());
        let inside = Inside::new(edge, (&caller, from), asks)?;
        (inside, whole(request, connection::BODY).await?)
    } else {
        DefaultBodyLimit::max(MOST_UNKNOWN).apply(&mut request);
        let body = whole(request, connection::BODY_UNKNOWN).await?;
        (Inside::new(edge, (&caller, from), asks)?, body)
    };
    in_line(edge, inside, move |edge, b| {
        let reply = ask(b, &shown, &body, n);
        count(edge, &reply, asks, (caller, from), &shown.sessions);
        if let Some(failed) = reply.answered.1 {
            eprintln!("uniti: request {n}: {failed}");
        }
        reply
    })
    .await
}

/// What an answer adds to the counts: whose the sessions are, what was not
/// recognised, and what the write gate rejected.
fn count(
    edge: &Edge,
    reply: &Reply,
    asks: Asks,
    (caller, from): (Caller, IpAddr),
    sessions: &[String],
) {
    let now = edge.now();
    let mut limits = edge.limits();
    let caller = match &reply.who {
        Who::NotAsked => caller,
        Who::Nobody => {
            limits.learn(sessions.iter(), None);
            caller
        }
        Who::Person(person, session) => {
            // Only what identity recognised: another put beside it, and sent
            // by others, would count as hers.
            limits.learn([session].into_iter(), Some(person));
            if let Some(Session::Is(renewed)) = &reply.session {
                limits.learn([renewed].into_iter(), Some(person));
                limits.renewed(session, renewed);
            }
            limits.person(person, session)
        }
    };
    let ((status, told), _) = &reply.answered;
    // A session that is none is no passkey that failed.
    if asks.proves && reply.who != Who::Nobody && *status == Code::NotRecognised.status() {
        limits.failed(&caller, from, now);
    }
    if doors_in_shape::rejected(told) {
        limits.rejected(&caller, now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn refused_with(method: Method, headers: &[(&'static str, &'static str)]) -> Option<Code> {
        let headers = headers
            .iter()
            .map(|(k, v)| {
                let name = axum::http::HeaderName::from_static(k);
                (name, HeaderValue::from_static(v))
            })
            .collect();
        refusal(&method, &headers, false).map(|r| r.code)
    }

    #[test]
    fn only_this_machine_and_its_own_pages_are_answered() {
        let host = ("host", "localhost:8080");
        let json = ("content-type", "application/json; charset=utf-8");
        let own = ("origin", "http://localhost:8080");
        assert_eq!(refused_with(Method::GET, &[host]), None);
        assert_eq!(refused_with(Method::POST, &[host, json, own]), None);
        for bad in [
            vec![],
            vec![("host", "evil.example")],
            vec![("host", "localhost.evil.example:8080")],
            vec![host, json, ("origin", "https://evil.example")],
            vec![host, json, ("origin", "null")],
            vec![host, json, ("origin", "http://localhost:9999")],
        ] {
            let code = refused_with(Method::POST, &bad);
            assert_eq!(code, Some(Code::NotRecognised), "{bad:?}");
        }
        for twice in [host, own, json] {
            let code = refused_with(Method::POST, &[host, json, own, twice]);
            assert_eq!(code, Some(Code::NotReadable), "{twice:?}");
        }
        let form = ("content-type", "text/plain");
        let code = refused_with(Method::POST, &[host, form]);
        assert_eq!(code, Some(Code::NotReadable));
    }
}
