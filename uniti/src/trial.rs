//! `uniti trial <folder> <the shell, built> <the login page, built> <folder
//! of modules>...` — **a trial organisation on this machine** (B-13): what
//! the modules say, tried as a person meets it. Opens every component in the
//! folder, and hands them to the doors in, which serve them to this machine
//! alone.
//!
//! In a new folder the organisation is founded, and its founder's link shown
//! once, with which they register a passkey — another in its place where the
//! trial was stopped before; a folder with a trial in it is
//! opened again, its people logging in with the passkeys they have.

mod stand_in;

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use doors_in::start::Again;
use doors_in::{Opened, Shell};
use identity::{Pages, People, With, door_13};
use kernel::{Id, Kernel, Value};

/// Where a trial listens unless `UNITI_LISTEN` says otherwise.
const DEFAULT_LISTEN: &str = "127.0.0.1:8081";
/// The birth package, and the modules tried.
const APPLICATION: &str = "demo/trial@v1";

/// The example organisation of the guide.
fn nusantara(address: &str) -> door_13::Founding {
    door_13::Founding {
        name: "PT Nusantara Sejahtera".into(),
        time_zone: "+07:00".into(),
        founder_name: "Sari Wulandari".into(),
        founder_email: Some("sari@nusantara.example".into()),
        shell: format!("{address}/"),
    }
}

fn founder(address: &str, invitation: &str) -> String {
    format!("{address}/login#invitation={invitation}")
}

/// The folders of the kernel and of the graph, in the trial's.
const KERNEL: &str = "kernel";
const MODELS: &str = "models";

/// Those who come to the trial; the one client they know is its own
/// stand-in, and no real one (F-75).
fn people(folder: &Path, address: &str, pages: &Pages) -> Result<People, String> {
    let mut people = identity::start::open(folder, address, pages.clone())?;
    let known = identity::start::knows(&mut people, stand_in::CLIENT, &stand_in::document());
    known.map_err(|e| format!("the stand-in agent: {e:?}"))?;
    Ok(people)
}

/// Where a trial is kept, to open it again after a fault, as if the program
/// were started again (F-59) — but for the founder's link: the one shown
/// stays good.
struct Trial<'a> {
    folder: &'a Path,
    address: &'a str,
    pages: Pages,
    /// Carrying out what waited broke the program off: left, for else every
    /// opening would break off so. Each login's own is tried when it is used.
    left: AtomicBool,
}

