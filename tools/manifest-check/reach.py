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
    "getrandom": (), "serde_json": (), "webauthn-rs": (),
    "base64": (), "form_urlencoded": (), "url": (),
    "rusqlite": ("tables",), "axum": ("network",), "tokio": ("network",),
    "hyper": ("network",), "hyper-util": ("network",),
}
# A function of a library that reaches further than the library does: `url`
# reads addresses alone, but for this one, which asks the network for a name.
LIBRARY_METHODS = {"socket_addrs": "network"}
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
# Methods of a path are asked of what is made from one of these.
PATHS = {"Path", "PathBuf", "temp_dir", "current_dir", "current_exe", "home_dir"}
# A network address, as data: written and read, never called.
ONLY_DATA = {"IpAddr", "Ipv4Addr", "Ipv6Addr", "SocketAddr", "SocketAddrV4", "SocketAddrV6", "AddrParseError"}
# An open file, passed on: opening one names a function of it, or of `fs`.
A_FILE = ("std", "fs", "File")
STARTS_A_PROGRAM = {"Command", "Stdio", "Child", "*"}

# The modules the standard names as its own, `uniti/<name>`: held by name, so
# that `uniti/1.0` of a program's own writing is none.
OF_THE_STANDARD = (
    "calc", "common", "depreciation", "education", "inventory", "item", "party", "payment", "transaction", "unit",
)


def content(repo: Path) -> re.Pattern[str]:
    """The addresses of the modules the system comes with, and of what is in
    them: the base modules', every owner of a folder of `content/`, and the
    standard's. Another's is not told from a path like `api/v1/actions`.
    `standard/type` and its like are none: they are parts of the form."""
    folder = repo / "content"
    owners = sorted(re.escape(p.name) for p in folder.iterdir() if p.is_dir()) if folder.is_dir() else []
    modules = [rf"uniti/(?:{'|'.join(OF_THE_STANDARD)})", *(rf"{owner}/[a-z][a-z0-9-]*" for owner in owners)]
    return re.compile(rf"(?<![\w/.:-])(?:{'|'.join(modules)})(?![\w-])(?:/[A-Za-z][A-Za-z0-9_]*)?(?![\w/])")


def addresses(source: Source, of_content: re.Pattern[str]) -> set[str]:
    return {a for text in source.texts for a in of_content.findall(text)}


def outside(source: Source) -> Iterator[tuple[str, str]]:
    """Each reach of a file, by its kind, and how it is made. A kind that is
    not one of the three is refused whatever the manifest says."""
    for p in source.paths:
        if len(p) == 2 and p[0] in ("Path", "PathBuf") and p[1] in PATH_METHODS:
            yield "files", f"asks the disk: `{'::'.join(p)}`"
        if p[0] != "std" or p == A_FILE:
            continue
        written = "::".join(p)
        if len(p) == 1 or p[1] in ("*", "$"):
            yield "use.not_readable", f"`{written}`: name what it takes of the standard library"
            continue
        for kind, places in STD.items():
            for place in places:
                if len(p) >= len(place) and all(a == b or "*" in (a, b) for a, b in zip(place, p)) \
                        and not (kind == "network" and len(p) > len(place) and p[len(place)] in ONLY_DATA):
                    yield kind, f"uses {written}"
        if p[:2] == ("std", "process") and len(p) > 2 and p[2] in STARTS_A_PROGRAM:
            yield "reach.not_allowed", f"`{written}`: no component starts another program"
        if len(p) > 1 and p[-2] in ("Path", "PathBuf") and p[-1] in PATH_METHODS:
            yield "files", f"asks the disk: `{written}`"
    for method in sorted({t.text for t in source.words} & LIBRARY_METHODS.keys()):
        yield LIBRARY_METHODS[method], f"asks outside: `{method}`"
    if any(t.text in PATHS for t in source.words):
        for method in sorted(source.calls() & PATH_METHODS):
            yield "files", f"asks the disk: `.{method}()`"
