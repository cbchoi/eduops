"""M1A UI shell static build acceptance tests.

Traceability:
- EDUOPS-UI-SHELL-DEMO-TEST-CARDS TC-UI-SHELL-001
- SWENG-EDUTECH-PROCESS-IPC
- RALPH-EDUOPS-20260514 M1A-T2
"""

from __future__ import annotations

import subprocess
from pathlib import Path


REPO = Path(__file__).resolve().parents[3]
DIST_INDEX = REPO / "apps" / "desktop-ui" / "dist" / "index.html"


def test_m1a_ui_shell_static_build_renders_controlled_local_status() -> None:
    result = subprocess.run(
        ["npm", "--prefix", "apps/desktop-ui", "run", "build"],
        cwd=REPO,
        text=True,
        capture_output=True,
        check=False,
    )

    assert result.returncode == 0, result.stdout + result.stderr
    html = DIST_INDEX.read_text(encoding="utf-8")

    assert "EduOps Desktop" in html
    assert "tauri2-webview2-shell" in html
    assert "adapter_modes=fake,local" in html
    assert "live_external_action=false" in html
    assert "direct_ui_filesystem_access=false" in html
    assert "direct_ui_git_access=false" in html
    assert "network_request_enabled=false" in html
    assert "Create local course" in html
