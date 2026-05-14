#!/usr/bin/env python3
"""Collect M1A desktop UI shell gate evidence.

This script is user-executed on the desktop capture host. It automates the
parts that do not require human observation: repository/toolchain metadata,
validation commands, platform runtime records, static UI build, run-summary
creation, and evidence manifest generation.

It does not fabricate the non-delegable human evidence. A real screenshot or
screen recording from a visible Windows or Linux desktop session must be
provided with --capture-file before the gate can be marked candidate-for-review.
"""

from __future__ import annotations

import argparse
import datetime as _dt
import hashlib
import json
import os
import platform
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Any
from urllib.parse import urlsplit, urlunsplit


REPO_ROOT = Path(__file__).resolve().parents[1]
DEFAULT_RELATIVE_EVIDENCE = Path("build/evidence/ui-shell-slice-a")


def now_stamp() -> str:
    return _dt.datetime.now().strftime("%Y%m%d-%H%M%S")


def run_command(command: list[str], log_path: Path, *, required: bool = True) -> dict[str, Any]:
    log_path.parent.mkdir(parents=True, exist_ok=True)
    try:
        proc = subprocess.run(
            command,
            cwd=REPO_ROOT,
            text=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            check=False,
        )
        log_path.write_text(proc.stdout, encoding="utf-8", errors="replace")
        return {
            "command": command,
            "log": str(log_path.relative_to(REPO_ROOT)),
            "exit_code": proc.returncode,
            "required": required,
            "passed": proc.returncode == 0 if required else True,
        }
    except FileNotFoundError as exc:
        log_path.write_text(str(exc), encoding="utf-8")
        return {
            "command": command,
            "log": str(log_path.relative_to(REPO_ROOT)),
            "exit_code": 127,
            "required": required,
            "passed": not required,
            "error": str(exc),
        }


def command_text(command: list[str]) -> str:
    try:
        proc = subprocess.run(
            command,
            cwd=REPO_ROOT,
            text=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            check=False,
        )
        return proc.stdout.strip()
    except FileNotFoundError as exc:
        return f"missing command: {exc}"


def redact_remote_url(remote_url: str) -> str:
    if not remote_url:
        return "<none>"
    if remote_url.startswith(("http://", "https://")):
        parts = urlsplit(remote_url)
        host = parts.hostname or ""
        if parts.port:
            host = f"{host}:{parts.port}"
        return urlunsplit((parts.scheme, host, parts.path, "", ""))
    if "@" in remote_url:
        return remote_url.split("@", 1)[-1]
    return remote_url


def detect_platform(explicit: str | None) -> str:
    detected = detected_host_platform()
    return explicit or detected


def detected_host_platform() -> str:
    system = platform.system().lower()
    if system.startswith("windows"):
        return "windows"
    if system.startswith("linux"):
        return "linux"
    return system or "unknown"


def valid_runtime_text(value: str) -> bool:
    stripped = value.strip()
    if not stripped:
        return False
    lowered = stripped.lower()
    placeholder_markers = ("<", ">", "placeholder", "todo", "unknown", "runtime details", "webview runtime")
    return not any(marker in lowered for marker in placeholder_markers)


