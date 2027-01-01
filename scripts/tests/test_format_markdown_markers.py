"""Direct tests for Git conflict-marker detection in the wrapper.

The paused-operation guard refuses a rewrite only when all three marker forms
begin lines. These tests pin that shape directly so a rule broadened to any
marker, or a lost line-start check, fails without the slower Git fixtures.
"""

from __future__ import annotations

import typing as typ

import pytest
from format_markdown_test_support import load_module

if typ.TYPE_CHECKING:  # pragma: no cover - typing helper
    import types


@pytest.fixture(name="markers_module")
def markers_module_fixture() -> types.ModuleType:
    """Load the conflict-marker module."""
    return load_module("format_markdown_markers")


@pytest.mark.parametrize(
    "text",
    [
        "A\n<<<<<<< HEAD\nours\n=======\ntheirs\n>>>>>>> side\nB\n",
        "top\n<<<<<<< ours\n=======\n>>>>>>> theirs\n",
    ],
)
def test_has_conflict_markers_accepts_complete_marker_set(
    markers_module: types.ModuleType,
    text: str,
) -> None:
    """All three marker forms at line starts identify a conflicted file."""
    assert markers_module.has_conflict_markers(text), (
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
    markers_module: types.ModuleType,
    text: str,
) -> None:
    """Partial, mid-line, or suffix-only marker forms are not conflicts."""
    assert not markers_module.has_conflict_markers(text), (
        "partial or inline marker forms must not be treated as conflicts"
    )
