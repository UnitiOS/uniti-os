"""Holds callers.toml against the specification's tables of doors: every door
of a table is there, under its number and name, and every caller of the list
is named by the row — or, marked `sheet`, by the caller's build sheet.
"""

import re
import tomllib
import unittest
from pathlib import Path

HERE = Path(__file__).parent
REPO = HERE.parent.parent
COMPONENTS = REPO / "specification" / "spec" / "3-components"
TABLES = {
    "c1-kernel": ("c1-kernel/04-doors.md", "### Doors"),
    "c2-model-store": ("c2-model-store/03-doors.md", "### Doors"),
    "c3-evaluator": ("c3-evaluator.md", "### The evaluator's doors"),
    "c4-write-gate": ("c4-write-gate.md", "### Its doors"),
    "c5-reactions-and-clock": ("c5-reactions-and-clock.md", "### Its doors"),
    "c6-doors-in": ("c6-doors-in.md", "### Its doors"),
    "c7-identity": ("c7-identity.md", "### Its doors"),
    "c10-module-lifecycle": ("c10-module-lifecycle.md", "### Its doors"),
    "c11-doors-out": ("c11-doors-out.md", "### Its doors"),
    "c12-read-gate": ("c12-read-gate.md", "### Its doors"),
    "c13-presentation": ("c13-presentation/01-concept.md", "### Its doors"),
}
# Numbers a row names that are no callers.
NOT_CALLERS = {
    ("c7-identity", "11"): {"c1", "c4", "c10"},  # whose acts are confirmed
    ("c7-identity", "12"): {"c4", "c10"},        # the same
    ("c12-read-gate", "1"): {"c5"},              # its door sets the time of reading
}
# How a row names a caller, beside its number.
NAMES = {
    "c3": "evaluator", "c4": "write gate", "c5": "reactions", "c6": "doors in", "c7": "identity",
    "c10": "module lifecycle", "c11": "doors out", "c12": "read gate", "c13": "presentation",
    "program": "operator|operations|operator procedures",
}
SHEETS = {p.name.split("-")[0]: p for p in (REPO / "docs" / "guide" / "components").glob("c*.md")}


def rows(component: str) -> dict[str, tuple[str, str]]:
    """Of each door of the table, its number: its first cell of text, and
    the cell of its callers."""
    path, heading = TABLES[component]
    section = (COMPONENTS / path).read_text(encoding="utf-8").split(f"\n{heading}\n")[1]
    found, callers_at = {}, None
    for line in re.split(r"\n#+ ", section)[0].splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if cells[0] == "#":
            callers_at = next((i for i, c in enumerate(cells) if c in ("Callers", "Caller")), None)
        elif callers_at and re.fullmatch(r"\d+", cells[0]) and len(cells) > callers_at:
            found[cells[0]] = (cells[1], cells[callers_at])
    return found


def names(text: str, caller: str) -> bool:
    by_number = caller != "program" and re.search(rf"\b{caller}\b", text, re.IGNORECASE)
    return bool(by_number or caller in NAMES and re.search(rf"\b(?:{NAMES[caller]})\b", text, re.IGNORECASE))


@unittest.skipUnless(COMPONENTS.is_dir(), "the specification is not here")
class TestCallers(unittest.TestCase):
    def setUp(self) -> None:
        self.callers = tomllib.loads((HERE / "callers.toml").read_text(encoding="utf-8"))

    def test_every_door_by_its_number_and_name(self):
        self.assertEqual(self.callers.keys(), TABLES.keys())
        for component, doors in self.callers.items():
            table = {n: row for n, row in rows(component).items() if "Withdrawn" not in row[0] + row[1] and row[1] != "—"}
            self.assertEqual(doors.keys(), table.keys(), component)
            for n, door in doors.items():
                if "name" in door:
                    self.assertIn(f"**{door['name']}**", table[n][0], f"{component} {n}")

    def test_every_caller_is_named_there(self):
        for component, doors in self.callers.items():
            table = rows(component)
            for n, door in doors.items():
                said = table[n][1]
                for caller in door["callers"] if door["callers"] != "all" else []:
                    self.assertTrue(names(said, caller), f"{component} {n}: {caller} is not in: {said}")
                if door["callers"] == "all":
                    self.assertRegex(said, r"^(All|Every component)\b", f"{component} {n}")
                for caller in door.get("sheet", []):
                    self.assertFalse(names(said, caller), f"{component} {n}: {caller} is in the table")
                    self.assertIn("Doors it uses", SHEETS[caller].read_text(encoding="utf-8"))

    def test_no_caller_named_there_is_left_out(self):
        """A component's number in the row that is not in the list. The
        component itself may be: what it calls of its own is no use."""
        for component, doors in self.callers.items():
            table = rows(component)
            for n, door in doors.items():
                if door["callers"] == "all":
                    continue
                # A link names a source, not a caller.
                said = re.sub(r"\[[^\]]*\]\([^)]*\)", "", table[n][1])
                found = {c.lower() for c in re.findall(r"\bC\d+\b", said)}
                extra = found - set(door["callers"]) - set(door.get("sheet", [])) - {component.split("-")[0]}
                with self.subTest(door=(component, n)):
                    self.assertEqual(extra, NOT_CALLERS.get((component, n), set()), f"{component} {n}: {said}")


if __name__ == "__main__":
    unittest.main()
