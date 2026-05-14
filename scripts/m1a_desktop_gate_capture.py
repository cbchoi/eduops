#!/usr/bin/env python3
"""Collect M1A desktop UI shell gate evidence.

This script is user-executed on the desktop capture host. It automates the
parts that do not require human observation: repository/toolchain metadata,
validation commands, platform runtime records, static UI build, run-summary
creation, and evidence manifest generation.

It does not fabricate the non-delegable human evidence. A real screenshot from
`--auto-capture`, or a screenshot/screen recording from a visible Windows or
Linux desktop session supplied with `--capture-file`, must exist before the gate
can be marked candidate-for-review.
"""

from __future__ import annotations

import argparse
import datetime as _dt
import hashlib
import json
import math
import os
import platform
import shutil
import subprocess
import sys
import time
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


def allowed_capture_suffixes() -> set[str]:
    return {".png", ".jpg", ".jpeg", ".webp", ".gif", ".mp4", ".mov", ".mkv", ".webm"}


def capture_suffix_for_platform(gate_platform: str) -> str:
    if gate_platform in {"linux", "windows"}:
        return ".png"
    raise ValueError(f"unsupported platform for automatic capture: {gate_platform}")


def select_linux_capture_command(command_exists, output_path: Path) -> list[str] | None:
    output = str(output_path)
    candidates = [
        ("gnome-screenshot", ["gnome-screenshot", "-f", output]),
        ("grim", ["grim", output]),
        ("spectacle", ["spectacle", "-b", "-n", "-o", output]),
        ("import", ["import", "-window", "root", output]),
        ("scrot", ["scrot", output]),
        ("maim", ["maim", output]),
    ]
    for name, command in candidates:
        if command_exists(name):
            return command
    return None


def powershell_single_quoted(value: str) -> str:
    return "'" + value.replace("'", "''") + "'"


def windows_capture_command(output_path: Path) -> list[str]:
    output = powershell_single_quoted(str(output_path))
    script = (
        "Add-Type -AssemblyName System.Windows.Forms; "
        "Add-Type -AssemblyName System.Drawing; "
        "$bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds; "
        "$bitmap = New-Object System.Drawing.Bitmap $bounds.Width, $bounds.Height; "
        "$graphics = [System.Drawing.Graphics]::FromImage($bitmap); "
        "$graphics.CopyFromScreen($bounds.Location, [System.Drawing.Point]::Empty, $bounds.Size); "
        f"$bitmap.Save({output}, [System.Drawing.Imaging.ImageFormat]::Png); "
        "$graphics.Dispose(); $bitmap.Dispose()"
    )
    return ["powershell", "-NoProfile", "-Command", script]


def capture_screen(gate_platform: str, output_path: Path) -> dict[str, Any]:
    output_path.parent.mkdir(parents=True, exist_ok=True)
    if gate_platform == "linux":
        command = select_linux_capture_command(lambda name: shutil.which(name) is not None, output_path)
        if command is None:
            return {
                "passed": False,
                "error": "no supported Linux screenshot tool found; install or use one of: gnome-screenshot, grim, spectacle, imagemagick import, scrot, maim",
            }
    elif gate_platform == "windows":
        command = windows_capture_command(output_path)
    else:
        return {"passed": False, "error": f"unsupported platform for automatic capture: {gate_platform}"}

    result = run_command(command, output_path.parent / "auto-capture.log")
    if not output_path.exists() or output_path.stat().st_size <= 0:
        return {**result, "passed": False, "error": "automatic capture command completed but did not create a non-empty capture file"}
    return {**result, "passed": result.get("passed") is True, "output": str(output_path.relative_to(REPO_ROOT))}


def copy_capture(capture_file: Path | None, evidence_root: Path) -> dict[str, Any] | None:
    if capture_file is None:
        return None
    source = capture_file.expanduser().resolve()
    if not source.exists():
        raise SystemExit(f"capture file not found: {source}")
    allowed_suffixes = allowed_capture_suffixes()
    if source.suffix.lower() not in allowed_suffixes:
        suffix_display = source.suffix or "<none>"
        raise SystemExit(f"capture file must be image/video evidence with suffix {sorted(allowed_suffixes)}, got: {suffix_display} for {source}")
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


