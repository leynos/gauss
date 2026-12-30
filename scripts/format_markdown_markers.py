"""Git conflict-marker detection for ``format_markdown_write.py``.

`mdtablefix --in-place --git` refuses conflicted Markdown while a merge or
other operation is paused. The wrapper reproduces that refusal, and this
module holds the marker test so the guard and its unit tests share one
definition.

Examples
--------
```python
assert has_conflict_markers("A\n<<<<<<< HEAD\nours\n=======\ntheirs\n>>>>>>> side\n")
```
"""

from __future__ import annotations

#: The shortest run that begins a Git conflict marker line.
_MARKER_RUN = 7
#: The three marker forms one conflicted hunk carries, in Git's order.
_MARKERS = ("<", "=", ">")


def has_conflict_markers(text: str) -> bool:
    """Whether text carries all three conflict marker forms at line starts."""
    lines = text.split("\n")
    return all(
        any(line.startswith(marker * _MARKER_RUN) for line in lines)
        for marker in _MARKERS
    )
