"""Which types do something, and which are only data.

A type that holds, at any depth, a file, a connection, a lock, or the like
does something: whoever has one and a public method of it needs no door. Such
a type leaves a component only closed — a type of the door crate that shows
nothing of what it holds. An error is data, whatever it holds.
"""

from __future__ import annotations

from dataclasses import dataclass, field

from rust_source import Source, Token, closing, is_mark, path_at, written_out

OWN = ("crate", "self", "super")

# What is no data: it changes, waits, or reaches outside.
HOLDS = {
    "File", "TcpStream", "TcpListener", "UdpSocket", "UnixStream", "UnixListener", "Child", "JoinHandle",
    "Mutex", "RwLock", "Condvar", "RefCell", "Cell", "UnsafeCell", "OnceCell", "OnceLock", "LazyCell", "LazyLock",
    "Sender", "SyncSender", "Receiver",
}


@dataclass
class Type:
    crate: str                       # as the code names it
    name: str
    inside: list[tuple[str, ...]]    # the types of its fields, or what it is another name of
    shown: list[tuple[str, ...]]     # those of its public fields
    methods: bool = False            # a public function of its own
    error: bool = False
    alias: bool = False


def types_in(words: list[Token], start: int, end: int, source: Source) -> list[tuple[str, ...]]:
    """Every type named between two places, written out in full by the
    imports of the module it stands in."""
    module = source.module_at(start)
    found: list[tuple[str, ...]] = []
    at = start
    while at < end:
        if words[at].kind != "word":
            at += 1
            continue
        path, at = path_at(words, at)
        if not path:
            continue
        whole = written_out(path, module.named)
        if len(whole) > 1:
            whole.discard(path)  # the name it is given here, and no path
        elif len(path) == 1:
            whole |= {(*of, path[0]) for of in module.globs}
        # `super::Kernel`, which the file itself only imports.
        for p in list(whole):
            if len(p) == 2 and p[0] in OWN:
                whole |= {w for w in source.modules[0].named.get(p[1], ()) if w[0] not in OWN}
        found += sorted(whole)
    return found


def head_of_impl(words: list[Token], at: int) -> tuple[list[str], int]:
    """The words between `impl` at `at` and its body, its generics left out,
    and the place of the body."""
    at += 1
    if at < len(words) and is_mark(words[at], "<"):
        depth = 0
        while at < len(words):
            if words[at].kind == "mark" and not (words[at].text == ">" and words[at - 1].text in "-="):
                depth += (words[at].text == "<") - (words[at].text == ">")
            at += 1
            if depth == 0:
                break
    head = []
    while at < len(words) and not (is_mark(words[at], "{") or is_mark(words[at], ";")):
        head.append(words[at].text)
        at += 1
    return head[:head.index("where")] if "where" in head else head, at


def public_functions(words: list[Token], at: int) -> bool:
    body = words[at:closing(words, at)]
    for i, t in enumerate(body[:-1]):
        if t.text == "pub" and t.kind == "word" and not is_mark(body[i + 1], "("):
            if "fn" in [x.text for x in body[i + 1:i + 6]]:
                return True
    return False


