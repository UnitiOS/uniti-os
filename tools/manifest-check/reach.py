"""What the code of a component touches outside itself: the content addresses
it names, and its reach outside the process.
"""

from __future__ import annotations

import re
from collections.abc import Iterator
from pathlib import Path

from rust_source import Source

# What a library reaches outside the process. Every library a component uses
# is here: one added says what it reaches when it is reviewed.
LIBRARIES: dict[str, tuple[str, ...]] = {
    "sha2": (), "unicode-normalization": (), "num-bigint": (), "num-integer": (),
    "rusqlite": ("tables",),
}
KINDS = ("files", "tables", "network")
# What of the standard library reaches outside.
STD = {
    "files": [("std", "fs"), ("std", "os", "*", "fs")],
    "network": [("std", "net"), ("std", "os", "*", "net")],
}
# Methods of a path that ask the disk, with no word of `std::fs`.
PATH_METHODS = {
    "exists", "try_exists", "is_file", "is_dir", "is_symlink", "metadata",
    "symlink_metadata", "read_dir", "read_link", "canonicalize",
}
STARTS_A_PROGRAM = {"Command", "Stdio", "Child", "*"}

# An address of three parts is a content's, whoever owns it; of two, a
# module's, where its owner is one whose content the repository holds.
CONTENT = re.compile(r"^[a-z][a-z0-9-]*/[a-z][a-z0-9-]*/[a-z][a-z0-9_]*(@[\w.]+)?$")


def owners_of_content(repo: Path) -> set[str]:
    """Whose modules the system holds: the base modules', and the standard's
    (`uniti/party`)."""
    folder = repo / "content"
    return {"uniti"} | ({p.name for p in folder.iterdir() if p.is_dir()} if folder.is_dir() else set())


def addresses(source: Source, owners: set[str]) -> set[str]:
    """`standard/type` and its like are none: they are parts of the form."""
    owner = "|".join(sorted(map(re.escape, owners), key=len, reverse=True))
    owned = re.compile(rf"(?<![\w/.:-])(?:{owner})/[a-z][a-z0-9-]*(?:/[a-z][a-z0-9_]*)?(?![\w/])")
    found: set[str] = set()
    for text in source.texts:
        found |= set(owned.findall(text))
        if CONTENT.match(text) and not text.startswith("standard/"):
            found.add(text.split("@")[0])
    return found


def outside(source: Source) -> Iterator[tuple[str, str]]:
    """Each reach of a file, by its kind, and how it is made. A kind that is
    not one of the three is refused whatever the manifest says."""
    for p in source.paths:
        if p[0] != "std":
            continue
        written = "::".join(p)
        if len(p) == 1 or p[1] in ("*", "$"):
            yield "use.not_readable", f"`{written}`: name what it takes of the standard library"
            continue
        for kind, places in STD.items():
            for place in places:
                if len(p) >= len(place) and all(a == b or "*" in (a, b) for a, b in zip(place, p)):
                    yield kind, f"uses {written}"
        if p[:2] == ("std", "process") and len(p) > 2 and p[2] in STARTS_A_PROGRAM:
            yield "reach.not_allowed", f"`{written}`: no component starts another program"
    if any(t.text in ("Path", "PathBuf") for t in source.words):
        for method in sorted(source.calls() & PATH_METHODS):
            yield "files", f"asks the disk: `.{method}()`"
