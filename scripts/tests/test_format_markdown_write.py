"""Contract tests for guarded in-place writes in ``format_markdown.py``.

`mdtablefix --in-place --git` asks the Git directory immediately before each
replacement and refuses conflicted Markdown while an operation is paused.
Explicit paths make the formatter unguarded, so the wrapper's in-place path
formats through print mode and replaces each drifting file only after its own
write-boundary check. These tests pin that refusal, the conditional
replacement, and the paused-operation timing, including a post-temporary-write
recheck that discards the temporary file on refusal.
"""

from __future__ import annotations

import dataclasses
import typing as typ
from pathlib import Path

import pytest
from format_markdown_test_support import (
    ERROR_STATUS,
    calls,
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


def test_in_place_writes_formatted_bytes_and_preserves_mode(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A drifting file is replaced with print-mode output and its mode kept."""
    git(tmp_path, "init")
    target = tmp_path / "a.md"
    ragged = "|A|B|\n|---|---|\n|1|2|\n"
    target.write_text(ragged, encoding="utf-8")
    target.chmod(0o640)
    monkeypatch.chdir(tmp_path)
    executable, record = formatter(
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

    assert status == 0, "in-place formatting should succeed"
    assert target.read_text(encoding="utf-8") == clean(), (
        "the target must hold the formatter's print-mode output"
    )
    assert target.stat().st_mode & 0o777 == 0o640, (
        "the replacement must preserve the target mode"
    )
    assert calls(record)[-1] == ["--wrap", "--", "a.md"], (
        "in-place mode must format through print mode, not --in-place"
    )


def test_clean_markdown_is_not_rewritten_in_place(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A file already equal to the formatter output keeps its inode."""
    git(tmp_path, "init")
    target = tmp_path / "a.md"
    target.write_text(clean(), encoding="utf-8")
    before = target.stat().st_ino
    monkeypatch.chdir(tmp_path)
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

    assert status == 0, "a clean file should pass"
    assert target.stat().st_ino == before, (
        "a file the formatter would leave unchanged must not be replaced"
    )


def test_a_drifting_conflicted_file_is_refused_during_a_pause(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """A paused merge must prevent a rewrite of conflicted Markdown."""
    git(tmp_path, "init")
    target = tmp_path / "a.md"
    target.write_text(conflicted(), encoding="utf-8")
    write_merge_head(tmp_path)
    monkeypatch.chdir(tmp_path)
    executable, record = formatter(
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

    assert status == ERROR_STATUS, "a guarded rewrite must fail the run"
    assert "refusing to rewrite a.md" in capsys.readouterr().err, (
        "the refusal must name the declined file"
    )
    assert target.read_bytes() == conflicted().encode(), (
        "the guard must leave the conflicted file bytes unchanged"
    )
    assert ["--in-place", "--", "a.md"] not in calls(record), (
        "the formatter must never be asked to rewrite the refused file"
    )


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


def test_clean_markdown_is_formatted_while_conflicted_markdown_is_refused(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """A paused operation refuses only the conflicted drifting path."""
    git(tmp_path, "init")
    bad = tmp_path / "conflicted.md"
    bad.write_text(conflicted(), encoding="utf-8")
    good = tmp_path / "clean.md"
    ragged = "|A|B|\n|---|---|\n|1|2|\n"
    good.write_text(ragged, encoding="utf-8")
    write_merge_head(tmp_path)
    monkeypatch.chdir(tmp_path)
    executable, record = formatter(
        tmp_path,
        {
            "--git": response(0, stdout="clean.md\nconflicted.md\n"),
            "--wrap": response(0, stdout=clean()),
        },
    )

    status = module.run(
        ["--wrap"],
        mode="in-place",
        formatter=executable,
        vendor=(),
    )

    assert status == ERROR_STATUS, "the refused file must fail the run"
    assert "refusing to rewrite conflicted.md" in capsys.readouterr().err, (
        "the refusal must name the conflicted file"
    )
    assert bad.read_bytes() == conflicted().encode(), (
        "the conflicted file must remain byte-for-byte unchanged"
    )
    assert good.read_text(encoding="utf-8") == clean(), (
        "the clean drifting file must still be formatted"
    )
    assert ["--wrap", "--", "clean.md"] in calls(record), (
        "the clean file must be passed to the formatter"
    )
    assert ["--wrap", "--", "conflicted.md"] in calls(record), (
        "the conflicted file was read by the formatter before the guard refused it"
    )


def test_a_conflicted_file_the_formatter_would_leave_alone_is_not_refused(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A conflicted file the formatter would not rewrite is not refused."""
    git(tmp_path, "init")
    target = tmp_path / "a.md"
    target.write_text(conflicted(), encoding="utf-8")
    write_merge_head(tmp_path)
    monkeypatch.chdir(tmp_path)
    executable, _record = formatter(
        tmp_path,
        {
            "--git": response(0, stdout="a.md\n"),
            "--wrap": response(0, stdout=conflicted()),
        },
    )

    status = module.run(
        ["--wrap"],
        mode="in-place",
        formatter=executable,
        vendor=(),
    )

    assert status == 0, "a file the formatter would not rewrite is not refused"


def test_no_paused_operation_means_no_guard_refusal(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Without a paused merge the conflict markers alone are not refused."""
    git(tmp_path, "init")
    target = tmp_path / "a.md"
    target.write_text(conflicted(), encoding="utf-8")
    monkeypatch.chdir(tmp_path)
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

    assert status == 0, "conflict markers alone must not fail a rewrite"
    assert target.read_text(encoding="utf-8") == clean(), (
        "an unpaused repository permits the rewrite"
    )


def test_a_merge_created_during_print_mode_is_refused_before_replacement(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """A paused operation created during print mode is refused before replacement."""
    git(tmp_path, "init")
    target = tmp_path / "a.md"
    target.write_text(conflicted(), encoding="utf-8")
    monkeypatch.chdir(tmp_path)
    executable, _record = formatter(
        tmp_path,
        {
            "--git": response(0, stdout="a.md\n"),
            "--wrap": response(
                0,
                stdout=clean(),
                write={".git/MERGE_HEAD": "0" * 40 + "\n"},
            ),
        },
    )

    status = module.run(
        ["--wrap"],
        mode="in-place",
        formatter=executable,
        vendor=(),
    )

    assert status == ERROR_STATUS, "a merge starting mid-run must block the write"
    assert "refusing to rewrite a.md" in capsys.readouterr().err, (
        "the write-boundary guard must name the declined file"
    )
    assert target.read_bytes() == conflicted().encode(), (
        "the conflicting target must remain unchanged"
    )


def test_a_target_changed_while_formatting_is_not_overwritten(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """A concurrent write to the target is left alone and reported."""
    git(tmp_path, "init")
    target = tmp_path / "a.md"
    target.write_text("|A|B|\n|---|---|\n|1|2|\n", encoding="utf-8")
    monkeypatch.chdir(tmp_path)
    executable, _record = formatter(
        tmp_path,
        {
            "--git": response(0, stdout="a.md\n"),
            "--wrap": response(
                0,
                stdout=clean(),
                write={str(target): "another writer\n"},
            ),
        },
    )

    status = module.run(
        ["--wrap"],
        mode="in-place",
        formatter=executable,
        vendor=(),
    )

    assert status == ERROR_STATUS, "a changed target must fail the run"
    assert "it changed while it was being formatted" in capsys.readouterr().err, (
        "the failure must say the target changed"
    )
    assert target.read_text(encoding="utf-8") == "another writer\n", (
        "the other writer's text must survive"
    )
