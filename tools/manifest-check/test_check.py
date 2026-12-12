"""Tests of the checker of manifests: one passing workspace, then each refusal.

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
addresses = []
{extra}
[reach]
files = {files}
tables = []
network = []
"""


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

    def crate(self, rel: str, name: str, deps=(), libs=(), lib_rs: str = "") -> None:
        self.write(f"{rel}/Cargo.toml", f'[package]\nname = "{name}"\n')
        self.write(f"{rel}/src/lib.rs", lib_rs)
        self.packages.append({
            "name": name,
            "manifest_path": str(self.root / rel / "Cargo.toml"),
            "dependencies": [{"name": d, "path": "x"} for d in deps] + [{"name": lib} for lib in libs],
        })

    def component(self, folder, name, judges="none", extra="", files="[]", **crate):
        self.write(f"components/{folder}/component.toml",
                   MANIFEST.format(role=name, judges=judges, extra=extra, files=files))
        self.crate(f"components/{folder}/door", name, **crate)

    def shared(self, **crate) -> None:
        self.write("shared/component.toml", MANIFEST.format(role="shared", judges="none", extra="", files="[]"))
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
        self.ws.write("components/c1-kernel/component.toml", MANIFEST.format(
            role="kernel", judges="none", files="[]",
            extra='[[offers]]\ndoor = 1\nname = "add an action"\n'))
        self.ws.replace("kernel", lib_rs="pub mod door_1 {}\n")
        self.ws.write("components/c4-write-gate/component.toml", MANIFEST.format(
            role="gate", judges="facts-in", files="[]",
            extra='[[uses]]\ncomponent = "c1-kernel"\ndoors = [1]\n'))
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
        self.ws.write("components/c4-write-gate/component.toml", MANIFEST.format(
            role="gate", judges="facts-in", files="[]",
            extra='[[uses]]\ncomponent = "c1-kernel"\ndoors = []\n'))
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
                          extra='[[offers]]\ndoor = 1\nname = "read"\n', lib_rs="pub mod door_1 {}\n")
        self.ws.component("c6-doors-in", "doors-in",
                          extra='[[uses]]\ncomponent = "c3-evaluator"\ndoors = [1]\n',
                          deps=["evaluator"], lib_rs="use evaluator::door_1;\n")
        self.assertIn("crossing.not_judge", self.ws.codes())

    def test_wrong_judge(self):
        self.ws.write("components/c4-write-gate/component.toml",
                      MANIFEST.format(role="gate", judges="none", extra="", files="[]"))
        self.assertIn("crossing.wrong_judge", self.ws.codes())

    def test_reach_not_declared_and_declared(self):
        self.ws.replace("kernel", lib_rs="use std::fs;\n")
        self.assertIn("reach.not_declared", self.ws.codes())
        self.ws.write("components/c1-kernel/component.toml", MANIFEST.format(
            role="kernel", judges="none", extra="", files='["the organisation\'s folder"]'))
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


if __name__ == "__main__":
    unittest.main()
