"""Contract tests for ``scripts/format_markdown.py``.

`make fmt` and `make check-fmt` run the wrapper, which asks `mdtablefix` for its
own ``--git --include-untracked --list-files`` selection, decodes and filters
the vendored paths, and forwards each remaining path as one argument. Explicit
file arguments make `mdtablefix` use its unguarded conflict policy, so the
wrapper must reproduce the paused-operation refusal itself for `--in-place`.

The registered Python formatter stub records each argv and returns scripted
responses, so these tests exercise selection, decoding, forwarding, and the
guard without depending on the formatter's own formatting behaviour.
"""

from __future__ import annotations

import importlib.util
import json
import subprocess
import sys
import typing as typ
from pathlib import Path

import pytest

if typ.TYPE_CHECKING:  # pragma: no cover - typing helper
    import types

#: The wrapper's status for a selection, guard, or formatter failure.
_ERROR_STATUS = 2
#: The stub's status for an unscripted invocation.
_UNEXPECTED_STATUS = 99

_STUB_SOURCE = """#!{python}
import json
import pathlib
import sys

spec = json.loads(pathlib.Path({spec!r}).read_text(encoding="utf-8"))
record = pathlib.Path({record!r})
argv = sys.argv[1:]
with record.open("a", encoding="utf-8") as handle:
    handle.write(json.dumps(argv) + "\\n")
response = spec.get(argv[0] if argv else "", spec.get("*"))
if response is None:
    sys.exit({unexpected})
sys.stdout.write(response.get("stdout", ""))
sys.stderr.write(response.get("stderr", ""))
sys.exit(response["status"])
"""

_CONFLICTED = "A\n<<<<<<< HEAD\nours\n=======\ntheirs\n>>>>>>> side\nB\n"
_CLEAN = "| A | B |\n|---|---|\n| 1 | 2 |\n"


def _response(status: int, *, stdout: str = "", stderr: str = "") -> dict[str, object]:
    """Return one scripted formatter response for a mode."""
    return {"status": status, "stdout": stdout, "stderr": stderr}


def _formatter(
    tmp_path: Path,
    responses: dict[str, dict[str, object]],
) -> tuple[str, Path]:
    """Write a stub formatter that records its argv and returns scripted responses."""
    specification = tmp_path / "formatter.json"
    record = tmp_path / "calls.jsonl"
    specification.write_text(json.dumps(responses), encoding="utf-8")
    executable = tmp_path / "mdtablefix"
    executable.write_text(
        _STUB_SOURCE.format(
            python=sys.executable,
            spec=str(specification),
            record=str(record),
            unexpected=_UNEXPECTED_STATUS,
        ),
        encoding="utf-8",
    )
    executable.chmod(0o755)
    return str(executable), record


def _calls(record: Path) -> list[list[str]]:
    """Return every argv the stub recorded, in order."""
    if not record.exists():
        return []
    return [
        typ.cast("list[str]", json.loads(line))
        for line in record.read_text(encoding="utf-8").splitlines()
    ]


def _git(repository: Path, *arguments: str) -> None:
    """Run one Git command in the repository and fail on a non-zero status."""
    completed = subprocess.run(
        ["git", *arguments],
        capture_output=True,
        text=True,
        check=False,
        cwd=repository,
        timeout=30,
    )
    assert completed.returncode == 0, (
        f"git {' '.join(arguments)} failed in the fixture repository:\n"
        f"{completed.stdout}{completed.stderr}"
    )


def _write_merge_head(repository: Path) -> None:
    """Mark the fixture repository as paused in a merge."""
    (repository / ".git" / "MERGE_HEAD").write_text("0" * 40 + "\n", encoding="utf-8")


@pytest.fixture(name="module")
def module_fixture() -> types.ModuleType:
    """Load the wrapper as ``uv run scripts/format_markdown.py`` would."""
    module_path = Path(__file__).resolve().parents[1] / "format_markdown.py"
    specification = importlib.util.spec_from_file_location(
        "format_markdown", module_path
    )
    if specification is None or specification.loader is None:
        message = "could not load format_markdown module"
        raise RuntimeError(message)
    module = importlib.util.module_from_spec(specification)
    specification.loader.exec_module(module)
    return module


