---
title: M1A Windows Gate Closure Runbook
document_id: EDUOPS-M1A-WINDOWS-GATE-CLOSURE-RUNBOOK
version: 0.1.0
status: ready-for-user-execution
date: 2026-05-14
owner: develop
quality_context: ISO 9001 draft documented information
traceability:
  upstream:
    - EDUOPS-UI-SHELL-DEMO-TEST-CARDS
    - EDUOPS-M1A-LOCAL-UI-SHELL-PREREQUISITE-EVIDENCE
---

# M1A Windows Gate Closure Runbook

## 1. Gate target

This runbook defines the user-executed evidence capture required to close:

```text
GATE-UI-SHELL-DEMO-SLICE-A
```

The Linux-local Ralph run accepted the local prerequisites, but did not close the full gate because `EDUOPS-UI-SHELL-DEMO-TEST-CARDS` requires a named Windows Tauri/WebView2 evidence-capture environment and reviewer/owner.

## 2. Closure rule

The gate may be marked closed only when all required evidence below exists and is reviewed:

```text
TC-UI-SHELL-001=true
TC-UI-SHELL-002=true
TC-UI-SHELL-003=true
windows_capture_environment=<recorded>
reviewer_owner=<recorded>
live_external_action=false
external_call_made=false
github_mutation_made=false
remote.origin.url=<none>
ui_screenshot_or_recording=<linked>
run-summary.json=<validated>
```

## 3. User-executed Windows capture procedure

Action requires user execution.

Reason: the current Ralph/Hermes environment is not the controlled Windows desktop environment and cannot produce WebView2 launch/capture evidence.

Risk: marking the gate closed without real Windows evidence would falsely claim a desktop demonstration.

Recommended user workflow on the Windows evidence-capture host:

```powershell
# 1. Open PowerShell in the EduOps repo root.
#    Use the same source revision as the local gate-closure checkpoint.
git rev-parse --short HEAD
git status --short --branch

# 2. Record environment information.
$EvidenceRoot = "build/evidence/ui-shell-slice-a/windows-local-$(Get-Date -Format yyyyMMdd-HHmmss)"
New-Item -ItemType Directory -Force -Path $EvidenceRoot | Out-Null
systeminfo | Out-File "$EvidenceRoot/windows-systeminfo.txt" -Encoding utf8
Get-Command cargo,node,npm | Format-List | Out-File "$EvidenceRoot/toolchain-paths.txt" -Encoding utf8
cargo --version | Out-File "$EvidenceRoot/toolchain-versions.txt" -Encoding utf8
node --version | Out-File "$EvidenceRoot/toolchain-versions.txt" -Append -Encoding utf8
npm --version | Out-File "$EvidenceRoot/toolchain-versions.txt" -Append -Encoding utf8

# 3. Run local validation.
cargo fmt --all --check | Tee-Object "$EvidenceRoot/cargo-fmt-check.log"
npm run m0:check | Tee-Object "$EvidenceRoot/npm-m0-check.log"
cargo test --workspace | Tee-Object "$EvidenceRoot/cargo-test-workspace.log"
python -m pytest tests/contract/m0_scaffold/test_m0_scaffold.py tests/contract/m1_slice_a/test_m1_slice_a_fixture_runner.py tests/contract/m1a_ui_shell/test_m1a_ui_shell_static.py -q | Tee-Object "$EvidenceRoot/pytest-contract.log"

# 4. Build the desktop UI shell evidence.
npm --prefix apps/desktop-ui run build | Tee-Object "$EvidenceRoot/desktop-ui-build.log"

# 5. Launch the Windows desktop shell or controlled smoke harness.
#    Capture a screenshot or short screen recording showing:
#      - EduOps Desktop
#      - tauri2-webview2-shell
#      - adapter_modes=fake,local
#      - live_external_action=false
#      - Create local course
#      - course_id=course_eduops-m0_2026-spring
#      - fake_git_status=clean
#    Save the capture under $EvidenceRoot.
#
#    If a Tauri smoke command has been added later, run it here and save output.
#    Otherwise run the documented app/shell launch command for the current repo revision.

# 6. Write the gate summary after capture.
@{
  gate = "GATE-UI-SHELL-DEMO-SLICE-A"
  tc_ui_shell_001 = $true
  tc_ui_shell_002 = $true
  tc_ui_shell_003 = $true
  live_external_action = $false
  external_call_made = $false
  github_mutation_made = $false
  remote_origin_url = "<none>"
  windows_capture_environment = "<fill: host name / OS / WebView2 runtime / display mode>"
  reviewer_owner = "<fill: reviewer/owner>"
  screenshot_or_recording = "<fill: relative path under evidence root>"
  result = "candidate-for-review"
} | ConvertTo-Json -Depth 5 | Out-File "$EvidenceRoot/run-summary.json" -Encoding utf8

# 7. Return the evidence root path and run-summary.json content to Ralph/Hermes.
Get-Content "$EvidenceRoot/run-summary.json"
```

## 4. Ralph closure action after user returns evidence

After the user provides the Windows capture evidence, Ralph shall:

1. verify the supplied `run-summary.json` fields;
2. verify that the linked screenshot or recording path exists or is attached;
3. verify that validation logs show pass results;
4. update `docs/06-implementation/m1a-local-ui-shell-prerequisite-evidence.md` or create a final `m1a-ui-shell-gate-evidence.md` document;
5. update `docs/06-implementation/implementation-milestones.md` from local-prerequisite accepted to full M1A gate accepted;
6. update `ralph.md` to mark `GATE-UI-SHELL-DEMO-SLICE-A` closed and set next task to `M2-PREP`;
7. run repo validation and commit a focused `docs:` gate-closure commit.

## 5. Current gate status

```text
status=blocked_by_missing_windows_capture
safe_next_action=user_run_windows_capture
ralph_may_close_gate_without_capture=false
ralph_may_proceed_to_m2_without_user_override=false
```
