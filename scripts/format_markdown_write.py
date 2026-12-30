"""Guarded per-file Markdown writes for ``format_markdown.py``.

`mdtablefix --in-place --git` checks the governing Git directory immediately
before replacing each drifting file and refuses to rewrite a file carrying
conflict markers while a merge, rebase, revert, or cherry-pick is paused.
Explicit file arguments install the formatter's unguarded conflict policy, so
this module reproduces that write-boundary guard for the wrapper's selected
paths and preserves the formatter's conditional replacement: a file that
changed after it was read is left alone. A save that lands between the final
check and the swap remains an unavoidable compare-and-swap race in a portable
Python writer, so the final check is repeated immediately before replacement
and the temporary file is discarded if the target changed.

Examples
--------
```python
status = format_in_place(["docs/guide.md"], "mdtablefix", ["--wrap"])
```
"""

from __future__ import annotations

import collections.abc as cabc
import contextlib
import os
import stat
import subprocess
import sys
import tempfile
from pathlib import Path

#: The status the wrapper reports when selection, guard, or formatting fails.
ERROR_STATUS = 2
#: Seconds allowed for a Git or formatter subprocess before it is stopped.
TIMEOUT_SECONDS = 300.0
#: Formatter flags that only adjust Markdown formatting and may be forwarded.
_FORMATTING_RULES = frozenset(
    {
        "--wrap",
        "--renumber",
        "--breaks",
        "--ellipsis",
        "--fences",
        "--footnotes",
        "--code-emphasis",
        "--headings",
    }
)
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
#: The Git variables that redirect an invocation at another repository.
_REDIRECTING = (
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
)


class GuardError(RuntimeError):
    """A formatted file could not be safely selected, checked, or rewritten."""


def validate_rules(rules: cabc.Sequence[str]) -> None:
    """Reject forwarded rules that are not formatting options.

    The formatter is always run over an explicit path in print mode, so a
    forwarded execution or selection option such as `--in-place` could change
    its mode outside this module's write-boundary guard.

    Parameters
    ----------
    rules
        The formatter flags forwarded from the wrapper's command line.

    Raises
    ------
    GuardError
        If any rule is not one of the formatter's formatting flags.

    Examples
    --------
    >>> validate_rules(["--wrap", "--renumber"])
    >>> validate_rules(["--in-place"])
    Traceback (most recent call last):
    ...
    format_markdown_write.GuardError: unsupported formatter rule '--in-place'; only formatting options may be forwarded
    """
    for rule in rules:
        if rule not in _FORMATTING_RULES:
            message = (
                f"unsupported formatter rule {rule!r}; only formatting "
                "options may be forwarded"
            )
            raise GuardError(message)


def git_environment() -> dict[str, str]:
    """Return an environment without variables that redirect Git elsewhere."""
    environment = os.environ.copy()
    for name in _REDIRECTING:
        environment.pop(name, None)
    return environment


def without_line_terminator(reported: str, *, windows: bool = os.name == "nt") -> str:
    """Remove Git's one line terminator while preserving path characters.

    Git terminates its output with `\n` on Unix and `\r\n` on Windows. Only
    Windows removes the carriage return before the newline: on Unix a final
    carriage return belongs to a directory name, such as a bare repository
    whose name ends in `\r`.
    """
    if not reported.endswith("\n"):
        return reported
    reported = reported[:-1]
    if windows and reported.endswith("\r"):
        reported = reported[:-1]
    return reported


def _run_git_probe() -> subprocess.CompletedProcess[bytes]:
    """Run the Git directory query, rejecting timeouts and I/O failures."""
    try:
        return subprocess.run(
            ["git", "rev-parse", "--absolute-git-dir"],
            check=False,
            capture_output=True,
            env=git_environment(),
            timeout=TIMEOUT_SECONDS,
        )
    except subprocess.TimeoutExpired as error:
        message = (
            "git rev-parse --absolute-git-dir timed out after "
            f"{TIMEOUT_SECONDS:g} seconds"
        )
        raise GuardError(message) from error
    except OSError as error:
        message = f"cannot run git: {error}"
        raise GuardError(message) from error


