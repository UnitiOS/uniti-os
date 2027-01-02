//! **The organisation a server is for**: founded at the first start, and
//! opened at every later one, from the settings its operator writes on the
//! server. Without them nothing is served but the health of the build.
//!
//! - **Never founded over one that is there**: it is made beside its place,
//!   and put there whole; what is in its place is opened, or the program
//!   stops and says why. Nor in the place of one that is gone: a mark beside it
//!   says that there was one.
//! - Its files — the shell, identity's pages, the modules — stand beside the
//!   program, in the package of the build.
//! - It listens to this machine alone; a proxy there ends HTTPS (B-14).
//! - Every module of the package is brought into the store at every start, so
//!   that a later build can bring a new version. **None is installed by
//!   itself**: a person does that.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use doors_in::Opened;
use identity::{Pages, People, door_13};
use model_store::ModelStore;

use crate::opening::{self, DRAFTS, KERNEL, Kept, MODELS};

/// The settings, unless `UNITI_ORGANISATION` names another file.
const SETTINGS: &str = "/etc/uniti/organisation.env";
/// Where the system keeps its state, unless systemd says otherwise.
const STATE: &str = "/var/lib/uniti";
/// Its folder there; and where it is made.
const FOLDER: &str = "organisation";
const MADE_IN: &str = "organisation.founding";
/// Says that one was founded here, wherever it is now.
const FOUNDED: &str = "organisation.founded";

const ADDRESS: &str = "ADDRESS";
const NAME: &str = "ORGANISATION_NAME";
const TIME_ZONE: &str = "TIME_ZONE";
const FOUNDER: &str = "FOUNDER_NAME";
const EMAIL: &str = "FOUNDER_EMAIL";

/// What the operator says of the organisation.
#[derive(Debug, PartialEq, Eq)]
pub struct Settings {
    /// `https://` and its name: the one passkeys are bound to.
    address: String,
    name: String,
    time_zone: String,
    founder_name: String,
    founder_email: Option<String>,
}

impl Settings {
    /// `None`: there are none, so this server is for no organisation.
    pub fn read() -> Result<Option<Settings>, String> {
        let at = std::env::var_os("UNITI_ORGANISATION");
        let at = at.map_or_else(|| PathBuf::from(SETTINGS), PathBuf::from);
        let told = |e: &dyn std::fmt::Display| format!("{}: {e}", at.display());
        match std::fs::read_to_string(&at) {
            Ok(text) => Settings::parse(&text).map(Some).map_err(|e| told(&e)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(told(&e)),
        }
    }

    /// One `NAME=value` a line, as in any file of settings of a server; its
    /// value may stand in quotes. What is wrong is told by its name alone.
    fn parse(text: &str) -> Result<Settings, String> {
        let mut all = BTreeMap::new();
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (name, value) = line
                .split_once('=')
                .ok_or_else(|| format!("line {} is no NAME=value", n + 1))?;
            let (name, value) = (name.trim(), value.trim());
            if ![ADDRESS, NAME, TIME_ZONE, FOUNDER, EMAIL].contains(&name) {
                return Err(format!("there is no setting {name}"));
            }
            let bare = ['"', '\''].into_iter().find_map(|q| {
                let inside = value.strip_prefix(q)?.strip_suffix(q)?;
                Some(inside.to_owned())
            });
            let value = bare.unwrap_or_else(|| value.to_owned());
            if all.insert(name.to_owned(), value).is_some() {
                return Err(format!("{name} is said twice"));
            }
        }
        let mut of = |name: &str| all.remove(name).filter(|v| !v.is_empty());
        let email = of(EMAIL);
        let mut must = |name: &str| of(name).ok_or_else(|| format!("{name} is not said"));
        Ok(Settings {
            address: must(ADDRESS)?,
            name: must(NAME)?,
            time_zone: must(TIME_ZONE)?,
            founder_name: must(FOUNDER)?,
            founder_email: email,
        })
    }
}

/// Those who come. No client of an agent is known, so that none is allowed
/// (B-25).
fn people(folder: &Path, address: &str, pages: &Pages) -> Result<People, String> {
    identity::start::open(folder, address, pages.clone())
}

/// For the system's own user alone.
fn make(folder: &Path) -> std::io::Result<()> {
    let mut making = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut making, 0o700);
    making.create(folder)
}

/// Founds the organisation beside its place, and puts it there whole.
fn found(
    state: &Path,
    folder: &Path,
    of: &Settings,
    (pages, documents): (&Pages, &[&str]),
) -> Result<(), String> {
    let at = state.join(MADE_IN);
    let told = |e: std::io::Error| format!("{}: {e}", at.display());
    // One broken off was never served: nobody has anything in it.
    match std::fs::remove_dir_all(&at) {
        Err(e) if e.kind() != ErrorKind::NotFound => return Err(told(e)),
        _ => make(&at).map_err(told)?,
    }
    let invitation = {
        let graph = open_graph(&at, documents)?;
        let sets = module_lifecycle::start::sets(&graph);
        let clock = reactions_and_clock::start::clock();
        let mut people = people(&at, &of.address, pages)?;
        let founding = door_13::Founding {
            name: of.name.clone(),
            time_zone: of.time_zone.clone(),
            founder_name: of.founder_name.clone(),
            founder_email: of.founder_email.clone(),
            shell: format!("{}/", of.address),
        };
        let with = (&graph, &sets, &clock);
        let founded = door_13::found(&mut people, &at.join(KERNEL), with, &founding);
        founded.map_err(|e| e.to_string())?.invitation
    };
    // Said before it is in its place: broken off in between, it is founded
    // again, with a link of its own, and never is there one without a link.
    eprintln!("uniti: the organisation is founded. For its founder, once, within 72 hours:");
    let link = opening::for_its_founder(&of.address, &invitation);
    eprintln!("uniti: open {link}");
    std::fs::rename(&at, folder).map_err(told)?;
    let held = std::fs::File::open(state).and_then(|f| f.sync_all());
    held.map_err(|e| format!("{}: {e}", state.display()))
}

