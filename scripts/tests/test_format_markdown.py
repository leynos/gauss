"""Contract tests for selection and check mode in ``format_markdown.py``.

`make fmt` and `make check-fmt` run the wrapper, which asks `mdtablefix` for
its own ``--git --include-untracked --list-files`` selection, decodes and
filters the vendored paths, and forwards each remaining path as one argument.
These tests cover that selection boundary and the check-mode exit relay.
"""

from __future__ import annotations

import typing as typ
from pathlib import Path
from unittest import mock

import pytest
from hypothesis import given, strategies as st
from format_markdown_test_support import (
    ERROR_STATUS,
    calls,
    formatter,
    load_module,
    response,
)

if typ.TYPE_CHECKING:  # pragma: no cover - typing helper
    import types


@pytest.fixture(name="module", scope="module")
def module_fixture() -> types.ModuleType:
    """Load the wrapper as ``uv run scripts/format_markdown.py`` would."""
    return load_module("format_markdown")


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
        "docs/carriage\\rreturn.md\n"
        "docs/guide.md\n"
        "README.MD\n"
    )
    executable, record = formatter(
        tmp_path,
        {
            "--git": response(0, stdout=listed),
            "*": response(0),
        },
    )

    status = module.run(
        ["--wrap", "--renumber"],
        mode="check",
        formatter=executable,
        vendor=["docs/guide.md"],
    )

    assert status == 0, "a clean selection must pass"
    assert calls(record) == [
        ["--git", "--include-untracked", "--list-files"],
        [
            "--check",
            "--wrap",
            "--renumber",
            "--",
            "docs/back\\slash.md",
            "docs/new\nline.md",
            "docs/new guide.md",
            "docs/carriage\rreturn.md",
            "README.MD",
        ],
    ], "decoded paths must be forwarded as single arguments in listed order"


def test_a_selection_failure_is_reported_and_fails_the_run(
    module: types.ModuleType,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """A formatter that cannot select files stops the gate with its diagnostic."""
    executable, record = formatter(
        tmp_path,
        {"--git": response(2, stderr="fatal: not a git repository\n")},
    )

    status = module.run([], mode="check", formatter=executable, vendor=())

    assert status == ERROR_STATUS, "a failed selection must fail the gate"
    assert "fatal: not a git repository" in capsys.readouterr().err, (
        "the formatter's diagnostic must reach the user"
    )
    assert calls(record) == [["--git", "--include-untracked", "--list-files"]], (
        "the formatter must not format anything after a failed selection"
    )


def test_an_empty_selection_passes_without_running_the_formatter(
    module: types.ModuleType,
    tmp_path: Path,
) -> None:
    """Nothing to format is success, not a call with no file arguments."""
    executable, record = formatter(tmp_path, {"--git": response(0, stdout="")})

    status = module.run([], mode="check", formatter=executable, vendor=())

    assert status == 0, "an empty selection must pass"
    assert calls(record) == [["--git", "--include-untracked", "--list-files"]], (
        "the formatter must not be invoked with zero positional arguments"
    )


def test_the_formatter_exit_status_is_relayed_unchanged(
    module: types.ModuleType,
    tmp_path: Path,
) -> None:
    """Drift reported by the formatter is drift reported by the wrapper."""
    executable, _record = formatter(
        tmp_path,
        {
            "--git": response(0, stdout="a.md\n"),
            "*": response(1, stdout="a.md +1 -1\n"),
        },
    )

    status = module.run([], mode="check", formatter=executable, vendor=())

    assert status == 1, "the formatter's drift status must be relayed"


def test_a_missing_formatter_is_reported_during_selection(
    module: types.ModuleType,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """A formatter that cannot start during selection fails with its reason."""
    absent = str(tmp_path / "absent-formatter")
    status = module.run(
        [],
        mode="check",
        formatter=absent,
        vendor=(),
    )

    assert status == ERROR_STATUS, "a missing formatter must fail the gate"
    diagnostic = capsys.readouterr().err
    assert "cannot run" in diagnostic and absent in diagnostic, (
        f"the missing executable {absent} must be named in the diagnostic: {diagnostic!r}"
    )


def test_a_formatter_start_failure_in_check_mode_is_reported(
    module: types.ModuleType,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """A formatter that disappears after selection still fails cleanly."""
    absent = str(tmp_path / "absent-formatter")
    with mock.patch.object(module, "_selected", return_value=["a.md"]):
        status = module.run(
            [],
            mode="check",
            formatter=absent,
            vendor=(),
        )

    assert status == ERROR_STATUS, "a check-step start failure must fail the gate"
    diagnostic = capsys.readouterr().err
    assert "cannot run" in diagnostic and absent in diagnostic, (
        f"the check-step diagnostic must name {absent}: {diagnostic!r}"
    )


def test_cli_passes_rules_after_double_dash(
    module: types.ModuleType,
    tmp_path: Path,
) -> None:
    """The command line accepts formatter flags after ``--``."""
    executable, record = formatter(
        tmp_path,
        {
            "--git": response(0, stdout="a.md\n"),
            "--check": response(0),
        },
    )

    status = module.main(
        [
            "--mode",
            "check",
            "--formatter",
            executable,
            "--",
            "--wrap",
            "--renumber",
        ]
    )

    assert status == 0, "the command line should relay a clean check"
    assert calls(record)[-1] == [
        "--check",
        "--wrap",
        "--renumber",
        "--",
        "a.md",
    ], "flags after -- must be forwarded ahead of the selected paths"


#: Characters the formatter escapes when listing selected paths.
_PATH_ALPHABET = st.characters(
    whitelist_categories=("Ll", "Lu", "Nd", "Po", "Zs"),
    whitelist_characters="\\nr\n\r",
)
_PATH_TEXT = st.text(alphabet=_PATH_ALPHABET, max_size=40)


def _encode_listed(path: str) -> str:
    """Encode a path the way ``mdtablefix --list-files`` prints it."""
    return path.replace("\\", "\\\\").replace("\n", "\\n").replace("\r", "\\r")


@given(path=_PATH_TEXT)
def test_decoder_round_trips_arbitrary_escaped_paths(
    module: types.ModuleType,
    path: str,
) -> None:
    """Every path survives encode-then-decode, including escape-order traps."""
    assert module._decode_listed(_encode_listed(path)) == path, (
        f"listed path {path!r} must round-trip through the decoder"
    )


def test_decoder_preserves_literal_backslash_before_n(
    module: types.ModuleType,
) -> None:
    """A literal backslash followed by n is not mistaken for a newline."""
    assert module._decode_listed(_encode_listed("a\\n")) == "a\\n", (
        "a literal backslash followed by n must survive the escape pair"
    )
