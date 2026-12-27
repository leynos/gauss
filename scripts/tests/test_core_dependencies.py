"""Exercise the editor dependency gate against offline Cargo workspaces."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

import pytest
from check_core_dependencies import violations

CHECKER = Path(__file__).resolve().parents[1] / "check_core_dependencies.py"


def package(directory: Path, name: str, edges: str = "") -> None:
    """Create a local library with no registry dependencies."""
    (directory / "src").mkdir(parents=True)
    (directory / "src/lib.rs").write_text("//! Dependency fixture.\n")
    (directory / "Cargo.toml").write_text(
        f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2024"\n{edges}\n'
    )


def check_workspace(root: Path) -> subprocess.CompletedProcess[str]:
    """Run the same entry point as CI with no network or compilation."""
    # Temporary directories otherwise fall back to the host default toolchain.
    shutil.copyfile(
        CHECKER.parents[1] / "rust-toolchain.toml", root / "rust-toolchain.toml"
    )
    env = dict(os.environ, CARGO_NET_OFFLINE="true")
    subprocess.run(
        ["cargo", "generate-lockfile", "--offline"], cwd=root, env=env, check=True
    )
    return subprocess.run(
        [sys.executable, str(CHECKER)],
        cwd=root,
        env=env,
        text=True,
        capture_output=True,
        check=False,
    )


@pytest.mark.parametrize(
    ("section", "adapter"),
    [
        ("dependencies", "gauss"),
        ("build-dependencies", "gauss-svg"),
        ("dependencies", "gpui"),
        ("target.'cfg(windows)'.dependencies", "accesskit_winit"),
        ("dependencies", "rustpython-vm"),
    ],
)
def test_direct_edge(tmp_path: Path, section: str, adapter: str) -> None:
    """A renamed dependency must still be identified by its package name."""
    package(tmp_path / "adapter", adapter)
    package(
        tmp_path,
        "gauss-core",
        f'[{section}]\nalias = {{ path = "adapter", package = "{adapter}" }}',
    )
    result = check_workspace(tmp_path)
    assert result.returncode == 1, result
    assert f"gauss-core -> {adapter}" in result.stderr, result


def test_indirect_optional_edge(tmp_path: Path) -> None:
    """An opt-in bridge still exposes the full path to the offending crate."""
    package(tmp_path / "ui", "gpui")
    package(tmp_path / "bridge", "bridge", '[dependencies]\ngpui = { path = "../ui" }')
    package(
        tmp_path,
        "gauss-core",
        '[dependencies]\nbridge = { path = "bridge", optional = true }',
    )
    result = check_workspace(tmp_path)
    assert result.returncode == 1, result
    assert "gauss-core -> bridge -> gpui" in result.stderr, result


def test_dev_only_edge(tmp_path: Path) -> None:
    """An adapter used exclusively by tests does not enter the shipped graph."""
    package(tmp_path / "ui", "gpui")
    package(tmp_path, "gauss-core", '[dev-dependencies]\ngpui = { path = "ui" }')
    result = check_workspace(tmp_path)
    assert result.returncode == 0, result


@pytest.mark.parametrize(
    "tree",
    ["", "0|other", "0|gauss-core\n2|gpui", "unexpected", "0|gauss-core\n0|gauss-core"],
)
def test_invalid_tree(tree: str) -> None:
    """Missing or malformed graph data cannot establish a passing check."""
    with pytest.raises(ValueError):
        list(violations(tree))
