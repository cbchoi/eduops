"""M1 SLICE-A fixture runner acceptance tests.

Traceability:
- TC-SLICE-A-001
- GATE-SLICE-A-LOCAL-SKELETON
- SWENG-EDUTECH-SLICE-A-TEST-CARDS
"""

from __future__ import annotations

import json
import shutil
import subprocess
from pathlib import Path


REPO = Path(__file__).resolve().parents[3]
EVIDENCE_DIR = REPO / "build" / "evidence" / "slice-a" / "pytest-local-skeleton"


def test_m1_t5_slice_a_runner_writes_local_only_evidence_package() -> None:
    if EVIDENCE_DIR.exists():
        shutil.rmtree(EVIDENCE_DIR)

    result = subprocess.run(
        [
            "cargo",
            "run",
            "-p",
            "eduops_fixture",
            "--",
            "run",
            "slice-a",
            "--mode",
            "local",
            "--fixture",
            "fixtures/slice-a",
            "--out",
            str(EVIDENCE_DIR),
        ],
        cwd=REPO,
        text=True,
        capture_output=True,
        check=False,
    )

    assert result.returncode == 0, result.stderr + result.stdout
    assert "slice_a_status=ok" in result.stdout

    summary = json.loads((EVIDENCE_DIR / "run-summary.json").read_text())
    assert summary["gate"] == "GATE-SLICE-A-LOCAL-SKELETON"
    assert summary["live_external_action"] is False
    assert summary["external_call_made"] is False
    assert summary["github_mutation_made"] is False
    assert summary["course_id"] == "course_eduops-m0_2026-spring"
    assert summary["artifacts"] == [
        "run-summary.json",
        "command-log.txt",
        "course.json",
        "audit.jsonl",
        "git-status.txt",
        "manifest.sha256",
    ]

    assert (EVIDENCE_DIR / "command-log.txt").exists()
    assert (EVIDENCE_DIR / "course.json").exists()
    assert "audit_" in (EVIDENCE_DIR / "audit.jsonl").read_text()
    assert "remote.origin.url=<none>" in (EVIDENCE_DIR / "git-status.txt").read_text()
    manifest = (EVIDENCE_DIR / "manifest.sha256").read_text()
    assert "run-summary.json" in manifest
    assert "course.json" in manifest

    shutil.rmtree(EVIDENCE_DIR)
