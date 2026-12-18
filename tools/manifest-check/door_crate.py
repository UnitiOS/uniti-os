"""What a door crate offers: its doors, the module `start` for the program,
and beside them types and constants only, none of them a way past the doors.
"""

from __future__ import annotations

import re
from collections.abc import Callable, Iterator
from pathlib import Path

from handles import Types, head_of_impl, public_functions, types_in
from rust_source import Source, Token, closing, is_mark, read_use, written_out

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
            return words[i].text
    return None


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
    for at, kind in public_items(words, root_only=True):
        called = words[at + 1].text
        if kind == "mod":
            if m := DOOR.match(called):
                offered.add(int(m[1]))
            elif called != "start":
                outside(f"the module `{called}`")
        elif kind == "fn":
            outside(f"the function `{called}`")
        elif kind == "trait":
            outside(f"the trait `{called}`, whose functions can be called on what has it")
        elif kind == "use":
            for use in read_use(words, at + 1, True)[0]:
                if not use.name[:1].isupper():
                    outside(f"`{'::'.join(use.path)}`")
                given_out.add(use.name)

    def is_open(path: tuple[str, ...]) -> bool:
        found = types.find(crate, path) if path[0] not in ("crate", "self", "super") and len(path) > 1 else None
        return found is not None and found.crate != crate and types.open(found)

    for source in sources.values():
        w = source.words
        for at, kind in public_items(w, root_only=False):
            if kind == "use":
                for use in read_use(w, at + 1, True)[0]:
                    for path in written_out(use.path, source.named):
                        if is_open(path):
                            opened("::".join(path))
            elif kind == "fn":
                for path in types_in(w, at + 1, signature(w, at), source):
                    if is_open(path):
                        opened("::".join(path))
                if (kind_of := handed_on(w, at)) in given_out:
                    opened(kind_of)
                elif kind_of and (own := types.known.get((crate, kind_of))) and own.methods:
                    outside(f"a function of `{kind_of}`")
            elif kind in ("struct", "enum", "union", "type"):
                own = types.known.get((crate, w[at + 1].text))
                for path in own.shown if own else []:
                    if is_open(path):
                        opened(f"{own.name}, showing {'::'.join(path)}")
        for i, t in enumerate(w):
            if t.text != "impl" or t.kind != "word":
                continue
            head, body = head_of_impl(w, i)
            of_a_trait = "for" in head
            on = next((own for word in (head[head.index("for") + 1:] if of_a_trait else head)
                       if (own := types.known.get((crate, word)))), None)
            if on is None or not types.acts(on):
                continue
            if of_a_trait and GIVES_THE_INSIDE & set(head[:head.index("for")]):
                outside(f"what is inside `{on.name}`")
            elif not of_a_trait and public_functions(w, body):
                outside(f"a function of `{on.name}`")
    return offered