def _git_probe_failure(result: subprocess.CompletedProcess[bytes]) -> GuardError:
    """Return the guard error for a failed Git directory query."""
    diagnostic = result.stderr.decode("utf-8", "replace").strip()
    diagnostic = diagnostic or f"exit status {result.returncode}"
    message = f"git rev-parse --absolute-git-dir: {diagnostic}"
    return GuardError(message)


def git_directory() -> Path:
    """Return the absolute Git directory governing the working tree."""
    result = _run_git_probe()
    if result.returncode != 0:
        raise _git_probe_failure(result)
    reported = without_line_terminator(os.fsdecode(result.stdout))
    if not reported:
        message = "git rev-parse --absolute-git-dir named no directory"
        raise GuardError(message)
    return Path(reported)


def has_conflict_markers(text: str) -> bool:
    """Whether text carries all three conflict marker forms at line starts."""
    lines = text.split("\n")
    return all(
        any(line.startswith(marker * _MARKER_RUN) for line in lines)
        for marker in _MARKERS
    )


def _entry_present(path: Path) -> bool:
    """Whether path exists, reporting failures other than absence."""
    try:
        os.lstat(path)
    except FileNotFoundError:
        return False
    except OSError as error:
        message = f"reading {path}: {error}"
        raise GuardError(message) from error
    return True


def operation_paused(git_dir: Path) -> bool:
    """Whether a merge, rebase, revert, or cherry-pick is paused in git_dir."""
    try:
        metadata = os.lstat(git_dir)
    except OSError as error:
        message = f"reading the Git directory {git_dir}: {error}"
        raise GuardError(message) from error
    if not stat.S_ISDIR(metadata.st_mode):
        message = f"the Git directory {git_dir} is not a directory"
        raise GuardError(message)
    return any(_entry_present(git_dir / name) for name in _IN_PROGRESS)


def _refusal(path: str) -> str:
    """Return the refusal for one file the paused-operation guard declines."""
    return (
        f"refusing to rewrite {path}: it contains conflict markers and a merge, "
        "rebase, revert, or cherry-pick is in progress. Resolve it first."
    )


def _changed_message(path: str) -> str:
    """Return the formatter-compatible diagnostic for a changed target."""
    return (
        f"not rewriting {path}: it changed while it was being formatted, "
        "so the text this run read is no longer there. Run mdtablefix "
        "again to format the file as it is now."
    )


def _formatted(formatter: str, rules: cabc.Sequence[str], path: str) -> bytes:
    """Return the formatter's print-mode output for path, byte for byte."""
    try:
        result = subprocess.run(
            [formatter, *rules, "--", path],
            check=False,
            capture_output=True,
            timeout=TIMEOUT_SECONDS,
        )
    except subprocess.TimeoutExpired as error:
        message = f"{formatter} {path}: timed out after {TIMEOUT_SECONDS:g} seconds"
        raise GuardError(message) from error
    except OSError as error:
        message = f"cannot run {formatter}: {error}"
        raise GuardError(message) from error
    if result.returncode != 0:
        diagnostic = result.stderr.decode("utf-8", "replace").strip()
        diagnostic = diagnostic or f"exit status {result.returncode}"
        raise GuardError(f"{formatter} {path}: {diagnostic}")
    return result.stdout


def _read_bytes(path: str) -> bytes:
    """Read the current bytes of path, naming it in any failure."""
    try:
        return Path(path).read_bytes()
    except OSError as error:
        message = f"reading {path}: {error}"
        raise GuardError(message) from error


def _target_metadata(path: str) -> os.stat_result:
    """Inspect path for replacement, refusing a symbolic link."""
    try:
        metadata = os.lstat(path)
    except OSError as error:
        message = f"reading {path}: {error}"
        raise GuardError(message) from error
    if stat.S_ISLNK(metadata.st_mode):
        message = f"refusing to replace the symlink {path}; rewrite its target instead"
        raise GuardError(message)
    return metadata


