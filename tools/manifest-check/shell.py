"""The rule for the shell (D-325; I-B5): a client like any other. It uses no
code from outside its own folder, and names no server: every address it asks
is a path of the server that gave it the page, which is the doors'.

Which paths are the doors' is added when the doors in are generated (1g).
"""

from __future__ import annotations

import re
from collections.abc import Iterator
from pathlib import Path

CODE = {".ts", ".tsx", ".mts", ".js", ".jsx", ".mjs", ".html", ".css", ".svg"}
# Not the shell's own: what others wrote, and what is built.
NOT_ITS_CODE = {"node_modules", ".yarn", "dist"}
IMPORT = re.compile(r"""(?:\bfrom|\bimport|\bimport\s*\(|\brequire\s*\(|@import)\s*["'`]([^"'`]+)["'`]""")
ADDRESS = re.compile(r"""["'`(=]\s*((?:https?|wss?)://[^\s"'`)]*|//[^\s"'`)]+)""", re.IGNORECASE)
# A remark, or a text that may hold what looks like one.
REMARK = re.compile(r"""("(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'|`(?:\\.|[^`\\])*`)|/\*.*?\*/|<!--.*?-->|(?<![:"'`(=/])//[^\n]*""", re.DOTALL)
# The name of a form of writing, never asked for.
NAMES = ("http://www.w3.org/",)


def check(root: Path) -> Iterator[tuple[Path, str, str]]:
    """Where, why, and the code of each refusal."""
    for path in sorted(root.rglob("*")):
        where = path.relative_to(root)
        # The settings of the tools that build it (`vite.config.ts`) are not
        # in the system.
        if path.suffix not in CODE or NOT_ITS_CODE & set(where.parts) or ".config." in path.name:
            continue
        text = REMARK.sub(lambda m: m[1] or " ", path.read_text(encoding="utf-8"))
        for name in IMPORT.findall(text):
            if name.startswith("/") or name.startswith(".") and not (path.parent / name).resolve().is_relative_to(root.resolve()):
                yield where, f"takes `{name}` from outside the shell", "shell.uses_server_code"
        for address in ADDRESS.findall(text):
            if not address.startswith(NAMES):
                yield where, f"names the address `{address}`; the shell asks only the doors it was served from", "shell.other_address"