def test_selection_decodes_escaped_paths_and_keeps_spaces(
    module: types.ModuleType,
    tmp_path: Path,
) -> None:
    """Every listed path reaches the formatter as one argument, decoded exactly.

    `mdtablefix` prints ``\\\\``, ``\\n``, and ``\\r`` for the three characters it
    escapes, and a path with spaces has no escaping at all. The vendored guide is
    dropped by exact path match, while ordinary names still reach the formatter
    in the order the formatter listed them.
    """
    listed = (
        "docs/back\\\\slash.md\n"
        "docs/new\\nline.md\n"
        "docs/new guide.md\n"
        "docs/guide.md\n"
        "README.MD\n"
    )
    formatter, record = _formatter(
        tmp_path,
        {
            "--git": _response(0, stdout=listed),
            "*": _response(0),
        },
    )

    status = module.run(
        ["--wrap", "--renumber"],
        mode="check",
        formatter=formatter,
        vendor=["docs/guide.md"],
    )

    assert status == 0, "a clean selection must pass"
    assert _calls(record) == [
        ["--git", "--include-untracked", "--list-files"],
        [
            "--check",
            "--wrap",
            "--renumber",
            "--",
            "docs/back\\slash.md",
            "docs/new\nline.md",
            "docs/new guide.md",
            "README.MD",
        ],
    ], "decoded paths must be forwarded as single arguments in listed order"


