"""Tests of the checker of manifests: one passing workspace, then each refusal,
then the ways past it that the review of 16 December 2026 found (B-4).

Run: python3 -m unittest discover -s tools/manifest-check
"""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import check  # noqa: E402

MANIFEST = """role = "{role}"
specification = "spec.md"
judges = "{judges}"
addresses = {addresses}
{extra}
[reach]
files = {files}
tables = []
network = []
"""


def manifest(role: str, judges: str = "none", extra: str = "", files: str = "[]", addresses: str = "[]") -> str:
    return MANIFEST.format(role=role, judges=judges, extra=extra, files=files, addresses=addresses)


def uses(component: str, *doors: int) -> str:
    return f'[[uses]]\ncomponent = "{component}"\ndoors = {list(doors)}\n'


class Workspace:
    """A small repository on disk with the metadata cargo would give for it."""

    def __init__(self) -> None:
        self.dir = tempfile.TemporaryDirectory()
        self.root = Path(self.dir.name)
        self.packages: list[dict] = []
        self.component("c1-kernel", "kernel")
        self.component("c4-write-gate", "write-gate", judges="facts-in")
        self.shared()

    def write(self, rel: str, text: str) -> None:
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def crate(self, rel: str, name: str, deps=(), libs=(), lib_rs: str = "", tests=(), renamed=(), lib=None) -> None:
        self.write(f"{rel}/Cargo.toml", f'[package]\nname = "{name}"\n')
        self.write(f"{rel}/src/lib.rs", lib_rs)
        self.packages.append({
            "name": name,
            "manifest_path": str(self.root / rel / "Cargo.toml"),
            "dependencies": [{"name": d, "path": "x"} for d in deps]
            + [{"name": d, "path": "x", "rename": "other"} for d in renamed]
            + [{"name": d, "path": "x", "kind": "dev"} for d in tests]
            + [{"name": d} for d in libs],
            "targets": [{"kind": ["lib"], "name": lib or name.replace("-", "_")}],
        })

    def component(self, folder, name, judges="none", extra="", files="[]", **crate):
        self.write(f"components/{folder}/component.toml",
                   manifest(name, judges, extra, files))
        self.crate(f"components/{folder}/door", name, **crate)

    def shared(self, **crate) -> None:
        self.write("shared/component.toml", manifest("shared"))
        self.crate("shared", "shared", **crate)

    def replace(self, name: str, **crate) -> None:
        pkg = next(p for p in self.packages if p["name"] == name)
        self.packages.remove(pkg)
        rel = Path(pkg["manifest_path"]).parent.relative_to(self.root).as_posix()
        self.crate(rel, name, **crate)

    def run(self) -> list[str]:
        return check.check(self.root, {"packages": self.packages})

    def codes(self) -> list[str]:
        return sorted({r.split(":")[0] for r in self.run()})


