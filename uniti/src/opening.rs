//! **What a trial and an organisation share**: the files they are served
//! with, the folder they are kept in, and how what is there is opened again
//! after a fault.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use doors_in::start::Again;
use doors_in::{Opened, Shell};
use identity::{Pages, People, With};
use kernel::Kernel;

/// The folders of the kernel and of the graph, in the organisation's.
pub const KERNEL: &str = "kernel";
pub const MODELS: &str = "models";
/// And of the drafts of its own modules.
pub const DRAFTS: &str = "drafts";

/// Opens those who come, at an address, with identity's pages.
pub type OpenPeople = fn(&Path, &str, &Pages) -> Result<People, String>;

/// Where it is kept, to open it again after a fault, as if the program were
/// started again (F-59) — but for the founder's link: the one shown stays
/// good.
pub struct Kept<'a> {
    pub folder: &'a Path,
    pub address: &'a str,
    pub pages: Pages,
    pub people: OpenPeople,
    /// Carrying out what waited broke the program off: left, for else every
    /// opening would break off so. Each login's own is tried when it is used.
    pub left: AtomicBool,
}

impl Again for Kept<'_> {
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
        let people = (self.people)(self.folder, self.address, &self.pages);
        let people = people.map_err(part("identity"))?;
        let kernel = kernel::start::open_again(&self.folder.join(KERNEL));
        let kernel = kernel.map_err(part("the kernel"))?;
        let releases = read_gate::start::releases(&kernel);
        let mut opened = Opened {
            graph: &graph,
            sets: module_lifecycle::start::sets(&graph),
            drafts: module_lifecycle::start::drafts(&self.folder.join(DRAFTS)),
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
pub fn catch_up(opened: &mut Opened<'_>) {
    let mut with = With {
        kernel: &mut opened.kernel,
        graph: opened.graph,
        sets: &opened.sets,
        drafts: &opened.drafts,
        clock: &opened.clock,
        releases: &mut opened.releases,
    };
    if let Err(why) = identity::start::catch_up(&mut opened.people, &mut with) {
        eprintln!("uniti: a passkey waits to be registered or revoked: {why:?}");
    }
}

/// Where the program broke off, and never the words of it, which may hold a
/// value (D-230).
pub fn tell_where_it_broke_off() {
    std::panic::set_hook(Box::new(|broken| match broken.location() {
        Some(at) => eprintln!("uniti: broken off at {}, line {}", at.file(), at.line()),
        None => eprintln!("uniti: broken off"),
    }));
}

/// The founder's link, by which they register a passkey.
pub fn for_its_founder(address: &str, invitation: &str) -> String {
    format!("{address}/login#invitation={invitation}")
}

/// The web shell, and identity's pages, as they were built.
pub fn files(shell: &Path, login: &Path) -> Result<(Shell, Pages), String> {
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
        modules_page: file(login, "modules.html")?,
        modules_script: file(login, "modules.js")?,
        passkeys_page: file(login, "passkeys.html")?,
        passkeys_script: file(login, "passkeys.js")?,
        allow_page: file(login, "allow.html")?,
        allow_script: file(login, "allow.js")?,
    };
    Ok((shell, pages))
}

/// The module documents of these folders, the versions of one module in their
/// order: the store takes the first before the second.
pub fn documents(folders: &[PathBuf]) -> Result<Vec<String>, String> {
    let mut all = Vec::new();
    for folder in folders {
        let why = |e: std::io::Error| format!("{}: {e}", folder.display());
        for file in std::fs::read_dir(folder).map_err(why)? {
            let path = file.map_err(why)?.path();
            if path.extension().is_some_and(|x| x == "json") {
                all.push(path);
            }
        }
    }
    // `@v10` after `@v9`.
    all.sort_by_key(|p| (p.as_os_str().len(), p.clone()));
    let read = |p: &PathBuf| {
        let text = std::fs::read_to_string(p);
        text.map_err(|e| format!("{}: {e}", p.display()))
    };
    all.iter().map(read).collect()
}
