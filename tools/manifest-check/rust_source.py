"""Reads Rust source as far as the checker of manifests needs: its words,
without comments and without what is compiled only for tests; the paths it
names, imports opened one by one; and the texts it holds.

Not a compiler. What it cannot follow — a name made by a macro — it does not
see; what it meets and cannot read, it gives as a path ending in `$`.
"""

from __future__ import annotations

import re
from dataclasses import dataclass
from pathlib import Path

TOKEN = re.compile(
    r"""
      (?P<space>\s+)
    | (?P<line>//[^\n]*)
    | (?P<block>/\*)
    | (?P<raw>(?:b|c)?r(?P<hashes>\#*)")
    | (?P<text>(?:b|c)?"(?:\\.|[^"\\])*")
    | (?P<char>b?'(?:\\(?:u\{[^}]*\}|x[0-9a-fA-F]{2}|.)|[^\\'])')
    | (?P<life>'[A-Za-z_]\w*)
    | (?P<word>(?:r\#)?[^\W\d]\w*)
    | (?P<number>\d[\w]*)
    | (?P<mark>::|.)
    """,
    re.VERBOSE | re.DOTALL,
)


@dataclass(frozen=True)
class Token:
    kind: str   # word, mark, text, number, char, life
    text: str


@dataclass(frozen=True)
class Use:
    """One thing a `use` brings in: its whole path, and the name it is given.
    `*` is the last part of a glob."""
    path: tuple[str, ...]
    name: str
    public: bool


def tokens(source: str) -> list[Token]:
    out: list[Token] = []
    at = 0
    while at < len(source):
        m = TOKEN.match(source, at)
        kind = m.lastgroup if m.lastgroup != "hashes" else "raw"
        at = m.end()
        if kind in ("space", "line"):
            continue
        if kind == "block":
            depth = 1
            while depth and at < len(source):
                if source.startswith("/*", at):
                    depth, at = depth + 1, at + 2
                elif source.startswith("*/", at):
                    depth, at = depth - 1, at + 2
                else:
                    at += 1
            continue
        if kind == "raw":
            end = source.find('"' + m["hashes"], at)
            end = len(source) if end < 0 else end
            out.append(Token("text", source[at:end]))
            at = end + 1 + len(m["hashes"])
            continue
        text = m.group()
        if kind == "word":
            text = text.removeprefix("r#")
        elif kind == "text":
            text = text[text.index('"') + 1:-1]
        out.append(Token(kind, text))
    return out


OPEN, CLOSE = {"(", "[", "{"}, {")", "]", "}"}
FOR_TESTS = ["#", "[", "cfg", "(", "test", ")", "]"]
# An item that may hold a comma before its body.
WITH_BODY = {"fn", "struct", "enum", "impl", "mod", "trait", "pub", "unsafe", "async", "extern"}
# An item that ends only at its semicolon.
TO_SEMICOLON = {"use", "const", "static", "type", "let"}


def is_mark(t: Token, text: str) -> bool:
    return t.kind == "mark" and t.text == text


def closing(ts: list[Token], at: int) -> int:
    """The place just past the bracket that closes the one at `at`."""
    depth = 0
    while at < len(ts):
        if ts[at].kind == "mark":
            depth += (ts[at].text in OPEN) - (ts[at].text in CLOSE)
        at += 1
        if depth == 0:
            return at
    return at


def without_tests(ts: list[Token]) -> tuple[list[Token], set[str]]:
    """The words without every item marked `#[cfg(test)]`, and the names of
    the modules so marked that are files of their own."""
    out: list[Token] = []
    modules: set[str] = set()
    at = 0
    while at < len(ts):
        if [t.text for t in ts[at:at + 7]] != FOR_TESTS:
            out.append(ts[at])
            at += 1
            continue
        at += 7
        while at + 1 < len(ts) and is_mark(ts[at], "#") and is_mark(ts[at + 1], "["):
            at = closing(ts, at + 1)
        start, first = at, ts[at].text if at < len(ts) else ""
        while at < len(ts):
            t = ts[at]
            if t.kind != "mark":
                at += 1
            elif t.text == ";" or t.text == "," and first not in WITH_BODY | TO_SEMICOLON:
                at += 1
                break
            elif t.text in CLOSE:
                break
            elif t.text in OPEN:
                at = closing(ts, at)
                if t.text == "{" and first not in TO_SEMICOLON:
                    break
            else:
                at += 1
        item = [t.text for t in ts[start:at]]
        if item[-1:] == [";"] and "mod" in item[:-2]:
            modules.add(item[-2])
    return out, modules


