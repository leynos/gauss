"""Post-temporary-write guard tests for in-place Markdown formatting.

The write-boundary check runs once before the temporary file is written and
again immediately before the replacement. These tests force a concurrent
change in the second window, proving the second guard refuses the rewrite,
preserves the target, and discards the temporary file.
"""

from __future__ import annotations

import sys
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


def test_a_merge_created_after_temporary_write_is_refused_before_replacement(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """A paused operation created after the temporary write is still refused."""
    git(tmp_path, "init")
    target = tmp_path / "a.md"
    target.write_text(conflicted(), encoding="utf-8")
    original_write = sys.modules["format_markdown_write"]._write_temporary

    def write_then_pause(path: Path, formatted: bytes, mode: int) -> Path:
        """Write the temporary, then mark the fixture repository paused."""
        temporary = original_write(path, formatted, mode)
        write_merge_head(tmp_path)
        return temporary

    monkeypatch.chdir(tmp_path)
    monkeypatch.setattr(
        sys.modules["format_markdown_write"], "_write_temporary", write_then_pause
    )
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

    assert status == ERROR_STATUS, "the post-temporary guard must fail the run"
    assert "refusing to rewrite a.md" in capsys.readouterr().err, (
        "the post-temporary guard must name the declined file"
    )
    assert target.read_bytes() == conflicted().encode(), (
        "the conflicted target must remain unchanged"
    )
    assert not list(tmp_path.glob(".a.md.*")), (
        "the temporary file must be discarded after the post-write refusal"
    )
    assert ["--wrap", "--", "a.md"] in calls(record), (
        "print mode must run before the post-temporary guard"
    )


def test_a_target_changed_after_temporary_write_is_not_overwritten(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """A save after the temporary write is detected and preserved."""
    git(tmp_path, "init")
    target = tmp_path / "a.md"
    target.write_text("|A|B|\n|---|---|\n|1|2|\n", encoding="utf-8")
    original_write = sys.modules["format_markdown_write"]._write_temporary

    def write_then_save(path: Path, formatted: bytes, mode: int) -> Path:
        """Write the temporary, then simulate a concurrent save to target."""
        temporary = original_write(path, formatted, mode)
        target.write_text("another writer after temp\n", encoding="utf-8")
        return temporary

    monkeypatch.chdir(tmp_path)
    monkeypatch.setattr(
        sys.modules["format_markdown_write"], "_write_temporary", write_then_save
    )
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

    assert status == ERROR_STATUS, "a post-temporary change must fail the run"
    assert "it changed while it was being formatted" in capsys.readouterr().err, (
        "the post-temporary guard must report the concurrent change"
    )
    assert target.read_text(encoding="utf-8") == "another writer after temp\n", (
        "the later save must survive"
    )
    assert not list(tmp_path.glob(".a.md.*")), (
        "the temporary file must be discarded after the change refusal"
    )
