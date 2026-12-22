//! `uniti trial <new folder> <the shell, built> <folder of modules>...` — **a trial
//! organisation on this machine** (B-13): what the modules say, tried as a
//! person meets it, before there is a login. Opens every component in a
//! folder of its own, and hands them to the doors in, which found the
//! organisation and serve it to this machine alone.

use std::net::TcpListener;
use std::path::{Path, PathBuf};

use doors_in::{Opened, Shell, Trial};

/// Where a trial listens unless `UNITI_LISTEN` says otherwise.
const DEFAULT_LISTEN: &str = "127.0.0.1:8081";

/// The example organisation of the guide.
fn nusantara(shell: Shell) -> Trial {
    Trial {
        organisation: "PT Nusantara Sejahtera".into(),
        time_zone: "+07:00".into(),
        founder: "Sari Wulandari".into(),
        email: Some("sari@nusantara.example".into()),
        application: "demo/trial@v1".into(),
        shell,
    }
}

/// Serves until the program is stopped; or says why it does not.
pub fn run(build: &'static str, given: &[String]) -> Result<(), String> {
    let (folder, shell, modules) = match given {
        [folder, shell, modules @ ..] if !modules.is_empty() => {
            (Path::new(folder), Path::new(shell), modules)
        }
        _ => {
            let how = "uniti trial <new folder> <the shell, built> <folder of modules>...";
            return Err(how.into());
        }
    };
    let file = |name: &str| {
        let path = shell.join(name);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    let shell = Shell {
        page: file("index.html")?,
        script: file("main.js")?,
        style: file("shell.css")?,
        icon: file("icon.svg")?,
    };
    // Never into a folder that holds something: a trial starts from nothing.
    std::fs::create_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let mut documents = Vec::new();
    for from in modules {
        for path in json_files(Path::new(from))? {
            let text = std::fs::read_to_string(&path);
            documents.push(text.map_err(|e| format!("{}: {e}", path.display()))?);
        }
    }

    let graph = model_store::start::open(&folder.join("models"));
    // Lent to every component for as long as the program runs.
    let graph: &'static _ = Box::leak(Box::new(graph.map_err(|e| e.to_string())?));
    let all: Vec<&str> = documents.iter().map(String::as_str).collect();
    module_lifecycle::start::bring_in(graph, &all).map_err(|e| e.to_string())?;
    let at = folder.join("kernel");
    let kernel = kernel::door_9::birth(&at, kernel::door_9::Kind::Test, "+00:00");
    let kernel = kernel.map_err(|e| e.to_string())?;
    let releases = read_gate::start::releases(&kernel).map_err(|e| e.to_string())?;
    let opened = Opened {
        kernel,
        graph,
        sets: module_lifecycle::start::sets(graph),
        clock: reactions_and_clock::start::clock(),
        releases,
    };

    let address = std::env::var("UNITI_LISTEN").unwrap_or_else(|_| DEFAULT_LISTEN.to_owned());
    let listener = TcpListener::bind(&address);
    let listener = listener.map_err(|e| format!("cannot listen on {address}: {e}"))?;
    let of = nusantara(shell);
    eprintln!("uniti: build {build}, a trial of {}", of.organisation);
    eprintln!("uniti: whoever opens it is taken for {}", of.founder);
    doors_in::start::trial(listener, build, opened, &of).map_err(|e| e.to_string())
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