@dataclass
class Types:
    """The types of every crate read, by crate and name; and the names of
    its traits and its modules."""
    known: dict[tuple[str, str], Type] = field(default_factory=dict)
    traits: set[tuple[str, str]] = field(default_factory=set)
    modules: set[tuple[str, str]] = field(default_factory=set)
    crates: set[str] = field(default_factory=set)
    reaching: set[str] = field(default_factory=set)  # libraries that reach outside

    def add(self, crate: str, sources: list[Source]) -> None:
        self.crates.add(crate)
        for source in sources:
            w = source.words
            for i, t in enumerate(w[:-1]):
                if t.kind == "word" and t.text in ("struct", "enum", "union", "type") and w[i + 1].kind == "word":
                    self.define(crate, source, i)
                elif t.kind == "word" and t.text in ("trait", "mod") and w[i + 1].kind == "word":
                    (self.traits if t.text == "trait" else self.modules).add((crate, w[i + 1].text))
        for source in sources:
            w = source.words
            for i, t in enumerate(w):
                if t.kind != "word" or t.text != "impl":
                    continue
                head, body = head_of_impl(w, i)
                of = head[head.index("for") + 1:] if "for" in head else head
                for name in of:
                    if on := self.known.get((crate, name)):
                        if "for" not in head:
                            on.methods |= public_functions(w, body)
                        elif "Error" in head[:head.index("for")]:
                            on.error = True
                        break

    def define(self, crate: str, source: Source, at: int) -> None:
        w, name = source.words, source.words[at + 1].text
        start = at + 2
        while start < len(w) and not (w[start].kind == "mark" and w[start].text in ("{", "(", ";", "=")):
            start += 1
        end = start
        if start < len(w) and w[start].text in ("{", "("):
            end = closing(w, start)
        elif start < len(w) and w[start].text == "=":
            while end < len(w) and not is_mark(w[end], ";"):
                end += 1
        inside = types_in(w, start, end, source)
        shown: list[tuple[str, ...]] = []
        if w[at].text in ("type", "enum"):
            shown = inside  # what a variant holds is seen without `pub`
        for i in range(start, end):
            if w[i].text == "pub" and w[i].kind == "word" and not is_mark(w[i + 1], "("):
                stop, depth = i + 1, 0
                while stop < end - 1 and not (depth <= 0 and is_mark(w[stop], ",")):
                    depth += (w[stop].text in ("<", "(", "[")) - (w[stop].text in (">", ")", "]")) if w[stop].kind == "mark" else 0
                    stop += 1
                shown += types_in(w, i + 1, stop, source)
        # A name may be defined twice, for two machines: what either holds.
        before = self.known.get((crate, name))
        self.known[crate, name] = Type(crate, name, inside + (before.inside if before else []), shown + (before.shown if before else []),
                                       alias=w[at].text == "type" or before is not None and before.alias)

    def is_own(self, crate: str, path: tuple[str, ...]) -> bool:
        """`crate::words::Sender`, or `words::Sender` by a module of its own."""
        return path[0] in OWN or len(path) > 1 and path[0] not in self.crates and (crate, path[0]) in self.modules

    def find(self, crate: str, path: tuple[str, ...]) -> Type | None:
        """The type a path names, seen from a crate: its own, or that of the
        crate the path begins with, given on from another included."""
        if self.is_own(crate, path) or len(path) == 1:
            return self.known.get((crate, path[-1]))
        if path[0] not in self.crates:
            return None
        if here := self.known.get((path[0], path[-1])):
            return here
        family = path[0].split("_")[0]
        among = [t for (c, n), t in self.known.items() if n == path[-1] and c.split("_")[0] == family]
        return among[0] if among else None

    def given_by(self, path: tuple[str, ...], names: set[tuple[str, str]]) -> bool:
        """Whether a path of another crate names one of these, there or in a
        crate of the same component that it gives on from."""
        return path[0] in self.crates and len(path) > 1 and any(
            n == path[-1] and c.split("_")[0] == path[0].split("_")[0] for c, n in names)

    def of_a_library(self, path: tuple[str, ...]) -> bool:
        """A connection, or what else a library that reaches outside gives."""
        return len(path) > 1 and path[0] in self.reaching and path[-1] not in ("Error", "Result")

    def no_data(self, crate: str, path: tuple[str, ...]) -> bool:
        """A lock, a file, or their like: the standard library's or another's,
        not a type of the system's own with the same name."""
        if path == ("dyn",) or self.of_a_library(path):
            return True
        if self.is_own(crate, path) or path[0] in self.crates or self.find(crate, path):
            return False
        return len(path) > 1 and (path[-1] in HOLDS or path[-1].startswith("Atomic"))

    def acts(self, of: Type, seen: frozenset[tuple[str, str]] = frozenset()) -> bool:
        """Whether it holds, at any depth, what is no data."""
        if of.error or (of.crate, of.name) in seen:
            return False
        seen |= {(of.crate, of.name)}
        for path in of.inside:
            if self.no_data(of.crate, path):
                return True
            inner = self.find(of.crate, path)
            if inner and self.acts(inner, seen):
                return True
        return False

    def open(self, of: Type) -> bool:
        """Whether one who holds it can do something with no door."""
        return self.acts(of) and (of.methods or self.shows(of))

    def shows(self, of: Type, seen: frozenset[tuple[str, str]] = frozenset()) -> bool:
        seen |= {(of.crate, of.name)}
        return any(self.of_a_library(path) or (inner := self.find(of.crate, path)) is not None
                   and (inner.crate, inner.name) not in seen and self.acts(inner) and (inner.methods or self.shows(inner, seen))
                   for path in of.shown)