def declared_modules(ts: list[Token]) -> set[str]:
    """The modules this file declares as files of their own."""
    return {ts[i + 1].text for i in range(len(ts) - 2)
            if ts[i].text == "mod" and ts[i].kind == "word" and is_mark(ts[i + 2], ";")}


def read_use(ts: list[Token], at: int, public: bool) -> tuple[list[Use], int]:
    """The tree of the `use` whose first word is at `at`, opened."""
    found: list[Use] = []

    def tree(at: int, before: tuple[str, ...]) -> int:
        path = before
        while at < len(ts):
            t = ts[at]
            if is_mark(t, "::"):
                at += 1
            elif is_mark(t, "{"):
                at += 1
                while at < len(ts) and not is_mark(ts[at], "}"):
                    at = tree(at, path)
                    if at < len(ts) and is_mark(ts[at], ","):
                        at += 1
                return at + 1
            elif is_mark(t, "*"):
                found.append(Use((*path, "*"), "*", public))
                return at + 1
            elif t.kind == "word" and t.text == "as":
                found.append(Use(path, ts[at + 1].text, public))
                return at + 2
            elif t.kind == "word":
                if not (t.text == "self" and path):
                    path = (*path, t.text)
                at += 1
            elif is_mark(t, "$"):
                # `$crate` is the crate itself; any other is not known here.
                path = (*path, "$" if ts[at + 1].text != "crate" else "crate")
                at += 2
            else:
                break
        if path:
            found.append(Use(path, path[-1], public))
        return at

    return found, tree(at, ())


@dataclass
class Source:
    """One file, read."""
    words: list[Token]          # without tests
    uses: list[Use]
    paths: list[tuple[str, ...]]  # every path of the code, imports included,
                                  # an imported name written out in full
    texts: list[str]

    def calls(self) -> set[str]:
        """The names called as a method: `.name(`."""
        w = self.words
        return {w[i + 1].text for i in range(len(w) - 2)
                if is_mark(w[i], ".") and w[i + 1].kind == "word" and is_mark(w[i + 2], "(")}


def read(ts: list[Token]) -> Source:
    uses: list[Use] = []
    plain: list[tuple[str, ...]] = []
    at = 0
    while at < len(ts):
        t = ts[at]
        if t.kind != "word":
            at += 1
            continue
        if t.text == "use" and at + 1 < len(ts) and not is_mark(ts[at + 1], "<"):
            public = at > 0 and ts[at - 1].text == "pub"
            got, at = read_use(ts, at + 1, public)
            uses += got
            continue
        # A path begins at a word not itself led to by a path: a leading `::`
        # is led to by none.
        led = at > 1 and is_mark(ts[at - 1], "::") and (ts[at - 2].kind == "word" or is_mark(ts[at - 2], ">"))
        path = [t.text]
        at += 1
        while at + 1 < len(ts) and is_mark(ts[at], "::"):
            if ts[at + 1].kind == "word":
                path.append(ts[at + 1].text)
                at += 2
            elif is_mark(ts[at + 1], "$"):
                path.append("$")
                at += 3
            else:
                break
        if len(path) > 1 and not led:
            plain.append(tuple(path))
    named = {u.name: u.path for u in uses if u.name not in ("*", "_")}
    paths = [u.path for u in uses]
    for p in plain:
        whole = named.get(p[0])
        paths.append((*whole, *p[1:]) if whole and whole != (p[0],) else p)
    return Source(ts, uses, paths, [t.text for t in ts if t.kind == "text"])


def module_file(of: Path, name: str) -> list[Path]:
    """Where the module `name` declared in the file `of` may live."""
    folder = of.parent if of.name in ("lib.rs", "main.rs", "mod.rs") else of.parent / of.stem
    return [folder / f"{name}.rs", folder / name]


def read_crate(folder: Path) -> dict[Path, Source]:
    """Every file of a crate that is compiled into the system, read. What is
    for tests alone is left out: `tests/`, `benches/`, `examples/`, and what
    is marked `#[cfg(test)]`, a module in a file of its own included."""
    kept: dict[Path, list[Token]] = {}
    tests: list[Path] = []
    for path in sorted(folder.rglob("*.rs")):
        if path.relative_to(folder).parts[0] in ("tests", "benches", "examples"):
            continue
        ts = tokens(path.read_text(encoding="utf-8"))
        if [t.text for t in ts[:8]] == ["#", "!", *FOR_TESTS[1:]]:
            tests.append(path)
            continue
        left, modules = without_tests(ts)
        kept[path] = left
        for name in modules - declared_modules(left):
            tests += module_file(path, name)
    return {p: read(ts) for p, ts in kept.items()
            if not any(p == t or t in p.parents for t in tests)}
