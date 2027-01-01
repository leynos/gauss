"""Paused-operation and marker-shape tests for guarded Markdown writes.

The write-boundary guard covers every Git pause entry and refuses only
complete line-start conflict markers. These cases exercise that boundary
through the wrapper so a missing pause entry or a broadened marker rule
fails with observable rewrite behaviour.
"""

from __future__ import annotations

import dataclasses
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


@dataclasses.dataclass
class _PauseEnvironment:
    """The wrapper, temporary tree, patcher, and capture for one pause case."""

    module: types.ModuleType
    tmp_path: Path
    monkeypatch: pytest.MonkeyPatch
    capsys: pytest.CaptureFixture[str]


@pytest.fixture(name="pause_environment")
def pause_environment_fixture(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> _PauseEnvironment:
    """Bundle the pause test's shared fixtures into one case object."""
    return _PauseEnvironment(module, tmp_path, monkeypatch, capsys)


def _paused_repository(tmp_path: Path, entry: str) -> Path:
    """Create a repository paused on an operation and conflicted Markdown."""
    git(tmp_path, "init")
    (tmp_path / "a.md").write_text(conflicted(), encoding="utf-8")
    (tmp_path / ".git" / entry).write_text("paused\n", encoding="utf-8")
    return tmp_path / "a.md"


@pytest.mark.parametrize(
    "entry",
    ["MERGE_HEAD", "rebase-merge", "rebase-apply", "CHERRY_PICK_HEAD", "REVERT_HEAD"],
)
def test_each_paused_operation_entry_refuses_a_conflicted_rewrite(
    pause_environment: _PauseEnvironment,
    entry: str,
) -> None:
    """Every Git pause entry protects conflicted Markdown from rewrite."""
    tmp_path = pause_environment.tmp_path
    target = _paused_repository(tmp_path, entry)
    pause_environment.monkeypatch.chdir(tmp_path)
    executable, _record = formatter(
        tmp_path,
        {
            "--git": response(0, stdout="a.md\n"),
            "--wrap": response(0, stdout=clean()),
        },
    )

    status = pause_environment.module.run(
        ["--wrap"], mode="in-place", formatter=executable, vendor=()
    )

    assert status == ERROR_STATUS, f"{entry} must fail a guarded rewrite"
    assert "refusing to rewrite a.md" in pause_environment.capsys.readouterr().err, (
        f"{entry} refusal must name the declined file"
    )
    assert target.read_bytes() == conflicted().encode(), (
        f"{entry} must leave the conflicted file unchanged"
    )


@pytest.mark.parametrize(
    "body",
    [
        "A\n<<<<<<< HEAD\nours\n=======\nB\n",
        "A\n<<<<<<< HEAD\nours\nB\n",
        "A\n=======\nours\n>>>>>>> side\nB\n",
        "A <<<<<<< HEAD\n=======\n>>>>>>> side\nB\n",
        "Heading\n=======\n>>>>>>> side\n",
    ],
)
def test_partial_or_inline_markers_are_not_granted_a_pause_refusal(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    body: str,
) -> None:
    """Only complete line-start conflict markers activate the pause guard."""
    git(tmp_path, "init")
    target = tmp_path / "a.md"
    target.write_text(body, encoding="utf-8")
    write_merge_head(tmp_path)
    monkeypatch.chdir(tmp_path)
    executable, _record = formatter(
        tmp_path,
        {
            "--git": response(0, stdout="a.md\n"),
            "--wrap": response(0, stdout=clean()),
        },
    )

    status = module.run(["--wrap"], mode="in-place", formatter=executable, vendor=())

    assert status == 0, "partial markers must not activate the conflict guard"
    assert target.read_text(encoding="utf-8") == clean(), (
        "a non-conflicted target must be formatted during a pause"
    )
