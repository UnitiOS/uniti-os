"""What a door crate offers: its doors, the module `start` for the program,
and beside them types only, none of them a way past the doors.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from pathlib import Path

from rust_source import Source, Token, closing, is_mark, read_use

DOOR = re.compile(r"^door_(\d+)$")
GIVES_THE_INSIDE = {"Deref", "DerefMut", "AsRef", "AsMut", "Borrow", "BorrowMut"}


def at_the_root(words: list[Token]) -> list[tuple[int, str]]:
    """Every public item of a file outside any body: where its keyword
    stands, and the keyword."""
    out, depth = [], 0
    for i, t in enumerate(words):
        if t.kind == "mark":
            depth += (t.text == "{") - (t.text == "}")
        elif depth == 0 and t.text == "pub" and not is_mark(words[i + 1], "("):
            at = i + 1
            # `pub const unsafe extern "C" fn` is a function.
            while words[at].kind == "text" or words[at].text in ("const", "unsafe", "async", "extern") and (
                words[at + 1].kind == "text" or words[at + 1].text in ("fn", "unsafe", "extern", "async", "trait")
            ):
                at += 1
            out.append((at, words[at].text))
    return out


def handles_called(words: list[Token], given_out: set[str]) -> set[str]:
    """The types, among those given out from within, that a function here
    takes and calls a method of: whoever holds one could call it too."""
    found: set[str] = set()
    i = 0
    while i < len(words):
        if words[i].text != "fn" or words[i].kind != "word":
            i += 1
            continue
        while i < len(words) and not is_mark(words[i], "("):
            i += 1
        end = closing(words, i)
        takes: dict[str, set[str]] = {}
        depth = 0
        for j in range(i, end):
            t = words[j]
            if t.kind == "mark":
                depth += (t.text in "([{<") - (t.text in ")]}>")
            elif depth == 1 and is_mark(words[j + 1], ":"):
                kind: set[str] = set()
                for k in range(j + 2, end):
                    if is_mark(words[k], ","):
                        break
                    kind.add(words[k].text)
                takes[t.text] = kind
        while end < len(words) and not (is_mark(words[end], "{") or is_mark(words[end], ";")):
            end += 1
        stop = closing(words, end) if end < len(words) and is_mark(words[end], "{") else end
        for j in range(end, stop - 3):
            if words[j].text in takes and is_mark(words[j + 1], ".") and words[j + 2].kind == "word" and is_mark(words[j + 3], "("):
                found |= takes[words[j].text] & given_out
        i = max(end, i + 1)
    return found


def check(name: str, lib: Path, sources: dict[Path, Source], refuse: Callable[[str, str, str], None]) -> set[int]:
    """The numbers of the doors it offers."""
    if lib not in sources:
        return set()
    words = sources[lib].words
    offered: set[int] = set()
    own: set[str] = set()         # types of the door crate itself
    given_out: set[str] = set()   # types of the component's other crates

    def outside(what: str) -> None:
        refuse("door.outside_a_door", name, f"offers {what} outside its doors; beside them it offers types only")

    for at, kind in at_the_root(words):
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
        elif kind in ("struct", "enum", "union", "type"):
            own.add(called)

    for source in sources.values():
        w = source.words
        for i, t in enumerate(w):
            if t.text != "impl" or t.kind != "word":
                continue
            at = i + 1
            while at < len(w) and not (is_mark(w[at], "{") or is_mark(w[at], ";")):
                at += 1
            head = [x.text for x in w[i + 1:at]]
            of_a_trait = "for" in head
            on = sorted(set(head[head.index("for") + 1:] if of_a_trait else head) & (own | given_out))
            if not on:
                continue
            if of_a_trait:
                if GIVES_THE_INSIDE & set(head):
                    outside(f"what is inside `{on[0]}`")
                continue
            body = w[at:closing(w, at)]
            if any(x.text == "pub" and not is_mark(y, "(") for x, y in zip(body, body[1:])):
                outside(f"a method of `{on[0]}`")
        for handle in sorted(handles_called(w, given_out)):
            refuse("door.open_handle", name, f"gives out `{handle}` with its methods, and its doors call them: whoever holds "
                                             "one passes the doors. Wrap it in a type of the door crate with nothing public")
    return offered
