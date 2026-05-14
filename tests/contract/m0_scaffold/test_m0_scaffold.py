"""M0 repository scaffold acceptance tests.

Traceability:
- Requirement/design anchors: EDUOPS-IMPLEMENTATION-MILESTONES §3 M0,
  SWENG-EDUTECH-MODULE-LAYOUT §1/§7.
- Gate: M0 Repository scaffold and toolchain bootstrap.
"""

from __future__ import annotations

import json
import subprocess
from pathlib import Path


REPO = Path(__file__).resolve().parents[3]


REQUIRED_PATHS = [
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "package.json",
    "package-lock.json",
    "apps/desktop/Cargo.toml",
    "apps/desktop/src/lib.rs",
    "apps/desktop-ui/package.json",
    "apps/desktop-ui/src/main.ts",
    "crates/eduops_domain/Cargo.toml",
    "crates/eduops_domain/src/lib.rs",
    "crates/eduops_api/Cargo.toml",
    "crates/eduops_api/src/lib.rs",
    "crates/eduops_core/Cargo.toml",
    "crates/eduops_core/src/lib.rs",
    "crates/eduops_storage/Cargo.toml",
    "crates/eduops_storage/src/lib.rs",
    "crates/eduops_config/Cargo.toml",
    "crates/eduops_config/src/lib.rs",
    "crates/eduops_credentials/Cargo.toml",
    "crates/eduops_credentials/src/lib.rs",
    "crates/eduops_git/Cargo.toml",
    "crates/eduops_git/src/lib.rs",
    "crates/eduops_export/Cargo.toml",
    "crates/eduops_export/src/lib.rs",
    "crates/eduops_runner/Cargo.toml",
    "crates/eduops_runner/src/lib.rs",
    "crates/eduops_workers/Cargo.toml",
    "crates/eduops_workers/src/lib.rs",
    "crates/eduops_diagnostics/Cargo.toml",
    "crates/eduops_diagnostics/src/lib.rs",
    "crates/eduops_fixture/Cargo.toml",
    "crates/eduops_fixture/src/main.rs",
    "fixtures/slice-a/empty-course.json",
]


RUST_WORKSPACE_MEMBERS = [
    "apps/desktop",
    "crates/eduops_domain",
    "crates/eduops_api",
    "crates/eduops_core",
    "crates/eduops_storage",
    "crates/eduops_config",
    "crates/eduops_credentials",
    "crates/eduops_git",
    "crates/eduops_export",
    "crates/eduops_runner",
    "crates/eduops_workers",
    "crates/eduops_diagnostics",
    "crates/eduops_fixture",
]


def test_m0_required_paths_exist() -> None:
    missing = [path for path in REQUIRED_PATHS if not (REPO / path).exists()]
    assert missing == []


def test_m0_cargo_workspace_members_are_declared() -> None:
    cargo_toml = (REPO / "Cargo.toml").read_text(encoding="utf-8")
    for member in RUST_WORKSPACE_MEMBERS:
        assert f'"{member}"' in cargo_toml


def test_m0_root_package_scripts_define_controlled_commands() -> None:
    package = json.loads((REPO / "package.json").read_text(encoding="utf-8"))
    assert package["packageManager"].startswith("npm@")
    assert package["scripts"]["m0:rust-check"] == "cargo check --workspace"
    assert package["scripts"]["m0:ui-typecheck"] == "npm --prefix apps/desktop-ui run typecheck"
    assert package["scripts"]["m0:ui-build"] == "npm --prefix apps/desktop-ui run build"
    assert package["scripts"]["m0:fixture-check"] == "cargo run -p eduops_fixture -- verify-corpus fixtures/slice-a"


def test_m0_workspace_cargo_check_passes() -> None:
    result = subprocess.run(
        ["cargo", "check", "--workspace"],
        cwd=REPO,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        timeout=120,
    )
    assert result.returncode == 0, result.stdout


def test_m0_fixture_corpus_command_passes() -> None:
    result = subprocess.run(
        ["cargo", "run", "-p", "eduops_fixture", "--", "verify-corpus", "fixtures/slice-a"],
        cwd=REPO,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        timeout=120,
    )
    assert result.returncode == 0, result.stdout
    assert "fixture_corpus_status=ok" in result.stdout


def test_m0_generated_ui_build_output_is_not_staged() -> None:
    result = subprocess.run(
        ["git", "diff", "--cached", "--name-only"],
        cwd=REPO,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        timeout=30,
    )
    assert result.returncode == 0, result.stdout
    staged_paths = result.stdout.splitlines()
    assert not any(path.startswith("apps/desktop-ui/dist/") for path in staged_paths)