def collect_environment(evidence_root: Path, gate_platform: str) -> dict[str, Any]:
    env_dir = evidence_root / "environment"
    env_dir.mkdir(parents=True, exist_ok=True)

    raw_remote_origin_url = command_text(["git", "config", "--get", "remote.origin.url"])
    metadata = {
        "platform_argument": gate_platform,
        "python_platform": platform.platform(),
        "python_version": sys.version,
        "machine": platform.machine(),
        "processor": platform.processor(),
        "git_head": command_text(["git", "rev-parse", "--short", "HEAD"]),
        "git_status": command_text(["git", "status", "--short", "--branch"]),
        "remote_origin_url": redact_remote_url(raw_remote_origin_url),
        "cargo_version": command_text(["cargo", "--version"]),
        "node_version": command_text(["node", "--version"]),
        "npm_version": command_text(["npm", "--version"]),
        "xdg_session_type": os.environ.get("XDG_SESSION_TYPE", "unknown"),
        "desktop_session": os.environ.get("DESKTOP_SESSION", "unknown"),
        "display": os.environ.get("DISPLAY", "none"),
        "wayland_display": os.environ.get("WAYLAND_DISPLAY", "none"),
    }
    (env_dir / "environment.json").write_text(json.dumps(metadata, indent=2), encoding="utf-8")

    if gate_platform == "linux":
        linux_text = []
        for path in (Path("/etc/os-release"), Path("/etc/lsb-release")):
            if path.exists():
                linux_text.append(f"# {path}\n{path.read_text(errors='replace')}")
        linux_text.append("# webview/gtk library probe")
        linux_text.append(command_text(["bash", "-lc", "ldconfig -p 2>/dev/null | grep -Ei 'webkit2gtk|gtk|javascriptcore' || true"]))
        (env_dir / "linux-desktop-runtime.txt").write_text("\n\n".join(linux_text), encoding="utf-8", errors="replace")
    elif gate_platform == "windows":
        (env_dir / "windows-systeminfo.txt").write_text(
            command_text(["cmd", "/c", "systeminfo"]), encoding="utf-8", errors="replace"
        )
        (env_dir / "windows-webview2-probe.txt").write_text(
            "Record WebView2 Runtime version here if the automatic probe is unavailable.\n"
            + command_text(["powershell", "-NoProfile", "-Command", "Get-ItemProperty 'HKLM:\\SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients\\*' | Select-Object name,pv | Format-List"]),
            encoding="utf-8",
            errors="replace",
        )
    return metadata


def copy_capture(capture_file: Path | None, evidence_root: Path) -> dict[str, Any] | None:
    if capture_file is None:
        return None
    source = capture_file.expanduser().resolve()
    if not source.exists():
        raise SystemExit(f"capture file not found: {source}")
    allowed_suffixes = {".png", ".jpg", ".jpeg", ".webp", ".gif", ".mp4", ".mov", ".mkv", ".webm"}
    if source.suffix.lower() not in allowed_suffixes:
        raise SystemExit(f"capture file must be image/video evidence, got: {source.suffix}")
    if source.stat().st_size <= 0:
        raise SystemExit("capture file is empty")
    target_dir = evidence_root / "capture"
    target_dir.mkdir(parents=True, exist_ok=True)
    target = target_dir / source.name
    if source != target.resolve():
        shutil.copy2(source, target)
    return {
        "path": str(target.relative_to(REPO_ROOT)),
        "sha256": sha256_file(target),
        "bytes": target.stat().st_size,
    }


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def write_manifest(evidence_root: Path) -> str:
    rows: list[str] = []
    for path in sorted(p for p in evidence_root.rglob("*") if p.is_file()):
        if path.name == "manifest.sha256":
            continue
        rows.append(f"{sha256_file(path)}  {path.relative_to(evidence_root).as_posix()}")
    manifest = evidence_root / "manifest.sha256"
    manifest.write_text("\n".join(rows) + "\n", encoding="utf-8")
    return str(manifest.relative_to(REPO_ROOT))