class TestChecker(unittest.TestCase):
    def setUp(self) -> None:
        self.ws = Workspace()

    def tearDown(self) -> None:
        self.ws.dir.cleanup()

    def wire_gate_to_kernel(self) -> None:
        """The write gate uses the kernel's door 1, declared: a valid workspace."""
        self.ws.write("components/c1-kernel/component.toml", manifest(
            "kernel", extra='[[offers]]\ndoor = 1\nname = "Add an action"\n'))
        self.ws.replace("kernel", lib_rs="pub mod door_1 {}\n")
        self.ws.write("components/c4-write-gate/component.toml", manifest(
            "gate", "facts-in", uses("c1-kernel", 1)))
        self.ws.replace("write-gate", deps=["kernel", "shared"], lib_rs="use kernel::door_1;\n")

    def test_a_valid_workspace_passes(self):
        self.wire_gate_to_kernel()
        self.assertEqual(self.ws.run(), [])

    def test_missing_manifest(self):
        (self.ws.root / "components/c1-kernel/component.toml").unlink()
        self.assertIn("manifest.missing", self.ws.codes())

    def test_component_without_door_crate(self):
        self.ws.replace("kernel")
        self.ws.packages[-1]["name"] = "kernel-journal"
        self.assertIn("door.not_one", self.ws.codes())

    def test_crate_outside_components(self):
        self.ws.crate("misc", "misc")
        self.assertIn("crate.outside_components", self.ws.codes())

    def test_use_not_through_door(self):
        self.wire_gate_to_kernel()
        self.ws.crate("components/c1-kernel/journal", "kernel-journal")
        self.ws.replace("write-gate", deps=["kernel", "kernel-journal"], lib_rs="use kernel::door_1;\n")
        self.assertIn("use.not_through_door", self.ws.codes())

    def test_use_not_declared_and_declared_not_made(self):
        self.ws.replace("write-gate", deps=["kernel"])
        self.assertIn("use.not_declared", self.ws.codes())
        self.ws.replace("write-gate")
        self.ws.write("components/c4-write-gate/component.toml", manifest(
            "gate", "facts-in", uses("c1-kernel")))
        self.assertIn("use.declared_not_made", self.ws.codes())

    def test_doors_used_against_the_list(self):
        self.wire_gate_to_kernel()
        self.ws.replace("write-gate", deps=["kernel"], lib_rs="use kernel::door_1;\nuse kernel::door_2;\n")
        self.assertIn("use.door_not_declared", self.ws.codes())
        self.ws.replace("write-gate", deps=["kernel"], lib_rs="// nothing used\n")
        self.assertIn("use.door_declared_not_made", self.ws.codes())

    def test_doors_offered_against_the_list(self):
        self.wire_gate_to_kernel()
        self.ws.replace("kernel", lib_rs="pub mod door_1 {}\npub mod door_2 {}\n")
        self.assertIn("door.offered_not_listed", self.ws.codes())
        self.ws.replace("kernel", lib_rs="")
        self.assertIn("door.listed_not_offered", self.ws.codes())

    def test_only_the_judge_adds_an_action(self):
        self.wire_gate_to_kernel()
        self.ws.component("c5-reactions-and-clock", "reactions-and-clock",
                          extra='[[uses]]\ncomponent = "c1-kernel"\ndoors = [1]\n',
                          deps=["kernel"], lib_rs="use kernel::door_1;\n")
        self.assertIn("crossing.not_judge", self.ws.codes())

    def test_doors_in_never_ask_the_evaluator_for_meaning(self):
        self.ws.component("c3-evaluator", "evaluator",
                          extra='[[offers]]\ndoor = 1\nname = "Ask"\n', lib_rs="pub mod door_1 {}\n")
        self.ws.component("c6-doors-in", "doors-in",
                          extra='[[uses]]\ncomponent = "c3-evaluator"\ndoors = [1]\n',
                          deps=["evaluator"], lib_rs="use evaluator::door_1;\n")
        self.assertIn("crossing.not_judge", self.ws.codes())

    def test_wrong_judge(self):
        self.ws.write("components/c4-write-gate/component.toml",
                      manifest("gate"))
        self.assertIn("crossing.wrong_judge", self.ws.codes())

    def test_reach_not_declared_and_declared(self):
        self.ws.replace("kernel", lib_rs="use std::fs;\n")
        self.assertIn("reach.not_declared", self.ws.codes())
        self.ws.write("components/c1-kernel/component.toml", manifest(
            "kernel", files='["the organisation\'s folder"]'))
        self.assertNotIn("reach.not_declared", self.ws.codes())
        self.ws.replace("kernel", libs=["rusqlite"])
        self.assertIn("reach.not_declared", self.ws.codes())

    def test_a_test_reading_files_is_no_reach(self):
        self.ws.write("components/c1-kernel/door/tests/fixtures.rs", "use std::fs;\n")
        self.assertNotIn("reach.not_declared", self.ws.codes())

    def test_the_shared_folder_stays_inside(self):
        self.ws.replace("shared", deps=["kernel"])
        self.assertIn("shared.uses_component", self.ws.codes())
        self.ws.replace("shared", lib_rs="use std::net::TcpStream;\n")
        self.assertIn("shared.reaches_outside", self.ws.codes())



