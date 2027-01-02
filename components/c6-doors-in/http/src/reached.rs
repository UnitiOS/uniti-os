//! **Where what is served is reached, and who is let to the doors there**: a
//! trial by the name of this machine, over plain HTTP; an organisation at its
//! own address, over HTTPS, which a proxy on this machine ends (B-14: Caddy).
//! Nothing else differs between the two.
//!
//! - **A name that is not ours is not answered**, nor a page of another site;
//!   but for the health of the build, which whoever keeps the machine asks by
//!   its number.
//! - **Who visits is told by the proxy**, in the last place of
//!   `x-forwarded-for`, and believed of this machine alone: what a visitor
//!   writes there stands before it, and is not read.

use std::net::IpAddr;

use axum::http::{HeaderMap, HeaderValue, Method, header};
use doors_in_shape::{Code, Refusal};

use crate::limits::origin;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reached {
    /// A trial, on this port of this machine.
    Here(u16),
    /// An organisation: its host, and its port where it is not that of HTTPS.
    At(String),
}

/// The pages a person opens by an address; of these one under another name of
/// ours is given at the right one.
const PAGES: [&str; 6] = [
    "/",
    "/login",
    "/confirm",
    "/modules",
    "/passkeys",
    "/authorize",
];
const HEALTH: &str = "/health";

fn stranger(why: &str) -> Option<Refusal> {
    Some(Refusal {
        code: Code::NotRecognised,
        why: why.into(),
    })
}

impl Reached {
    /// An organisation's `address`, `https://` and a host; `None` for any
    /// other.
    pub fn at(address: &str) -> Option<Reached> {
        let host = address.strip_prefix("https://")?;
        let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-.:".contains(&b);
        let is = !host.is_empty() && host.bytes().all(plain);
        is.then(|| Reached::At(host.to_owned()))
    }

    /// The name of the cookie that keeps a session. A browser shares cookies
    /// between the ports of one machine, and more than one trial may run
    /// there; and it takes a name of this beginning from this host alone,
    /// over HTTPS, so that none beside it can put its own there.
    pub fn cookie(&self) -> String {
        match self {
            Reached::Here(port) => format!("uniti_{port}"),
            Reached::At(_) => "__Host-uniti".to_owned(),
        }
    }

    pub fn is_https(&self) -> bool {
        matches!(self, Reached::At(_))
    }

    /// Where a request comes from, as it is counted: `peer`, or whom the
    /// proxy says it hands on.
    pub fn visitor(&self, peer: IpAddr, headers: &HeaderMap) -> IpAddr {
        if !self.is_https() || !peer.is_loopback() {
            return peer;
        }
        let last = headers.get_all("x-forwarded-for").iter().next_back();
        let last = last.and_then(|v| v.to_str().ok()?.rsplit(',').next());
        let said = last.and_then(|v| v.trim().parse().ok());
        said.map_or(peer, origin)
    }

    /// A passkey is bound to a name, and a number is none: a page asked for
    /// by the machine's number, or over plain HTTP, is at this address, with
    /// what a client asks.
    pub fn elsewhere(
        &self,
        (method, headers): (&Method, &HeaderMap),
        (path, query): (&str, Option<&str>),
    ) -> Option<String> {
        if method != Method::GET || !PAGES.contains(&path) {
            return None;
        }
        let host = host(headers);
        let to = match self {
            Reached::Here(port) => (this_machine(host) && host_name(host) != "localhost")
                .then(|| format!("http://localhost:{port}"))?,
            Reached::At(own) => {
                (host != own || is_plain(headers)).then(|| format!("https://{own}"))?
            }
        };
        let asks = match query {
            Some(query) if path == "/authorize" => format!("?{query}"),
            _ => String::new(),
        };
        Some(format!("{to}{path}{asks}"))
    }

    /// Why a request reaches no door at all. `form`: the door says itself
    /// what it is sent.
    pub fn refusal(
        &self,
        (method, path): (&Method, &str),
        headers: &HeaderMap,
        form: bool,
    ) -> Option<Refusal> {
        // Said twice, which of the two is judged and which is meant may differ.
        for name in [header::HOST, header::ORIGIN, header::CONTENT_TYPE] {
            if headers.get_all(&name).iter().count() > 1 {
                return Some(Refusal {
                    code: Code::NotReadable,
                    why: format!("`{name}` is said once"),
                });
            }
        }
        // It tells the number of the build, and nothing of anybody.
        if self.is_https() && method == Method::GET && path == HEALTH {
            return None;
        }
        // A name of another site made to point at this machine is not ours.
        let host = host(headers);
        let (ours, scheme) = match self {
            Reached::Here(_) => (this_machine(host), "http://"),
            Reached::At(own) => (host == own && !is_plain(headers), "https://"),
        };
        if !ours {
            return stranger(match self {
                Reached::Here(_) => "a trial answers to the name of this machine only",
                Reached::At(_) => "this is answered at the organisation's own address only",
            });
        }
        if let Some(from) = headers.get(header::ORIGIN).map(|v| v.to_str().ok())
            && from.and_then(|o| o.strip_prefix(scheme)) != Some(host)
        {
            return stranger("no page of another site is answered");
        }
        // A browser says where every request that acts comes from; one that
        // shows a session and does not say it is not trusted.
        if method == Method::POST
            && headers.contains_key(header::COOKIE)
            && !headers.contains_key(header::ORIGIN)
        {
            return stranger("a request with a session says its origin");
        }
        // A form of another site can send text, and never says it is JSON.
        let kind = said(headers.get(header::CONTENT_TYPE));
        let kind = kind.split(';').next().unwrap_or_default().trim();
        if method == Method::POST && !form && !kind.eq_ignore_ascii_case("application/json") {
            return Some(Refusal {
                code: Code::NotReadable,
                why: "the body is sent as application/json".into(),
            });
        }
        None
    }
}

