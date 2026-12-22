#!/usr/bin/env python3
"""The checker of component manifests (D-323 - D-325; the file D-394; how it
reads the code B-4).

A build tool, never part of the running system. It compares each
component's `component.toml` with the code and refuses a mismatch with a
named reason, in the style of a refusal code:

  manifest.missing            a component folder without component.toml
  manifest.malformed          a manifest that cannot be read, or lacks a key
  crate.outside_components    a crate in no component folder, the shared folder,
                              the program, or tools
  crate.other_name            a crate used, or built, under another name
  door.not_one                a component folder without exactly one door crate
  door.offered_not_listed     a door of the door crate missing from [[offers]]
  door.listed_not_offered     a door in [[offers]] the door crate does not offer
  door.not_in_specification   a door the specification does not number or name so
  door.outside_a_door         something to call, offered by a door crate outside
                              its doors
  door.open_handle            a handle the doors take, given out with its methods
  use.not_through_door        a crate of another component used, not its door
  use.not_declared            a component used and not in [[uses]]
  use.declared_not_made       a component in [[uses]] and never used
  use.door_not_declared       a door of another component used and not listed
  use.door_declared_not_made  a door listed in [[uses]] and never used
  use.not_a_caller            a door called by one the specification does not name
  use.not_readable            a use written so that what it takes cannot be told
  use.passed_on               a door of another component offered as one's own
  crossing.not_judge          a crossing made by any but its judge
  crossing.wrong_judge        a manifest's `judges` other than the specification's
  address.not_declared        a content address in the code, not in `addresses`
  address.declared_not_used   an address in `addresses` the code does not name
  reach.not_declared          files, tables, or the network reached and not declared
  reach.declared_not_made     a reach declared and never made
  reach.not_allowed           another program started
  reach.library_not_known     a library whose reach is not stated in reach.py
  shared.uses_component       the shared folder using a component
  shared.reaches_outside      the shared folder reaching outside at all
  shell.uses_server_code      the shell holding a crate, or a file of outside it
  shell.other_address         an address in the shell other than the doors'

Conventions it reads (CLAUDE.md, section 9):
  - a component is a folder components/c<N>-<name>/; its door crate is the
    crate named <name>, its other crates <name>-<part>;
  - a door is a public module `door_<number>` of the door crate's lib.rs; who
    may call each is in callers.toml, from the specification;
  - the module `start` of a door crate is the program's alone: opening and
    assembling, never a way to what a door does;
  - beside them a door crate offers types and constants only;
  - the shell is the component c14-web-shell, a TypeScript package.

What is only for tests is not the system: it may use any door, and only
doors, and nothing of it is in a manifest.

It tells an honest author of a mistake. It is no wall against one who hides a
use on purpose: a name made by a macro, an address put together from pieces.
Nor does it see a call made through an interface that the program hands over.

Usage: check.py [repository]      (runs `cargo metadata` itself)
       check.py --metadata FILE [repository]
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
import tomllib
from dataclasses import dataclass, field
from pathlib import Path

import door_crate
import handles
import reach
import rust_source
import shell
from rust_source import Source, is_mark

# The crossings and their judges, from the specification: only the judge
# makes a crossing (section 2, main paths, rule 6; I-B4).
JUDGES = {
    "c4-write-gate": "facts-in",      # the one way in for facts
    "c10-module-lifecycle": "model-in",  # the one way in for changes to the model
    "c12-read-gate": "meaning-out",   # the one way out for meaning
}
# The doors that are a crossing: add an action (D-48), store a version
# (D-366), and the evaluator's doors that answer (D-107). A breach of one is
# named as such; who may call it is in callers.toml, as for every door.
CROSSINGS = {
    ("c1-kernel", 1), ("c2-model-store", 49),
    ("c3-evaluator", 1), ("c3-evaluator", 2), ("c3-evaluator", 5), ("c3-evaluator", 6),
}
# Who submits an action says so in the call (B-9, 5), and some kinds of action
# are taken only from one of them (F-26, D-41): so only that one may say it.
# The word alone is refused in every other component but the write gate, and
# in the program: a name given on — by a `*`, a type of one's own, or another
# crate of the component — changes the path and never this word.
SAYS_WHO = {"Identity": "c7", "Birth": "c10"}
CALLERS = tomllib.loads((Path(__file__).parent / "callers.toml").read_text(encoding="utf-8"))
PROGRAM = "program"
SHELL = "c14-web-shell"
# The folder of pages a component serves itself (C7).
PAGES = "pages"

COMPONENT_DIR = re.compile(r"^c(\d+)-([a-z0-9-]+)$")


@dataclass
class Crate:
    name: str
    root: Path            # the crate's folder, relative to the repository
    deps: list[str] = field(default_factory=list)       # crates of ours it is built from
    test_deps: list[str] = field(default_factory=list)  # those only its tests use
    renamed: list[str] = field(default_factory=list)    # those it gives another name
    libraries: set[str] = field(default_factory=set)    # others it is built from
    lib: str | None = None                              # what its library is built as
    sources: dict[Path, Source] = field(default_factory=dict)


@dataclass
class Component:
    folder: str
    name: str
    root: Path
    manifest: dict = field(default_factory=dict)
    crates: list[Crate] = field(default_factory=list)

    @property
    def number(self) -> str:
        return self.folder.split("-")[0]


def load_crates(meta: dict, repo: Path) -> list[Crate]:
    crates = []
    for pkg in meta["packages"]:
        root = Path(pkg["manifest_path"]).resolve().parent
        crate = Crate(pkg["name"], root.relative_to(repo))
        for d in pkg.get("dependencies", []):
            for_tests = d.get("kind") == "dev"
            if d.get("path"):
                (crate.test_deps if for_tests else crate.deps).append(d["name"])
                if d.get("rename"):
                    crate.renamed.append(d["name"])
            elif not for_tests:
                crate.libraries.add(d["name"])
        for target in pkg.get("targets", []):
            if "lib" in target.get("kind", []):
                crate.lib = target["name"]
        crate.sources = rust_source.read_crate(root)
        crates.append(crate)
    return crates


class Checker:
    def __init__(self, repo: Path, meta: dict) -> None:
        self.repo = repo.resolve()
        self.refusals: list[str] = []
        self.crates = load_crates(meta, self.repo)
        self.crate_by_name = {c.name: c for c in self.crates}
        self.components: dict[str, Component] = {}
        self.shared = Component("shared", "shared", Path("shared"))
        self.program: list[Crate] = []
        self.owner: dict[str, Component] = {}
        self.types = handles.Types(reaching={lib.replace("-", "_") for lib, kinds in reach.LIBRARIES.items() if kinds})
        for crate in self.crates:
            self.types.add(crate.name.replace("-", "_"), crate.sources)

    def refuse(self, code: str, where: str, why: str) -> None:
        line = f"{code}: {where}: {why}"
        if line not in self.refusals:
            self.refusals.append(line)

    def at(self, path: Path) -> str:
        return path.relative_to(self.repo).as_posix()

    def run(self) -> list[str]:
        self.manifests()
        self.places()
        self.hidden_code()
        self.offers()
        for comp in self.components.values():
            self.uses(comp)
        self.doors_used("the program", PROGRAM, self.program)
        self.shared_folder()
        self.addresses()
        self.reach()
        self.shell()
        return self.refusals

    # ---- What there is -------------------------------------------------------

    def manifests(self) -> None:
        root = self.repo / "components"
        for folder in sorted(p for p in root.iterdir() if p.is_dir()) if root.is_dir() else []:
            if m := COMPONENT_DIR.match(folder.name):
                self.components[folder.name] = Component(folder.name, m[2], Path("components") / folder.name)
            else:
                self.refuse("manifest.malformed", f"components/{folder.name}", "a component folder is named c<N>-<name>")
        for comp in [*self.components.values(), self.shared]:
            path = self.repo / comp.root / "component.toml"
            if not path.is_file():
                self.refuse("manifest.missing", comp.root.as_posix(), "no component.toml")
                continue
            try:
                comp.manifest = tomllib.loads(path.read_text(encoding="utf-8"))
            except tomllib.TOMLDecodeError as e:
                self.refuse("manifest.malformed", self.at(path), str(e))
                continue
            for key in ("role", "specification", "judges", "addresses", "reach"):
                if key not in comp.manifest:
                    self.refuse("manifest.malformed", self.at(path), f"no key `{key}`")
            spec = comp.manifest.get("specification", "")
            if spec and (self.repo / "specification" / "spec").is_dir() and not (self.repo / spec).exists():
                self.refuse("manifest.malformed", self.at(path), f"`specification` names {spec}, which does not exist")
            want, got = JUDGES.get(comp.folder, "none"), comp.manifest.get("judges", "none")
            if got != want:
                self.refuse("crossing.wrong_judge", comp.folder, f"judges `{got}`; the specification makes it `{want}`")

    def places(self) -> None:
        """Every crate belongs somewhere, under its own name."""
        for crate in self.crates:
            parts = crate.root.parts
            if parts[:1] == ("components",) and len(parts) > 1 and parts[1] in self.components:
                comp = self.components[parts[1]]
                comp.crates.append(crate)
                self.owner[crate.name] = comp
                if crate.name != comp.name and not crate.name.startswith(comp.name + "-"):
                    self.refuse("door.not_one", crate.name, f"a crate of {comp.folder} is named {comp.name} or {comp.name}-<part>")
            elif parts[:1] == ("shared",):
                self.shared.crates.append(crate)
                self.owner[crate.name] = self.shared
            elif parts[:1] == ("uniti",):
                self.program.append(crate)
            elif parts[:1] != ("tools",):
                self.refuse("crate.outside_components", crate.name, f"at {crate.root.as_posix()}")
        for crate in self.crates:
            for dep in crate.renamed:
                self.refuse("crate.other_name", crate.name, f"uses {dep} under another name")
            if crate.lib and crate.lib != crate.name.replace("-", "_"):
                self.refuse("crate.other_name", crate.name, f"its library is built as `{crate.lib}`")
            for dep in crate.deps + crate.test_deps:
                if dep not in self.crate_by_name:
                    self.refuse("crate.outside_components", crate.name, f"uses {dep}, a crate outside the repository")
                elif dep in crate.deps and dep not in self.owner and crate.root.parts[:1] != ("tools",):
                    self.refuse("crate.outside_components", crate.name, f"uses {dep}, which is no component")
        for comp in self.components.values():
            if comp.folder != SHELL and sum(c.name == comp.name for c in comp.crates) != 1:
                self.refuse("door.not_one", comp.folder, f"needs exactly one door crate named `{comp.name}`")

    def hidden_code(self) -> None:
        """Code that this checker would not find, or not find the place of."""
        for crate in self.crates:
            for path, source in crate.sources.items():
                w = source.words
                for i in range(len(w) - 2):
                    if w[i].text == "include" and is_mark(w[i + 1], "!") \
                            or w[i].kind == "mark" and w[i].text in "[,(" and w[i + 1].text == "path" \
                            and is_mark(w[i + 2], "=") and i + 3 < len(w) and w[i + 3].kind == "text":
                        self.refuse("use.not_readable", self.at(path), "takes code from a file named by hand")
                    if w[i].text == "macro_export" and crate.name in self.owner:
                        self.refuse("use.not_readable", self.at(path), "offers a macro, which is in no door")

    # ---- Doors ---------------------------------------------------------------

    def offers(self) -> None:
        for comp in self.components.values():
            crate = self.crate_by_name.get(comp.name)
            if crate is None or self.owner.get(crate.name) is not comp or not comp.manifest:
                continue
            lib = self.repo / crate.root / "src" / "lib.rs"
            offered = door_crate.check(crate.name, lib, crate.sources, self.types, self.refuse)
            listed = {int(o.get("door", -1)): o.get("name", "") for o in comp.manifest.get("offers", [])}
            for n in sorted(offered - listed.keys()):
                self.refuse("door.offered_not_listed", comp.folder, f"door {n} is in the door crate and not in [[offers]]")
            for n in sorted(listed.keys() - offered):
                self.refuse("door.listed_not_offered", comp.folder, f"door {n} is in [[offers]] and not in the door crate")
            for n, name in sorted(listed.items()):
                known = CALLERS.get(comp.folder, {}).get(str(n))
                if known is None:
                    self.refuse("door.not_in_specification", comp.folder, f"door {n}: the specification numbers none so")
                elif known.get("name", name) != name:
                    self.refuse("door.not_in_specification", comp.folder, f"door {n} is \"{known['name']}\", not \"{name}\"")

    def doors_used(self, user: str, number: str, crates: list[Crate]) -> tuple[set[str], dict[str, set[int]]]:
        """The components used, and of each the doors; what the user may not
        use is refused here."""
        components: set[str] = set()
        doors: dict[str, set[int]] = {}
        for crate in crates:
            names: dict[str, Component] = {}
            for dep in crate.deps + crate.test_deps:
                target = self.owner.get(dep)
                if target is None or target is self.shared or target is self.owner.get(crate.name):
                    continue
                if dep != target.name:
                    self.refuse("use.not_through_door", crate.name, f"uses {dep}, an inner crate of {target.folder}; only `{target.name}` may be used")
                elif dep in crate.deps:
                    components.add(target.folder)
                    names[dep.replace("-", "_")] = target
            for path, source in crate.sources.items():
                for p in source.paths:
                    if p[0] not in names:
                        continue
                    part = p[1] if len(p) > 1 else ""
                    if m := door_crate.DOOR.match(part):
                        doors.setdefault(names[p[0]].folder, set()).add(int(m[1]))
                    elif part == "start":
                        if number != PROGRAM:
                            self.refuse("use.not_a_caller", user, f"uses `{p[0]}::start`, the program's alone")
                    elif not part[:1].isupper():
                        self.refuse("use.not_readable", self.at(path),
                                    f"`{'::'.join(p)}`: name the door, `{p[0]}::door_<number>`, with no other name, no `*`, and no macro")
                said = {w.text for w in source.words if w.kind == "word"} if number != "c4" else set()
                for who in sorted(said & set(SAYS_WHO)):
                    if SAYS_WHO[who] != number:
                        self.refuse("use.not_a_caller", self.at(path), f"says `{who}`: an action is submitted as `By::{who}` only by {SAYS_WHO[who]}; name anything else of yours otherwise")
                for use in source.uses:
                    if use.public and use.path[0] in names and not use.path[-1][:1].isupper():
                        self.refuse("use.passed_on", self.at(path), f"`pub use {'::'.join(use.path)}`: a door is offered by its own component only")
        for folder, used in sorted(doors.items()):
            for n in sorted(used):
                self.may_call(user, number, folder, n)
        return components, doors

    def may_call(self, user: str, number: str, folder: str, n: int) -> None:
        known = CALLERS.get(folder, {}).get(str(n))
        if known is None:
            self.refuse("door.not_in_specification", user, f"uses door {n} of {folder}, which the specification does not number")
            return
        callers = known["callers"] + known.get("sheet", [])
        if number not in callers:
            code = "crossing.not_judge" if (folder, n) in CROSSINGS else "use.not_a_caller"
            self.refuse(code, user, f"uses door {n} of {folder}; its callers in the specification: {', '.join(callers) or 'none'}")

    def uses(self, comp: Component) -> None:
        """What a component uses, against its manifest."""
        components, doors = self.doors_used(comp.folder, comp.number, comp.crates)
        if comp.folder == SHELL:
            components = {"c6-doors-in"}  # as any client, by the doors to the outside, which have no number
        declared = {u.get("component", ""): set(u.get("doors", [])) for u in comp.manifest.get("uses", [])}
        for folder in sorted(components - declared.keys()):
            self.refuse("use.not_declared", comp.folder, f"uses {folder} and its manifest does not list it")
        for folder in sorted(declared.keys() - components):
            self.refuse("use.declared_not_made", comp.folder, f"lists {folder} in [[uses]] and never uses it")
        for folder in sorted(doors.keys() | declared.keys()):
            made, said = doors.get(folder, set()), declared.get(folder, set())
            for n in sorted(made - said):
                self.refuse("use.door_not_declared", comp.folder, f"uses door {n} of {folder}, not listed in [[uses]]")
            for n in sorted(said - made):
                self.refuse("use.door_declared_not_made", comp.folder, f"lists door {n} of {folder} and never uses it")

    def shared_folder(self) -> None:
        for crate in self.shared.crates:
            for dep in crate.deps + crate.test_deps:
                if self.owner.get(dep, self.shared) is not self.shared:
                    self.refuse("shared.uses_component", crate.name, f"uses {dep}")
        if self.shared.manifest.get("uses") or self.shared.manifest.get("offers"):
            self.refuse("shared.uses_component", "shared", "its manifest has no [[uses]] and no [[offers]]")

    # ---- What is outside -----------------------------------------------------

    def addresses(self) -> None:
        of_content = reach.content(self.repo)
        for comp in [*self.components.values(), self.shared]:
            if comp.folder == SHELL or not comp.manifest:
                continue
            named: dict[str, str] = {}
            for crate in comp.crates:
                for path, source in crate.sources.items():
                    for address in reach.addresses(source, of_content):
                        named.setdefault(address, self.at(path))
            said = set(comp.manifest.get("addresses", []))
            for address in sorted(named.keys() - said):
                self.refuse("address.not_declared", comp.folder, f"{named[address]} names `{address}`, not in `addresses`")
            for address in sorted(said - named.keys()):
                self.refuse("address.declared_not_used", comp.folder, f"lists `{address}` and never names it")

    def reach(self) -> None:
        for comp in [*self.components.values(), self.shared]:
            reached: dict[str, str] = {}
            for crate in comp.crates:
                for lib in sorted(crate.libraries):
                    if lib not in reach.LIBRARIES:
                        self.refuse("reach.library_not_known", crate.name,
                                    f"uses {lib}; say in tools/manifest-check/reach.py what it reaches, as its review found")
                    for kind in reach.LIBRARIES.get(lib, ()):
                        reached.setdefault(kind, f"{crate.name} uses {lib}")
                for path, source in crate.sources.items():
                    for kind, how in reach.outside(source):
                        if kind in reach.KINDS:
                            reached.setdefault(kind, f"{self.at(path)} {how}")
                        else:
                            self.refuse(kind, self.at(path), how)
            said = comp.manifest.get("reach", {})
            for kind, how in sorted(reached.items()):
                if comp is self.shared:
                    self.refuse("shared.reaches_outside", "shared", f"{kind}: {how}")
                elif not said.get(kind):
                    self.refuse("reach.not_declared", comp.folder, f"{kind}: {how}")
            for kind, what in sorted(said.items()):
                if kind not in reach.KINDS:
                    self.refuse("manifest.malformed", comp.folder, f"`reach` has files, tables, and network, not `{kind}`")
                elif what and kind not in reached and comp.folder != SHELL:
                    self.refuse("reach.declared_not_made", comp.folder, f"{kind} is declared and never reached")

    def shell(self) -> None:
        if comp := self.components.get(SHELL):
            for crate in comp.crates:
                self.refuse("shell.uses_server_code", crate.name, "the shell is a TypeScript package, with no crate")
        # Identity's own pages are held to the same: they ask the doors they
        # were served from, and take nothing from outside their folder.
        folders = [c.root for c in [self.components.get(SHELL)] if c]
        folders += [c.root / PAGES for c in self.components.values() if (self.repo / c.root / PAGES).is_dir()]
        for root in folders:
            for where, why, code in shell.check(self.repo / root):
                self.refuse(code, (root / where).as_posix(), why)


def check(repo: Path, meta: dict) -> list[str]:
    return Checker(repo, meta).run()


def main(argv: list[str]) -> int:
    args = list(argv)
    meta_file = None
    if args[:1] == ["--metadata"]:
        meta_file = Path(args[1])
        args = args[2:]
    repo = Path(args[0] if args else ".").resolve()
    if meta_file:
        meta = json.loads(meta_file.read_text(encoding="utf-8"))
    else:
        out = subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"],
            cwd=repo, check=True, capture_output=True, text=True,
        ).stdout
        meta = json.loads(out)
    refusals = check(repo, meta)
    for r in refusals:
        print(r)
    if refusals:
        print(f"manifest-check: {len(refusals)} refusal(s)")
        return 1
    print("manifest-check: every manifest matches the code")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
