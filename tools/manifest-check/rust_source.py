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


# Written `r#type`, one of these is a name, and stays apart from the keyword.
KEYWORDS = {
    "as", "async", "await", "const", "dyn", "else", "enum", "extern", "fn", "for", "if", "impl", "in", "let", "loop", "match",
    "mod", "move", "mut", "pub", "ref", "return", "static", "struct", "trait", "type", "union", "unsafe", "use", "where", "while",
}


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
            text = text if text.removeprefix("r#") in KEYWORDS else text.removeprefix("r#")
        elif kind == "text":
            text = text[text.index('"') + 1:-1]
        out.append(Token(kind, text))
    return out


OPEN, CLOSE = {"(", "[", "{"}, {")", "]", "}"}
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


def only_for_tests(ts: list[Token], at: int) -> int:
    """The place just past `#[cfg(test)]` at `at`, or `#[cfg(all(test, …))]`;
    0 where there is neither. `any(test, …)` is not only for tests."""
    if [t.text for t in ts[at:at + 4]] != ["#", "[", "cfg", "("]:
        return 0
    end = closing(ts, at + 1)
    asked = ts[at + 4:end - 2]
    if [t.text for t in asked] == ["test"]:
        return end
    if [t.text for t in asked[:2]] == ["all", "("]:
        depth = 0
        for before, t in zip(asked[1:], asked[2:]):
            depth += (before.text in OPEN) - (before.text in CLOSE)
            if depth == 1 and t.text == "test" and before.text in ("(", ","):
                return end
    return 0


def ends_at_semicolon(item: list[Token]) -> bool:
    """Whether an item ends only at its semicolon, braces or not: `use`,
    `const A`, `static`, `type`, `let`; not `const fn`, nor `const { … }`."""
    at = 0
    if item and item[0].text == "pub":
        at = closing(item, 1) if len(item) > 1 and is_mark(item[1], "(") else 1
    word = item[at].text if at < len(item) else ""
    after = item[at + 1] if at + 1 < len(item) else Token("mark", ";")
    if word == "const":
        return not is_mark(after, "{") and after.text not in ("fn", "unsafe", "async", "extern")
    return word in ("use", "static", "type", "let")


# The first word of an item that may hold a comma before its body.
WITH_BODY = {"fn", "struct", "enum", "union", "impl", "mod", "trait", "pub", "unsafe", "async", "extern", "const"}


def without_tests(ts: list[Token]) -> tuple[list[Token], set[str]]:
    """The words without every item marked as only for tests, and the names
    of the modules so marked that are files of their own."""
    out: list[Token] = []
    modules: set[str] = set()
    at = 0
    while at < len(ts):
        past = only_for_tests(ts, at)
        if not past:
            # `mod tests { #![cfg(test)] … }`: said inside.
            if is_mark(ts[at], "{") and [t.text for t in ts[at + 1:at + 3]] == ["#", "!"] and len(out) > 1 \
                    and out[-2].text == "mod" and only_for_tests([ts[at + 1], *ts[at + 3:at + 60]], 0):
                out[-2:] = []
                if out and out[-1].text == "pub":
                    out.pop()
                at = closing(ts, at)
                continue
            out.append(ts[at])
            at += 1
            continue
        at = past
        while at + 1 < len(ts) and is_mark(ts[at], "#") and is_mark(ts[at + 1], "["):
            at = closing(ts, at + 1)
        start, first = at, ts[at].text if at < len(ts) else ""
        to_semicolon = ends_at_semicolon(ts[at:at + 40])
        while at < len(ts):
            t = ts[at]
            if t.kind != "mark":
                at += 1
            elif t.text == ";" or t.text == "," and not to_semicolon and first not in WITH_BODY:
                at += 1
                break
            elif t.text in CLOSE:
                break
            elif t.text in OPEN:
                at = closing(ts, at)
                if t.text == "{" and not to_semicolon:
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
class Module:
    """The file, or a module written in it, braces and all."""
    start: int
    end: int
    path: tuple[str, ...]  # from the file
    named: dict[str, set[tuple[str, ...]]]  # its own imports: a module takes none of those around it
    globs: list[tuple[str, ...]]
    defined: set[str]


@dataclass
class Source:
    """One file, read."""
    words: list[Token]          # without tests
    uses: list[Use]
    paths: list[tuple[str, ...]]  # every path of the code, imports included,
                                  # as written and written out in full
    texts: list[str]
    named: dict[str, set[tuple[str, ...]]]  # what each imported name stands for
    modules: list["Module"]     # the file itself first, then those written in it

    def module_at(self, at: int) -> "Module":
        """The innermost module that holds the word at `at`."""
        return max((m for m in self.modules if m.start <= at < m.end), key=lambda m: m.start)

    def calls(self) -> set[str]:
        """The names called as a method: `.name(`."""
        w = self.words
        return {w[i + 1].text for i in range(len(w) - 2)
                if is_mark(w[i], ".") and w[i + 1].kind == "word" and is_mark(w[i + 2], "(")}


