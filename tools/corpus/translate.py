"""The corpus of module documents the graph's compiler is tested on.

A build tool, never product code (the C2 build sheet, "The compiler inside").
Translates every module of the standard's conformance cases and content into
a module document with the translator from the standard's notation, read
from the specification at its locked version, and copies beside them the
system's own samples of the specification. For every document it writes the
fingerprint the reference tool gives, so that the compiler is checked
against it.

    python3 tools/corpus/translate.py <empty folder>

Writes the documents in `<folder>/standard/<case>/` and
`<folder>/system/<group>/`, and `<folder>/fingerprints.tsv`: one line per
document, its path in the folder, a tab, its fingerprint. And
`<folder>/complete.tsv`: for every module of the standard, its path, a tab,
and `complete` or `incomplete` as the reference calculator's check of the
full form judges it (appendix A §2.8).
"""

from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
STANDARD = ROOT / "standard"
TOOL = ROOT / "specification" / "test" / "Q-15-module-format" / "tool"
SAMPLES = ROOT / "specification" / "spec" / "conformance" / "module-text"

# The translator looks for the standard beside the specification's own
# checkout; here it is the submodule `standard/`, put first on the path.
sys.path[:0] = [str(STANDARD / "reference"), str(TOOL)]

import document as D          # noqa: E402
import from_notation as F     # noqa: E402
from calculator import completeness  # noqa: E402
from calculator.module_set import ModuleSet  # noqa: E402

LIBRARY = sorted((STANDARD / "content").rglob("*.md"))
FILES = sorted((STANDARD / "conformance").glob("[0-9]*.md")) + LIBRARY


def main() -> int:
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    lines, judged = [], []
    modules = {f: F.read(f.read_text(encoding="utf-8"), markdown=True) for f in FILES}
    for f in FILES:
        other = [m for p in LIBRARY if p != f for m in modules[p]]
        module_set = ModuleSet(modules[f] + other)
        folder = Path("standard") / f.stem
        (out / folder).mkdir(parents=True, exist_ok=True)
        for m in modules[f]:
            doc = F.document(m, module_set)
            path = folder / f"{doc['module'].replace('/', '.')}@{doc['version']}.json"
            (out / path).write_text(D.pretty(doc), encoding="utf-8", newline="\n")
            lines.append(f"{path.as_posix()}\t{D.fingerprint(doc)}")
            judged.append(f"{path.as_posix()}\t{'incomplete' if completeness.check(m) else 'complete'}")
    for sample in sorted(SAMPLES.rglob("*.json")):
        text = sample.read_text(encoding="utf-8")
        path = Path("system") / sample.relative_to(SAMPLES)
        (out / path).parent.mkdir(parents=True, exist_ok=True)
        (out / path).write_text(text, encoding="utf-8", newline="\n")
        lines.append(f"{path.as_posix()}\t{D.fingerprint(D.load(text))}")
    (out / "fingerprints.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    (out / "complete.tsv").write_text("\n".join(judged) + "\n", encoding="utf-8", newline="\n")
    print(f"corpus: {len(lines)} documents in {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
