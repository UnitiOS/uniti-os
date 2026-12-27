"""The stories of the base modules' rules, written for the gates' own tests.

A build tool, never product code. `stories.py` names things by their short
names; here every property, concept, choice, and kind of action gets its
address, so that the tests in Rust send the same steps through the write
gate (`components/c10-module-lifecycle/door/tests/stories.rs`).

    python3 -B tools/base-rules/export.py <file>
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).parent))

from stories import STORIES  # noqa: E402

FOLDER = ROOT / "content" / "uniti-base"
BASE = ("system", "permissions", "approvals")
# The standard's, which the base modules use; not a document of this
# repository.
PARTY = {"Person": "uniti/party/Person"}


def names_of(docs: list[dict]) -> dict[str, str]:
    """The address of every card and choice, by its short name; two cards of
    one name would make a story unclear, and stop this tool."""
    out = {"type": "standard/type", **PARTY}
    for d in docs:
        for name, card in d["content"].items():
            address = f"{d['module']}/{name}"
            if name in out:
                raise ValueError(f"{name}: both {out[name]} and {address}")
            out[name] = address
            for choice in card.get("choices", []):
                out[f"choice {choice}"] = f"{d['module']}/{choice}"
    return out


def value(v: dict, names: dict[str, str]) -> dict:
    if "concept" in v:
        return {"concept": names[v["concept"]]}
    if "choice" in v:
        return {"choice": names[f"choice {v['choice']}"]}
    return v


def step(s: dict, names: dict[str, str]) -> dict:
    out = dict(s)
    if "kind" in s:
        out["kind"] = names[s["kind"]]
    if "facts" in s:
        out["facts"] = [{**f, "property": names[f["property"]],
                         **({"value": value(f["value"], names)} if "value" in f else {})}
                        for f in s["facts"]]
    if "entities" in s:
        out["entities"] = {role: [{**one, "given": {p: value(v, names) for p, v in one.get("given", {}).items()}}
                                  for one in ones] for role, ones in s["entities"].items()}
    return out


def with_forms(d: dict) -> dict:
    """The forms a module beside the base modules uses, stated as its
    document must; a whole document states its own."""
    if d.get("forms"):
        return d
    used = {"module", *(c["form"] for c in d["content"].values())} | ({"applies_to"} if d["applies_to"] else set())
    used |= {"formula"} if any("condition" in c for c in d["content"].values()) else set()
    used |= {"setting"} if any(c.get("setting") for c in d["content"].values()) else set()
    return {**{k: v for k, v in d.items() if v}, "forms": {f: "1" for f in sorted(used)}}


def main() -> None:
    base = [json.loads((FOLDER / f"{n}@v1.json").read_text(encoding="utf-8")) for n in BASE]
    out = []
    for title, others, steps in STORIES:
        names = names_of([*base, *others])
        out.append({"title": title, "modules": [with_forms(d) for d in others], "steps": [
            {"words": words, "step": step(s, names), "expected": sorted(expected)}
            for words, s, expected in steps]})
    Path(sys.argv[1]).write_text(json.dumps(out, ensure_ascii=False, indent=1), encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
