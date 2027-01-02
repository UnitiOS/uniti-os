//! The Uniti OS program.
//!
//! Started with nothing said, as on a server, it serves **the organisation the
//! server is for**, where its operator wrote one down ([`organisation`]). A
//! server with none does one thing: it answers its address of health with the
//! number of its build, so that installing by pull can check that a new build
//! runs before keeping it (implementation guide, *where v1 runs*, D-306 point
//! 3); that answer rests on the standard library alone.
//!
//! `uniti trial`, built with the feature `trial` and in no release, tries the
//! components on a developer's machine.

mod opening;
mod organisation;
#[cfg(feature = "trial")]
mod trial;

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

/// The number of this build, set by CI; `dev` for a build made by hand.
const BUILD: &str = match option_env!("UNITI_BUILD") {
    Some(build) => build,
    None => "dev",
};

/// Where the program listens unless `UNITI_LISTEN` says otherwise.
const DEFAULT_LISTEN: &str = "127.0.0.1:8080";

/// The most bytes read of one request: enough for its head, nothing more.
const MAX_REQUEST: usize = 8 * 1024;

fn main() {
    let given: Vec<String> = std::env::args().skip(1).collect();
    match given.split_first() {
        None => {}
        #[cfg(feature = "trial")]
        Some((command, given)) if command == "trial" => {
            if let Err(why) = trial::with_room(BUILD, given) {
                eprintln!("uniti: {why}");
                std::process::exit(1);
            }
            return;
        }
        Some((command, _)) => {
            eprintln!("uniti: no command {command:?}");
            std::process::exit(2);
        }
    }
    let address = std::env::var("UNITI_LISTEN").unwrap_or_else(|_| DEFAULT_LISTEN.to_owned());
    let served = organisation::Settings::read().and_then(|of| match of {
        Some(of) => organisation::with_room(BUILD, &address, &of).map(|()| true),
        None => Ok(false),
    });
    match served {
        Ok(true) => return,
        Ok(false) => {}
        // Settings that are wrong are said, and never passed over.
        Err(why) => {
            eprintln!("uniti: {why}");
            std::process::exit(1);
        }
    }
    let listener = match TcpListener::bind(&address) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("uniti: cannot listen on {address}: {error}");
            std::process::exit(1);
        }
    };
    eprintln!("uniti: build {BUILD}, listening on {address}");
    for stream in listener.incoming().flatten() {
        thread::spawn(move || serve(stream));
    }
}

/// Answers one connection, then closes it.
fn serve(mut stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let head = read_head(&mut stream);
    let _ = stream.write_all(&respond(&head));
}

/// Reads until the end of the request's head, or until the limit.
fn read_head(stream: &mut TcpStream) -> Vec<u8> {
    let mut head = Vec::new();
    let mut buffer = [0_u8; 1024];
    while head.len() < MAX_REQUEST {
        match stream.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(read) => {
                head.extend_from_slice(&buffer[..read]);
                if head.windows(4).any(|window| window == b"\r\n\r\n") {
                    break;
                }
            }
        }
    }
    head
}

/// The answer to a request's head: `ok <build>` at `/health`, nothing else.
fn respond(head: &[u8]) -> Vec<u8> {
    let first_line = head.split(|&byte| byte == b'\n').next().unwrap_or_default();
    let mut parts = first_line.split(|&byte| byte == b' ');
    let (method, path) = (parts.next(), parts.next());
    let (status, body) = match (method, path) {
        (Some(b"GET"), Some(b"/health")) => ("200 OK", format!("ok {BUILD}\n")),
        (Some(b"GET"), Some(_)) => ("404 Not Found", "not found\n".to_owned()),
        _ => ("400 Bad Request", "bad request\n".to_owned()),
    };
    format!(
        "HTTP/1.1 {status}\r\ncontent-type: text/plain; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    )
    .into_bytes()
}

#[cfg(test)]
mod tests {
    use super::respond;

    fn answer(request: &str) -> String {
        String::from_utf8(respond(request.as_bytes())).expect("the answer is text")
    }

    #[test]
    fn health_answers_ok_with_the_build() {
        let answer = answer("GET /health HTTP/1.1\r\nhost: x\r\n\r\n");
        assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(answer.ends_with(&format!("\r\n\r\nok {}\n", super::BUILD)));
    }

    #[test]
    fn another_path_is_not_found() {
        assert!(answer("GET /other HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 404 "));
    }

    #[test]
    fn anything_else_is_a_bad_request() {
        assert!(answer("POST /health HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 400 "));
        assert!(answer("").starts_with("HTTP/1.1 400 "));
    }
}
