"""Contract tests for Git directory discovery and guard helpers.

These tests pin the Git directory query that the write-boundary guard uses,
including its path decoding and removal of repository-redirection variables.
They exercise `format_markdown_write` helpers directly with real Git
repositories in temporary directories.
"""

from __future__ import annotations

import dataclasses
import os
import sys
import typing as typ
from pathlib import Path

import pytest
from format_markdown_test_support import (
    ERROR_STATUS,
    calls,
    clean,
    conflicted,
    delayed,
    formatter,
    git,
    load_module,
    response,
    write_merge_head,
)

if typ.TYPE_CHECKING:  # pragma: no cover - typing helper
    import types


@pytest.fixture(name="module")
def module_fixture() -> types.ModuleType:
    """Load the wrapper as ``uv run scripts/format_markdown.py`` would."""
    return load_module("format_markdown")


@pytest.fixture(name="write_module")
def write_module_fixture() -> types.ModuleType:
    """Load the guarded write module."""
    return load_module("format_markdown_write")


@pytest.mark.parametrize(
    "variable",
    ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR"],
)
def test_git_environment_drops_redirection_variable(
    write_module: types.ModuleType,
    monkeypatch: pytest.MonkeyPatch,
    variable: str,
) -> None:
    """Every repository-redirection variable is removed from Git probes."""
    monkeypatch.setenv(variable, "/tmp/elsewhere/.git")
    assert variable not in write_module.git_environment(), (
        f"{variable} must not reach a Git subprocess"
    )


@dataclasses.dataclass
class _GuardEnvironment:
    """The wrapper, temporary tree, patcher, and capture for one guard case."""

    module: types.ModuleType
    tmp_path: Path
    monkeypatch: pytest.MonkeyPatch
    capsys: pytest.CaptureFixture[str]


