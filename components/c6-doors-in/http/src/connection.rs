//! **How long a connection may take** (F-57): whoever sends slowly, reads
//! slowly, or says nothing holds a place, and gives it back. HTTP itself is
//! the library's.

use std::io::ErrorKind;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::{Service, service_fn};
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::service::TowerToHyperService;
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{sleep, timeout};

use crate::edge::Edge;
use crate::limits::{TOLD_EVERY, origin};

/// For the head of a request, and for saying nothing between two.
const HEAD: Duration = Duration::from_secs(15);
/// The most a head holds.
const HEAD_BYTES: usize = 64 * 1024;
/// In all: then it takes no more requests, and what is on its way has as
/// long as a body.
const LIFE: Duration = Duration::from_secs(10 * 60);
/// For the body of a request; and of one whose sender is not known, who
/// sends little.
pub const BODY: Duration = Duration::from_secs(60);
pub const BODY_UNKNOWN: Duration = Duration::from_secs(15);

/// Where a request comes from, as it is counted.
#[derive(Clone, Copy)]
pub struct Origin(pub IpAddr);

/// A place taken by a connection, given back when it ends, however it does.
/// `None`: it is the proxy's.
struct Place(Arc<Edge>, Option<IpAddr>);

impl Drop for Place {
    fn drop(&mut self) {
        self.0.limits().disconnects(self.1);
    }
}

fn left(why: ErrorKind) -> bool {
    use ErrorKind::{ConnectionAborted, ConnectionRefused, ConnectionReset};
    matches!(why, ConnectionAborted | ConnectionRefused | ConnectionReset)
}

pub async fn serve(listener: TcpListener, edge: Arc<Edge>, doors: Router) {
    let doors = TowerToHyperService::new(doors);
    let log = edge.clone();
    tokio::spawn(async move {
        loop {
            sleep(TOLD_EVERY).await;
            log.tell();
        }
    });
    loop {
        let (stream, from) = match listener.accept().await {
            Ok((stream, from)) => (stream, origin(from.ip())),
            // The caller left already: nobody else waits for that.
            Err(e) if left(e.kind()) => continue,
            Err(_) => {
                // The machine has no more to give: tried again, and not at
                // once for ever.
                sleep(Duration::from_millis(100)).await;
                continue;
            }
        };
        let now = edge.now();
        let whose = (!edge.reached.is_https()).then_some(from);
        if !edge.limits().connects(whose, now) {
            edge.met("connections");
            continue; // closed, unread
        }
        let place = Place(edge.clone(), whose);
        let doors = doors.clone();
        tokio::spawn(async move {
            connection(stream, (&place.0, from), doors).await;
            drop(place);
        });
    }
}

async fn connection(
    stream: TcpStream,
    (edge, from): (&Edge, IpAddr),
    doors: TowerToHyperService<Router>,
) {
    let doors = service_fn(move |request: hyper::Request<Incoming>| {
        let mut request = request.map(Body::new);
        let from = edge.reached.visitor(from, request.headers());
        request.extensions_mut().insert(Origin(from));
        doors.call(request)
    });
    let mut http = http1::Builder::new();
    http.timer(TokioTimer::new())
        .header_read_timeout(HEAD)
        .max_buf_size(HEAD_BYTES);
    let mut served = std::pin::pin!(http.serve_connection(TokioIo::new(stream), doors));
    // What a caller breaks off is no fault of the system's.
    if timeout(LIFE, served.as_mut()).await.is_err() {
        served.as_mut().graceful_shutdown();
        let _ = timeout(BODY, served).await;
    }
}