impl Again for Trial<'_> {
    fn stuck(&self, kernel: &Kernel) -> bool {
        kernel::start::stuck(kernel)
    }

    fn has_room(&self, kernel: &Kernel) -> bool {
        kernel::start::has_room(kernel)
    }

    fn open(&self, serve: &mut dyn FnMut(Opened<'_>)) -> Result<(), &'static str> {
        fn part<E>(name: &'static str) -> impl FnOnce(E) -> &'static str {
            move |_| name
        }
        let graph = model_store::start::open(&self.folder.join(MODELS));
        let graph = graph.map_err(part("the graph"))?;
        let people = people(self.folder, self.address, &self.pages);
        let people = people.map_err(part("identity"))?;
        let kernel = kernel::start::open_again(&self.folder.join(KERNEL));
        let kernel = kernel.map_err(part("the kernel"))?;
        let releases = read_gate::start::releases(&kernel);
        let mut opened = Opened {
            graph: &graph,
            sets: module_lifecycle::start::sets(&graph),
            clock: reactions_and_clock::start::clock(),
            releases: releases.map_err(part("the record of releases"))?,
            kernel,
            people,
        };
        if self.left.swap(true, Ordering::Relaxed) {
            eprintln!("uniti: what waits to be registered or revoked is left as it is");
        } else {
            catch_up(&mut opened);
            self.left.store(false, Ordering::Relaxed);
        }
        serve(opened);
        Ok(())
    }
}

/// What was broken off is carried out. What cannot be recorded now waits on;
/// who can log in still reads.
fn catch_up(opened: &mut Opened<'_>) {
    let mut with = With {
        kernel: &mut opened.kernel,
        graph: opened.graph,
        sets: &opened.sets,
        clock: &opened.clock,
        releases: &mut opened.releases,
    };
    if let Err(why) = identity::start::catch_up(&mut opened.people, &mut with) {
        eprintln!("uniti: a passkey waits to be registered or revoked: {why:?}");
    }
}

/// An agent proposes three things to the founder (B-32), at a later second
/// than the founding.
fn example(opened: &mut Opened<'_>, founder: (&Id, i64)) -> Result<(), String> {
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let text = |of: &str| Value::Text {
        text: of.to_owned(),
        lang: None,
    };
    let seats = |of: &str| Value::Number {
        number: of.into(),
        unit: None,
    };
    let all = vec![
        door_13::Proposed {
            kind: "demo/boat-hire/record_boat",
            entity: "boat",
            founder: false,
            given: vec![
                ("name", text("Elang Laut")),
                ("berth", text("Dermaga 3")),
                ("seats", seats("8")),
            ],
            reason: "You asked me to put the new boat on the list.",
        },
        door_13::Proposed {
            kind: "uniti-base/system/record_person",
            entity: "person",
            founder: false,
            given: vec![
                ("name", text("Budi Santoso")),
                ("email", text("budi@nusantara.example")),
            ],
            reason: "You told me that Budi begins next week.",
        },
    ];
    // Nothing personal, which an agent in a chat proposes no change of (F-71).
    let berth = door_13::Corrected {
        kind: "demo/boat-hire/record_boat",
        entity: "boat",
        given: vec![
            ("name", text("Bintang Timur")),
            ("berth", text("Dermaga 1")),
            ("seats", seats("6")),
        ],
        property: "demo/boat-hire/berth",
        to: text("Dermaga 5"),
        reason: "The harbour's letter you showed me gives this berth.",
    };
    let mut with = With {
        kernel: &mut opened.kernel,
        graph: opened.graph,
        sets: &opened.sets,
        clock: &opened.clock,
        releases: &mut opened.releases,
    };
    door_13::example_correcting(&mut with, founder, all, vec![berth]).map(drop)
}

/// All of it on a thread with the room the deepest answer takes (F-39).
pub fn with_room(build: &'static str, given: &[String]) -> Result<(), String> {
    let ran = evaluator::start::with_room(|| run(build, given));
    ran.map_err(|e| format!("no thread to run on: {e}"))?
}

/// Serves until the program is stopped; or says why it does not.
fn run(build: &'static str, given: &[String]) -> Result<(), String> {
    let (folder, shell, login, modules) = match given {
        [folder, shell, login, modules @ ..] if !modules.is_empty() => (
            Path::new(folder),
            Path::new(shell),
            Path::new(login),
            modules,
        ),
        _ => {
            let how = "uniti trial <folder> <the shell, built> <the login page, built> \
                       <folder of modules>...";
            return Err(how.into());
        }
    };
    let file = |of: &Path, name: &str| {
        let path = of.join(name);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    let shell = Shell {
        page: file(shell, "index.html")?,
        script: file(shell, "main.js")?,
        style: file(shell, "shell.css")?,
        icon: file(shell, "icon.svg")?,
    };
    let pages = Pages {
        page: file(login, "login.html")?,
        script: file(login, "login.js")?,
        style: file(login, "login.css")?,
        confirm_page: file(login, "confirm.html")?,
        confirm_script: file(login, "confirm.js")?,
        passkeys_page: file(login, "passkeys.html")?,
        passkeys_script: file(login, "passkeys.js")?,
        allow_page: file(login, "allow.html")?,
        allow_script: file(login, "allow.js")?,
    };
    let mut documents = Vec::new();
    for from in modules {
        for path in json_files(Path::new(from))? {
            let text = std::fs::read_to_string(&path);
            documents.push(text.map_err(|e| format!("{}: {e}", path.display()))?);
        }
    }

    let address = std::env::var("UNITI_LISTEN").unwrap_or_else(|_| DEFAULT_LISTEN.to_owned());
    let listener = TcpListener::bind(&address);
    let listener = listener.map_err(|e| format!("cannot listen on {address}: {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let address = format!("http://localhost:{port}");

    // Where the program broke off, and never the words of it, which may hold a
    // value (D-230).
    std::panic::set_hook(Box::new(|broken| match broken.location() {
        Some(at) => eprintln!("uniti: broken off at {}, line {}", at.file(), at.line()),
        None => eprintln!("uniti: broken off"),
    }));
    // Never into a folder that holds something else.
    let at = folder.join(KERNEL);
    let again = at.is_dir();
    if !again {
        std::fs::create_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    let graph = model_store::start::open(&folder.join(MODELS));
    let graph = &graph.map_err(|e| e.to_string())?;
    let sets = module_lifecycle::start::sets(graph);
    let clock = reactions_and_clock::start::clock();
    let mut people = people(folder, &address, &pages)?;
    let (kernel, founder_is, link) = if again {
        let kernel = kernel::start::open(&at).map_err(|e| e.to_string())?;
        let again = door_13::invite_again(&mut people).map_err(|e| format!("{e:?}"))?;
        let link = again.map_or(format!("{address}/"), |i| founder(&address, &i));
        (kernel, None, link)
    } else {
        let all: Vec<&str> = documents.iter().map(String::as_str).collect();
        module_lifecycle::start::bring_in(graph, &all).map_err(|e| e.to_string())?;
        let with = (graph, &sets, &clock);
        let of = nusantara(&address);
        let founded = door_13::trial(&mut people, &at, with, &of, APPLICATION);
        let founded = founded.map_err(|e| e.to_string())?;
        let link = founder(&address, &founded.invitation);
        (founded.kernel, Some((founded.founder, founded.at)), link)
    };
    let releases = read_gate::start::releases(&kernel).map_err(|e| e.to_string())?;
    let mut opened = Opened {
        kernel,
        graph,
        sets,
        clock,
        releases,
        people,
    };
    catch_up(&mut opened);
    if let Some((founder, at)) = founder_is
        && let Err(why) = example(&mut opened, (&founder, at))
    {
        eprintln!("uniti: no agent proposes anything in this trial: {why}");
    }

    eprintln!("uniti: build {build}, a trial in {}", folder.display());
    if link.contains('#') {
        eprintln!(
            "uniti: for its founder, once, within 72 hours of the founding (then begin a new trial):"
        );
    }
    eprintln!("uniti: open {link}");
    match stand_in::listen(port) {
        Ok(link) => {
            eprintln!(
                "uniti: then, as an agent would send you there, to allow a stand-in for one:"
            );
            eprintln!("uniti: agent {link}");
        }
        Err(why) => eprintln!("uniti: no agent asks to come in, in this trial: {why}"),
    }
    let again = Trial {
        folder,
        address: &address,
        pages,
        left: AtomicBool::new(false),
    };
    let served = doors_in::start::trial(listener, build, opened, &again, &shell);
    served.map_err(|e| e.to_string())
}

fn json_files(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let why = |e: std::io::Error| format!("{}: {e}", folder.display());
    let mut out = Vec::new();
    for file in std::fs::read_dir(folder).map_err(why)? {
        let path = file.map_err(why)?.path();
        if path.extension().is_some_and(|x| x == "json") {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}
