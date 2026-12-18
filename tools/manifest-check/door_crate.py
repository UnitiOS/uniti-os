"""What a door crate offers: its doors, the module `start` for the program,
and beside them types and constants only, none of them a way past the doors.
"""

from __future__ import annotations

import re
from collections.abc import Callable, Iterator
from pathlib import Path

from handles import OWN, Types, head_of_impl, public_functions, types_in
from rust_source import Source, Token, closing, is_mark, module_file, read_use, written_out

DOOR = re.compile(r"^door_(\d+)$")
GIVES_THE_INSIDE = {"Deref", "DerefMut", "AsRef", "AsMut", "Borrow", "BorrowMut"}


def public_items(words: list[Token], root_only: bool) -> Iterator[tuple[int, str]]:
    """Every public item of a file — outside any body, or anywhere: where
    its keyword stands, and the keyword."""
    depth = 0
    for i, t in enumerate(words[:-2]):
        if t.kind == "mark":
            depth += (t.text == "{") - (t.text == "}")
        elif (depth == 0 or not root_only) and t.text == "pub" and t.kind == "word" and not is_mark(words[i + 1], "("):
            at = i + 1
            # `pub const unsafe extern "C" fn` is a function.
            while words[at].kind == "text" or words[at].text in ("const", "unsafe", "async", "extern") and (
                words[at + 1].kind == "text" or words[at + 1].text in ("fn", "unsafe", "extern", "async", "trait")
            ):
                at += 1
            yield at, words[at].text


def signature(words: list[Token], at: int) -> int:
    """Where the signature of the function whose `fn` is at `at` ends."""
    while at < len(words) and not (is_mark(words[at], "{") or is_mark(words[at], ";")):
        at = closing(words, at) if words[at].kind == "mark" and words[at].text in ("(", "[") else at + 1
    return at


def handed_on(words: list[Token], at: int) -> str | None:
    """The type of what a function is given, where all it does at its end is
    to call a method of it: that method is then the door, and whoever holds
    the thing can call it without."""
    body = signature(words, at)
    if body >= len(words) or not is_mark(words[body], "{"):
        return None
    end = closing(words, body) - 1
    # The last expression: what follows the last semicolon or block.
    start, i = body + 1, body + 1
    while i < end:
        if words[i].kind == "mark" and words[i].text in ("(", "[", "{"):
            block, i = words[i].text == "{", closing(words, i)
            if block:
                start = i
            continue
        i += 1
        if is_mark(words[i - 1], ";"):
            start = i
    last = words[start:end]
    if len(last) < 4 or last[0].kind != "word" or not is_mark(last[1], ".") or last[2].kind != "word" or not is_mark(last[3], "("):
        return None
    while not is_mark(words[at], "("):
        at += 1
    for i in range(at, body):
        if words[i].text == last[0].text and is_mark(words[i + 1], ":"):
            i += 2
            while is_mark(words[i], "&") or words[i].kind == "life" or words[i].text in ("mut", "dyn", "impl"):
                i += 1
            while is_mark(words[i + 1], "::") and words[i + 2].kind == "word":
                i += 2
            return words[i].text
    return None


def seen_files(lib: Path, sources: dict[Path, Source]) -> set[Path]:
    """The files whose public items can be seen from outside the crate: not
    those of a module declared without `pub`. One whose declaration is not
    found is taken as seen."""
    declared: dict[Path, list[tuple[Path, bool]]] = {}
    for path, source in sources.items():
        w = source.words
        for i in range(len(w) - 2):
            if w[i].text == "mod" and w[i].kind == "word" and is_mark(w[i + 2], ";"):
                for file in module_file(path, w[i + 1].text):
                    declared.setdefault(file, []).append((path, i > 0 and w[i - 1].text == "pub" and source.module_at(i).shown))

    def seen(file: Path, below: frozenset[Path] = frozenset()) -> bool:
        if file == lib or file not in declared:
            return True
        return file not in below and any(public and seen(by, below | {file}) for by, public in declared[file])

    return {file for file in sources if seen(file)}


