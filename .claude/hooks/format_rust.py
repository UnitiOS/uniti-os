"""A hook after every edit: format an edited Rust file with rustfmt, as CI's
`cargo fmt --check` expects. Never refuses: any failure is left to CI.
"""
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SKIP = ("vendor", "specification", "standard")


def main():
    try:
        data = json.load(sys.stdin)
    except ValueError:
        return 0
    path = (data.get("tool_input") or {}).get("file_path") or ""
    if not path.endswith(".rs") or not os.path.isfile(path):
        return 0
    rel = os.path.relpath(os.path.realpath(path), os.path.realpath(ROOT))
    if rel.startswith("..") or rel.split(os.sep)[0] in SKIP:
        return 0
    try:
        subprocess.run(["rustfmt", "--edition", "2024", path], cwd=ROOT,
                       capture_output=True, timeout=50)
    except (OSError, subprocess.SubprocessError):
        pass
    return 0


if __name__ == "__main__":
    sys.exit(main())
