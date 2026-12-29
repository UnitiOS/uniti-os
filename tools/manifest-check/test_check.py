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

    def test_only_identity_says_it_is_identity(self):
        def says(folder, name, code):
            self.ws = Workspace()
            self.ws.replace("write-gate", lib_rs="pub mod door_1 { pub enum By { Doors, Identity, Birth } }\n")
            self.ws.component(folder, name, extra=uses("c4-write-gate", 1), deps=["write-gate"], lib_rs=code)
            return self.ws.codes()
        for code in ("use write_gate::door_1::By;\nfn f() { let _ = By::Identity; }\n",
                     "fn f() { let _ = write_gate::door_1::By::Birth; }\n",
                     "use write_gate::door_1::By::{Doors, Identity};\n",
                     "use write_gate::door_1::By as Who;\nfn f() { let _ = Who::Identity; }\n",
                     "use write_gate::door_1::By::*;\nfn f() { let _ = Identity; }\n",
                     "type Who = write_gate::door_1::By;\nfn f() { let _ = Who::Identity; }\n",
                     "use write_gate::door_1::*;\nfn f() { let _ = By::Identity; }\n",
                     "mod a { pub use write_gate::door_1::By; }\nfn f() { let _ = crate::a::By::Identity; }\n",
                     "use write_gate::door_1::By;\nmod a { fn f() { let _ = super::By::Identity; } }\n",
                     "use write_gate::door_1::By;\nfn f() { let _ = crate::By::Birth; }\n",
                     "fn f() { let _ = <write_gate::door_1::By>::Identity; }\n"):
            self.assertIn("use.not_a_caller", says("c6-doors-in", "doors-in", code), code)
        # Given on by an inner crate, which alone uses the write gate.
        for given, code in (("pub use write_gate::door_1::By;\n", "fn f() { let _ = doors_in_gate::By::Identity; }\n"),
                            ("pub type Who = write_gate::door_1::By;\n", "fn f() { let _ = doors_in_gate::Who::Identity; }\n")):
            self.ws = Workspace()
            self.ws.replace("write-gate", lib_rs="pub mod door_1 { pub enum By { Doors, Identity, Birth } }\n")
            self.ws.component("c6-doors-in", "doors-in", extra=uses("c4-write-gate", 1), deps=["doors-in-gate"], lib_rs=code)
            self.ws.crate("components/c6-doors-in/gate", "doors-in-gate", deps=["write-gate"], lib_rs=given)
            self.assertIn("use.not_a_caller", self.ws.codes(), given)
        self.assertNotIn("use.not_a_caller", says("c7-identity", "identity", "use write_gate::door_1::By;\nfn f() { let _ = By::Identity; }\n"))
        self.assertNotIn("use.not_a_caller", says("c6-doors-in", "doors-in", "use write_gate::door_1::By;\nfn f() { let _ = By::Doors; }\n"))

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
        for code in ("use kernel as k;", "use kernel::*;", "use kernel::{self as k};", "use kernel;", "extern crate kernel as k; fn f() { k::door_1::add() }",
                     "use kernel::{self};",
                     "macro_rules! m { ($d:ident) => { kernel::$d::add() } }", "use kernel::{door_2, *};"):
            self.assertIn("use.not_readable", self.gate(code, 1), code)
        self.assertIn("crate.other_name", self.gate("use other::door_1;", 1, deps=[], renamed=["kernel"]))
        self.assertIn("crate.other_name", self.gate("", lib="kernel_2"))

    def test_code_taken_from_elsewhere_is_refused(self):
        for code in ('include!("../../c1-kernel/x.rs");', '#[path = "../../x.rs"] mod x;', '#[cfg_attr(unix, path = "../x.rs")] mod x;'):
            self.assertIn("use.not_readable", self.gate("use kernel::door_1;" + code, 1), code)

    def test_a_door_is_offered_by_its_own_component(self):
        for code in ("pub use kernel::door_1;", "pub use kernel::door_1::add;", "pub use kernel::door_1::*;", "mod a { pub use kernel::door_1 as d; }"):
            self.assertIn("use.passed_on", self.gate(code, 1), code)
        self.assertEqual(self.gate("use kernel::door_1; pub use kernel::{Kernel, door_1::KernelError};", 1), [])

    def test_only_the_callers_the_specification_names(self):
        self.ws.component("c13-presentation", "presentation", extra=uses("c1-kernel", 2),
                          deps=["kernel"], lib_rs="use kernel::door_2;\n")
        self.assertEqual(self.ws.codes(), ["use.not_a_caller"])

    def test_the_graph_is_not_for_every_component(self):
        """All, says the table: those its point 4 names."""
        self.ws.component("c2-model-store", "model-store", extra='[[offers]]\ndoor = 3\nname = "A record"\n', lib_rs="pub mod door_3 {}\n")
        self.ws.component("c13-presentation", "presentation", extra=uses("c2-model-store", 3), deps=["model-store"], lib_rs="use model_store::door_3;")
        self.assertEqual(self.ws.codes(), ["use.not_a_caller"])
        self.ws.component("c5-reactions-and-clock", "reactions-and-clock", extra=uses("c2-model-store", 3), deps=["model-store"], lib_rs="use model_store::door_3;")
        self.ws.replace("presentation")
        self.ws.write("components/c13-presentation/component.toml", manifest("presentation"))
        self.assertEqual(self.ws.run(), [])

    def test_the_evaluator_called_by_one_that_is_no_judge(self):
        self.ws.component("c3-evaluator", "evaluator", extra='[[offers]]\ndoor = 1\nname = "Ask"\n', lib_rs="pub mod door_1 {}\n")
        self.ws.component("c7-identity", "identity", extra=uses("c3-evaluator", 1), deps=["evaluator"], lib_rs="use evaluator::door_1;")
        self.assertEqual(self.ws.codes(), ["crossing.not_judge"])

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
        right = "pub mod door_1 {}\npub mod door_2 { pub fn holds() {} }\npub struct Kernel(std::sync::Mutex<u8>);\n"
        for more in ("pub fn add() {}", 'pub unsafe extern "C" fn add() {}', "pub const fn add() {}", "pub mod inner {}", "pub use kernel_store;",
                     "pub use kernel_store::*;", "pub use kernel_store::add;", "pub trait Adds {}", "impl Kernel { pub fn add(&self) {} }", "impl<'a> Kernel { pub const fn add() {} }",
                     "impl std::ops::Deref for Kernel { type Target = u8; }", "mod a { impl crate::Kernel { pub fn add(&self) {} } }"):
            self.ws.replace("kernel", lib_rs=right + more)
            self.assertEqual(self.ws.codes(), ["door.outside_a_door"], more)
        self.ws.replace("kernel", lib_rs=right + "pub(crate) fn a() {} pub use kernel_store::{State, Error}; impl Kernel { fn a() {} pub(crate) fn b() {} } pub const A: u8 = 1;"
                        "pub struct Refused(&'static str); impl Refused { pub fn code(&self) -> &str { self.0 } } impl AsRef<str> for Refused {}")
        self.assertEqual(self.ws.run(), [])

    def test_a_handle_is_closed(self):
        self.ws.crate("components/c1-kernel/values", "kernel-values", lib_rs="pub struct Values { lock: std::sync::Mutex<u8> }")
        self.ws.crate("components/c1-kernel/store", "kernel-store", lib_rs="use kernel_values::Values; pub struct Kernel { values: Values }"
                      " impl Kernel { pub fn add(&self) {} } pub struct State(u8); impl State { pub fn last(&self) {} }"
                      " pub enum Error { Io(Box<dyn std::error::Error>) } impl std::error::Error for Error {} impl Error { pub fn code(&self) {} }")
        doors = " pub mod door_2 {} pub mod door_1 { use crate::Kernel; pub fn add(kernel: &mut Kernel, a: &[A]) -> u64 { %s } }"
        for given, how in (("pub use kernel_store::Kernel;", "kernel.add(a)"), ("pub use kernel_store::Kernel;", "kernel_store::Kernel::add(kernel)"),
                           ("pub type Kernel = kernel_store::Kernel;", "kernel.add(a)"), ("pub struct Kernel(pub kernel_store::Kernel);", "kernel.0.add(a)"),
                           ("pub struct Kernel { pub a: u8, pub inner: Vec<kernel_store::Kernel> }", "kernel.inner.add(a)"),
                           ("use kernel_store as s; pub use s::Kernel;", "kernel.add(a)"),
                           ("pub struct Kernel(kernel_store::Kernel); pub mod start { pub fn open() -> kernel_store::Kernel {} }", "kernel.0.add(a)")):
            self.ws.replace("kernel", lib_rs=given + doors % how)
            self.assertEqual(self.ws.codes(), ["door.open_handle"], given)
        closed = "pub struct Kernel(kernel_store::Kernel); pub use kernel_store::{State, Error};"
        self.ws.replace("kernel", lib_rs=closed + doors % "if a.is_empty() { return 0; } let b = a.clone(); kernel.0.add(a)")
        self.assertEqual(self.ws.run(), [])

    def store(self) -> None:
        self.ws.crate("components/c1-kernel/store", "kernel-store", lib_rs="pub mod inner {} pub struct Kernel(std::sync::Mutex<u8>);"
                      " impl Kernel { pub fn add(&self) {} } pub trait Adds { fn add(&self); } pub fn count() {}")

    def test_a_handle_given_out_another_way(self):
        self.store()
        closed = "pub struct Kernel(kernel_store::Kernel); pub mod door_1 {} pub mod door_2 { %s } %s"
        for inside, beside, code in (
                ("", "pub enum Opened { Yes(kernel_store::Kernel), No }", "door.open_handle"),
                ("", "pub enum Opened { Yes { kernel: kernel_store::Kernel }, No }", "door.open_handle"),
                ("pub use kernel_store;", "", "door.outside_a_door"), ("pub use kernel_store as s;", "", "door.outside_a_door"),
                ("pub use kernel_store::*;", "", "door.outside_a_door"), ("pub use kernel_store::inner;", "", "door.outside_a_door"),
                ("pub extern crate kernel_store;", "", "door.outside_a_door"),
                ("", "pub use kernel_store::Adds;", "door.outside_a_door"), ("", "pub static A: u8 = B;", "door.outside_a_door"),
                ("pub static A: Mutex<Option<kernel_store::Kernel>> = B;", "", "door.open_handle"),
                ("pub fn db() -> rusqlite::Connection {}", "", "door.open_handle"),
                ("use rusqlite::Connection; pub fn db() -> Connection {}", "", "door.open_handle"),
                ("", "pub struct Db { pub db: rusqlite::Connection }", "door.open_handle"),
                ("", "pub struct Someone { pub waits: std::sync::Mutex<u8> }", "door.open_handle"),
                ("", "use std::sync::RwLock; pub enum Waits { Yes(RwLock<u8>) }", "door.open_handle"),
                ("use std::{cell::RefCell, sync::Arc}; pub fn waits() -> Arc<RefCell<u8>> {}", "", "door.open_handle"),
                ("pub fn a() -> crate::Inner {}", "type Inner = kernel_store::Kernel;", "door.open_handle"),
                ("use kernel_store::Kernel; pub fn a() -> Kernel {}", "pub mod start { use crate::Kernel; pub fn open() -> Kernel {} }", "door.open_handle"),
                ("pub fn a() -> super::Inner {}", "use kernel_store::Kernel as Inner;", "door.open_handle"),
                ("pub struct A; impl A { pub fn inside(self) -> kernel_store::Kernel {} }", "", "door.open_handle"),
                ("pub use crate::kept::Cache;", "mod kept { pub struct Cache(std::cell::RefCell<u8>); impl Cache { pub fn new() {} } }", "door.outside_a_door"),
                ("pub fn a() -> crate::kept::Cache {}", "mod kept { pub struct Cache(std::cell::RefCell<u8>); impl Cache { pub fn new() {} } }", "door.outside_a_door")):
            self.ws.replace("kernel", lib_rs=closed % (inside, beside), libs=["rusqlite"])
            self.ws.write("components/c1-kernel/component.toml", (self.ws.root / "components/c1-kernel/component.toml").read_text(encoding="utf-8")
                          .replace("tables = []", 'tables = ["its own"]'))
            self.assertEqual(self.ws.codes(), [code], inside + beside)

    def test_what_is_data_or_stays_inside_is_no_handle(self):
        self.store()
        closed = "pub struct Kernel(kernel_store::Kernel); pub mod door_1 {} pub mod door_2 { %s } %s"
        for inside, beside in (
                ("", "pub enum Cell { Value(String), Closed } pub struct Answer { cells: Vec<Cell> } impl Answer { pub fn rows(&self) -> &[Cell] {} }"),
                ("", "mod words { pub enum Sender { Person } } use words::Sender; pub struct Login { by: Sender } impl Login { pub fn by(&self) {} }"),
                ("", "mod cache { use std::cell::RefCell; pub struct Cache { kept: RefCell<u8> } impl Cache { pub fn new(k: kernel_store::Kernel) -> Self {} } }"),
                ("pub struct Answer(u8); impl Answer { pub fn rows(&self) {} }", "mod written { pub fn show(a: &crate::door_2::Answer) -> String { a.to_string() } }"),
                ("pub fn file() -> Option<std::fs::File> {} pub fn stream() -> std::sync::mpsc::Receiver<u8> {}", "pub struct Waits { waits: std::sync::Mutex<u8> }"),
                ("pub fn all() -> Vec<crate::Cell> {}", "pub struct Cell(u8);"),
                ("pub use kernel_store::count; pub fn a() -> rusqlite::Result<u8> {}", ""),
                ("use crate::Kernel; pub fn a(kernel: &Kernel) {}", "mod made { use kernel_store::Kernel; pub fn a() -> Kernel {} }"),
                ("pub struct Model(kernel_store::Kernel); pub fn plans(model: &Model) -> u8 { model.0.plans() }", "")):
            self.ws.replace("kernel", lib_rs=closed % (inside, beside))
            self.assertEqual([r for r in self.ws.run() if r.startswith("door.")], [], inside + beside)

    def test_a_private_module_in_its_own_file(self):
        self.store()
        kept = "pub struct Cache(std::cell::RefCell<u8>); impl Cache { pub fn new() {} } pub fn inside() -> kernel_store::Kernel {}"
        right = "pub struct Kernel(kernel_store::Kernel); pub mod door_1; pub mod door_2 {} "
        self.ws.replace("kernel", lib_rs=right + "mod cache;")
        self.ws.write("components/c1-kernel/door/src/cache.rs", kept)
        self.ws.write("components/c1-kernel/door/src/door_1.rs", "")
        self.assertEqual(self.ws.run(), [])
        self.ws.write("components/c1-kernel/door/src/door_1.rs", "pub fn inside() -> kernel_store::Kernel {}")
        self.assertEqual(self.ws.codes(), ["door.open_handle"])

    def test_what_a_private_module_holds_and_a_name_gives_on(self):
        """How a long door crate is split: the previous words of the checker
        took it for private."""
        self.store()
        kernel = "pub struct Kernel(kernel_store::Kernel);"
        for lib, files, code in (
                ("mod handle; pub use handle::Kernel;", {"handle": "pub struct Kernel { pub inner: kernel_store::Kernel }"}, "door.open_handle"),
                ("mod handle; pub use handle::Kernel;", {"handle": "pub struct Kernel(kernel_store::Kernel); impl Kernel { pub fn add() {} }"}, "door.outside_a_door"),
                (kernel + "mod api; pub mod door_7 { pub use crate::api::raw; }", {"api": "pub fn raw(k: &crate::Kernel) -> &kernel_store::Kernel {}"}, "door.open_handle"),
                (kernel + "mod api; pub mod door_7 { pub use crate::api::*; }", {"api": "pub fn raw(k: &crate::Kernel) -> &kernel_store::Kernel {}"}, "door.open_handle"),
                (kernel + "mod api; pub mod door_7 { pub use super::api; }", {"api": "pub enum A { Yes(kernel_store::Kernel) }"}, "door.open_handle"),
                (kernel + "mod api; pub mod door_7 { pub use crate::api::raw; }", {"api": "mod deep; pub use deep::raw;", "api/deep": "pub static raw: A<kernel_store::Kernel> = 1;"}, "door.open_handle"),
                (kernel + "mod api; pub mod door_7 { pub use crate::api::*; }", {"api": "pub mod deep;", "api/deep": "pub use kernel_store::Kernel;"}, "door.open_handle"),
                (kernel + "mod adds; pub use adds::Adds;", {"adds": "pub trait Adds { fn add(&self); } impl Adds for crate::Kernel {}"}, "door.outside_a_door"),
                (kernel + "use kernel_store::Kernel as Inner; pub mod door_7;", {"door_7": "use crate::{Inner, Kernel}; pub fn raw(k: &mut Kernel) -> &mut Inner {}"}, "door.open_handle"),
                (kernel + "use kernel_store::Kernel as Inner; pub mod door_7;", {"door_7": "use super::*; pub fn raw(k: &mut Kernel) -> &mut Inner {}"}, "door.open_handle"),
                (kernel + "use kernel_store as s; pub mod door_7;", {"door_7": "use super::s::Kernel as K; pub fn raw(k: K) {}"}, "door.open_handle"),
                (kernel + "pub mod door_7;", {"door_7": "pub trait Raw { fn raw(&self) -> &kernel_store::Kernel; }"}, "door.open_handle")):
            self.ws.replace("kernel", lib_rs="pub mod door_1 {} pub mod door_2 {} " + lib)
            manifest_of = self.ws.root / "components/c1-kernel/component.toml"
            kept = manifest_of.read_text(encoding="utf-8")
            if "door_7" in lib:
                manifest_of.write_text(kept.replace("[reach]", '[[offers]]\ndoor = 7\nname = "Attachments"\n\n[reach]'), encoding="utf-8")
            for name, text in files.items():
                self.ws.write(f"components/c1-kernel/door/src/{name}.rs", text)
            self.assertEqual(self.ws.codes(), [code], (lib, files))
            manifest_of.write_text(kept, encoding="utf-8")
            for name in files:
                (self.ws.root / f"components/c1-kernel/door/src/{name}.rs").unlink()

    def test_a_lock_named_by_another_file(self):
        right = "pub struct Kernel(u8); pub mod door_1 {} pub mod door_2 {} pub use kernel_store::Pool;"
        for lib, pool in (("use std::sync::Mutex; mod pool; pub use pool::Pool;", "use super::*; pub struct Pool { c: Mutex<u8> } impl Pool { pub fn take() {} }"),
                          ("use std::sync::Mutex; mod pool; pub use pool::Pool;", "use crate::Mutex as M; pub struct Pool { c: M<u8> } impl Pool { pub fn take() {} }"),
                          ("mod pool; pub use pool::Pool;", "use std::sync::*; pub struct Pool { c: Mutex<u8> } impl Pool { pub fn take() {} }"),
                          ("mod pool; pub use pool::Pool;", "pub struct Pool { c: Mutex<u8> } impl Pool { pub fn take() {} }")):
            self.ws.crate("components/c1-kernel/store", "kernel-store", lib_rs=lib)
            self.ws.write("components/c1-kernel/store/src/pool.rs", pool)
            self.ws.replace("kernel", lib_rs=right)
            self.assertEqual(self.ws.codes(), ["door.open_handle"], lib + pool)
        self.ws.crate("components/c1-kernel/store", "kernel-store", lib_rs="mod pool; mod cell; use cell::Cell; pub use pool::Pool;")
        self.ws.write("components/c1-kernel/store/src/cell.rs", "pub enum Cell { Closed }")
        self.ws.write("components/c1-kernel/store/src/pool.rs", "use super::*; pub struct Pool { c: Vec<Cell> } impl Pool { pub fn take() {} }")
        self.assertEqual(self.ws.run(), [])

    def test_a_file_passed_on_is_no_reach(self):
        self.ws.replace("write-gate", lib_rs="fn f() -> Option<std::fs::File> { a }")
        self.assertEqual(self.ws.run(), [])
        for code in ("fn f() { std::fs::File::open(a) }", "use std::fs::File; fn f() { a.map(File::open) }", "use std::fs; fn f() { fs::File::create(a) }"):
            self.ws.replace("write-gate", lib_rs=code)
            self.assertEqual(self.ws.codes(), ["reach.not_declared"], code)

    def test_what_a_door_only_hands_on_is_the_door(self):
        """A model only read holds no lock, and its methods pass the door."""
        self.ws.crate("components/c1-kernel/store", "kernel-store", lib_rs="pub struct Model(u8); impl Model { pub fn card(&self) {} }")
        for given in ("pub use kernel_store::Model;", "pub struct Model(u8); impl Model { pub fn card(&self) {} }"):
            lib = given + " pub mod door_2 {} pub mod door_1 { use crate::Model; pub fn card(model: &Model, a: &Id) -> u8 { %s } }"
            self.ws.replace("kernel", lib_rs=lib % "let a = a.clone(); model.card(a)")
            self.assertIn(self.ws.codes(), (["door.open_handle"], ["door.outside_a_door"]), given)
            self.ws.replace("kernel", lib_rs=lib.replace("&Model", "&crate::Model") % "model.card(a)")
            self.assertIn(self.ws.codes(), (["door.open_handle"], ["door.outside_a_door"]), given)
            self.ws.replace("kernel", lib_rs=lib % "if model.card() { return 1; } 2")
            self.assertEqual(self.ws.run(), [], given)

    def test_reach_however_it_is_written(self):
        for code, kind in (("use std::{net};", "network"), ("use std::{fmt, net::{self, TcpStream}};", "network"), ("use std::os::unix::net::UnixStream;", "network"),
                           ("use std::os; type A = os::unix::net::UnixStream;", "network"), ("use std::fs as f;", "files"),
                           ("use std::path::Path; fn f(p: &Path) -> bool { Path::exists(p) }", "files"), ("use std::net; use net::TcpStream;", "network"),
                           ("fn f() -> bool { std::env::temp_dir().join(A).exists() }", "files"), ("mod a { use std::net as d; } mod b { use crate::x as d; }", "network"),
                           ("use std::path::Path; fn f(p: &Path) -> bool { p.exists() }", "files"),
                           ("fn f(u: &Url) -> bool { u.socket_addrs(|| None).is_ok() }", "network"),
                           ("fn f(u: &Url) -> bool { Url::socket_addrs(u, g).is_ok() }", "network")):
            self.ws.replace("write-gate", lib_rs=code)
            said = self.ws.run()
            self.assertEqual(len(said), 1, code)
            self.assertTrue(said[0].startswith(f"reach.not_declared: c4-write-gate: {kind}"), said)

    def test_what_no_manifest_allows(self):
        for code in ("use std::process::Command;", "use std::process; use process::Command;", "use std::process; fn f() { process::Command::new(a) }"):
            self.ws.replace("write-gate", lib_rs=code)
            self.assertEqual(self.ws.codes(), ["reach.not_allowed"], code)
        for code in ("use std::*;", "use std as s;", "extern crate std as s; fn f() { s::process::Command::new(a) }"):
            self.ws.replace("write-gate", lib_rs=code)
            self.assertIn("use.not_readable", self.ws.codes(), code)
        self.ws.replace("write-gate", lib_rs="use std::process; fn f() { process::exit(1) }", libs=["ureq"])
        self.assertEqual(self.ws.codes(), ["reach.library_not_known"])

    def test_an_address_of_the_network_as_data(self):
        self.ws.replace("write-gate", lib_rs="fn f(a: &str) -> bool { a.parse::<std::net::IpAddr>().is_ok() } use std::net::{SocketAddr, Ipv4Addr};")
        self.assertEqual(self.ws.run(), [])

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
                              ('const A: &str = "uniti/party/name";', "uniti/party/name"), ('const A: &str = "uniti/party/Person";', "uniti/party/Person"), ('fn f() { g("read uniti-base/system/name of it") }', "uniti-base/system/name")):
            self.ws.write("components/c4-write-gate/component.toml", manifest("gate", "facts-in"))
            self.ws.replace("write-gate", lib_rs=code)
            self.assertEqual(self.ws.codes(), ["address.not_declared"], code)
            self.ws.write("components/c4-write-gate/component.toml", manifest("gate", "facts-in", addresses=f'["{address}"]'))
            self.assertEqual(self.ws.run(), [], code)
        self.ws.replace("write-gate", lib_rs='const A: &str = "standard/type"; const B: &str = "text/html"; // uniti-base/system\n'
                        'const C: &str = "api/v1/actions"; const D: &str = "uniti/preview"; const E: &str = "content/uniti-base/system@v1.json";')
        self.assertEqual(self.ws.codes(), ["address.declared_not_used"])

    def test_tests_are_not_the_system(self):
        """They may use any door, and only doors."""
        self.ws.write("components/c4-write-gate/door/src/story.rs", 'use kernel::door_2; const A: &str = "a/b/c";')
        self.ws.write("components/c4-write-gate/door/src/story/deep.rs", "use std::fs;")
        self.ws.write("components/c4-write-gate/door/src/whole.rs", "//! Help.\n#![cfg(test)]\nuse std::fs;")
        self.ws.replace("write-gate", lib_rs="pub mod tests { #![cfg(test)] use std::fs; use kernel::door_2; }")
        self.ws.write("components/c4-write-gate/door/src/story.rs", "")
        self.ws.write("components/c4-write-gate/door/src/story/deep.rs", "")
        self.assertEqual(self.ws.run(), [])
        for asked in ("all(test, unix)", "all(unix, test)"):
            self.ws.replace("write-gate", lib_rs=f"#[cfg({asked})] mod tests {{ use std::fs; }}")
            self.ws.write("components/c4-write-gate/door/src/story.rs", "")
            self.ws.write("components/c4-write-gate/door/src/story/deep.rs", "")
            self.assertEqual(self.ws.run(), [], asked)
        self.ws.write("components/c4-write-gate/door/src/story/deep.rs", "use std::fs;")
        self.ws.write("components/c4-write-gate/door/src/story.rs", 'use kernel::door_2; mod deep; const A: &str = "uniti-base/b/c";')
        code = "#[cfg(test)] mod story; #[cfg(test)] #[allow(x)] mod tests { use std::net; use kernel::{door_1, door_2}; }"
        self.ws.replace("write-gate", tests=["kernel"], lib_rs=code)
        self.assertEqual(self.ws.run(), [])
        self.ws.crate("components/c1-kernel/store", "kernel-store")
        self.ws.replace("write-gate", tests=["kernel-store"], lib_rs="#[cfg(test)] mod story;")
        self.assertEqual(self.ws.codes(), ["use.not_through_door"])

    def test_what_is_not_only_for_tests_is_the_system(self):
        for code in ("#[cfg(test)] use a::{b, c}; use std::fs;", "#[cfg(not(test))] use std::fs;", "#[cfg(test)] fn f<A, B>(a: A) -> B {} use std::fs;",
                     "#[cfg(test)] const A: [u8; 2] = [1, 2]; use std::fs;", "struct A { #[cfg(test)] a: u8, b: std::fs::OpenOptions }", "#[cfg(test)] mod a; mod a { use std::fs; }",
                     "#[cfg(test)] const fn a() -> u8 { 1 } fn b() { let a = std::fs::read; }", "#[cfg(test)] pub(crate) const unsafe fn a() {} use std::fs;",
                     "#[cfg(any(test, unix))] use std::fs;", "#[cfg(all(unix, not(test)))] use std::fs;", "#[cfg(test)] const { assert!(A) } use std::fs;",
                     "#[cfg(test)] extern \"C\" { fn a(); } use std::fs;", "#[cfg(test)] macro_rules! a { () => {} } use std::fs;",
                     "struct A { #[cfg(test)] r#type: u8, a: Option<std::net::TcpStream> }",
                     "#[cfg(test)] mod a { } use std::fs;", "mod a { #![cfg(test)] fn b() {} } use std::fs;", "mod a { #![cfg(unix)] use std::fs; }",
                     "fn f() { #[cfg(test)] let a = B { b: 1 }; std::fs::read(a) }", "fn f() { #[cfg(test)] if a { b } std::fs::read(a) }"):
            self.ws.replace("write-gate", lib_rs=code)
            self.assertEqual(self.ws.codes(), ["reach.not_declared"], code)
        self.ws.write("components/c4-write-gate/door/src/a.rs", "use std::fs;")
        self.ws.replace("write-gate", lib_rs="#[cfg(test)] mod a; #[cfg(not(test))] mod a;")
        self.assertEqual(self.ws.codes(), ["reach.not_declared"])
        self.ws.write("components/c4-write-gate/door/src/main.rs", "mod a;")
        self.ws.write("components/c4-write-gate/door/src/a.rs", "mod b;")
        self.ws.write("components/c4-write-gate/door/src/a/b.rs", "use std::fs;")
        self.ws.replace("write-gate", lib_rs="#[cfg(test)] mod a;")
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
        self.assertEqual(self.said_of("src/a/page.tsx", 'import { b } from "../b"; import React from "react"; // see "https://example.org"\n/* (//a) */ fetch("/api/page");\n'
                                      'const svg = "http://www.w3.org/2000/svg";'), [])

    def test_another_address(self):
        for text in ('fetch("https://example.org/x")', "new WebSocket(`wss://example.org`)", 'new WebSocket("ws://" + host)', 'const a = "/* "; fetch("https://example.org"); // */',
                      'fetch("//example.org")'):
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