def check(name: str, lib: Path, sources: dict[Path, Source], types: Types, refuse: Callable[[str, str, str], None]) -> set[int]:
    """The numbers of the doors it offers."""
    if lib not in sources:
        return set()
    crate = name.replace("-", "_")
    offered: set[int] = set()
    given_out: set[str] = set()   # types of the component's other crates

    def outside(what: str) -> None:
        refuse("door.outside_a_door", name, f"offers {what} outside its doors; beside them it offers types and constants only")

    def opened(what: str) -> None:
        refuse("door.open_handle", name, f"gives out `{what}`, which can be used with no door. Wrap it in a type of the door "
                                         "crate that shows nothing of what it holds")

    words = sources[lib].words
    visible = seen_files(lib, sources)
    for at, kind in public_items(words, root_only=True):
        called = words[at + 1].text
        if kind == "mod":
            if m := DOOR.match(called):
                offered.add(int(m[1]))
            elif called != "start":
                outside(f"the module `{called}`")
        elif kind == "fn":
            outside(f"the function `{called}`")
        elif kind == "static":
            outside(f"the static `{called}`")
        elif kind == "trait":
            outside(f"the trait `{called}`, whose functions can be called on what has it")
        elif kind == "use":
            for use in read_use(words, at + 1, True)[0]:
                if not use.name[:1].isupper() or any(
                        types.given_by(p, types.traits) for p in written_out(use.path, sources[lib].modules[0].named)):
                    outside(f"`{'::'.join(use.path)}`")
                given_out.add(use.name)

    def is_open(path: tuple[str, ...], below: frozenset[str] = frozenset()) -> bool:
        """A type of another crate that can be used with no door, by a name
        of its own here or not."""
        if types.of_a_library(path):
            return True
        found = types.find(crate, path)
        if found is None:
            return False
        if found.crate == crate:
            return found.alias and found.name not in below and any(is_open(p, below | {found.name}) for p in found.shown)
        return types.open(found)

    def its_type(w: list[Token], impl: int) -> str | None:
        """The type of this crate whose `impl` this is."""
        head, _ = head_of_impl(w, impl)
        return next((word for word in (head[head.index("for") + 1:] if "for" in head else head) if (crate, word) in types.known), None)

    # What can be seen from outside: the public items of public modules, and
    # the types of this crate that these name.
    seen: list[tuple[Source, int, str]] = []
    methods: list[tuple[Source, int, str | None]] = []
    impls: list[tuple[Source, int]] = []
    for file, source in sources.items():
        w = source.words
        bodies = [(i, closing(w, body)) for i, t in enumerate(w) if t.text == "impl" and t.kind == "word"
                  for body in [head_of_impl(w, i)[1]] if body < len(w) and is_mark(w[body], "{")]
        impls += [(source, i) for i, _ in bodies]
        for at, kind in public_items(w, root_only=False):
            of = [i for i, end in bodies if i < at < end]
            if of and kind == "fn":
                methods.append((source, at, its_type(w, of[-1])))
            elif not of and file in visible and source.module_at(at).shown:
                seen.append((source, at, kind))

    def names(source: Source, at: int, kind: str) -> list[tuple[str, ...]]:
        """The types a public item names."""
        w = source.words
        if kind == "fn":
            return types_in(w, at + 1, signature(w, at), source)
        if kind in ("static", "const"):
            end = at
            while end < len(w) and not (is_mark(w[end], "=") or is_mark(w[end], ";")):
                end += 1
            return types_in(w, at + 2, end, source)
        if kind == "use":
            return [p for use in read_use(w, at + 1, True)[0] for p in written_out(use.path, source.module_at(at).named)]
        own = types.known.get((crate, w[at + 1].text)) if kind in ("struct", "enum", "union", "type") else None
        return [("crate", own.name), *own.shown] if own else []

    def own_names(paths: list[tuple[str, ...]]) -> set[str]:
        return {p[-1] for p in paths if p[0] not in types.crates and (crate, p[-1]) in types.known}

    out: set[str] = set()
    more = set().union(*(own_names(names(*item)) for item in seen))
    while more - out:
        out |= more
        more = {n for of in out for n in own_names(types.known[crate, of].shown)}
        more |= {n for source, at, of in methods if of in out for n in own_names(names(source, at, "fn"))}

    for source, at, kind in seen:
        w = source.words
        if kind == "extern" and w[at + 1].text == "crate":
            outside(f"the whole of `{w[at + 2].text}`")
        if kind == "use":
            for path in names(source, at, kind):
                if path[-1] == "*" and path[0] not in OWN or path[0] in types.crates and len(path) == 1 or types.given_by(path, types.modules):
                    outside(f"all that is in `{'::'.join(path)}`")
                elif is_open(path):
                    opened("::".join(path))
        elif kind in ("struct", "enum", "union", "type"):
            for path in types.known[crate, w[at + 1].text].shown:
                if is_open(path):
                    opened(f"{w[at + 1].text}, showing {'::'.join(path)}")
        else:
            for path in names(source, at, kind):
                if is_open(path):
                    opened("::".join(path))
        if kind == "fn":
            if (kind_of := handed_on(w, at)) in given_out:
                opened(kind_of)
            elif kind_of in out and types.known[crate, kind_of].methods:
                outside(f"a function of `{kind_of}`")
    for source, at, of in methods:
        for path in names(source, at, "fn") if of in out else []:
            if is_open(path):
                opened("::".join(path))
    for source, at in impls:
        w = source.words
        head, body = head_of_impl(w, at)
        on = its_type(w, at)
        if on not in out or not types.acts(types.known[crate, on]):
            continue
        if "for" in head:
            if GIVES_THE_INSIDE & set(head[:head.index("for")]):
                outside(f"what is inside `{on}`")
        elif public_functions(w, body):
            outside(f"a function of `{on}`")
    return offered
