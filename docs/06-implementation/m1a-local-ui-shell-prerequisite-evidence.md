---
title: M1A Local UI Shell Prerequisite Evidence
document_id: EDUOPS-M1A-LOCAL-UI-SHELL-PREREQUISITE-EVIDENCE
version: 0.1.0
status: accepted-local-prerequisite
date: 2026-05-14
owner: develop
quality_context: ISO 9001 draft documented information
traceability:
  upstream:
    - EDUOPS-UI-SHELL-DEMO-TEST-CARDS
    - SWENG-EDUTECH-PROCESS-IPC
    - SWENG-EDUTECH-INTERNAL-API
    - EDUOPS-M1-SLICE-A-LOCAL-SKELETON-EVIDENCE
---

# M1A Local UI Shell Prerequisite Evidence

## 1. Decision

The Linux-local prerequisites for M1A are accepted. After the product target update, the full `GATE-UI-SHELL-DEMO-SLICE-A` may be closed by a controlled Windows or Linux desktop capture when the evidence package records the platform runtime and reviewer/owner.

```text
local_prerequisite_status=accepted
gate=GATE-UI-SHELL-DEMO-SLICE-A
full_gate_status=awaiting_windows_or_linux_desktop_capture
live_external_action=false
external_call_made=false
github_mutation_made=false
remote.origin.url=<none>
```

## 2. Accepted local evidence

### TC-UI-SHELL-001 local prerequisite

Implemented by:

```text
apps/desktop/tests/ui_shell_launch_health.rs
apps/desktop/src/lib.rs
```

Evidence:

```text
cargo test -p eduops_desktop --test ui_shell_launch_health -- --nocapture: PASS
```

Accepted local properties:

- backend health/capability query exists as `query_session_capabilities`;
- request and result use the controlled `RequestEnvelope` and `ResultEnvelope` types;
- response records `desktop_shell=true`;
- response records `api_version=eduops.api/0.1`;
- response records `ui_shell=tauri2-webview2-shell`;
- response records `adapter_modes=fake,local`;
- response records `live_actions_enabled=false`;
- response records no direct UI filesystem, Git, or network access.

### TC-UI-SHELL-002 local prerequisite

Implemented by:

```text
apps/desktop-ui/src/main.ts
apps/desktop-ui/scripts/build.mjs
tests/contract/m1a_ui_shell/test_m1a_ui_shell_static.py
```

Evidence:

```text
python3 -m pytest tests/contract/m1a_ui_shell/test_m1a_ui_shell_static.py -q: 2 passed
npm --prefix apps/desktop-ui run typecheck: PASS
npm --prefix apps/desktop-ui run build: PASS
```

Accepted local properties:

- static UI build renders product and shell identity;
- static UI build renders `adapter_modes=fake,local`;
- static UI build renders `live_external_action=false`;
- static UI build renders `direct_ui_filesystem_access=false`;
- static UI build renders `direct_ui_git_access=false`;
- static UI build renders `network_request_enabled=false`;
- static UI build renders the `Create local course` action label;
- static UI build renders the SLICE-A fixture course ID, audit event ID, evidence path, fake Git status/checkpoint, GitHub mutation flag, and absent remote origin.

## 3. Full gate blocker

The full M1A gate remains awaiting the explicit evidence required by `docs/03-verification-validation/ui-shell-demo-test-cards.md`:

```text
The run shall record a named desktop evidence-capture environment and reviewer/owner before the gate is marked complete. A Windows run shall record WebView2 details. A Linux run shall record distribution, display/session type, and webview runtime details. Either Windows or Linux may close GATE-UI-SHELL-DEMO-SLICE-A when all test cards and evidence fields pass.
```

Current host evidence does not yet include:

- real desktop shell launch in a controlled Windows or Linux desktop session;
- platform webview runtime evidence;
- screenshot or screen recording from the launched desktop app;
- named desktop capture environment;
- reviewer/owner acceptance for that captured run.

## 4. Regression validation

The local gate was checked with:

```text
cargo fmt --all --check
npm run m0:check
cargo test --workspace
python3 -m pytest tests/contract/m0_scaffold/test_m0_scaffold.py tests/contract/m1_slice_a/test_m1_slice_a_fixture_runner.py tests/contract/m1a_ui_shell/test_m1a_ui_shell_static.py -q
git diff --check
Markdown local links: PASS
JSON parse: PASS
```

## 5. Next action

Stop before M2. The next safe action is to execute the [M1A desktop gate closure runbook](m1a-desktop-gate-closure-runbook.md) on a controlled Windows or Linux desktop host and return the evidence package for `GATE-UI-SHELL-DEMO-SLICE-A`, or to explicitly defer desktop capture and authorize Ralph to proceed to M2 with M1A full gate still open.
