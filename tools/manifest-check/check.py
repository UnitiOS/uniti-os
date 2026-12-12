#!/usr/bin/env python3
"""The checker of component manifests (D-323 - D-325; the file D-394).

A build tool, never part of the running system. It compares each
component's `component.toml` with the code and refuses a mismatch with a
named reason, in the style of a refusal code:

  manifest.missing            a component folder without component.toml
  manifest.malformed          a manifest that cannot be read, or lacks a key
  door.not_one                a component folder without exactly one door crate
  crate.outside_components    a crate in no component folder, the shared folder,
                              the program, or tools
  use.not_through_door        a crate of another component used, not its door
  use.not_declared            a component used and not in [[uses]]
  use.declared_not_made       a component in [[uses]] and never used
  use.door_not_declared       a door of another component used and not listed
  use.door_declared_not_made  a door listed in [[uses]] and never used
  door.offered_not_listed     a door of the door crate missing from [[offers]]
  door.listed_not_offered     a door in [[offers]] the door crate does not offer
  crossing.not_judge          a crossing made by a component that is not its judge
  crossing.wrong_judge        a manifest's `judges` other than the specification's
  reach.not_declared          files, tables, or the network reached and not declared
  shared.uses_component       the shared folder using a component
  shared.reaches_outside      the shared folder reaching outside at all

Conventions it reads (CLAUDE.md, section 9):
  - a component is a folder components/c<N>-<name>/; its door crate is the
    crate named <name>, its other crates <name>-<part>;
  - a door is a public module `door_<number>` of the door crate's lib.rs;
  - a use of a door is a path `<crate>::door_<number>` in a component's code.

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

# The crossings and their judges, from the specification: only the judge
# makes a crossing (section 2, main paths, rule 6; I-B4).
JUDGES = {
    "c4-write-gate": "facts-in",      # the one way in for facts
    "c10-module-lifecycle": "model-in",  # the one way in for changes to the model
    "c12-read-gate": "meaning-out",   # the one way out for meaning
}
# (component offering, door) -> the only component allowed to call it.
CROSSING_DOORS = {
    ("c1-kernel", 1): "c4-write-gate",          # add an action (C1 doors, D-48)
    ("c2-model-store", 49): "c10-module-lifecycle",  # store a version (D-366)
}
# The evaluator's answering doors, never called by a component that is not
# a judge of meaning out for outside askers: C6 reaches only door 10, C11
# delivers only what C12 released, C13 gets its content from C12 (D-107, D-110).
MEANING_DOORS = {1, 2, 5, 6}
NEVER_ASK_THE_EVALUATOR = {"c6-doors-in", "c11-doors-out", "c13-presentation"}

# What counts as a reach outside the process.
REACH_PATHS = {
    "files": [r"\bstd::fs\b", r"\btokio::fs\b"],
    "network": [r"\bstd::net\b", r"\btokio::net\b"],
    "tables": [],
}
REACH_LIBRARIES = {
    "files": {"tempfile", "walkdir"},
    "network": {"hyper", "reqwest", "axum", "tower-http", "h2", "tokio-tungstenite"},
    "tables": {"rusqlite", "duckdb", "libsqlite3-sys", "sqlx"},
}

COMPONENT_DIR = re.compile(r"^c(\d+)-([a-z0-9-]+)$")
DOOR_MODULE = re.compile(r"^\s*pub\s+mod\s+door_(\d+)\b", re.MULTILINE)


@dataclass
class Crate:
    name: str
    root: Path            # the crate's folder, relative to the repository
    deps: list[str]       # names of path dependencies within the workspace
    libraries: set[str]   # names of every other dependency


@dataclass
class Component:
    folder: str
    name: str
    root: Path
    manifest: dict = field(default_factory=dict)
    crates: list[Crate] = field(default_factory=list)

    @property
    def door(self) -> str:
        return self.name


def load_crates(meta: dict, repo: Path) -> list[Crate]:
    repo = repo.resolve()
    by_path = {}
    crates = []
    for pkg in meta["packages"]:
        root = Path(pkg["manifest_path"]).resolve().parent
        by_path[root] = pkg["name"]
    for pkg in meta["packages"]:
        root = Path(pkg["manifest_path"]).resolve().parent
        deps, libs = [], set()
        for d in pkg.get("dependencies", []):
            if d.get("path"):
                deps.append(d["name"])
            else:
                libs.add(d["name"])
        crates.append(Crate(pkg["name"], root.relative_to(repo), deps, libs))
    return crates


def rust_files(repo: Path, root: Path) -> list[Path]:
    return sorted((repo / root).rglob("*.rs"))


# The folders of a crate whose code never runs in the system: a test may read
# its fixtures from files, and that is no reach of the component.
NOT_IN_THE_SYSTEM = {"tests", "benches"}


def product_files(repo: Path, root: Path) -> list[Path]:
    return [p for p in rust_files(repo, root)
            if not NOT_IN_THE_SYSTEM & set(p.relative_to(repo / root).parts[:1])]


def check(repo: Path, meta: dict) -> list[str]:
    refusals: list[str] = []

    def refuse(code: str, where: str, why: str) -> None:
        refusals.append(f"{code}: {where}: {why}")

    crates = load_crates(meta, repo)
    crate_by_name = {c.name: c for c in crates}

    # The components and the shared folder.
    components: dict[str, Component] = {}
    comp_root = repo / "components"
    folders = sorted(p for p in comp_root.iterdir() if p.is_dir()) if comp_root.is_dir() else []
    for folder in folders:
        m = COMPONENT_DIR.match(folder.name)
        if not m:
            refuse("manifest.malformed", f"components/{folder.name}", "a component folder is named c<N>-<name>")
            continue
        comp = Component(folder.name, m.group(2), Path("components") / folder.name)
        components[folder.name] = comp
    shared = Component("shared", "shared", Path("shared"))

    for comp in [*components.values(), shared]:
        path = repo / comp.root / "component.toml"
        if not path.is_file():
            refuse("manifest.missing", str(comp.root), "no component.toml")
            continue
        try:
            comp.manifest = tomllib.loads(path.read_text(encoding="utf-8"))
        except tomllib.TOMLDecodeError as e:
            refuse("manifest.malformed", str(path.relative_to(repo)), str(e))
            continue
        for key in ("role", "specification", "judges", "addresses", "reach"):
            if key not in comp.manifest:
                refuse("manifest.malformed", str(path.relative_to(repo)), f"no key `{key}`")
        spec = comp.manifest.get("specification", "")
        if spec and (repo / "specification" / "spec").is_dir() and not (repo / spec).exists():
            refuse("manifest.malformed", str(path.relative_to(repo)), f"`specification` names {spec}, which does not exist")

    # Every crate belongs somewhere.
    owner: dict[str, Component | None] = {}
    for crate in crates:
        parts = crate.root.parts
        if parts[:1] == ("components",) and len(parts) > 1 and parts[1] in components:
            comp = components[parts[1]]
            comp.crates.append(crate)
            owner[crate.name] = comp
            if crate.name != comp.name and not crate.name.startswith(comp.name + "-"):
                refuse("door.not_one", crate.name, f"a crate of {comp.folder} is named {comp.name} or {comp.name}-<part>")
        elif parts[:1] == ("shared",):
            shared.crates.append(crate)
            owner[crate.name] = shared
        elif parts[:1] in (("uniti",), ("tools",)):
            owner[crate.name] = None  # the program and build tools: not components
        else:
            refuse("crate.outside_components", crate.name, f"at {crate.root}")
            owner[crate.name] = None

    for comp in components.values():
        doors = [c for c in comp.crates if c.name == comp.name]
        if len(doors) != 1:
            refuse("door.not_one", comp.folder, f"needs exactly one door crate named `{comp.name}`")

    # The judges named by the manifests.
    for comp in components.values():
        if not comp.manifest:
            continue
        want = JUDGES.get(comp.folder, "none")
        got = comp.manifest.get("judges", "none")
        if got != want:
            refuse("crossing.wrong_judge", comp.folder, f"judges `{got}`; the specification makes it `{want}`")

    # Doors offered.
    for comp in components.values():
        door = crate_by_name.get(comp.name)
        if door is None or not comp.manifest:
            continue
        lib = repo / door.root / "src" / "lib.rs"
        offered = {int(n) for n in DOOR_MODULE.findall(lib.read_text(encoding="utf-8"))} if lib.is_file() else set()
        listed = {int(o.get("door", -1)) for o in comp.manifest.get("offers", [])}
        for n in sorted(offered - listed):
            refuse("door.offered_not_listed", comp.folder, f"door {n} is in the door crate and not in [[offers]]")
        for n in sorted(listed - offered):
            refuse("door.listed_not_offered", comp.folder, f"door {n} is in [[offers]] and not in the door crate")

    # Uses between components, by crate and by door.
    door_crate_of = {comp.name: comp for comp in components.values()}

    def check_user(user_name: str, user_crates: list[Crate], manifest: dict | None, is_component: bool) -> None:
        declared = {}
        if manifest is not None:
            for u in manifest.get("uses", []):
                declared[u.get("component", "")] = set(u.get("doors", []))
        used_components: set[str] = set()
        for crate in user_crates:
            for dep in crate.deps:
                target = owner.get(dep)
                if target is None or target is shared:
                    continue
                if user_name == target.folder:
                    continue
                if dep != target.name:
                    refuse("use.not_through_door", crate.name, f"uses {dep}, an inner crate of {target.folder}; only `{target.name}` may be used")
                    continue
                used_components.add(target.folder)
        if not is_component:
            return
        for folder in sorted(used_components - declared.keys()):
            refuse("use.not_declared", user_name, f"uses {folder} and its manifest does not list it")
        for folder in sorted(declared.keys() - used_components):
            refuse("use.declared_not_made", user_name, f"lists {folder} in [[uses]] and never uses it")
        # Door by door, from the code.
        used_doors: dict[str, set[int]] = {}
        for crate in user_crates:
            for path in rust_files(repo, crate.root):
                text = path.read_text(encoding="utf-8")
                for target_name, target in door_crate_of.items():
                    if target.folder == user_name:
                        continue
                    ident = target_name.replace("-", "_")
                    for n in re.findall(rf"\b{ident}::door_(\d+)\b", text):
                        used_doors.setdefault(target.folder, set()).add(int(n))
        for folder, doors in sorted(used_doors.items()):
            for n in sorted(doors - declared.get(folder, set())):
                refuse("use.door_not_declared", user_name, f"uses door {n} of {folder}, not listed in [[uses]]")
        for folder, doors in sorted(declared.items()):
            for n in sorted(doors - used_doors.get(folder, set())):
                refuse("use.door_declared_not_made", user_name, f"lists door {n} of {folder} and never uses it")
        # Crossings.
        for folder, doors in used_doors.items():
            for n in doors:
                judge = CROSSING_DOORS.get((folder, n))
                if judge and judge != user_name:
                    refuse("crossing.not_judge", user_name, f"calls door {n} of {folder}, a crossing only {judge} makes")
                if folder == "c3-evaluator" and n in MEANING_DOORS and user_name in NEVER_ASK_THE_EVALUATOR:
                    refuse("crossing.not_judge", user_name, f"calls the evaluator's door {n}; meaning goes out only through c12-read-gate")

    for comp in components.values():
        check_user(comp.folder, comp.crates, comp.manifest or {}, True)
    program = [c for c in crates if owner.get(c.name) is None and c.root.parts[:1] in (("uniti",), ("tools",))]
    check_user("the program", program, None, False)

    # The shared folder uses no component.
    for crate in shared.crates:
        for dep in crate.deps:
            target = owner.get(dep)
            if target is not None and target is not shared:
                refuse("shared.uses_component", crate.name, f"uses {dep}")

    # Reach outside the process.
    for comp in [*components.values(), shared]:
        reached: dict[str, list[str]] = {}
        for crate in comp.crates:
            for kind, libs in REACH_LIBRARIES.items():
                for lib in sorted(crate.libraries & libs):
                    reached.setdefault(kind, []).append(f"{crate.name} depends on {lib}")
            for path in product_files(repo, crate.root):
                text = path.read_text(encoding="utf-8")
                for kind, patterns in REACH_PATHS.items():
                    for pat in patterns:
                        if re.search(pat, text):
                            reached.setdefault(kind, []).append(f"{path.relative_to(repo).as_posix()} uses {pat.strip(chr(92)+'b')}")
        declared_reach = (comp.manifest or {}).get("reach", {})
        for kind, why in sorted(reached.items()):
            if comp is shared:
                refuse("shared.reaches_outside", "shared", f"{kind}: {why[0]}")
            elif not declared_reach.get(kind):
                refuse("reach.not_declared", comp.folder, f"{kind}: {why[0]}")

    return refusals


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
