//! The network's side: which door a request names, who may reach it, and
//! what every answer carries. No meaning is read here, and none is kept.

use std::net::TcpListener;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::rejection::{BytesRejection, PathRejection};
use axum::extract::{DefaultBodyLimit, Path, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::{MethodRouter, get, post};
use doors_in_shape::{Code, Refusal, refused};
use identity::door_8;
use shared::canonical::canonical;
use shared::json::Json;

use crate::session::{self, Reply, Shown};
use crate::{Answered, Behind, Confirm, Login, Own, Shell};

/// The body of a request (D-199).
const MOST: usize = 10 * 1024 * 1024;

struct Edge {
    build: &'static str,
    behind: Mutex<Behind>,
    /// Of the cookie that keeps a session.
    cookie: String,
    /// The number of each request, told with a fault (D-240).
    requests: AtomicU64,
}

pub fn serve(
    listener: TcpListener,
    build: &'static str,
    behind: Behind,
    shell: &Shell,
) -> std::io::Result<()> {
    let port = listener.local_addr()?.port();
    let login = door_8::pages(&behind.0.people).clone();
    let ask = |door| post(move |s, h, b| login_door(s, door, h, b));
    let confirm = |door| post(move |s, h, b| confirm_door(s, door, h, b));
    let own = |door| post(move |s, h, b| own_door(s, door, h, b));
    let edge = Arc::new(Edge {
        build,
        behind: Mutex::new(behind),
        cookie: session::name(port),
        requests: AtomicU64::new(0),
    });
    let doors = Router::new()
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
        .route("/confirm/show", confirm(Confirm::Show))
        .route("/confirm/ask", confirm(Confirm::Ask))
        .route("/confirm/answer", confirm(Confirm::Answer))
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
        .route("/api/action/{owner}/{module}/{kind}", post(action))
        .fallback(no_door)
        .method_not_allowed_fallback(no_door)
        .layer(DefaultBodyLimit::max(MOST))
        .layer(middleware::from_fn(guard))
        .layer(middleware::from_fn(move |r, n| one_name(port, r, n)))
        .with_state(edge);
    listener.set_nonblocking(true)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()?;
    runtime.block_on(async {
        let listener = tokio::net::TcpListener::from_std(listener)?;
        axum::serve(listener, doors).await
    })
}

/// A passkey is bound to a name, and `127.0.0.1` is none: a page asked for
/// by the machine's number is given by its name.
async fn one_name(port: u16, request: Request, next: Next) -> Response {
    let host = request.headers().get(header::HOST);
    let host = host.and_then(|h| h.to_str().ok()).unwrap_or_default();
    let page = ["/", "/login", "/confirm", "/passkeys"].contains(&request.uri().path());
    if request.method() != Method::GET || !page || !this_machine(host) || named(host) {
        return next.run(request).await;
    }
    let mut response = Response::new(Body::empty());
    *response.status_mut() = StatusCode::TEMPORARY_REDIRECT;
    let to = format!("http://localhost:{port}{}", request.uri().path());
    if let Ok(to) = HeaderValue::from_str(&to) {
        response.headers_mut().insert(header::LOCATION, to);
    }
    response
}

/// Before any door: the caller is on this machine, and is no page of another
/// site. After it: what every answer carries.
async fn guard(request: Request, next: Next) -> Response {
    let mut response = match refusal(request.method(), request.headers()) {
        Some(r) => respond(refused(&r, 0)),
        None => next.run(request).await,
    };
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

fn refusal(method: &Method, headers: &HeaderMap) -> Option<Refusal> {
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
    if method == Method::POST && !kind.eq_ignore_ascii_case("application/json") {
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

fn respond((status, body): (u16, Json)) -> Response {
    let mut response = Response::new(Body::from(canonical(&body)));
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

type Sent = Result<Bytes, BytesRejection>;

type Asked = State<Arc<Edge>>;

type Kind = Result<Path<(String, String, String)>, PathRejection>;

async fn page(State(edge): Asked, headers: HeaderMap, body: Sent) -> Response {
    let broken = |n| crate::fault("page: broken off behind the doors", n);
    let ask = |b: &mut Behind, shown: &Shown, body: &[u8], n| {
        b.person(shown, n, |b, who| b.page(who, body, n))
    };
    behind(edge, &headers, body, ask, broken).await
}

async fn action(State(edge): Asked, kind: Kind, headers: HeaderMap, body: Sent) -> Response {
    let Ok(Path((owner, module, kind))) = kind else {
        return no_door().await;
    };
    let kind = format!("{owner}/{module}/{kind}");
    let ask = move |b: &mut Behind, shown: &Shown, body: &[u8], n| {
        b.person(shown, n, |b, who| b.action(who, &kind, body, n))
    };
    behind(edge, &headers, body, ask, crate::unknown).await
}

async fn to_confirm(State(edge): Asked, kind: Kind, headers: HeaderMap, body: Sent) -> Response {
    let Ok(Path((owner, module, kind))) = kind else {
        return no_door().await;
    };
    let kind = format!("{owner}/{module}/{kind}");
    let broken = |n| crate::fault("a link to confirm: broken off behind the doors", n);
    let ask = move |b: &mut Behind, shown: &Shown, body: &[u8], n| {
        b.person(shown, n, |b, who| b.confirm_at(who, &kind, body, n))
    };
    behind(edge, &headers, body, ask, broken).await
}

async fn confirm_door(
    State(edge): Asked,
    door: Confirm,
    headers: HeaderMap,
    body: Sent,
) -> Response {
    let ask = move |b: &mut Behind, shown: &Shown, body: &[u8], n| {
        b.person(shown, n, |b, who| b.confirm(who, door, body, n))
    };
    behind(edge, &headers, body, ask, crate::unknown).await
}

async fn own_door(State(edge): Asked, door: Own, headers: HeaderMap, body: Sent) -> Response {
    let ask = move |b: &mut Behind, shown: &Shown, body: &[u8], n| {
        b.person(shown, n, |b, who| b.passkeys(who, door, body, n))
    };
    behind(edge, &headers, body, ask, crate::unknown).await
}

async fn login_door(State(edge): Asked, door: Login, headers: HeaderMap, body: Sent) -> Response {
    let broken = |n| crate::fault("login: broken off behind the doors", n);
    let ask = move |b: &mut Behind, shown: &Shown, body: &[u8], n| b.login(door, shown, body, n);
    behind(edge, &headers, body, ask, broken).await
}

async fn out(State(edge): Asked, headers: HeaderMap, body: Sent) -> Response {
    let broken = |n| crate::fault("logging out: broken off behind the doors", n);
    let ask = |b: &mut Behind, shown: &Shown, _: &[u8], n| b.out(shown, n);
    behind(edge, &headers, body, ask, broken).await
}

/// One request at a time goes behind the doors, off the network's thread:
/// the kernel has one writer, and its disk is waited for. `broken`: what is
/// told where it was broken off.
async fn behind<F>(
    edge: Arc<Edge>,
    headers: &HeaderMap,
    body: Sent,
    ask: F,
    broken: fn(u64) -> Answered,
) -> Response
where
    F: FnOnce(&mut Behind, &Shown, &[u8], u64) -> Reply + Send + 'static,
{
    let n = edge.requests.fetch_add(1, Ordering::Relaxed) + 1;
    let body = match body {
        Ok(body) => body,
        Err(e) => {
            let (code, why) = match e.status() == StatusCode::PAYLOAD_TOO_LARGE {
                true => (Code::TooLarge, "a request holds at most 10 MB"),
                false => (Code::NotReadable, "the body did not arrive whole"),
            };
            let why = why.into();
            return respond(refused(&Refusal { code, why }, n));
        }
    };
    let shown = session::shown(&edge.cookie, headers);
    let of = edge.clone();
    let asked = tokio::task::spawn_blocking(move || {
        // After a panic behind the doors nothing there is trusted any more:
        // every request is a fault until the program is started again.
        let mut behind = of.behind.lock().ok()?;
        Some(ask(&mut behind, &shown, &body, n))
    });
    let reply = match asked.await {
        Ok(Some(reply)) => reply,
        _ => broken(n).into(),
    };
    let (answer, failed) = reply.answered;
    if let Some(failed) = failed {
        eprintln!("uniti: request {n}: {failed}");
    }
    let mut response = respond(answer);
    let kept = reply.session.and_then(|s| session::kept(&edge.cookie, &s));
    if let Some(kept) = kept {
        response.headers_mut().insert(header::SET_COOKIE, kept);
    }
    response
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
        refusal(&method, &headers).map(|r| r.code)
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