def _discard(temporary: Path) -> None:
    """Remove a temporary file, ignoring cleanup failures."""
    with contextlib.suppress(OSError):
        temporary.unlink()


def _write_temporary(path: Path, formatted: bytes, mode: int) -> Path:
    """Write formatted bytes to a temporary beside path with path's mode."""
    parent = path.parent if str(path.parent) else Path(".")
    try:
        descriptor, name = tempfile.mkstemp(prefix=f".{path.name}.", dir=parent)
    except OSError as error:
        message = f"writing {path}: {error}"
        raise GuardError(message) from error
    temporary = Path(name)
    try:
        with os.fdopen(descriptor, "wb") as handle:
            handle.write(formatted)
            handle.flush()
            os.fsync(handle.fileno())
        os.chmod(temporary, stat.S_IMODE(mode))
    except OSError as error:
        _discard(temporary)
        message = f"writing {path}: {error}"
        raise GuardError(message) from error
    return temporary


def _check_before_replace(
    path: str,
    original: bytes,
    text: str,
    git_dir: Path,
) -> None:
    """Refuse a target that changed or became conflicted before replacement."""
    if _read_bytes(path) != original:
        raise GuardError(_changed_message(path))
    if has_conflict_markers(text) and operation_paused(git_dir):
        raise GuardError(_refusal(path))


def _decode_original(path: str, original: bytes) -> str:
    """Decode a target's original bytes, naming path in any failure."""
    try:
        return original.decode("utf-8")
    except UnicodeDecodeError as error:
        message = f"reading {path}: {error}"
        raise GuardError(message) from error


def _swap(temporary: Path, target: Path, path: str) -> None:
    """Replace target with temporary, naming path in any failure."""
    try:
        os.replace(temporary, target)
    except OSError as error:
        message = f"writing {path}: {error}"
        raise GuardError(message) from error


def _replace(
    path: str,
    original: bytes,
    formatted: bytes,
    git_dir: Path,
) -> None:
    """Replace path with formatted bytes under the formatter's guards.

    The target is rechecked immediately before the swap; a save that lands in
    the remaining check-to-swap interval cannot be detected by a portable
    path-based replacement and is the documented residual race. Any failure
    discards the temporary file.
    """
    text = _decode_original(path, original)
    _check_before_replace(path, original, text, git_dir)
    target = Path(path)
    metadata = _target_metadata(path)
    temporary = _write_temporary(target, formatted, metadata.st_mode)
    try:
        _check_before_replace(path, original, text, git_dir)
        _swap(temporary, target, path)
    except BaseException:
        _discard(temporary)
        raise


def _rewrite_file(
    path: str,
    formatter: str,
    rules: cabc.Sequence[str],
    git_dir: Path,
) -> None:
    """Format one path and rewrite it only when its bytes change."""
    original = _read_bytes(path)
    formatted = _formatted(formatter, rules, path)
    if formatted == original:
        return
    _replace(path, original, formatted, git_dir)


def format_in_place(
    paths: cabc.Sequence[str],
    formatter: str,
    rules: cabc.Sequence[str],
) -> int:
    """Format each path in place with the formatter's conflict guard.

    Parameters
    ----------
    paths
        Selected repository-relative paths, processed in argument order.
    formatter
        The formatter executable to run in print mode.
    rules
        The formatter's own flags forwarded before the path.

    Returns
    -------
    int
        ``0`` when every path was formatted, or ``2`` when the Git directory,
        a formatter run, the guard, or a write failed.
    """
    try:
        validate_rules(rules)
        git_dir = git_directory()
    except GuardError as error:
        print(f"format-markdown: {error}", file=sys.stderr)
        return ERROR_STATUS
    errored = False
    for path in paths:
        try:
            _rewrite_file(path, formatter, rules, git_dir)
        except GuardError as error:
            print(error, file=sys.stderr)
            errored = True
    return ERROR_STATUS if errored else 0