def resolve_evidence_root(requested_root: Path | None, gate_platform: str) -> Path:
    evidence_root = requested_root or (REPO_ROOT / DEFAULT_RELATIVE_EVIDENCE / f"desktop-local-{gate_platform}-{now_stamp()}")
    if not evidence_root.is_absolute():
        evidence_root = REPO_ROOT / evidence_root
    resolved = evidence_root.resolve()
    try:
        resolved.relative_to(REPO_ROOT.resolve())
    except ValueError as exc:
        raise SystemExit(f"evidence root must stay under repo: {resolved}") from exc
    return resolved


def validate_capture_delay(value: float) -> float:
    if not math.isfinite(value) or value < 0:
        raise SystemExit("capture delay must be a finite non-negative number")
    return value


def pytest_contract_command() -> list[str]:
    return [
        sys.executable,
        "-m",
        "pytest",
        "tests/contract/m0_scaffold/test_m0_scaffold.py",
        "tests/contract/m1_slice_a/test_m1_slice_a_fixture_runner.py",
        "tests/contract/m1a_ui_shell/test_m1a_ui_shell_static.py",
        "-q",
    ]


def desktop_ui_build_command() -> list[str]:
    return ["npm", "--prefix", "apps/desktop-ui", "run", "build"]


def open_static_ui_command(command_resolver) -> list[str]:
    index = REPO_ROOT / "apps/desktop-ui/dist/index.html"
    for name in ("firefox", "xdg-open"):
        resolved = command_resolver(name)
        if resolved:
            return [str(resolved), str(index)]
    raise SystemExit("no supported browser command found; install firefox or xdg-open, or open apps/desktop-ui/dist/index.html manually")


def launch_static_ui(log_path: Path) -> dict[str, Any]:
    log_path.parent.mkdir(parents=True, exist_ok=True)
    index = REPO_ROOT / "apps/desktop-ui/dist/index.html"
    if not index.exists():
        error = f"static UI index not found: {index}; run npm --prefix apps/desktop-ui run build"
        log_path.write_text(error, encoding="utf-8", errors="replace")
        return {
            "command": desktop_ui_build_command(),
            "log": str(log_path.relative_to(REPO_ROOT)) if log_path.is_relative_to(REPO_ROOT) else str(log_path),
            "exit_code": 127,
            "required": True,
            "passed": False,
            "error": error,
        }
    try:
        command = open_static_ui_command(lambda name: shutil.which(name))
    except SystemExit as exc:
        log_path.write_text(str(exc), encoding="utf-8", errors="replace")
        return {
            "command": ["firefox", str(index)],
            "log": str(log_path.relative_to(REPO_ROOT)) if log_path.is_relative_to(REPO_ROOT) else str(log_path),
            "exit_code": 127,
            "required": True,
            "passed": False,
            "error": str(exc),
        }
    try:
        with log_path.open("w", encoding="utf-8", errors="replace") as log_file:
            proc = subprocess.Popen(command, cwd=REPO_ROOT, stdout=log_file, stderr=subprocess.STDOUT)
        time.sleep(0.5)
        return_code = proc.poll()
        passed = return_code in {None, 0}
        return {
            "command": command,
            "log": str(log_path.relative_to(REPO_ROOT)),
            "exit_code": return_code,
            "required": True,
            "passed": passed,
            "background": return_code is None,
            **({"error": f"browser command exited immediately with status {return_code}"} if not passed else {}),
        }
    except Exception as exc:
        log_path.write_text(str(exc), encoding="utf-8", errors="replace")
        return {
            "command": command,
            "log": str(log_path.relative_to(REPO_ROOT)) if log_path.is_relative_to(REPO_ROOT) else str(log_path),
            "exit_code": 127,
            "required": True,
            "passed": False,
            "error": str(exc),
        }