class TestWaysPast(unittest.TestCase):
    """Each is a small workspace that is right but for the one way past."""

    def setUp(self) -> None:
        self.ws = Workspace()
        self.ws.write("components/c1-kernel/component.toml", manifest(
            "kernel", extra='[[offers]]\ndoor = 1\nname = "Add an action"\n[[offers]]\ndoor = 2\nname = "Facts that hold"\n'))
        self.ws.replace("kernel", lib_rs="pub struct Kernel(u8);\npub mod start {}\npub mod door_1 {}\npub mod door_2 {}\n")

    def tearDown(self) -> None:
        self.ws.dir.cleanup()

    def gate(self, code: str, *doors: int, **crate) -> list[str]:
        """What is said of a write gate so written that declares the doors."""
        self.ws.write("components/c4-write-gate/component.toml", manifest("gate", "facts-in", uses("c1-kernel", *doors)))
        self.ws.replace("write-gate", **{"deps": ["kernel"], **crate}, lib_rs=code)
        return self.ws.codes()

    def test_a_door_is_found_however_its_import_is_written(self):
        for code in ("use kernel::{door_1, door_2};", "use ::kernel::{door_1::add, Kernel, door_2::{self, holds}};",
                     "use {kernel::door_1 as d, kernel::door_2};", "fn f() { kernel::door_1::add(); ::kernel::door_2::holds() }",
                     "use kernel // a remark\n :: door_1; type A = <kernel::door_2::Ask as B>::C;", "use kernel::r#door_1; use kernel::door_2;"):
            self.assertEqual(self.gate(code, 1, 2), [], code)
            self.assertEqual(self.gate(code, 1), ["use.door_not_declared"], code)

    def test_a_door_only_spoken_of_is_not_used(self):
        for code in ("// kernel::door_2", "/* /* a */ kernel::door_2 */", 'const A: &str = "kernel::door_2";',
                     'const A: &str = r#"" kernel::door_2"#;', "const A: char = '\"'; // kernel::door_2 \"",
                     "use crate::kernel::door_2;", "fn f<'a>(x: &'a str) { self::kernel::door_2() }"):
            self.assertEqual(self.gate("use kernel::door_1; " + code, 1), [], code)

    def test_a_use_that_hides_its_door_is_refused(self):
        for code in ("use kernel as k;", "use kernel::*;", "use kernel::{self as k};", "use kernel;", "extern crate kernel as k; use kernel::{self};",
                     "macro_rules! m { ($d:ident) => { kernel::$d::add() } }", "use kernel::{door_2, *};"):
            self.assertIn("use.not_readable", self.gate(code, 1), code)
        self.assertIn("crate.other_name", self.gate("use other::door_1;", 1, deps=[], renamed=["kernel"]))
        self.assertIn("crate.other_name", self.gate("", lib="kernel_2"))

    def test_code_taken_from_elsewhere_is_refused(self):
        for code in ('include!("../../c1-kernel/x.rs");', '#[path = "../../x.rs"] mod x;'):
            self.assertIn("use.not_readable", self.gate("use kernel::door_1;" + code, 1), code)

    def test_a_door_is_offered_by_its_own_component(self):
        for code in ("pub use kernel::door_1;", "pub use kernel::door_1::add;", "pub use kernel::door_1::*;", "mod a { pub use kernel::door_1 as d; }"):
            self.assertIn("use.passed_on", self.gate(code, 1), code)
        self.assertEqual(self.gate("use kernel::door_1; pub use kernel::{Kernel, door_1::KernelError};", 1), [])

    def test_only_the_callers_the_specification_names(self):
        self.ws.component("c13-presentation", "presentation", extra=uses("c1-kernel", 2),
                          deps=["kernel"], lib_rs="use kernel::door_2;\n")
        self.assertEqual(self.ws.codes(), ["use.not_a_caller"])

    def test_the_program_opens_and_crosses_nothing(self):
        self.ws.crate("uniti", "uniti", deps=["kernel"], lib_rs="use kernel::{start, Kernel};")
        self.assertEqual(self.ws.run(), [])
        self.ws.replace("uniti", deps=["kernel"], lib_rs="use kernel::door_1;")
        self.assertEqual(self.ws.codes(), ["crossing.not_judge"])
        self.ws.replace("uniti", deps=["kernel"], lib_rs="use kernel::door_2;")
        self.assertEqual(self.ws.codes(), ["use.not_a_caller"])
        self.ws.replace("uniti")
        self.assertEqual(self.gate("use kernel::{door_1, start};", 1), ["use.not_a_caller"])

    def test_the_evaluator_asked_through_a_grouped_import(self):
        self.ws.component("c3-evaluator", "evaluator", extra='[[offers]]\ndoor = 1\nname = "Ask"\n', lib_rs="pub mod door_1 {}\n")
        self.ws.component("c6-doors-in", "doors-in", extra=uses("c3-evaluator", 1), deps=["evaluator"], lib_rs="use evaluator::{door_1};")
        self.assertEqual(self.ws.codes(), ["crossing.not_judge"])

    def test_a_door_crate_offers_nothing_to_call_beside_its_doors(self):
        right = "pub mod door_1 {}\npub mod door_2 { pub fn holds() {} }\npub struct Kernel(u8);\n"
        for more in ("pub fn add() {}", 'pub unsafe extern "C" fn add() {}', "pub const fn add() {}", "pub mod inner {}", "pub use kernel_store;",
                     "pub use kernel_store::*;", "pub use kernel_store::add;", "pub trait Adds {}", "impl Kernel { pub fn add(&self) {} }",
                     "impl std::ops::Deref for Kernel { type Target = u8; }"):
            self.ws.replace("kernel", lib_rs=right + more)
            self.assertEqual(self.ws.codes(), ["door.outside_a_door"], more)
        self.ws.replace("kernel", lib_rs=right + "pub(crate) fn a() {} pub use kernel_store::{State, Error}; impl Kernel { fn a() {} } pub const A: u8 = 1;")
        self.assertEqual(self.ws.run(), [])

    def test_a_handle_is_closed(self):
        door = "pub use kernel_store::Kernel; pub mod door_2 {} pub mod door_1 { pub fn add(kernel: &mut Kernel, a: &[A]) -> u64 "
        self.ws.replace("kernel", lib_rs=door + "{ kernel.add(a) } }")
        self.assertEqual(self.ws.codes(), ["door.open_handle"])
        self.ws.replace("kernel", lib_rs=door + "{ kernel.0.add(a) } }")
        self.assertEqual(self.ws.run(), [])

    def test_reach_however_it_is_written(self):
        for code, kind in (("use std::{net};", "network"), ("use std::{fmt, net::{self, TcpStream}};", "network"), ("use std::os::unix::net::UnixStream;", "network"),
                           ("use std::os; type A = os::unix::net::UnixStream;", "network"), ("use std::fs as f;", "files"),
                           ("use std::path::Path; fn f(p: &Path) -> bool { p.exists() }", "files")):
            self.ws.replace("write-gate", lib_rs=code)
            said = self.ws.run()
            self.assertEqual(len(said), 1, code)
            self.assertTrue(said[0].startswith(f"reach.not_declared: c4-write-gate: {kind}"), said)

    def test_what_no_manifest_allows(self):
        for code in ("use std::process::Command;", "use std::process; fn f() { process::Command::new(a) }"):
            self.ws.replace("write-gate", lib_rs=code)
            self.assertEqual(self.ws.codes(), ["reach.not_allowed"], code)
        for code in ("use std::*;", "use std as s;"):
            self.ws.replace("write-gate", lib_rs=code)
            self.assertEqual(self.ws.codes(), ["use.not_readable"], code)
        self.ws.replace("write-gate", lib_rs="use std::process; fn f() { process::exit(1) }", libs=["ureq"])
        self.assertEqual(self.ws.codes(), ["reach.library_not_known"])

    def test_a_reach_declared_and_not_made(self):
        self.ws.write("components/c4-write-gate/component.toml", manifest("gate", "facts-in", files='["a file"]'))
        self.assertEqual(self.ws.codes(), ["reach.declared_not_made"])

    def test_a_crate_that_is_no_component(self):
        self.ws.crate("tools/load", "load")
        self.ws.replace("write-gate", deps=["load"])
        self.assertEqual(self.ws.codes(), ["crate.outside_components"])
        self.ws.replace("write-gate", deps=["elsewhere"])
        self.assertEqual(self.ws.codes(), ["crate.outside_components"])

    def test_a_content_address_is_declared(self):
        self.ws.write("content/uniti-base/system@v1.json", "{}")
        for code, address in (('const A: &str = "uniti-base/system/person";', "uniti-base/system/person"), ('const A: &str = "uniti-base/system";', "uniti-base/system"),
                              ('const A: &str = "alex/rental/customer";', "alex/rental/customer"), ('fn f() { g("read uniti-base/system/name of it") }', "uniti-base/system/name")):
            self.ws.write("components/c4-write-gate/component.toml", manifest("gate", "facts-in"))
            self.ws.replace("write-gate", lib_rs=code)
            self.assertEqual(self.ws.codes(), ["address.not_declared"], code)
            self.ws.write("components/c4-write-gate/component.toml", manifest("gate", "facts-in", addresses=f'["{address}"]'))
            self.assertEqual(self.ws.run(), [], code)
        self.ws.replace("write-gate", lib_rs='const A: &str = "standard/type"; const B: &str = "text/html"; // alex/rental/name')
        self.assertEqual(self.ws.codes(), ["address.declared_not_used"])

    def test_tests_are_not_the_system(self):
        """They may use any door, and only doors."""
        self.ws.write("components/c4-write-gate/door/src/story.rs", 'use kernel::door_2; const A: &str = "a/b/c";')
        code = "#[cfg(test)] mod story; #[cfg(test)] #[allow(x)] mod tests { use std::net; use kernel::{door_1, door_2}; }"
        self.ws.replace("write-gate", tests=["kernel"], lib_rs=code)
        self.assertEqual(self.ws.run(), [])
        self.ws.crate("components/c1-kernel/store", "kernel-store")
        self.ws.replace("write-gate", tests=["kernel-store"], lib_rs="#[cfg(test)] mod story;")
        self.assertEqual(self.ws.codes(), ["use.not_through_door"])

    def test_what_is_not_only_for_tests_is_the_system(self):
        for code in ("#[cfg(test)] use a::{b, c}; use std::fs;", "#[cfg(not(test))] use std::fs;", "#[cfg(test)] fn f<A, B>(a: A) -> B {} use std::fs;",
                     "#[cfg(test)] const A: [u8; 2] = [1, 2]; use std::fs;", "struct A { #[cfg(test)] a: u8, b: std::fs::File }", "#[cfg(test)] mod a; mod a { use std::fs; }"):
            self.ws.replace("write-gate", lib_rs=code)
            self.assertEqual(self.ws.codes(), ["reach.not_declared"], code)
        self.ws.write("components/c4-write-gate/door/src/a.rs", "use std::fs;")
        self.ws.replace("write-gate", lib_rs="#[cfg(test)] mod a; #[cfg(not(test))] mod a;")
        self.assertEqual(self.ws.codes(), ["reach.not_declared"])


