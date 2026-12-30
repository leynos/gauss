#!/usr/bin/env -S uv run python
# /// script
# requires-python = ">=3.13"
# dependencies = []
# ///
"""Format repository Markdown through `mdtablefix`'s own Git selection.

`mdtablefix --git --include-untracked` selects exactly the Markdown files Git
reports: it applies a case-insensitive extension filter, skips symlinks and
paths outside the tree, deduplicates hard links, and, under `--in-place`,
refuses to rewrite a file carrying conflict markers while a merge, rebase,
revert, or cherry-pick is paused.

`mdtablefix` has no per-file ignore, and `--git` cannot be combined with an
explicit file list. This wrapper therefore asks the formatter for its own
selection with `--git --include-untracked --list-files`, decodes the escaped
path names, drops the vendored upstream guides, and passes each remaining path
to the formatter as one argument. Explicit positional arguments install the
formatter's unguarded conflict policy, so the wrapper applies the same
refusal itself for `--in-place` runs while a Git operation is paused.

The formatter's exit status is relayed unchanged. A selection, guard, or
formatter failure exits `2`; an empty selection succeeds without reading
standard input.

Examples
--------
```bash
scripts/format_markdown.py --mode check --formatter mdtablefix \
  --vendor docs/rstest-bdd-v0-6-0-migration-guide.md -- --wrap --renumber
```
"""

from __future__ import annotations

import argparse
import collections.abc as cabc
import os
import subprocess
import sys
import typing as typ
from pathlib import Path

#: The shortest run that begins a Git conflict marker line.
_MARKER_RUN = 7
#: The three marker forms one conflicted hunk carries, in Git's order.
_MARKERS = ("<", "=", ">")
#: The entries a Git directory holds only while an operation is paused.
_IN_PROGRESS = (
    "MERGE_HEAD",
    "rebase-merge",
    "rebase-apply",
    "CHERRY_PICK_HEAD",
    "REVERT_HEAD",
)
#: The status the formatter reports when `--check` finds drift.
_DRIFT_STATUS = 1
#: The status the wrapper reports when a selection, guard, or formatter fails.
_ERROR_STATUS = 2


class SelectionError(RuntimeError):
    """The formatter selection or conflict guard could not be resolved."""


def _decode_listed(line: str) -> str:
    """Decode one `--list-files` line into the path it names.

    `mdtablefix` escapes backslashes, newlines, and carriage returns as `\\\\`,
    `\\n`, and `\\r` so that one printed line is one selected path. Every other
    character is printed as itself.
    """
    decoded: list[str] = []
    cursor = 0
    escapes = {"\\": "\\", "n": "\n", "r": "\r"}
    while cursor < len(line):
        character = line[cursor]
        if character == "\\" and cursor + 1 < len(line) and line[cursor + 1] in escapes:
            decoded.append(escapes[line[cursor + 1]])
            cursor += 2
            continue
        decoded.append(character)
        cursor += 1
    return "".join(decoded)


def _run_formatter(
    formatter: str,
    arguments: cabc.Sequence[str],
    *,
    capture: bool,
) -> subprocess.CompletedProcess[str]:
    """Run one formatter command, reporting a missing binary as an error."""
    try:
        return subprocess.run(
            [formatter, *arguments],
            check=False,
            capture_output=capture,
            text=True,
        )
    except OSError as error:
        message = f"cannot run {formatter}: {error}"
        raise SelectionError(message) from error


def _listed(formatter: str) -> list[str]:
    """Return the paths the formatter's own Git selection names."""
    result = _run_formatter(
        formatter,
        ("--git", "--include-untracked", "--list-files"),
        capture=True,
    )
    if result.returncode != 0:
        diagnostic = result.stderr.strip() or f"exit status {result.returncode}"
        raise SelectionError(diagnostic)
    lines = result.stdout.split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    return [_decode_listed(line) for line in lines]


def _selected(formatter: str, vendor: cabc.Iterable[str]) -> list[str]:
    """Return the formatter selection without the vendored paths."""
    skipped = set(vendor)
    return [path for path in _listed(formatter) if path not in skipped]


def _has_conflict_markers(text: str) -> bool:
    """Whether text carries all three conflict marker forms at line starts."""
    lines = text.split("\n")
    return all(
        any(line.startswith(marker * _MARKER_RUN) for line in lines)
        for marker in _MARKERS
    )


def _git_directory() -> Path:
    """Return the absolute Git directory governing the working tree."""
    try:
        result = subprocess.run(
            ["git", "rev-parse", "--absolute-git-dir"],
            check=False,
            capture_output=True,
            text=True,
        )
    except OSError as error:
        message = f"cannot run git: {error}"
        raise SelectionError(message) from error
    if result.returncode != 0:
        diagnostic = result.stderr.strip() or f"exit status {result.returncode}"
        raise SelectionError(f"git rev-parse --absolute-git-dir: {diagnostic}")
    reported = result.stdout
    if reported.endswith("\n"):
        reported = reported[:-1]
    if reported.endswith("\r"):
        reported = reported[:-1]
    if not reported:
        message = "git rev-parse --absolute-git-dir named no directory"
        raise SelectionError(message)
    return Path(reported)


def _entry_present(path: Path) -> bool:
    """Whether path exists, reporting failures other than absence."""
    try:
        os.lstat(path)
    except FileNotFoundError:
        return False
    except OSError as error:
        message = f"reading {path}: {error}"
        raise SelectionError(message) from error
    return True