fn said(of: Option<&HeaderValue>) -> &str {
    of.and_then(|v| v.to_str().ok()).unwrap_or_default()
}

fn host(headers: &HeaderMap) -> &str {
    said(headers.get(header::HOST))
}

/// The proxy took it over plain HTTP.
fn is_plain(headers: &HeaderMap) -> bool {
    let scheme = said(headers.get("x-forwarded-proto"));
    scheme.eq_ignore_ascii_case("http")
}

/// A host without its port.
fn host_name(host: &str) -> &str {
    match host.rsplit_once(':') {
        Some((name, port)) if port.bytes().all(|b| b.is_ascii_digit()) => name,
        _ => host,
    }
}

fn this_machine(host: &str) -> bool {
    ["localhost", "127.0.0.1", "[::1]"].contains(&host_name(host))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(of: &[(&'static str, &'static str)]) -> HeaderMap {
        let of = of.iter().map(|(k, v)| {
            let name = axum::http::HeaderName::from_static(k);
            (name, HeaderValue::from_static(v))
        });
        of.collect()
    }

    fn refused_at(
        reached: &Reached,
        method: Method,
        of: &[(&'static str, &'static str)],
    ) -> Option<Code> {
        let refused = reached.refusal((&method, "/api/page"), &headers(of), false);
        refused.map(|r| r.code)
    }

    fn ours() -> Reached {
        Reached::at("https://uniti.example").expect("an address")
    }

    #[test]
    fn only_this_machine_and_its_own_pages_are_answered_in_a_trial() {
        let refused_with = |method, of: &[_]| refused_at(&Reached::Here(8080), method, of);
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

    #[test]
    fn an_organisation_is_answered_at_its_own_address_alone() {
        for none in [
            "http://uniti.example",
            "https://",
            "https://uniti.example/",
            "https://a@uniti.example",
            "uniti.example",
        ] {
            assert_eq!(Reached::at(none), None, "{none}");
        }
        let refused_with = |method, of: &[_]| refused_at(&ours(), method, of);
        let host = ("host", "uniti.example");
        let json = ("content-type", "application/json");
        let own = ("origin", "https://uniti.example");
        let https = ("x-forwarded-proto", "https");
        assert_eq!(refused_with(Method::POST, &[host, json, own, https]), None);
        for bad in [
            vec![json],
            vec![("host", "localhost:8080"), json],
            vec![("host", "192.0.2.7"), json],
            vec![("host", "www.uniti.example"), json],
            vec![host, json, ("origin", "http://uniti.example")],
            vec![host, json, ("origin", "https://www.uniti.example")],
            vec![host, json, own, ("x-forwarded-proto", "http")],
            vec![host, json, ("cookie", "__Host-uniti=x")],
        ] {
            let code = refused_with(Method::POST, &bad);
            assert_eq!(code, Some(Code::NotRecognised), "{bad:?}");
        }
        // Whoever keeps the machine asks it by its number.
        let number = headers(&[("host", "127.0.0.1:8080")]);
        let of = |path| ours().refusal((&Method::GET, path), &number, false);
        assert!(of("/health").is_none() && of("/").is_some());
    }

    #[test]
    fn a_page_is_given_at_the_right_name() {
        let get = |reached: &Reached, path, of: &[_]| {
            reached.elsewhere((&Method::GET, &headers(of)), (path, Some("a=b")))
        };
        let here = Reached::Here(8081);
        let to = get(&here, "/authorize", &[("host", "127.0.0.1:8081")]);
        assert_eq!(to.as_deref(), Some("http://localhost:8081/authorize?a=b"));
        assert_eq!(get(&here, "/", &[("host", "localhost:8081")]), None);
        assert_eq!(get(&here, "/", &[("host", "evil.example")]), None);
        let host = ("host", "uniti.example");
        assert_eq!(get(&ours(), "/login", &[host]), None);
        let plain = ("x-forwarded-proto", "http");
        for of in [vec![("host", "192.0.2.7")], vec![host, plain]] {
            let to = get(&ours(), "/login", &of);
            assert_eq!(to.as_deref(), Some("https://uniti.example/login"));
            assert_eq!(get(&ours(), "/api/page", &of), None);
        }
    }

    #[test]
    fn a_visitor_is_who_the_proxy_says_and_not_who_they_say() {
        let ip = |s: &str| s.parse::<IpAddr>().expect("an address");
        let here = ip("127.0.0.1");
        let said = headers(&[
            ("x-forwarded-for", "198.51.100.1"),
            ("x-forwarded-for", "198.51.100.2, 192.0.2.7"),
        ]);
        assert_eq!(ours().visitor(here, &said), ip("192.0.2.7"));
        // Of any other than this machine, and in a trial, it is not read.
        let other = ip("203.0.113.9");
        assert_eq!(ours().visitor(other, &said), other);
        assert_eq!(Reached::Here(8081).visitor(here, &said), here);
        for none in [
            headers(&[]),
            headers(&[("x-forwarded-for", "192.0.2.7, me")]),
        ] {
            assert_eq!(ours().visitor(here, &none), here);
        }
        // A home of the sixth version is one, as where no proxy stands.
        let six = headers(&[("x-forwarded-for", "2001:db8:1:2:3:4:5:6")]);
        assert_eq!(ours().visitor(here, &six), ip("2001:db8:1:2::"));
    }
}