@pytest.fixture(name="guard_environment")
def guard_environment_fixture(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> _GuardEnvironment:
    """Bundle the guard test's shared fixtures into one case object."""
    return _GuardEnvironment(module, tmp_path, monkeypatch, capsys)


def _paused_worktree(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> tuple[Path, Path]:
    """Create and enter a paused worktree beside an idle repository."""
    worktree = tmp_path / "worktree"
    idle = tmp_path / "idle"
    worktree.mkdir()
    idle.mkdir()
    git(worktree, "init")
    git(idle, "init")
    (worktree / "a.md").write_text(conflicted(), encoding="utf-8")
    write_merge_head(worktree)
    monkeypatch.chdir(worktree)
    return worktree, idle


@pytest.mark.parametrize(
    "variable",
    ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR"],
)
def test_git_redirection_variables_do_not_redirect_the_guard(
    guard_environment: _GuardEnvironment,
    variable: str,
) -> None:
    """An ambient Git redirection variable must not hide a paused worktree."""
    module = guard_environment.module
    tmp_path = guard_environment.tmp_path
    worktree, idle = _paused_worktree(tmp_path, guard_environment.monkeypatch)
    target = worktree / "a.md"
    guard_environment.monkeypatch.setenv(variable, str(idle / ".git"))
    executable, _record = formatter(
        tmp_path,
        {
            "--git": response(0, stdout="a.md\n"),
            "--wrap": response(0, stdout=clean()),
        },
    )

    status = module.run(
        ["--wrap"],
        mode="in-place",
        formatter=executable,
        vendor=(),
    )

    assert status == ERROR_STATUS, "the paused worktree must still be guarded"
    assert "refusing to rewrite a.md" in guard_environment.capsys.readouterr().err, (
        "the guard must inspect the worktree's repository"
    )
    assert target.read_bytes() == conflicted().encode(), (
        "the conflicted file must remain unchanged"
    )


def test_git_directory_keeps_a_trailing_carriage_return(
    write_module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A carriage return in the Git directory's own name is not stripped."""
    repository = tmp_path / "bare\x0d"
    repository.mkdir()
    git(repository, "init", "--bare")
    monkeypatch.chdir(repository)

    git_dir = write_module.git_directory()

    assert str(git_dir) == str(repository), (
        "the reported Git directory must keep every path character, including "
        "a trailing carriage return"
    )


def test_without_line_terminator_removes_only_git_terminator(
    write_module: types.ModuleType,
) -> None:
    """Git's terminator is removed while path carriage returns stay."""
    assert write_module.without_line_terminator("repo\n") == "repo", (
        "a newline terminator is removed"
    )
    assert (
        write_module.without_line_terminator("repo\r\n", windows=False) == "repo\r"
    ), "a Unix bare newline leaves a trailing carriage return in the path"
    assert write_module.without_line_terminator("repo\r\n", windows=True) == "repo", (
        "a Windows CRLF terminator is removed"
    )
    assert write_module.without_line_terminator("repo\r") == "repo\r", (
        "a bare carriage return belongs to the path"
    )
    assert write_module.without_line_terminator("repo\n\n") == "repo\n", (
        "exactly one terminator is removed"
    )


@pytest.mark.parametrize("mode", ["check", "in-place"])
def test_non_formatting_rules_are_rejected_before_the_formatter_runs(
    module: types.ModuleType,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
    mode: str,
) -> None:
    """Execution-mode options cannot reach the formatter through the wrapper."""
    executable, record = formatter(tmp_path, {"*": response(0)})

    status = module.run(
        ["--in-place"],
        mode=typ.cast('typ.Literal["check", "in-place"]', mode),
        formatter=executable,
        vendor=(),
    )

    assert status == ERROR_STATUS, "an execution-mode rule must fail the gate"
    assert "unsupported formatter rule '--in-place'" in capsys.readouterr().err, (
        "the refusal must name the unsupported rule"
    )
    assert calls(record) == [], (
        "the formatter must not run before the rules are validated"
    )


def test_a_stalled_selection_formatter_times_out(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """A formatter that stops responding during selection fails with a reason."""
    executable, _record = formatter(
        tmp_path,
        {"--git": delayed(response(0, stdout="a.md\n"), 5)},
    )
    monkeypatch.setattr(module, "_TIMEOUT_SECONDS", 0.2)

    status = module.run([], mode="check", formatter=executable, vendor=())

    assert status == ERROR_STATUS, "a stalled selection must fail the gate"
    diagnostic = capsys.readouterr().err
    assert "timed out" in diagnostic and "0.2" in diagnostic, (
        f"the timeout diagnostic must name the deadline: {diagnostic!r}"
    )


def test_a_stalled_git_probe_times_out(
    write_module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A Git directory query that stops responding is reported as a guard error."""
    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    stalled = bin_dir / "git"
    stalled.write_text("#!/bin/sh\nexec sleep 5\n", encoding="utf-8")
    stalled.chmod(0o755)
    monkeypatch.setenv(
        "PATH",
        f"{bin_dir}{os.pathsep}{os.environ.get('PATH', '')}",
    )
    monkeypatch.setattr(write_module, "TIMEOUT_SECONDS", 0.2)

    with pytest.raises(write_module.GuardError) as caught:
        write_module.git_directory()

    assert "timed out" in str(caught.value), (
        f"the guard error must say the Git probe timed out: {caught.value!r}"
    )


def test_a_stalled_in_place_formatter_times_out(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """A formatter that stops responding during a write fails the run."""
    git(tmp_path, "init")
    target = tmp_path / "a.md"
    target.write_text("|A|B|\n|---|---|\n|1|2|\n", encoding="utf-8")
    monkeypatch.chdir(tmp_path)
    executable, record = formatter(
        tmp_path,
        {
            "--git": response(0, stdout="a.md\n"),
            "--wrap": delayed(response(0, stdout=clean()), 5),
        },
    )
    monkeypatch.setattr(sys.modules["format_markdown_write"], "TIMEOUT_SECONDS", 0.2)
    monkeypatch.setattr(module, "_TIMEOUT_SECONDS", 0.2)

    status = module.run(["--wrap"], mode="in-place", formatter=executable, vendor=())

    assert status == ERROR_STATUS, "a stalled in-place formatter must fail the run"
    diagnostic = capsys.readouterr().err
    assert f"{executable} a.md: timed out" in diagnostic, (
        f"the path-specific formatter timeout must be reported: {diagnostic!r}"
    )
    assert ["--wrap", "--", "a.md"] in calls(record), (
        "the print-mode invocation must have started before timing out"
    )
    assert target.read_text(encoding="utf-8") == "|A|B|\n|---|---|\n|1|2|\n", (
        "a stalled formatter must leave the target bytes unchanged"
    )


def test_a_symlink_target_is_refused_for_in_place(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """The replacement refuses a symbolic link at the selected path."""
    git(tmp_path, "init")
    real = tmp_path / "real.md"
    real.write_text("|A|B|\n|---|---|\n|1|2|\n", encoding="utf-8")
    link = tmp_path / "link.md"
    os.symlink(real, link)
    monkeypatch.chdir(tmp_path)
    executable, _record = formatter(
        tmp_path,
        {
            "--git": response(0, stdout="link.md\n"),
            "--wrap": response(0, stdout=clean()),
        },
    )

    status = module.run(
        ["--wrap"],
        mode="in-place",
        formatter=executable,
        vendor=(),
    )

    assert status == ERROR_STATUS, "a symlink target must be refused"
    assert "refusing to replace the symlink" in capsys.readouterr().err, (
        "the refusal must name the symlink"
    )
    assert link.is_symlink(), "the link must remain a symbolic link"


@pytest.mark.parametrize(
    "text",
    [
        "A\n<<<<<<< HEAD\nours\n=======\ntheirs\n>>>>>>> side\nB\n",
        "top\n<<<<<<< ours\n=======\n>>>>>>> theirs\n",
    ],
)
def test_has_conflict_markers_accepts_complete_marker_set(
    write_module: types.ModuleType,
    text: str,
) -> None:
    """All three marker forms at line starts identify a conflicted file."""
    assert write_module.has_conflict_markers(text), (
        "a complete conflict marker set must be detected"
    )


@pytest.mark.parametrize(
    "text",
    [
        "A\n<<<<<<< HEAD\n=======\nB\n",
        "A\n<<<<<<< HEAD\n>>>>>>> side\nB\n",
        "A\n=======\n>>>>>>> side\nB\n",
        "A <<<<<<< HEAD\n=======\n>>>>>>> side\nB\n",
    ],
)
def test_has_conflict_markers_rejects_partial_or_inline_markers(
    write_module: types.ModuleType,
    text: str,
) -> None:
    """Partial, mid-line, or suffix-only marker forms are not conflicts."""
    assert not write_module.has_conflict_markers(text), (
        "partial or inline marker forms must not be treated as conflicts"
    )