fn open_graph(folder: &Path, documents: &[&str]) -> Result<ModelStore, String> {
    let graph = model_store::start::open(&folder.join(MODELS));
    let graph = graph.map_err(|e| format!("the graph: {e}"))?;
    // A version is never changed: one that is there and says something else
    // stops the program, and so the build that brought it is not kept.
    let brought = module_lifecycle::start::bring_in(&graph, documents);
    brought.map_err(|e| format!("a module of this build: {e}"))?;
    Ok(graph)
}

/// The folders of modules of this build, one for each place they come from.
fn modules(beside: &Path) -> Result<Vec<PathBuf>, String> {
    let at = beside.join("modules");
    let why = |e: std::io::Error| format!("{}: {e}", at.display());
    let all = std::fs::read_dir(&at).map_err(why)?;
    let all = all.map(|f| f.map(|f| f.path())).collect::<Result<_, _>>();
    all.map_err(why)
}

/// All of it on a thread with the room the deepest answer takes (F-39).
pub fn with_room(build: &'static str, listen: &str, of: &Settings) -> Result<(), String> {
    let ran = evaluator::start::with_room(|| run(build, listen, of));
    ran.map_err(|e| format!("no thread to run on: {e}"))?
}

/// Serves until the program is stopped; or says why it does not.
fn run(build: &'static str, listen: &str, of: &Settings) -> Result<(), String> {
    opening::tell_where_it_broke_off();
    let program = std::env::current_exe().map_err(|e| format!("the program's place: {e}"))?;
    let beside = program.parent().ok_or("the program is in no folder")?;
    let (shell, pages) = opening::files(&beside.join("shell"), &beside.join("login"))?;
    let documents = opening::documents(&modules(beside)?)?;
    let documents: Vec<&str> = documents.iter().map(String::as_str).collect();
    let state = std::env::var_os("STATE_DIRECTORY");
    let state = state.map_or_else(|| PathBuf::from(STATE), PathBuf::from);
    let folder = state.join(FOLDER);

    // First, so that two programs never found at once.
    let listener = TcpListener::bind(listen);
    let listener = listener.map_err(|e| format!("cannot listen on {listen}: {e}"))?;
    let mark = state.join(FOUNDED);
    let there = |at: &Path| {
        let there = at.try_exists();
        there.map_err(|e| format!("{}: {e}", at.display()))
    };
    if !there(&folder)? {
        if there(&mark)? {
            return Err(format!(
                "{} is gone, and one was founded here: it is put back from a copy; \
                 or, to begin anew, {} is removed too",
                folder.display(),
                mark.display()
            ));
        }
        found(&state, &folder, of, (&pages, &documents))?;
    }
    std::fs::write(&mark, "").map_err(|e| format!("{}: {e}", mark.display()))?;
    let graph = open_graph(&folder, &documents)?;
    let kernel = kernel::start::open(&folder.join(KERNEL));
    let kernel = kernel.map_err(|e| format!("the kernel in {}: {e}", folder.display()))?;
    let releases = read_gate::start::releases(&kernel);
    let mut opened = Opened {
        graph: &graph,
        sets: module_lifecycle::start::sets(&graph),
        drafts: module_lifecycle::start::drafts(&folder.join(DRAFTS)),
        clock: reactions_and_clock::start::clock(),
        releases: releases.map_err(|e| format!("the record of releases: {e}"))?,
        people: people(&folder, &of.address, &pages)?,
        kernel,
    };
    opening::catch_up(&mut opened);
    eprintln!("uniti: build {build}, serving {} on {listen}", of.address);
    let again = Kept {
        folder: &folder,
        address: &of.address,
        pages,
        people,
        left: AtomicBool::new(false),
    };
    let at = (&shell, of.address.as_str());
    let served = doors_in::start::organisation(listener, build, opened, &again, at);
    served.map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: &str = "# An example\nADDRESS=https://uniti.example\n\n\
        ORGANISATION_NAME = \"PT Nusantara = Sejahtera\"\nTIME_ZONE='+07:00'\n\
        FOUNDER_NAME=Sari Wulandari\n";

    #[test]
    fn settings_are_read_as_they_are_written() {
        let read = Settings::parse(ALL).expect("settings");
        assert_eq!(read.name, "PT Nusantara = Sejahtera");
        assert_eq!(read.time_zone, "+07:00");
        assert_eq!(read.founder_name, "Sari Wulandari");
        assert_eq!(read.founder_email, None);
        for (wrong, why) in [
            (ALL.replace("TIME_ZONE", "#"), "TIME_ZONE is not said"),
            (ALL.replace("='+07:00'", "="), "TIME_ZONE is not said"),
            (
                format!("{ALL}FOUNDER_NAME=Budi"),
                "FOUNDER_NAME is said twice",
            ),
            (format!("{ALL}FOUNDER=Budi"), "there is no setting FOUNDER"),
            (format!("{ALL}Budi"), "line 7 is no NAME=value"),
        ] {
            assert_eq!(Settings::parse(&wrong), Err(why.to_owned()));
        }
    }
}
