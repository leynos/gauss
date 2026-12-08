"""Shared plumbing for the repository's spelling-exception tests.

The tests load `typos.local.toml`, inspect tracked Markdown, and run the
pinned `typos-config-builder` gate over scratch repositories. Keeping that
plumbing here leaves each test module focused on the exceptions it guards.
"""

from __future__ import annotations

import re
import shutil
import subprocess
import tomllib
from pathlib import Path

import pytest

REPOSITORY_ROOT = Path(__file__).resolve().parents[1]
LOCAL_OVERLAY = REPOSITORY_ROOT / "typos.local.toml"


def accepted_words() -> set[str]:
    """Return the bare words the local overlay accepts outright.

    Examples
    --------
    The committed overlay accepts none, so this returns an empty set.
    """
    document = tomllib.loads(LOCAL_OVERLAY.read_text(encoding="utf-8"))
    return set(document["words"]["accepted"])


def load_overlay_patterns(section: str) -> list[re.Pattern[str]]:
    """Compile the expressions listed under one `[patterns]` key.

    Parameters
    ----------
    section
        The key to read, either ``ignore`` or ``markdown_only``.

    Returns
    -------
    list[re.Pattern[str]]
        The compiled expressions in the order the overlay lists them.

    Examples
    --------
    The `markdown_only` masks are confined to Markdown, never to source.
    """
    document = tomllib.loads(LOCAL_OVERLAY.read_text(encoding="utf-8"))
    return [re.compile(pattern) for pattern in document["patterns"][section]]


def is_covered(
    patterns: list[re.Pattern[str]], line: str, start: int, end: int
) -> bool:
    """Return whether an ignore pattern matches a span containing the term."""
    return any(
        match.start() <= start and end <= match.end()
        for pattern in patterns
        for match in pattern.finditer(line)
    )


def tracked_markdown_files() -> list[Path]:
    """Return tracked Markdown files, which are the files the gate scans."""
    listing = subprocess.run(
        ["git", "ls-files", "-z"],
        cwd=REPOSITORY_ROOT,
        check=True,
        capture_output=True,
    ).stdout.decode()
    return [
        REPOSITORY_ROOT / name for name in listing.split("\0") if name.endswith(".md")
    ]


def run_gate(repository: Path, prose: str) -> subprocess.CompletedProcess[str]:
    """Run the pinned spelling gate over a scratch repository.

    Parameters
    ----------
    repository
        Empty directory that becomes the scratch repository.
    prose
        Markdown text written to `guide.md`.

    Returns
    -------
    subprocess.CompletedProcess[str]
        The finished gate process, with its exit code and captured output.
    """
    uv = shutil.which("uv")
    git = shutil.which("git")
    if uv is None or git is None:
        pytest.skip("uv and git are needed to run the spelling gate")
    makefile = (REPOSITORY_ROOT / "Makefile").read_text(encoding="utf-8")
    version = re.search(
        r"^TYPOS_CONFIG_BUILDER_VERSION\s*\?=\s*(\S+)$", makefile, re.MULTILINE
    )
    assert version is not None, "the builder version is not pinned"
    (repository / "guide.md").write_text(prose + "\n", encoding="utf-8")
    shutil.copy(LOCAL_OVERLAY, repository / "typos.local.toml")
    (repository / ".gitignore").write_text(
        ".typos-oxendict-base.json\n.typos-oxendict-base.toml\n", encoding="utf-8"
    )
    subprocess.run([git, "init", "-q"], cwd=repository, check=True)
    subprocess.run(
        [git, "add", "guide.md", "typos.local.toml", ".gitignore"],
        cwd=repository,
        check=True,
    )
    builder = "git+https://github.com/leynos/typos-config-builder.git@" + version.group(
        1
    )
    return subprocess.run(
        [
            uv,
            "tool",
            "run",
            "--python",
            "3.14",
            "--from",
            builder,
            "typos-config-builder",
            "gate",
            "--repository",
            str(repository),
        ],
        check=False,
        capture_output=True,
        text=True,
        timeout=300,
    )