def main() -> int:
    parser = argparse.ArgumentParser(description="Collect M1A desktop UI shell gate evidence.")
    parser.add_argument("--reviewer-owner", required=True, help="Human reviewer/owner name recorded for the gate evidence.")
    parser.add_argument("--platform", choices=["windows", "linux"], help="Override detected capture platform.")
    parser.add_argument("--capture-file", type=Path, help="Screenshot or screen recording captured from the visible desktop shell. If omitted with --auto-capture, the script writes an automatic screenshot under the evidence root.")
    parser.add_argument("--auto-capture", action="store_true", help="Automatically capture the current visible desktop screenshot before packaging evidence.")
    parser.add_argument("--platform-webview-runtime", required=True, help="Human-provided runtime details, e.g. WebView2 version or WebKitGTK package/version.")
    parser.add_argument("--attest-visible-ui-fields", action="store_true", help="Human attestation that the capture shows the required visible UI fields from the runbook.")
    parser.add_argument("--evidence-root", type=Path, help="Output evidence root. Defaults under build/evidence/ui-shell-slice-a/.")
    parser.add_argument("--skip-validations", action="store_true", help="Create environment/summary only; marks validation commands as skipped.")
    parser.add_argument("--open-ui", action="store_true", help="Open the built static UI HTML in the default browser to support manual capture.")
    parser.add_argument("--capture-delay-seconds", type=float, default=0.0, help="Seconds to wait after --open-ui and before --auto-capture. Use this to let the UI window come forward.")
    args = parser.parse_args()
    capture_delay_seconds = validate_capture_delay(args.capture_delay_seconds)

    gate_platform = detect_platform(args.platform)
    host_platform = detected_host_platform()
    platform_match = gate_platform == host_platform
    if gate_platform not in {"windows", "linux"}:
        raise SystemExit(f"unsupported platform for gate capture: {gate_platform}")

    evidence_root = resolve_evidence_root(args.evidence_root, gate_platform)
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
                run_command(pytest_contract_command(), logs_dir / "pytest-contract.log"),
                run_command(desktop_ui_build_command(), logs_dir / "desktop-ui-build.log"),
            ]
        )

    open_ui_results: list[dict[str, Any]] = []
    if args.open_ui:
        if args.skip_validations:
            command_results.append(run_command(desktop_ui_build_command(), logs_dir / "desktop-ui-build.log"))
        open_ui_results.append(launch_static_ui(logs_dir / "desktop-ui-open.log"))

    if args.auto_capture and capture_delay_seconds:
        time.sleep(capture_delay_seconds)

    capture_results: list[dict[str, Any]] = []
    capture_file = args.capture_file
    if args.auto_capture:
        auto_capture_path = evidence_root / "capture" / f"auto-capture-{gate_platform}{capture_suffix_for_platform(gate_platform)}"
        auto_capture_result = capture_screen(gate_platform, auto_capture_path)
        capture_results.append(auto_capture_result)
        if auto_capture_result.get("passed"):
            capture_file = auto_capture_path

    capture_evidence = copy_capture(capture_file, evidence_root)
    validations_passed = all(item.get("passed") for item in command_results)
    open_ui_passed = not args.open_ui or all(item.get("passed") for item in open_ui_results)
    capture_present = capture_evidence is not None
    auto_capture_passed = not args.auto_capture or capture_present
    runtime_recorded = valid_runtime_text(args.platform_webview_runtime)
    attested = bool(args.attest_visible_ui_fields)
    remote_origin_url = env_metadata.get("remote_origin_url") or "<none>"
    remote_ok = remote_origin_url in {"<none>", ""}

    status = "candidate-for-review" if validations_passed and open_ui_passed and auto_capture_passed and capture_present and runtime_recorded and attested and remote_ok and platform_match else "awaiting-required-evidence"
    remaining = []
    if args.open_ui and not open_ui_passed:
        remaining.append("static UI must open successfully or open apps/desktop-ui/dist/index.html manually")
    if args.auto_capture and not auto_capture_passed:
        remaining.append("automatic desktop screenshot capture must pass or provide --capture-file")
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
        "capture_results": capture_results,
        "open_ui_results": open_ui_results,
        "open_ui_requested": args.open_ui,
        "auto_capture_requested": args.auto_capture,
        "capture_delay_seconds": capture_delay_seconds,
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