def test_a_selection_failure_is_reported_and_fails_the_run(
    module: types.ModuleType,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """A formatter that cannot select files stops the gate with its diagnostic."""
    formatter, record = _formatter(
        tmp_path,
        {"--git": _response(2, stderr="fatal: not a git repository\n")},
    )

    status = module.run([], mode="check", formatter=formatter, vendor=())

    assert status == _ERROR_STATUS, "a failed selection must fail the gate"
    assert "fatal: not a git repository" in capsys.readouterr().err, (
        "the formatter's diagnostic must reach the user"
    )
    assert _calls(record) == [["--git", "--include-untracked", "--list-files"]], (
        "the formatter must not format anything after a failed selection"
    )


def test_an_empty_selection_passes_without_running_the_formatter(
    module: types.ModuleType,
    tmp_path: Path,
) -> None:
    """Nothing to format is success, not a call with no file arguments."""
    formatter, record = _formatter(tmp_path, {"--git": _response(0, stdout="")})

    status = module.run([], mode="check", formatter=formatter, vendor=())

    assert status == 0, "an empty selection must pass"
    assert _calls(record) == [["--git", "--include-untracked", "--list-files"]], (
        "the formatter must not be invoked with zero positional arguments"
    )


def test_the_formatter_exit_status_is_relayed_unchanged(
    module: types.ModuleType,
    tmp_path: Path,
) -> None:
    """Drift reported by the formatter is drift reported by the wrapper."""
    formatter, _record = _formatter(
        tmp_path,
        {
            "--git": _response(0, stdout="a.md\n"),
            "*": _response(1, stdout="a.md +1 -1\n"),
        },
    )

    status = module.run([], mode="check", formatter=formatter, vendor=())

    assert status == 1, "the formatter's drift status must be relayed"


def test_in_place_relays_the_formatter_exit_status(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """An in-place failure status comes from the formatter, not a wrapper default."""
    _git(tmp_path, "init")
    monkeypatch.chdir(tmp_path)
    formatter, _record = _formatter(
        tmp_path,
        {
            "--git": _response(0, stdout="a.md\n"),
            "--in-place": _response(3, stderr="formatter failure\n"),
        },
    )

    status = module.run([], mode="in-place", formatter=formatter, vendor=())

    assert status == 3, "the in-place formatter status must be relayed"


def test_a_drifting_conflicted_file_is_refused_during_a_pause(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """A paused merge must prevent a rewrite of conflicted Markdown."""
    _git(tmp_path, "init")
    conflicted = tmp_path / "a.md"
    conflicted.write_text(_CONFLICTED, encoding="utf-8")
    _write_merge_head(tmp_path)
    monkeypatch.chdir(tmp_path)
    formatter, record = _formatter(
        tmp_path,
        {
            "--git": _response(0, stdout="a.md\n"),
            "--check": _response(1),
            "--in-place": _response(0),
        },
    )

    status = module.run([], mode="in-place", formatter=formatter, vendor=())

    assert status == _ERROR_STATUS, "a guarded rewrite must fail the run"
    assert "refusing to rewrite a.md" in capsys.readouterr().err, (
        "the refusal must name the declined file"
    )
    assert conflicted.read_bytes() == _CONFLICTED.encode(), (
        "the guard must leave the conflicted file bytes unchanged"
    )
    assert ["--in-place", "--", "a.md"] not in _calls(record), (
        "the formatter must not be asked to rewrite the refused file"
    )


def test_a_failed_guard_probe_stops_without_rewriting(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """A guard probe that cannot diagnose drift must fail closed."""
    _git(tmp_path, "init")
    conflicted = tmp_path / "a.md"
    conflicted.write_text(_CONFLICTED, encoding="utf-8")
    _write_merge_head(tmp_path)
    monkeypatch.chdir(tmp_path)
    formatter, record = _formatter(
        tmp_path,
        {
            "--git": _response(0, stdout="a.md\n"),
            "--check": _response(2, stderr="probe failed\n"),
            "--in-place": _response(0),
        },
    )

    status = module.run([], mode="in-place", formatter=formatter, vendor=())

    assert status == _ERROR_STATUS, "a failed guard probe must fail the run"
    assert "probe failed" in capsys.readouterr().err, (
        "the failed probe diagnostic must reach the user"
    )
    assert conflicted.read_bytes() == _CONFLICTED.encode(), (
        "the conflicted file bytes must remain unchanged"
    )
    assert not any(call[0] == "--in-place" for call in _calls(record)), (
        "the formatter must not rewrite after a failed guard probe"
    )


def test_clean_markdown_is_formatted_while_conflicted_markdown_is_refused(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """A paused operation refuses only the conflicted drifting path."""
    _git(tmp_path, "init")
    conflicted = tmp_path / "conflicted.md"
    conflicted.write_text(_CONFLICTED, encoding="utf-8")
    clean = tmp_path / "clean.md"
    clean.write_text(_CLEAN, encoding="utf-8")
    _write_merge_head(tmp_path)
    monkeypatch.chdir(tmp_path)
    formatter, record = _formatter(
        tmp_path,
        {
            "--git": _response(0, stdout="clean.md\nconflicted.md\n"),
            "--check": _response(1),
            "--in-place": _response(0),
        },
    )

    status = module.run([], mode="in-place", formatter=formatter, vendor=())

    assert status == _ERROR_STATUS, "the refused file must fail the run"
    assert "refusing to rewrite conflicted.md" in capsys.readouterr().err, (
        "the refusal must name the conflicted file"
    )
    assert conflicted.read_bytes() == _CONFLICTED.encode(), (
        "the conflicted file must remain byte-for-byte unchanged"
    )
    assert clean.read_text(encoding="utf-8") == _CLEAN, (
        "the clean file should be forwarded to the formatter unchanged by the guard"
    )
    assert ["--in-place", "--", "clean.md"] in _calls(record), (
        "the clean file must still be passed to the formatter"
    )
    assert ["--in-place", "--", "conflicted.md"] not in _calls(record), (
        "the conflicted file must not be passed to in-place formatting"
    )


def test_a_conflicted_file_the_formatter_would_leave_alone_is_not_refused(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A conflicted file the formatter would not rewrite is not refused."""
    _git(tmp_path, "init")
    (tmp_path / "a.md").write_text(_CONFLICTED, encoding="utf-8")
    _write_merge_head(tmp_path)
    monkeypatch.chdir(tmp_path)
    formatter, record = _formatter(
        tmp_path,
        {
            "--git": _response(0, stdout="a.md\n"),
            "--check": _response(0),
            "--in-place": _response(0),
        },
    )

    status = module.run([], mode="in-place", formatter=formatter, vendor=())

    assert status == 0, "a file the formatter would not rewrite is not refused"
    assert _calls(record)[-1] == ["--in-place", "--", "a.md"], (
        "the formatter must still be asked to format the file"
    )


def test_no_paused_operation_means_no_guard_check(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Without a paused merge the conflict markers alone are not refused."""
    _git(tmp_path, "init")
    (tmp_path / "a.md").write_text(_CONFLICTED, encoding="utf-8")
    monkeypatch.chdir(tmp_path)
    formatter, record = _formatter(
        tmp_path,
        {"--git": _response(0, stdout="a.md\n"), "--in-place": _response(0)},
    )

    status = module.run([], mode="in-place", formatter=formatter, vendor=())

    assert status == 0, "conflict markers alone must not fail a rewrite"
    assert not any(call[0] == "--check" for call in _calls(record)), (
        "the drift probe is only needed while an operation is paused"
    )


def test_cli_passes_rules_after_double_dash(
    module: types.ModuleType,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """The command line accepts formatter flags after ``--``."""
    _git(tmp_path, "init")
    _write_merge_head(tmp_path)
    monkeypatch.chdir(tmp_path)
    formatter, record = _formatter(
        tmp_path,
        {
            "--git": _response(0, stdout="a.md\n"),
            "--check": _response(0),
        },
    )

    status = module.main(
        [
            "--mode",
            "check",
            "--formatter",
            formatter,
            "--",
            "--wrap",
            "--renumber",
        ]
    )

    assert status == 0, "the command line should relay a clean check"
    assert _calls(record)[-1] == [
        "--check",
        "--wrap",
        "--renumber",
        "--",
        "a.md",
    ], "flags after -- must be forwarded ahead of the selected paths"
