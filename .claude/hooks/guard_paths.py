"""A hook before every edit: refuse a file of another repository of the
workspace (a folder beside this one) or inside a submodule (the rules of work,
section 2), in the repository's folder and in every lane's copy of it under
`.claude/worktrees/` (section 12). An agent that works in a lane's copy is
refused every other copy too. Files elsewhere — the workspace's own file,
temporary files — are left alone. Exit 2 refuses the edit.

Reads the hook's JSON from standard input; standard library only.
"""
import json
import os
import re
import sys

LOCKED = ("specification", "standard")
LANES = os.path.join(".claude", "worktrees")


def norm(path):
    if os.name == "nt":  # other writings of one path: \\?\C:\a, and Git Bash's /c/a
        path = path.replace("/", os.sep)
        path = path[4:] if path.startswith("\\\\?\\") else path
        path = re.sub(r"^\\([A-Za-z])(?=\\|$)", r"\1:", path)
    return os.path.normcase(os.path.realpath(path))


def within(path, folder):
    try:
        return os.path.commonpath([path, folder]) == folder
    except ValueError:  # another drive
        return False


def repository(folder):
    """The repository's own folder, also when the hook runs from a lane's copy."""
    lanes = os.path.dirname(folder)
    root = os.path.dirname(os.path.dirname(lanes))
    return root if norm(os.path.join(root, LANES)) == lanes else folder


def copy_of(path, root):
    """The copy of the repository that holds a path: a lane's, or the first."""
    lanes = norm(os.path.join(root, LANES))
    if within(path, lanes) and path != lanes:
        return os.path.join(lanes, os.path.relpath(path, lanes).split(os.sep)[0])
    return root


def refusal(path, cwd, root):
    """Why an edit is refused, or None."""
    target, root = norm(path), repository(norm(root))
    workspace = os.path.dirname(root)
    if not within(target, root):
        rest = os.path.relpath(target, workspace).split(os.sep) if within(target, workspace) else []
        if len(rest) > 1:
            return (f"Refused: {path} belongs to another repository of the workspace "
                    f"({rest[0]}/). The specification's and the standard's repositories are "
                    "never changed from here: record a finding in docs/findings.md "
                    "(CLAUDE.md, section 2).")
        return None
    copy = copy_of(target, root)
    first = os.path.relpath(target, copy).split(os.sep)[0]
    if first in LOCKED:
        return (f"Refused: {path} is inside the submodule {first}/, locked at a tag. Record a "
                "finding in docs/findings.md instead (CLAUDE.md, section 2).")
    at = norm(cwd)
    if within(at, root):
        own = copy_of(at, root)
        if own != root and own != copy:
            return (f"Refused: {path} is outside this lane's copy of the repository, {own}. "
                    "A lane changes its own copy alone (CLAUDE.md, section 12).")
    return None


def main():
    try:
        data = json.load(sys.stdin)
    except ValueError:
        return 0
    root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    tool_input = data.get("tool_input") or {}
    path = tool_input.get("file_path") or tool_input.get("notebook_path")
    if not path:
        return 0
    cwd = data.get("cwd") or root
    why = refusal(path if path.startswith("/") or os.path.isabs(path) else os.path.join(cwd, path), cwd, root)
    if why:
        print(why, file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