class TestShell(unittest.TestCase):
    def setUp(self) -> None:
        self.ws = Workspace()
        self.ws.write("components/c14-web-shell/component.toml", manifest("shell", extra=uses("c6-doors-in")))

    def tearDown(self) -> None:
        self.ws.dir.cleanup()

    def said_of(self, name: str, text: str) -> list[str]:
        self.ws.write(f"components/c14-web-shell/{name}", text)
        return self.ws.codes()

    def test_a_client_like_any_other(self):
        self.assertEqual(self.said_of("src/a/page.tsx", 'import { b } from "../b"; import React from "react"; // a remark\nfetch("/api/page");\n'
                                      'const svg = "http://www.w3.org/2000/svg";'), [])

    def test_another_address(self):
        for text in ('fetch("https://example.org/x")', "new WebSocket(`wss://example.org`)", 'fetch("//example.org")'):
            self.assertEqual(self.said_of("src/a.ts", text), ["shell.other_address"], text)
        self.ws.write("components/c14-web-shell/src/a.ts", "")
        self.assertEqual(self.said_of("src/a.css", "a { background: url(https://example.org/a.png) }"), ["shell.other_address"])

    def test_server_code(self):
        for text in ('import a from "../../c1-kernel/a";', 'const a = await import("../../../shared/a");', 'import "/a";'):
            self.assertEqual(self.said_of("src/a.ts", text), ["shell.uses_server_code"], text)
        self.ws.write("components/c14-web-shell/src/a.ts", "")
        self.ws.crate("components/c14-web-shell/wasm", "web-shell-wasm")
        self.assertEqual(self.ws.codes(), ["shell.uses_server_code"])


if __name__ == "__main__":
    unittest.main()
