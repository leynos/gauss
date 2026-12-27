# /// script
# requires-python = ">=3.13"
# dependencies = []
# ///
"""Reject production dependency paths from the editor core into adapters."""

from __future__ import annotations

import subprocess
import sys
from collections.abc import Iterator

CORE = "gauss-core"
FAMILIES = ("gpui", "accesskit", "rustpython")


def is_adapter(name: str) -> bool:
    """Match Cargo package names, including family members such as rustpython-vm."""
    canonical = name.replace("_", "-")
    return canonical in {"gauss", "gauss-svg"} or any(
        canonical == family or canonical.startswith(f"{family}-") for family in FAMILIES
    )


def parse_row(line: str) -> tuple[int, str]:
    """Separate the depth from package names that may start with a digit."""
    prefix, _, package = line.partition("|")
    fields = package.split()
    if not prefix.isdecimal() or not fields:
        raise ValueError(f"unexpected Cargo tree row: {line!r}")
    return int(prefix), fields[0]


def violations(tree: str) -> Iterator[str]:
    """Recover paths from Cargo's depth-first output, rejecting broken ancestry."""
    rows = map(parse_row, tree.splitlines())
    if next(rows, None) != (0, CORE):
        raise ValueError("expected a Cargo dependency tree rooted at gauss-core")
    path = [CORE]
    for depth, name in rows:
        if not 1 <= depth <= len(path):
            raise ValueError(f"unexpected Cargo tree ancestry: {depth}|{name}")
        del path[depth:]
        path.append(name)
        if is_adapter(name):
            yield " -> ".join(path)


def main() -> int:
    """Check the locked workspace from its root and report offending paths."""
    result = subprocess.run(
        [
            "cargo",
            "tree",
            "--locked",
            "--package",
            CORE,
            "--all-features",
            "--target",
            "all",
            "--edges",
            "normal,build",
            "--prefix",
            "depth",
            "--format",
            "|{p}",
            "--color",
            "never",
        ],
        stdout=subprocess.PIPE,
        text=True,
        encoding="utf-8",
        check=False,
    )
    if result.returncode:
        return 1
    try:
        paths = list(violations(result.stdout))
    except ValueError as error:
        print(error, file=sys.stderr)
        return 1
    for path in paths:
        print(f"Forbidden editor dependency: {path}", file=sys.stderr)
    return int(bool(paths))


if __name__ == "__main__":
    sys.exit(main())
