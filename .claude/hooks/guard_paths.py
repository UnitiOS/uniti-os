"""A hook before every edit: refuse a file of another repository of the
workspace (a folder beside this one) or inside a submodule (the rules of work,
section 2). Files elsewhere — the workspace's own file, temporary files — are
left alone. Exit 2 refuses the edit.

Reads the hook's JSON from standard input; standard library only.
"""
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
LOCKED = ("specification", "standard")


def norm(path):
    return os.path.normcase(os.path.realpath(path))


def main():
    try:
        data = json.load(sys.stdin)
    except ValueError:
        return 0
    tool_input = data.get("tool_input") or {}
    path = tool_input.get("file_path") or tool_input.get("notebook_path")
    if not path:
        return 0
    if not os.path.isabs(path):
        path = os.path.join(data.get("cwd") or ROOT, path)
    target, root = norm(path), norm(ROOT)
    workspace = os.path.dirname(root)
    try:
        inside_root = os.path.commonpath([target, root]) == root
        inside_ws = os.path.commonpath([target, workspace]) == workspace
    except ValueError:  # another drive
        return 0
    if not inside_root:
        rest = os.path.relpath(target, workspace).split(os.sep)
        if inside_ws and len(rest) > 1:
            print(f"Refused: {path} belongs to another repository of the workspace "
                  f"({rest[0]}/). The specification's and the standard's repositories are "
                  "never changed from here: record a finding in docs/findings.md "
                  "(CLAUDE.md, section 2).", file=sys.stderr)
            return 2
        return 0
    first = os.path.relpath(target, root).split(os.sep)[0]
    if first in LOCKED:
        print(f"Refused: {path} is inside the submodule {first}/, locked at a tag. Record a "
              "finding in docs/findings.md instead (CLAUDE.md, section 2).", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
