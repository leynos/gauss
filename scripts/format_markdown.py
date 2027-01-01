#!/usr/bin/env -S uv run python
# /// script
# requires-python = ">=3.13"
# dependencies = []
# ///
"""Format repository Markdown through `mdtablefix`'s own Git selection.

`mdtablefix --git --include-untracked` selects exactly the Markdown files Git
reports: it applies a case-insensitive extension filter, skips symlinks and
paths outside the tree, and deduplicates hard links. Under `--in-place` it
also asks the Git directory immediately before each replacement and refuses
to rewrite a file carrying conflict markers while a merge, rebase, revert, or
cherry-pick is paused.

`mdtablefix` has no per-file ignore, and `--git` cannot be combined with an
explicit file list. This wrapper asks the formatter for its own selection with
`--git --include-untracked --list-files`, decodes the escaped path names,
drops the vendored upstream guides, and passes each remaining path as one
argument. Explicit positional arguments install the formatter's unguarded
conflict policy, so in-place runs use the formatter's print mode and replace
each drifting file through `format_markdown_write`, which asks the governing
Git directory immediately before the swap.

The formatter's `--check` exit status is relayed unchanged. A selection,
guard, or formatter failure exits `2`; an empty selection succeeds without
reading standard input.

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
import re
import subprocess
import sys
import typing as typ

from format_markdown_write import ERROR_STATUS as _ERROR_STATUS
from format_markdown_write import TIMEOUT_SECONDS as _TIMEOUT_SECONDS
from format_markdown_write import GuardError, format_in_place, validate_rules


class SelectionError(RuntimeError):
    """The formatter selection could not be resolved."""


#: The characters `mdtablefix` escapes in `--list-files` output.
_LISTED_ESCAPES = {"\\": "\\", "n": "\n", "r": "\r"}


def _decode_listed(line: str) -> str:
    """Decode one `--list-files` line into the path it names.

    `mdtablefix` escapes backslashes, newlines, and carriage returns as `\\\\`,
    `\\n`, and `\\r` so that one printed line is one selected path. Every other
    character is printed as itself.
    """
    return re.sub(
        r"\\([\\nr])",
        lambda match: _LISTED_ESCAPES[match.group(1)],
        line,
    )


def _run_formatter(
    formatter: str,
    arguments: cabc.Sequence[str],
) -> subprocess.CompletedProcess[bytes]:
    """Run one captured formatter command, rejecting I/O failures."""
    try:
        return subprocess.run(
            [formatter, *arguments],
            check=False,
            capture_output=True,
            timeout=_TIMEOUT_SECONDS,
        )
    except subprocess.TimeoutExpired as error:
        message = (
            f"cannot run {formatter}: timed out after {_TIMEOUT_SECONDS:g} seconds"
        )
        raise SelectionError(message) from error
    except OSError as error:
        message = f"cannot run {formatter}: {error}"
        raise SelectionError(message) from error


def _listed(formatter: str) -> list[str]:
    """Return the paths the formatter's own Git selection names."""
    result = _run_formatter(
        formatter,
        ("--git", "--include-untracked", "--list-files"),
    )
    if result.returncode != 0:
        diagnostic = (
            result.stderr.decode("utf-8", "replace").strip()
            or f"exit status {result.returncode}"
        )
        raise SelectionError(diagnostic)
    output = result.stdout.decode("utf-8")
    lines = output.split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    return [_decode_listed(line) for line in lines]


def _selected(formatter: str, vendor: cabc.Iterable[str]) -> list[str]:
    """Return the formatter selection without the vendored paths."""
    skipped = set(vendor)
    return [path for path in _listed(formatter) if path not in skipped]


def _check_paths(
    paths: cabc.Sequence[str],
    formatter: str,
    rules: cabc.Sequence[str],
) -> int:
    """Run the formatter's check over every selected path."""
    try:
        result = subprocess.run(
            [formatter, "--check", *rules, "--", *paths],
            check=False,
            timeout=_TIMEOUT_SECONDS,
        )
    except subprocess.TimeoutExpired:
        print(
            f"format-markdown: {formatter} timed out after "
            f"{_TIMEOUT_SECONDS:g} seconds",
            file=sys.stderr,
        )
        return _ERROR_STATUS
    except OSError as error:
        print(f"format-markdown: cannot run {formatter}: {error}", file=sys.stderr)
        return _ERROR_STATUS
    return result.returncode


def select_and_format(
    rules: cabc.Sequence[str],
    *,
    mode: typ.Literal["check", "in-place"],
    formatter: str,
    vendor: cabc.Sequence[str],
) -> int:
    """Select and format the repository's Markdown.

    Parameters
    ----------
    rules
        The formatter's own flags, collected after `--` on the command line.
    mode
        Report drift and fail on it, or rewrite the drifting files in place.
    formatter
        The formatter executable to run, named on `PATH` or by absolute path.
    vendor
        Selected paths to leave untouched.

    Returns
    -------
    int
        The formatter's check exit status, `0` for a successful in-place run,
        or `2` when selection, the conflict guard, or formatting fails.
    """
    try:
        validate_rules(rules)
    except GuardError as error:
        print(f"format-markdown: {error}", file=sys.stderr)
        return _ERROR_STATUS
    try:
        paths = _selected(formatter, vendor)
    except SelectionError as error:
        print(f"format-markdown: {error}", file=sys.stderr)
        return _ERROR_STATUS
    if not paths:
        return 0
    if mode == "in-place":
        return format_in_place(paths, formatter, rules)
    return _check_paths(paths, formatter, rules)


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
        Report drift and fail on it, or rewrite the drifting files in place.
    formatter
        The formatter executable to run.
    vendor
        Selected paths to leave untouched.

    Returns
    -------
    int
        The formatter's check exit status, `0` for a successful in-place run,
        or `2` when selection, the conflict guard, or formatting fails.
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
