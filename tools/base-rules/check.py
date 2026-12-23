"""The rules of the base modules, tried on stories (F-13, F-14, F-22 – F-25).

A build tool, never product code. The base modules' constraints say who may
do what; until the evaluator of v1 runs them (step 1e), this tool runs them
on the standard's reference calculator, with the stand-ins of the
specification's check Q-15: the one that turns a call of a kind of action
into facts, and the one that reads `this_action.kind`; `this_action.recorded`
(F-22) is added here.

Run by hand when a base module changes, never in CI (D-370):

    python3 -B tools/base-rules/check.py [<folder of the base modules>]

Each story starts at the founding of Nusantara by Sari and goes on step by
step; a step accepted adds its facts. A step `sees` asks the read rules what
a reader sees, by the meaning of the read rule in the module text format:
whether an entity is there for them, and which of its values are open.
What is not judged here, since it is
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
from calculator import compute as C           # noqa: E402
from calculator import examples as E          # noqa: E402
from calculator import values as V            # noqa: E402
from calculator.module_set import ModuleSet   # noqa: E402
from calculator.reader import Rule            # noqa: E402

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


def install_recorded() -> None:
    """`this_action.recorded`: the time the action being checked is recorded
    (F-22), beside the parts the stand-in of Q-15 knows."""
    special = C.Evaluator._special

    def with_recorded(self, n, env):
        x = special(self, n, env)
        if n.keyword != "this_action":
            return x
        return V.Record({"actor": x.get("actor"), "approver": x.get("approver"), "kind": x.get("kind"),
                         "task": x.get("task"), "on_behalf_of": x.get("on_behalf_of"),
                         "recorded": self.action.recorded})

    C.Evaluator._special = with_recorded


READER, QUESTION_TIME = "the_reader", "the_question_time"
READ_AT = object()   # the time a rule is read at, as an argument


def with_arguments(x):
    """A condition of a read rule whose two own values are arguments. A plain
    name "reader" is none of them, and is not found."""
    if isinstance(x, list):
        return [with_arguments(y) for y in x]
    if not isinstance(x, dict):
        return x
    if x.get("op") in ("reader", "question_time"):
        return {"op": "name", "name": "the_" + x["op"]}
    return {k: with_arguments(v) for k, v in x.items()}


ACTS = ("actor", "approver", "recorded")


def with_who_acts(x):
    """A condition of a change rule (F-56) whose parts of the action are
    arguments: who acts, who approved, when it is recorded. Another part is
    not known here, and is not found."""
    if isinstance(x, list):
        return [with_who_acts(y) for y in x]
    if not isinstance(x, dict):
        return x
    if x.get("op") == "get" and x["from"] == {"op": "this_action"} and x["name"] in ACTS:
        return {"op": "name", "name": "the_" + x["name"]}
    return {k: with_who_acts(v) for k, v in x.items()}


def in_the_notation(doc: dict) -> str:
    """The module with nothing the standard's notation cannot write: without
    the kinds of action and the marks of the system; a read rule becomes a
    helper that takes the reader and the time of the question, a change rule
    one that takes who acts."""
    doc = copy.deepcopy(doc)
    content = {}
    for name, card in doc["content"].items():
        if card["form"] == "action_kind":
            continue
        if card["form"] == "read_rule":
            card = {"form": "helper", "concept": card["applies_to"]["concept"],
                    "parameters": [READER, QUESTION_TIME], "result": {"type": "yes_no"},
                    "label": card["label"], "definition": card["definition"],
                    "formula": with_arguments(card["condition"])}
        if card["form"] == "change_rule":
            card = {"form": "helper", "concept": card["applies_to"]["concept"],
                    "parameters": ["the_" + a for a in ACTS], "result": {"type": "yes_no"},
                    "label": card["label"], "definition": card["definition"],
                    "formula": with_who_acts(card["condition"])}
        for mark in ("setting", "default", "searchable", "title", "named_only"):
            card.pop(mark, None)
        content[name] = card
    applies = {c: {p: {k: v for k, v in a.items() if k != "title"} for p, a in props.items()}
               for c, props in doc["applies_to"].items()}
    return N.module({**doc, "content": content, "applies_to": applies})


def without_new_parts(kind: dict, call: dict) -> dict:
    """The kind as it is for this call: a part `when_new` is given only where
    its entity is created, which the stand-in of Q-15 does not know."""
    made = {e for e, d in kind["entities"].items()
            if d["is"] == "new" or any(one.get("new") for one in call["entities"].get(e, []))}
    return {**kind, "given": {n: g for n, g in kind.get("given", {}).items()
                              if not g.get("when_new") or g["entity"] in made}}


def target(rows: list[dict], written: str) -> str:
    """The label of the fact "entity.property", the last one; or
    "entity.property=value", the last with a value that refers to that; or
    "entity.property!", the last that states a value."""
    if written.endswith("!"):
        return [r["label"] for r in rows if f"{r['entity']}.{r['property']}!" == written and "value" in r][-1]
    name, _, value = written.partition("=")
    return [r["label"] for r in rows if f"{r['entity']}.{r['property']}" == name
            and (not value or r.get("value") == {"entity": value})][-1]


class Judge:
    def __init__(self, docs: list[dict], others: list[dict] = ()):
        X.install()
        if not getattr(C.Evaluator, "recorded", False):
            install_recorded()
            C.Evaluator.recorded = True
        E.check = _checked
        docs = [*docs, *others]
        self.docs = {d["module"]: d for d in docs}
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
            _, facts, wrong = S.expand(without_new_parts(self.kinds[step["kind"]], call), call,
                                       S.State(self.merged, {"facts": {"rows": rows}, "zone": ZONE}))
            if wrong:
                raise ValueError(f"the call does not fit: {wrong}")
        else:
            facts = [{"valid": step["recorded"], **f} for f in step["facts"]]
            for f in facts:   # a target is written "entity.property"
                if "target" in f:
                    f["target"] = target(rows, f["target"])
        refused = self.may_not_change(rows, step, facts)
        if refused:   # asked before anything else, and told alone
            return refused, []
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

    def asking(self, rows: list[dict], when: str):
        """What a rule is asked with, on the facts recorded up to now."""
        doc = {"module": "a/story", "version": "v1", "uses": self.uses, "content": {"step": {
            "form": "example", "kind": "compute", "title": "A step", "explanation": "A step",
            "zone": ZONE, "facts": {"recorded": "2020-01-01", "rows": rows}}}}
        story = F.read(N.module(doc), markdown=False)
        module_set = ModuleSet(self.modules + story)
        run = E._Run(module_set, story[0].content["step"])
        store = C.FactStore(run.facts(), run.zone)
        at = run._to_instant(N.time(when, ZONE))
        ask = C.Evaluator(module_set, run.installed, store, at)

        def yes(module: str, name: str, entity: str, arguments: list) -> bool:
            rule = next(m for m in run.installed if m.address == module).content[name]
            assert isinstance(rule, Rule)
            given = [at if x is READ_AT else V.EMPTY if x is None else run._entity_named(x) for x in arguments]
            try:
                return ask.compute(rule, run._entity_named(entity), given, at) is True
            except V.NotComputable:   # one that cannot tell does not say yes
                return False

        return yes

    def guards(self, module: str, card: dict) -> set[str]:
        """The properties a change rule guards."""
        what = card["applies_to"]
        if "properties" in what:
            return set(what["properties"])
        settings = {n for d in self.docs.values() for n, c in d["content"].items() if c.get("setting")}
        return {p for d in self.docs.values() for p in d["applies_to"].get(what["concept"], {}) if p in settings}

    def may_not_change(self, rows: list[dict], step: dict, facts: list[dict]) -> set[str]:
        """The change rules that say no to the one who acts (F-56): each asked
        of an entity there already, as it stands before the step. A rule for a
        concept above the entity's is not followed."""
        is_a = {(r["entity"], r["value"]["concept"]) for r in rows if r["property"] == "type" and "value" in r}
        touched = {(f["entity"], f["property"]) for f in facts}
        asked = [(module, name, entity) for module, doc in self.docs.items() for name, card in doc["content"].items()
                 if card["form"] == "change_rule"
                 for entity in sorted({e for e, p in touched if p in self.guards(module, card)
                                       and (e, card["applies_to"]["concept"]) in is_a})]
        if not asked:
            return set()
        yes = self.asking(rows, step["recorded"])
        who = [step["actor"], step.get("approver"), READ_AT]
        return {name for module, name, entity in asked if not yes(module, name, entity, who)}

    def known_to(self, module: str) -> set[str]:
        """The module, and those it uses."""
        doc = self.docs.get(module)
        uses = doc["uses"] if doc else {}
        return {module}.union(*(self.known_to(m) for m in uses)) if uses else {module}

    def sees(self, rows: list[dict], reader: str, entity: str, when: str) -> set[str]:
        """What the reader sees of an entity: "there", and the properties with
        a rule that opens them. A closing, the organisation's own, is not known
        here and is refused; a rule for a concept above the entity's is not followed."""
        opens = self.asking(rows, when)

        seen: set[str] = set()
        for module, doc in self.docs.items():
            known = self.known_to(module)
            for name, card in doc["content"].items():
                if card["form"] != "read_rule":
                    continue
                if card.get("closes"):
                    raise ValueError(f"{name}: a rule that closes is not run here")
                if not opens(module, name, entity, [reader, READ_AT]):
                    continue
                named = card["applies_to"].get("properties")
                if named is not None:
                    seen.update(named)
                    continue
                seen.add("there")
                concept = card["applies_to"]["concept"]
                for other in known & set(self.docs):
                    content = self.docs[other]["content"]
                    stated = set(self.docs[other]["applies_to"].get(concept, {}))
                    stated |= {n for n, c in content.items() if c["form"] == "computed" and c["concept"] == concept}
                    for p in stated:
                        mark = next(d["content"][p] for d in self.docs.values() if p in d["content"])
                        if not (mark.get("named_only") or mark.get("personal")):
                            seen.add(p)
        return seen if "there" in seen else set()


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
            if "sees" in step:
                seen = judge.sees(rows, **step["sees"])
                ok = seen == set(expected)
                wrong += not ok
                print(f"  {'ok   ' if ok else 'WRONG'} {words}: {', '.join(sorted(seen)) or 'nothing'}"
                      + ("" if ok else f" — expected {', '.join(sorted(expected)) or 'nothing'}"))
                continue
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
