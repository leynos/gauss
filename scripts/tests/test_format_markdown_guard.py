"""Contract tests for Git directory discovery and guard helpers.

These tests pin the Git directory query that the write-boundary guard uses,
including its path decoding and removal of repository-redirection variables.
They exercise `format_markdown_write` helpers directly with real Git
repositories in temporary directories.
"""

from __future__ import annotations

import os
import typing as typ
from pathlib import Path

import pytest
from format_markdown_test_support import (
    ERROR_STATUS,
    clean,
    conflicted,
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


def test_git_redirection_variables_do_not_redirect_the_guard(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """An ambient GIT_DIR must not send the guard to an idle repository."""
    worktree = tmp_path / "worktree"
    idle = tmp_path / "idle"
    worktree.mkdir()
    idle.mkdir()
    git(worktree, "init")
    git(idle, "init")
    target = worktree / "a.md"
    target.write_text(conflicted(), encoding="utf-8")
    write_merge_head(worktree)
    monkeypatch.chdir(worktree)
    monkeypatch.setenv("GIT_DIR", str(idle / ".git"))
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
    assert "refusing to rewrite a.md" in capsys.readouterr().err, (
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
    """A carriage return inside a Git directory path is not stripped."""
    repository = tmp_path / "repo\rname"
    repository.mkdir()
    git(repository, "init")
    monkeypatch.chdir(repository)

    git_dir = write_module.git_directory()

    assert git_dir == repository / ".git", (
        "the reported Git directory must keep every path character"
    )


def test_without_line_terminator_removes_only_git_terminator(
    write_module: types.ModuleType,
) -> None:
    """Git's newline terminator is removed while path carriage returns stay."""
    assert write_module.without_line_terminator("repo\n") == "repo", (
        "a newline terminator is removed"
    )
    assert write_module.without_line_terminator("repo\r\n") == "repo", (
        "a CRLF terminator is removed"
    )
    assert write_module.without_line_terminator("repo\r") == "repo\r", (
        "a bare carriage return belongs to the path"
    )
    assert write_module.without_line_terminator("repo\n\n") == "repo\n", (
        "exactly one terminator is removed"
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
