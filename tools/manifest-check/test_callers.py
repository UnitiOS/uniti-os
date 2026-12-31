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
# The components inside that call the graph directly for any of its doors (its
# point 4); presentation calls door 48 only.
INSIDE = {"c3", "c4", "c5", "c6", "c7", "c10", "c11", "c12"}
# Doors a sheet names beside a component, and the caller does not call: a door
# of a third component in the same words, or what another hands on to it.
NOT_A_CALL: dict[tuple[str, str], set[str]] = {
    ("c1-kernel", "1"): {"c5"},                 # the clock's own door 1
    ("c4-write-gate", "4"): {"c7", "c13"},      # the read gate's door 4, the answer filtered
    ("c5-reactions-and-clock", "1"): {"c3"},    # the evaluator's own door 1
    ("c5-reactions-and-clock", "12"): {"c3"},   # its own door 12, called by the clock
    ("c5-reactions-and-clock", "44"): {"c3"},   # the graph's, asked by the read gate
    ("c7-identity", "1"): {"c4", "c12"},        # who acts and who reads, carried by the doors in
    ("c7-identity", "4"): {"c5"},               # asked by the doors out
    ("c7-identity", "12"): {"c10"},             # a confirmed act, handed to it by identity
    ("c10-module-lifecycle", "4"): {"c6", "c13"},  # presentation's door 4
    ("c10-module-lifecycle", "5"): {"c13"},     # presentation's own door 5
    ("c12-read-gate", "6"): {"c11"},            # the doors out's own door 6
}
# The order the components are built on each other: each calls those before it
# (B-7). Two crates cannot be built on each other, so a call the other way is
# here by name, with how, or when, it is made possible.
ORDER = ["c1", "c2", "c3", "c5", "c12", "c4", "c13", "c10", "c7", "c11", "c6"]
UPWARD = {
    # Asked by the form in the graph's door 1, answered by the module lifecycle.
    ("c10", "1"): {"c3", "c4", "c5", "c12"},
    # Decided before the work of their stage.
    ("c4", "1"): {"c5"},         # stage 4: a reaction's own action
    ("c5", "2"): {"c3"},         # stage 4: how far the reactions have run
    ("c6", "1"): {"c10"},        # stage 4: the examples of a message in
    ("c6", "2"): {"c11"},        # stage 4: the answer to our own call
    ("c7", "6"): {"c10"},        # stage 5: signing as the home
    **{("c11", n): {"c10"} for n in "1234"},  # stage 5: packages sent and fetched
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


def sheet(caller: str) -> dict[str, set[str]]:
    """Of each component the caller's build sheet says it uses, the doors:
    by their numbers, or by their names."""
    text = SHEETS[caller].read_text(encoding="utf-8")
    row = next(line for line in text.splitlines() if "**Doors it uses**" in line)
    row = re.sub(r"\((?:[^()]*\[[^\]]*\]\([^)]*\))+[^()]*\)|\[[^\]]*\]\([^)]*\)", "", row)
    found: dict[str, set[str]] = {}
    parts = re.split(r"\*\*[^*]*\((C\d+)\)[^*]*\*\*", row)
    for number, said in zip(parts[1::2], parts[2::2]):
        component = next((c for c in TABLES if c.split("-")[0] == number.lower()), None)
        if component is None:
            continue
        doors = found.setdefault(component, set())
        for several in re.findall(r"\bdoors? ((?:\d+(?: – \d+)?(?:, and |, | and )?)+)", said):
            for first, last in re.findall(r"(\d+)(?: – (\d+))?", several):
                doors |= {str(n) for n in range(int(first), int(last or first) + 1)}
        for n, (cell, _) in rows(component).items():
            if (name := re.match(r"\*\*([^*]+)\*\*", cell)) and name[1].lower() in said.lower():
                doors.add(n)
    return found


def names(text: str, caller: str) -> bool:
    by_number = caller != "program" and re.search(rf"\b{caller}\b", text, re.IGNORECASE)
    return bool(by_number or caller in NAMES and re.search(rf"\b(?:{NAMES[caller]})\b", text, re.IGNORECASE))


@unittest.skipUnless(COMPONENTS.is_dir(), "the specification is not here")
class TestCallers(unittest.TestCase):
    def setUp(self) -> None:
        self.callers = tomllib.loads((HERE / "callers.toml").read_text(encoding="utf-8"))

    def in_the_tables(self):
        """The doors of each component, but those a finding adds."""
        for component, doors in self.callers.items():
            yield component, {n: door for n, door in doors.items() if "finding" not in door}

    def test_every_door_by_its_number_and_name(self):
        self.assertEqual(self.callers.keys(), TABLES.keys())
        for component, doors in self.in_the_tables():
            table = {n: row for n, row in rows(component).items() if "Withdrawn" not in row[0] + row[1] and row[1] != "—"}
            self.assertEqual(doors.keys(), table.keys(), component)
            for n, door in doors.items():
                if "name" in door:
                    self.assertIn(f"**{door['name']}**", table[n][0], f"{component} {n}")

    def test_every_call_goes_one_way_but_those_named(self):
        upward: dict[tuple[str, str], set[str]] = {}
        for component, doors in self.callers.items():
            called = component.split("-")[0]
            for n, door in doors.items():
                for caller in {*door["callers"], *door.get("sheet", [])} - {"program"}:
                    if ORDER.index(caller) <= ORDER.index(called):
                        upward.setdefault((called, n), set()).add(caller)
        self.assertEqual(upward, UPWARD)

    def test_a_door_a_finding_adds_is_in_the_sheets(self):
        """It is approved or proposed there, no table holds it, the sheet of its own
        component tells it, and so does that of each caller."""
        findings = (REPO / "docs" / "findings.md").read_text(encoding="utf-8")
        for component, doors in self.callers.items():
            table, own = rows(component), component.split("-")[0]
            for n, door in doors.items():
                if "finding" not in door:
                    continue
                with self.subTest(door=(component, n)):
                    self.assertIn(f"| {door['finding']} |", findings)
                    self.assertNotIn(n, table)
                    self.assertEqual(door["callers"], [])
                    row = f"| {n} | **{door['name']}**"
                    self.assertIn(row, SHEETS[own].read_text(encoding="utf-8"))
                    for caller in door["sheet"]:
                        self.assertIn(n, sheet(caller).get(component, set()), caller)

    def test_every_caller_is_named_there(self):
        for component, doors in self.in_the_tables():
            table = rows(component)
            for n, door in doors.items():
                said = table[n][1]
                if re.match(r"(All|Every component)\b", said):
                    # Those the graph's point 4 names, but itself.
                    all_of_them = INSIDE - {component.split("-")[0]}
                    self.assertEqual(set(door["callers"]), all_of_them, f"{component} {n}")
                    continue
                for caller in door["callers"]:
                    self.assertTrue(names(said, caller), f"{component} {n}: {caller} is not in: {said}")
                for caller in door.get("sheet", []):
                    with self.subTest(door=(component, n), caller=caller):
                        self.assertFalse(names(said, caller), "it is in the table")
                        self.assertIn(n, sheet(caller).get(component, set()), "its sheet does not name the door")

    def test_no_caller_named_there_is_left_out(self):
        """A component's number in the row that is not in the list. The
        component itself may be: what it calls of its own is no use."""
        for component, doors in self.in_the_tables():
            table = rows(component)
            for n, door in doors.items():
                # A link names a source, not a caller.
                said = re.sub(r"\[[^\]]*\]\([^)]*\)", "", table[n][1])
                found = {c.lower() for c in re.findall(r"\bC\d+\b", said)}
                extra = found - set(door["callers"]) - set(door.get("sheet", [])) - {component.split("-")[0]}
                with self.subTest(door=(component, n)):
                    self.assertEqual(names(said, "program"), "program" in door["callers"], said)
                    self.assertEqual(extra, NOT_CALLERS.get((component, n), set()), f"{component} {n}: {said}")

    def test_no_door_a_sheet_names_is_left_out(self):
        """What the caller's build sheet says it uses, it may."""
        for caller in SHEETS.keys() - {"c14"}:  # the shell uses them as any client
            for component, doors in sheet(caller).items():
                for n in doors:
                    with self.subTest(caller=caller, door=(component, n)):
                        door = self.callers[component].get(n, {"callers": []})
                        if caller not in NOT_A_CALL.get((component, n), set()):
                            self.assertIn(caller, door["callers"] + door.get("sheet", []))


if __name__ == "__main__":
    unittest.main()
