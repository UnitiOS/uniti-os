//! **The program as a server runs it** (B-14): with its files beside it and
//! its settings in a file, asked as the proxy on that server asks. It founds
//! the organisation once; its founder comes in with the link of the log; and
//! they are still there when it starts again.

#[path = "../../components/c7-identity/passkey/tests/device.rs"]
mod device;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use device::Device;
use serde_json::{Value, json};

const HOST: &str = "uniti.example";

/// The package of a build, and a server's folder.
struct Server {
    at: PathBuf,
    listen: String,
}

struct Running {
    program: Child,
    log: Receiver<String>,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.program.kill();
        let _ = self.program.wait();
    }
}

fn copy_json(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a folder");
    for file in std::fs::read_dir(from).expect("a folder") {
        let file = file.expect("a file").path();
        if file.extension().is_some_and(|x| x == "json") {
            let name = file.file_name().expect("a name");
            std::fs::copy(&file, to.join(name)).expect("copied");
        }
    }
}

impl Server {
    /// `None` outside CI where the corpus is not there.
    fn new(name: &str) -> Option<Server> {
        let Some(corpus) = std::env::var_os("UNITI_CORPUS") else {
            assert!(std::env::var_os("CI").is_none(), "UNITI_CORPUS is not set");
            eprintln!("organisation: UNITI_CORPUS not set; skipped");
            return None;
        };
        let at = std::env::temp_dir().join(format!("uniti-server-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        let package = at.join("package");
        for (folder, files) in [
            (
                "shell",
                &["index.html", "main.js", "shell.css", "icon.svg"][..],
            ),
            (
                "login",
                &[
                    "login.html",
                    "login.js",
                    "login.css",
                    "confirm.html",
                    "confirm.js",
                    "modules.html",
                    "modules.js",
                    "passkeys.html",
                    "passkeys.js",
                    "allow.html",
                    "allow.js",
                ],
            ),
        ] {
            std::fs::create_dir_all(package.join(folder)).expect("a folder");
            for file in files {
                std::fs::write(package.join(folder).join(file), file).expect("written");
            }
        }
        std::fs::create_dir_all(at.join("state")).expect("a folder");
        std::fs::copy(env!("CARGO_BIN_EXE_uniti"), package.join("uniti")).expect("copied");
        let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
        let modules = package.join("modules");
        copy_json(&content.join("uniti-base"), &modules.join("uniti-base"));
        let words = Path::new(&corpus).join("standard");
        for of in ["party", "item", "payment"] {
            copy_json(&words.join(of), &modules.join(of));
        }
        // Those of the system itself, where they are there already.
        let built_in = content.join("built-in");
        if built_in.is_dir() {
            copy_json(&built_in, &modules.join("built-in"));
        }
        // A port nobody has now.
        let free = TcpListener::bind("127.0.0.1:0").expect("a port");
        let listen = free.local_addr().expect("an address").to_string();
        Some(Server { at, listen })
    }

    fn settle(&self, more: &str) {
        let settings = format!(
            "ADDRESS=https://{HOST}\nORGANISATION_NAME=PT Nusantara Sejahtera\n\
             TIME_ZONE=+07:00\nFOUNDER_NAME=Sari Wulandari\n{more}"
        );
        std::fs::write(self.at.join("organisation.env"), settings).expect("written");
    }

    fn starts(&self) -> Running {
        let mut program = Command::new(self.at.join("package/uniti"))
            .env("UNITI_LISTEN", &self.listen)
            .env("UNITI_ORGANISATION", self.at.join("organisation.env"))
            .env("STATE_DIRECTORY", self.at.join("state"))
            .stderr(Stdio::piped())
            .spawn()
            .expect("started");
        let told = BufReader::new(program.stderr.take().expect("its log"));
        let (tell, log) = channel();
        std::thread::spawn(move || {
            let lines = told.lines().map_while(Result::ok);
            lines.for_each(|line| drop(tell.send(line)));
        });
        Running { program, log }
    }

    /// Up, and healthy, as the updater asks.
    fn healthy(&self) -> bool {
        let since = Instant::now();
        while since.elapsed() < Duration::from_secs(60) {
            if let Some((200, _, body)) = self.asked(&format!(
                "GET /health HTTP/1.1\r\nhost: {}\r\nconnection: close\r\n\r\n",
                self.listen
            )) {
                return body == "ok dev\n";
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        false
    }

    fn asked(&self, request: &str) -> Option<(u16, String, String)> {
        let mut stream = TcpStream::connect(&self.listen).ok()?;
        stream.write_all(request.as_bytes()).ok()?;
        let mut all = String::new();
        stream.read_to_string(&mut all).ok()?;
        let (head, body) = all.split_once("\r\n\r\n")?;
        let status = head.split(' ').nth(1)?.parse().ok()?;
        Some((status, head.to_owned(), body.to_owned()))
    }

    /// As the proxy hands it on.
    fn post(&self, path: &str, body: &str, cookie: &str) -> (u16, Option<String>, Value) {
        let request = format!(
            "POST {path} HTTP/1.1\r\nhost: {HOST}\r\norigin: https://{HOST}\r\n{cookie}\
             x-forwarded-for: 192.0.2.7\r\nx-forwarded-proto: https\r\n\
             content-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        let (status, head, body) = self.asked(&request).expect("an answer");
        let kept = head.lines().find_map(|l| l.strip_prefix("set-cookie: "));
        let kept = kept.and_then(|c| c.split(';').next());
        let kept = kept.map(|c| format!("cookie: {c}\r\n"));
        (status, kept, serde_json::from_str(&body).expect("JSON"))
    }
}

impl Running {
    /// What it said until it served, or ended.
    fn said(&self) -> Vec<String> {
        let mut all = Vec::new();
        while let Ok(line) = self.log.recv_timeout(Duration::from_secs(60)) {
            let last = line.contains("serving") || line.contains("listening");
            all.push(line);
            if last {
                break;
            }
        }
        all
    }

    /// It ends by itself, and says why.
    fn refuses(mut self) -> String {
        let all = self.said().join("\n");
        let ended = self.program.wait().expect("ended");
        assert_eq!(ended.code(), Some(1), "{all}");
        all
    }
}

fn reader(page: &Value) -> [&str; 2] {
    let said = &page["frame"]["reader"];
    ["entity", "title"].map(|k| said[k].as_str().unwrap_or_else(|| panic!("{page}")))
}

#[test]
fn an_organisation_is_founded_once_and_there_at_every_start() {
    let Some(server) = Server::new("founded") else {
        return;
    };
    // Without settings: the health of the build, and nothing made.
    let running = server.starts();
    assert!(server.healthy());
    assert!(running.said()[0].contains("listening"));
    drop(running);
    let state = server.at.join("state");
    assert_eq!(std::fs::read_dir(&state).expect("there").count(), 0);

    // One whose founding was broken off is begun anew.
    let broken = state.join("organisation.founding");
    std::fs::create_dir_all(broken.join("kernel")).expect("made");
    std::fs::write(broken.join("kernel/half"), "half").expect("written");
    server.settle("");
    let running = server.starts();
    let said = running.said();
    assert!(server.healthy(), "{said:?}");
    assert!(!broken.exists());
    let links = said.iter().filter_map(|l| l.split_once("#invitation="));
    let links: Vec<_> = links.collect();
    assert_eq!(links.len(), 1, "{said:?}");
    assert_eq!(links[0].0, format!("uniti: open https://{HOST}/login"));
    let invitation = links[0].1;

    let mut phone = Device::new(1, &format!("https://{HOST}"));
    let shown = json!({ "invitation": invitation }).to_string();
    let (status, _, asked) = server.post("/login/invited", &shown, "");
    assert_eq!(status, 200, "{asked}");
    let answer = |asked: &Value, answer: String| {
        json!({ "question": asked["question"], "answer": answer }).to_string()
    };
    let made = phone.make(asked["ask"].as_str().expect("asked"));
    let (status, session, told) = server.post("/login/register", &answer(&asked, made), "");
    assert_eq!(status, 200, "{told}");
    let session = session.expect("a session");
    let (_, _, page) = server.post("/api/page", "{}", &session);
    let [sari, name] = reader(&page).map(str::to_owned);
    assert_eq!(name, "Sari Wulandari");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let of = std::fs::metadata(state.join("organisation")).expect("there");
        assert_eq!(of.permissions().mode() & 0o777, 0o700);
    }
    drop(running);

    // Started again, killed as it was, and with another name in the settings:
    // the same organisation, with no link; she is logged in, and logs in.
    server.settle("FOUNDER_EMAIL=budi@nusantara.example\n");
    let running = server.starts();
    let said = running.said();
    assert!(server.healthy(), "{said:?}");
    assert!(!said.iter().any(|l| l.contains("invitation")), "{said:?}");
    let (status, _, page) = server.post("/api/page", "{}", &session);
    assert_eq!((status, reader(&page)), (200, [&*sari, &*name]));
    let (_, _, asked) = server.post("/login/ask", "{}", "");
    let shown = phone.show(asked["ask"].as_str().expect("asked"));
    let (status, _, told) = server.post("/login/answer", &answer(&asked, shown), "");
    assert_eq!(status, 200, "{told}");
    drop(running);
    let _ = std::fs::remove_dir_all(&server.at);
}

#[test]
fn nothing_is_founded_over_what_is_there_nor_from_wrong_settings() {
    let Some(server) = Server::new("refused") else {
        return;
    };
    let place = server.at.join("state/organisation");
    server.settle("TIME_ZONE=+08:00\n");
    assert!(
        server
            .starts()
            .refuses()
            .contains("TIME_ZONE is said twice")
    );
    assert!(!place.exists());
    // What is there is no organisation: looked at by a person, never replaced.
    server.settle("");
    std::fs::create_dir_all(&place).expect("made");
    std::fs::write(place.join("kept"), "kept").expect("written");
    let said = server.starts().refuses();
    assert!(
        said.contains("the kernel in") && !said.contains("invitation"),
        "{said}"
    );
    assert_eq!(std::fs::read(place.join("kept")).expect("there"), b"kept");

    // One that is gone is missed, and no other founded in its place.
    std::fs::remove_dir_all(&place).expect("removed");
    std::fs::remove_file(server.at.join("state/organisation.founded")).expect("removed");
    let running = server.starts();
    let said = running.said();
    assert!(server.healthy(), "{said:?}");
    drop(running);
    let away = server.at.join("away");
    std::fs::rename(&place, &away).expect("moved");
    let said = server.starts().refuses();
    assert!(said.contains("put back from a copy"), "{said}");
    std::fs::rename(&away, &place).expect("moved");

    // A version of a module there that says something else: the build stops.
    let system = server.at.join("package/modules/uniti-base/system@v1.json");
    let text = std::fs::read_to_string(&system).expect("there");
    let changed = text.replacen("Holds a passkey not revoked", "Holds a passkey", 1);
    assert_ne!(changed, text);
    std::fs::write(&system, changed).expect("written");
    let said = server.starts().refuses();
    assert!(said.contains("a module of this build"), "{said}");
    let _ = std::fs::remove_dir_all(&server.at);
}
