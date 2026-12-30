"""Shared fixtures for the Markdown formatter wrapper tests.

The tests run the wrapper against a scripted formatter executable that records
every argv and returns scripted responses, so selection, decoding, conflict
guarding, and replacement are exercised without depending on the real
formatter's behaviour. Keeping the stub and Git fixture plumbing here leaves
each test module focused on one boundary.
"""

from __future__ import annotations

import importlib.util
import json
import os
import subprocess
import sys
import typing as typ
from pathlib import Path

if typ.TYPE_CHECKING:  # pragma: no cover - typing helper
    import types

#: The wrapper's status for a selection, guard, or formatter failure.
ERROR_STATUS = 2
#: The stub's status for an unscripted invocation.
_UNEXPECTED_STATUS = 99
#: Repository root, so tests can locate the scripts directory.
REPOSITORY_ROOT = Path(__file__).resolve().parents[1]
#: Directory holding the wrapper modules.
SCRIPTS_DIRECTORY = REPOSITORY_ROOT / "scripts"
#: Git variables that would redirect a fixture repository at another tree.
_REDIRECTING = (
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
)

_CONFLICTED = "A\n<<<<<<< HEAD\nours\n=======\ntheirs\n>>>>>>> side\nB\n"
_CLEAN = "| A   | B   |\n| --- | --- |\n| 1   | 2   |\n"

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
sleep = response.get("sleep")
if sleep:
    import time
    time.sleep(sleep)
for name, text in response.get("write", {{}}).items():
    path = pathlib.Path(name)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(text.encode("utf-8"))
sys.stdout.buffer.write(response.get("stdout", "").encode("utf-8"))
sys.stderr.write(response.get("stderr", ""))
sys.exit(response["status"])
"""


def response(
    status: int,
    *,
    stdout: str = "",
    stderr: str = "",
    write: typ.Mapping[str, str] | None = None,
) -> dict[str, object]:
    """Return one scripted formatter response for a mode.

    Parameters
    ----------
    status
        Exit status the stub returns.
    stdout
        Text the stub writes to standard output, unchanged.
    stderr
        Text the stub writes to standard error, unchanged.
    write
        Mapping of paths to text the stub writes while running, creating
        missing parent directories first.
    """
    return {
        "status": status,
        "stdout": stdout,
        "stderr": stderr,
        "write": dict(write or {}),
    }


def delayed(
    scripted: dict[str, object],
    seconds: float,
) -> dict[str, object]:
    """Return a scripted response that stalls for seconds before answering.

    Parameters
    ----------
    scripted
        A response mapping produced by :func:`response`.
    seconds
        Seconds the stub sleeps before writing its scripted result.

    Returns
    -------
    dict[str, object]
        A copy of ``scripted`` carrying the ``sleep`` delay.

    Examples
    --------
    ```python
    stalling = delayed(response(0, stdout="a.md\\n"), 5)
    assert stalling["sleep"] == 5
    ```
    """
    return {**scripted, "sleep": seconds}


def formatter(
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


def calls(record: Path) -> list[list[str]]:
    """Return every argv the stub recorded, in order."""
    if not record.exists():
        return []
    return [
        typ.cast("list[str]", json.loads(line))
        for line in record.read_text(encoding="utf-8").splitlines()
    ]


def git(repository: Path, *arguments: str) -> None:
    """Run one Git command in the repository and fail on a non-zero status."""
    environment = {
        **os.environ,
        "GIT_CONFIG_NOSYSTEM": "1",
        "GIT_CONFIG_GLOBAL": "/dev/null",
    }
    for name in _REDIRECTING:
        environment.pop(name, None)
    completed = subprocess.run(
        ["git", *arguments],
        capture_output=True,
        text=True,
        check=False,
        cwd=repository,
        timeout=30,
        env=environment,
    )
    assert completed.returncode == 0, (
        f"git {' '.join(arguments)} failed in the fixture repository:\n"
        f"{completed.stdout}{completed.stderr}"
    )


def write_merge_head(repository: Path) -> None:
    """Mark the fixture repository as paused in a merge."""
    (repository / ".git" / "MERGE_HEAD").write_text("0" * 40 + "\n", encoding="utf-8")


def load_module(name: str) -> types.ModuleType:
    """Load one wrapper module from the scripts directory."""
    module_path = SCRIPTS_DIRECTORY / f"{name}.py"
    specification = importlib.util.spec_from_file_location(name, module_path)
    if specification is None or specification.loader is None:
        message = f"could not load {name} module"
        raise RuntimeError(message)
    if str(SCRIPTS_DIRECTORY) not in sys.path:
        sys.path.insert(0, str(SCRIPTS_DIRECTORY))
    module = importlib.util.module_from_spec(specification)
    specification.loader.exec_module(module)
    return module


def conflicted() -> str:
    """Return a conflicted Markdown fixture carrying all three marker forms."""
    return _CONFLICTED


def clean() -> str:
    """Return an already formatted Markdown fixture."""
    return _CLEAN