def main() -> int:
    parser = argparse.ArgumentParser(description="Collect M1A desktop UI shell gate evidence.")
    parser.add_argument("--reviewer-owner", required=True, help="Human reviewer/owner name recorded for the gate evidence.")
    parser.add_argument("--platform", choices=["windows", "linux"], help="Override detected capture platform.")
    parser.add_argument("--capture-file", type=Path, help="Screenshot or screen recording captured from the visible desktop shell.")
    parser.add_argument("--platform-webview-runtime", required=True, help="Human-provided runtime details, e.g. WebView2 version or WebKitGTK package/version.")
    parser.add_argument("--attest-visible-ui-fields", action="store_true", help="Human attestation that the capture shows the required visible UI fields from the runbook.")
    parser.add_argument("--evidence-root", type=Path, help="Output evidence root. Defaults under build/evidence/ui-shell-slice-a/.")
    parser.add_argument("--skip-validations", action="store_true", help="Create environment/summary only; marks validation commands as skipped.")
    parser.add_argument("--open-ui", action="store_true", help="Open the built static UI HTML in the default browser to support manual capture.")
    args = parser.parse_args()

    gate_platform = detect_platform(args.platform)
    host_platform = detected_host_platform()
    platform_match = gate_platform == host_platform
    if gate_platform not in {"windows", "linux"}:
        raise SystemExit(f"unsupported platform for gate capture: {gate_platform}")

    evidence_root = args.evidence_root or (REPO_ROOT / DEFAULT_RELATIVE_EVIDENCE / f"desktop-local-{gate_platform}-{now_stamp()}")
    if not evidence_root.is_absolute():
        evidence_root = REPO_ROOT / evidence_root
    evidence_root.mkdir(parents=True, exist_ok=True)

    env_metadata = collect_environment(evidence_root, gate_platform)
    command_results: list[dict[str, Any]] = []
    logs_dir = evidence_root / "logs"

    if args.skip_validations:
        command_results.append({"command": "validations skipped by user", "required": True, "passed": False, "exit_code": None})
    else:
        command_results.extend(
            [
                run_command(["cargo", "fmt", "--all", "--check"], logs_dir / "cargo-fmt-check.log"),
                run_command(["npm", "run", "m0:check"], logs_dir / "npm-m0-check.log"),
                run_command(["cargo", "test", "--workspace"], logs_dir / "cargo-test-workspace.log"),
                run_command(
                    [
                        "python3" if gate_platform == "linux" else "python",
                        "-m",
                        "pytest",
                        "tests/contract/m0_scaffold/test_m0_scaffold.py",
                        "tests/contract/m1_slice_a/test_m1_slice_a_fixture_runner.py",
                        "tests/contract/m1a_ui_shell/test_m1a_ui_shell_static.py",
                        "-q",
                    ],
                    logs_dir / "pytest-contract.log",
                ),
                run_command(["npm", "--prefix", "apps/desktop-ui", "run", "build"], logs_dir / "desktop-ui-build.log"),
            ]
        )

    if args.open_ui:
        index = REPO_ROOT / "apps/desktop-ui/dist/index.html"
        if index.exists():
            import webbrowser

            webbrowser.open(index.resolve().as_uri())

    capture_evidence = copy_capture(args.capture_file, evidence_root)
    validations_passed = all(item.get("passed") for item in command_results)
    capture_present = capture_evidence is not None
    runtime_recorded = valid_runtime_text(args.platform_webview_runtime)
    attested = bool(args.attest_visible_ui_fields)
    remote_origin_url = env_metadata.get("remote_origin_url") or "<none>"
    remote_ok = remote_origin_url in {"<none>", ""}

    status = "candidate-for-review" if validations_passed and capture_present and runtime_recorded and attested and remote_ok and platform_match else "awaiting-required-evidence"
    remaining = []
    if not capture_present:
        remaining.append("--capture-file screenshot_or_recording")
    if not attested:
        remaining.append("--attest-visible-ui-fields")
    if not runtime_recorded:
        remaining.append("non-placeholder --platform-webview-runtime runtime_details")
    if not platform_match:
        remaining.append(f"--platform must match detected host platform: {host_platform}")
    if not remote_ok:
        remaining.append("remote.origin.url must be <none> for this local gate")
    summary = {
        "gate": "GATE-UI-SHELL-DEMO-SLICE-A",
        "status": status,
        "platform": gate_platform,
        "detected_host_platform": host_platform,
        "platform_argument": args.platform or "<auto>",
        "platform_match": platform_match,
        "tc_ui_shell_001": capture_present and attested,
        "tc_ui_shell_002": validations_passed,
        "tc_ui_shell_003": capture_present and runtime_recorded and attested,
        "live_external_action": False,
        "external_call_made": False,
        "github_mutation_made": False,
        "remote_origin_url": remote_origin_url or "<none>",
        "desktop_capture_environment": str(evidence_root.relative_to(REPO_ROOT)),
        "platform_webview_runtime": args.platform_webview_runtime,
        "platform_webview_runtime_accepted": runtime_recorded,
        "reviewer_owner": args.reviewer_owner,
        "ui_screenshot_or_recording": capture_evidence,
        "human_attestation_visible_ui_fields": attested,
        "candidate_for_review_is_not_gate_closure": True,
        "command_results": command_results,
        "required_human_evidence_remaining": remaining,
        "headless_linux_command_output_alone_is_sufficient": False,
        "generated_at": _dt.datetime.now().isoformat(timespec="seconds"),
    }
    (evidence_root / "run-summary.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")
    manifest_rel = write_manifest(evidence_root)
    print(json.dumps({"status": status, "evidence_root": str(evidence_root.relative_to(REPO_ROOT)), "run_summary": str((evidence_root / "run-summary.json").relative_to(REPO_ROOT)), "manifest": manifest_rel}, indent=2))
    return 0 if status == "candidate-for-review" else 2


if __name__ == "__main__":
    raise SystemExit(main())
