"""The rules of the base modules, tried on stories (F-13, F-14).

A build tool, never product code. The base modules' constraints say who may
do what; until the evaluator of v1 runs them (step 1e), this tool runs them
on the standard's reference calculator, with the stand-ins of the
specification's check Q-15: the one that turns a call of a kind of action
into facts, and the one that reads `this_action.kind`.

Run by hand when a base module changes, never in CI (D-370):

    python3 -B tools/base-rules/check.py [<folder of the base modules>]

Each story starts at the founding of Nusantara by Sari and goes on step by
step; a step accepted adds its facts. What is not judged here, since it is
the write gate's own: its fences (who may repair, who may add facts
directly, the fit of a call to a kind), and the proof of an approval. One
story shows what only a fence can refuse, accepted here (F-18).
"""

from __future__ import annotations

import copy
import itertools
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOOL = ROOT / "specification" / "test" / "Q-15-module-format" / "tool"
sys.path[:0] = [str(ROOT / "standard" / "reference"), str(TOOL), str(Path(__file__).parent)]

import extensions as X                        # noqa: E402
import from_notation as F                     # noqa: E402
import system_forms as S                      # noqa: E402
import to_notation as N                       # noqa: E402
from calculator import examples as E          # noqa: E402
from calculator.module_set import ModuleSet   # noqa: E402

from stories import STORIES                   # noqa: E402

FOLDER = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "content" / "uniti-base"
BASE = ("system", "permissions", "approvals")
ZONE = "+07:00"

_rejections: list = []
_check = E.check


def _checked(*args):
    _rejections[:] = _check(*args)
    return _rejections


def document(name: str) -> dict:
    path = FOLDER / f"{name}@v1.json"
    return json.loads(path.read_text(encoding="utf-8"))


def in_the_notation(doc: dict) -> str:
    """The module with nothing the standard's notation cannot write: the
    kinds of action, the read rules, the marks of the system."""
    doc = copy.deepcopy(doc)
    content = {}
    for name, card in doc["content"].items():
        if card["form"] in ("action_kind", "read_rule"):
            continue
        for mark in ("setting", "default", "searchable", "title"):
            card.pop(mark, None)
        content[name] = card
    return N.module({**doc, "content": content})


class Judge:
    def __init__(self, docs: list[dict], others: list[dict] = ()):
        X.install()
        E.check = _checked
        docs = [*docs, *others]
        self.kinds = {n: c for d in docs for n, c in d["content"].items()
                      if c["form"] == "action_kind"}
        self.merged = {"content": {n: c for d in docs for n, c in d["content"].items()}}
        self.uses = {d["module"]: d["version"] for d in docs} | {"uniti/party": "v1"}
        library = [m for f in sorted((ROOT / "standard" / "content").rglob("*.md"))
                   for m in F.read(f.read_text(encoding="utf-8"), markdown=True)]
        self.modules = library + [m for d in docs for m in F.read(in_the_notation(d), markdown=False)]

    def step(self, rows: list[dict], step: dict) -> tuple[set[str], list[dict]]:
        """The rules that refuse the step — none if it is accepted —, and the
        facts it records."""
        if "kind" in step and "facts" not in step:
            call = {"valid": step["recorded"], **step}
            _, facts, wrong = S.expand(self.kinds[step["kind"]], call,
                                       S.State(self.merged, {"facts": {"rows": rows}, "zone": ZONE}))
            if wrong:
                raise ValueError(f"the call does not fit: {wrong}")
        else:
            facts = [{"valid": step["recorded"], **f} for f in step["facts"]]
            for f in facts:   # a target is written "entity.property"
                if "target" in f:
                    f["target"] = [r["label"] for r in rows if f"{r['entity']}.{r['property']}" == f["target"]][-1]
        fresh = (f"f{n}" for n in itertools.count(len(rows) + 1))
        labels = {f["label"]: next(fresh) for f in facts if "label" in f}
        for f in facts:
            f["label"] = labels.get(f.get("label")) or next(fresh)
        action = {k: step[k] for k in ("recorded", "actor", "approver") if k in step}
        action |= {"facts": facts, "result": {"accepted": True}}
        doc = {"module": "a/story", "version": "v1", "uses": self.uses, "content": {"step": {
            "form": "example", "kind": "accept", "title": "A step", "explanation": "A step",
            "zone": ZONE, "facts": {"recorded": "2020-01-01", "rows": rows}, "action": action}}}
        X.SIDE["kinds"].clear()
        X.SIDE["kinds"].update(self.kinds)
        X.SIDE["actions"].clear()
        X.SIDE["actions"]["a/story/step"] = {k: step[k] for k in ("kind", "task") if k in step}
        _rejections[:] = []
        story = F.read(N.module(doc), markdown=False)
        module_set = ModuleSet(self.modules + story)
        report = next(r for r in E.run_all(module_set) if r.example == "a/story/step")
        refused = {r.by.rpartition("/")[2] for r in _rejections}
        if not refused and report.status != "passed":
            raise ValueError(f"not run: {report.status} {report.detail}")
        return refused, [{**f, "recorded": step["recorded"]} for f in facts]


def main() -> int:
    judge_of: dict[int, Judge] = {}
    wrong = steps = 0
    for title, others, story in STORIES:
        judge = judge_of.setdefault(id(others), None) or Judge([document(n) for n in BASE], others)
        judge_of[id(others)] = judge
        rows: list[dict] = []
        print(title)
        for words, step, expected in story:
            steps += 1
            refused, facts = judge.step(rows, copy.deepcopy(step))
            ok = refused == set(expected)
            wrong += not ok
            said = ", ".join(sorted(refused)) or "accepted"
            print(f"  {'ok   ' if ok else 'WRONG'} {words}: {said}"
                  + ("" if ok else f" — expected {', '.join(sorted(expected)) or 'accepted'}"))
            if not refused:
                rows += facts
    print(f"{steps} steps, {wrong} wrong")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