def _operation_paused(git_dir: Path) -> bool:
    """Whether a merge, rebase, revert, or cherry-pick is paused."""
    return any(_entry_present(git_dir / name) for name in _IN_PROGRESS)


def _has_markers(path: str) -> bool:
    """Whether the file at path carries conflict markers."""
    try:
        text = Path(path).read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as error:
        message = f"reading {path}: {error}"
        raise SelectionError(message) from error
    return _has_conflict_markers(text)


def _drifts(path: str, formatter: str, rules: cabc.Sequence[str]) -> bool:
    """Whether the formatter would rewrite path, by its own `--check`."""
    result = _run_formatter(
        formatter,
        ("--check", *rules, "--", path),
        capture=True,
    )
    if result.returncode not in {0, _DRIFT_STATUS}:
        diagnostic = result.stderr.strip() or f"exit status {result.returncode}"
        raise SelectionError(f"mdtablefix --check {path}: {diagnostic}")
    return result.returncode == _DRIFT_STATUS


def _conflicted_drifters(
    paths: cabc.Iterable[str],
    formatter: str,
    rules: cabc.Sequence[str],
    git_dir: Path,
) -> list[str]:
    """Return selected files the paused-operation guard must refuse."""
    if not _operation_paused(git_dir):
        return []
    marked = [path for path in paths if _has_markers(path)]
    return [path for path in marked if _drifts(path, formatter, rules)]


def _refusal(path: str) -> str:
    """Return the refusal for one file the guard declines to rewrite."""
    return (
        f"refusing to rewrite {path}: it contains conflict markers and a merge, "
        "rebase, revert, or cherry-pick is in progress. Resolve it first."
    )


def _check_paths(
    paths: cabc.Sequence[str],
    formatter: str,
    rules: cabc.Sequence[str],
) -> int:
    """Run the formatter's check over every selected path."""
    result = _run_formatter(
        formatter,
        ("--check", *rules, "--", *paths),
        capture=False,
    )
    return result.returncode


def _in_place_paths(
    paths: cabc.Sequence[str],
    formatter: str,
    rules: cabc.Sequence[str],
) -> int:
    """Rewrite selected paths while preserving the paused-operation guard."""
    refused = _conflicted_drifters(paths, formatter, rules, _git_directory())
    refused_set = set(refused)
    remaining = [path for path in paths if path not in refused_set]
    if refused:
        for path in refused:
            print(_refusal(path), file=sys.stderr)
    if remaining:
        result = _run_formatter(
            formatter,
            ("--in-place", *rules, "--", *remaining),
            capture=False,
        )
        if refused:
            return _ERROR_STATUS
        return result.returncode
    return _ERROR_STATUS if refused else 0


def select_and_format(
    rules: cabc.Sequence[str],
    *,
    mode: typ.Literal["check", "in-place"],
    formatter: str,
    vendor: cabc.Sequence[str],
) -> int:
    """Select, guard, and format the repository's Markdown.

    Parameters
    ----------
    rules
        The formatter's own flags, collected after `--` on the command line.
    mode
        Report drift and fail on it, or rewrite the drifting files.
    formatter
        The formatter executable to run, named on `PATH` or by absolute path.
    vendor
        Selected files to leave untouched.

    Returns
    -------
    int
        The formatter's exit status, or `2` when the selection or guard cannot
        be resolved.
    """
    try:
        paths = _selected(formatter, vendor)
        if not paths:
            return 0
        if mode == "in-place":
            return _in_place_paths(paths, formatter, rules)
        return _check_paths(paths, formatter, rules)
    except SelectionError as error:
        print(f"format-markdown: {error}", file=sys.stderr)
        return _ERROR_STATUS


def run(
    rules: cabc.Sequence[str] | None = None,
    *,
    mode: typ.Literal["check", "in-place"],
    formatter: str = "mdtablefix",
    vendor: cabc.Sequence[str] | None = None,
) -> int:
    """Run the command line's selection and report its exit status.

    Parameters
    ----------
    rules
        The formatter's own flags, collected after `--`.
    mode
        Report drift and fail on it, or rewrite the drifting files.
    formatter
        The formatter executable to run.
    vendor
        Selected files to leave untouched.

    Returns
    -------
    int
        The formatter's exit status, or `2` when the selection or guard cannot
        be resolved.
    """
    return select_and_format(
        rules or (),
        mode=mode,
        formatter=formatter,
        vendor=vendor or (),
    )


def _parse_args(argv: cabc.Sequence[str] | None = None) -> argparse.Namespace:
    """Parse the wrapper's command line."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--mode",
        choices=("check", "in-place"),
        required=True,
        help="report drift or rewrite the selected files",
    )
    parser.add_argument(
        "--formatter",
        default="mdtablefix",
        help="formatter executable to run",
    )
    parser.add_argument(
        "--vendor",
        action="append",
        default=[],
        help="selected path to leave untouched",
    )
    parser.add_argument("rules", nargs="*", help="flags forwarded after `--`")
    return parser.parse_args(argv)


def main(argv: cabc.Sequence[str] | None = None) -> int:
    """Run the command line and return the process exit status."""
    arguments = list(sys.argv[1:] if argv is None else argv)
    parsed = _parse_args(arguments)
    return run(
        parsed.rules,
        mode=typ.cast("typ.Literal['check', 'in-place']", parsed.mode),
        formatter=parsed.formatter,
        vendor=parsed.vendor,
    )


if __name__ == "__main__":  # pragma: no cover - CLI entry point
    sys.exit(main())