def written_out(path: tuple[str, ...], named: dict[str, set[tuple[str, ...]]]) -> set[tuple[str, ...]]:
    """A path with its first name, where an import gave it, written out in
    full. One file may give one name twice, in two modules: then both."""
    done, left = {path}, [path]
    while left:
        p = left.pop()
        for whole in named.get(p[0], ()):
            longer = (*whole, *p[1:])
            if whole[0] != p[0] and longer not in done and len(longer) < 20:
                done.add(longer)
                left.append(longer)
    return done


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
        if t.text == "extern" and at + 2 < len(ts) and ts[at + 1].text == "crate":
            name = ts[at + 2].text
            alias = ts[at + 4].text if at + 4 < len(ts) and ts[at + 3].text == "as" else name
            uses.append(Use((name,), alias, at > 0 and ts[at - 1].text == "pub"))
            at += 3
            continue
        path, at = path_at(ts, at)
        if len(path) > 1:
            plain.append(path)
    named: dict[str, set[tuple[str, ...]]] = {}
    for u in uses:
        if u.name not in ("*", "_"):
            named.setdefault(u.name, set()).add(u.path)
    paths: dict[tuple[str, ...], None] = {}
    for p in [u.path for u in uses] + plain:
        for whole in sorted(written_out(p, named)):
            paths[whole] = None
    return Source(ts, uses, list(paths), [t.text for t in ts if t.kind == "text"], named, modules_in(ts))


ITEMS = {"struct", "enum", "union", "type", "trait", "mod", "fn", "const", "static"}


def modules_in(ts: list[Token]) -> list[Module]:
    found = [Module(0, len(ts) + 1, (), {}, [], set())]

    def around(at: int) -> Module:
        return max((m for m in found if m.start <= at < m.end), key=lambda m: m.start)

    for at, t in enumerate(ts[:-2]):
        if t.kind == "word" and t.text == "mod" and is_mark(ts[at + 2], "{"):
            found.append(Module(at + 2, closing(ts, at + 2), (*around(at).path, ts[at + 1].text), {}, [], set()))
    for at, t in enumerate(ts[:-1]):
        if t.kind != "word":
            continue
        if t.text in ITEMS and ts[at + 1].kind == "word":
            around(at).defined.add(ts[at + 1].text)
        elif t.text == "extern" and ts[at + 1].text == "crate" and [x.text for x in ts[at + 3:at + 4]] == ["as"]:
            around(at).named.setdefault(ts[at + 4].text, set()).add((ts[at + 2].text,))
        elif t.text == "use" and not is_mark(ts[at + 1], "<"):
            module = around(at)
            for use in read_use(ts, at + 1, False)[0]:
                if use.name == "*":
                    module.globs.append(use.path[:-1])
                elif use.name != "_":
                    module.named.setdefault(use.name, set()).add(use.path)
    return found


def path_at(ts: list[Token], at: int) -> tuple[tuple[str, ...], int]:
    """The path whose first word is at `at`, and the place past it; empty
    where the word is itself led to by a path. A leading `::` is led to by
    none."""
    led = at > 1 and is_mark(ts[at - 1], "::") and (ts[at - 2].kind == "word" or is_mark(ts[at - 2], ">"))
    path = [ts[at].text]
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
    return (() if led else tuple(path)), at


def module_file(of: Path, name: str) -> list[Path]:
    """The files the module `name`, declared in the file `of`, may be."""
    folder = of.parent if of.name in ("lib.rs", "main.rs", "mod.rs") else of.parent / of.stem
    return [folder / f"{name}.rs", folder / name / "mod.rs"]


def read_crate(folder: Path) -> dict[Path, Source]:
    """Every file of a crate that is compiled into the system, read. What is
    for tests alone is left out: `tests/`, `benches/`, `examples/`, and what
    is marked `#[cfg(test)]`, a module in a file of its own included — with
    the modules below it, unless what is in the system declares them too."""
    kept: dict[Path, list[Token]] = {}
    tests: set[Path] = set()
    for path in sorted(folder.rglob("*.rs")):
        if path.relative_to(folder).parts[0] in ("tests", "benches", "examples"):
            continue
        ts = tokens(path.read_text(encoding="utf-8"))
        kept[path], modules = without_tests(ts)
        if len(ts) > 1 and is_mark(ts[1], "!") and only_for_tests([ts[0], *ts[2:]], 0):
            tests.add(path)
        for name in modules:
            tests.update(module_file(path, name))
    below = {p.parent if p.name == "mod.rs" else p.with_suffix("") for p in tests}
    out = {p for p in kept if p in tests or below & set(p.parents)}
    while back := {f for p in kept.keys() - out for name in declared_modules(kept[p]) for f in module_file(p, name)} & out:
        out -= back
    return {p: read(ts) for p, ts in kept.items() if p not in out}
