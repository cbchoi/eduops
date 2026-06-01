---
title: Demo MVP Presenter Checklist
document_id: EDUOPS-DEMO-MVP-PRESENTER-CHECKLIST
version: 0.1.0
status: draft
owner: develop
quality_context: fixture-local presenter runbook
---

# Demo MVP Presenter Checklist

## Purpose

This checklist gives a short presenter-facing path for demonstrating the current EduOps fixture-local desktop MVP without implying live service, credential, server-backed submission, DEMO-1, release, or production-readiness claims.

Use it when the goal is to show the current local Notion-style assignment/report workspace, the no-live boundary, and the available evidence handles in one controlled flow.

## Authority and non-claims

Ralph/Hermes may run the local validation and preview-generation commands listed here. Ralph/Hermes must not run or claim:

- live HTTP/network/backend/GitHub calls;
- credential lookup, validation, refresh, storage, or mutation;
- repository push, PR, release, installer, or deployment;
- official submission/grading reliance or SB-6 acceptance;
- final DEMO-1 acceptance;
- human-observed desktop gate closure without explicit human screenshot/attestation review.

## Pre-demo local readiness

From the repository root, run:

```bash
npm run demo:mvp -- --dry-run
npm run m0:check
```

Expected presenter-safe markers:

```text
demo_mvp_readiness=ok
mode=dry-run-local
notion_preview_test=ok
notion_editable_preview_test=ok
desktop_smoke_status=candidate-for-review
live_external_action=false
network_request_enabled=false
claim_boundary=fixture-local-candidate-only
```

The readiness command generates local preview HTML under:

```text
build/evidence/notion-style-demo-scenario/demo-mvp-readiness-dry-run/index.html
```

The generated preview is reviewable local candidate evidence. It is not live desktop evidence by itself.

## Five-minute presentation flow

1. **Open with the boundary.** State that this is a fixture-local desktop MVP slice: no live network, no credentials, no GitHub mutation, no production student data, and no final DEMO-1 claim.
2. **Show the Notion-style workspace.** Open the generated preview HTML and point to the title, block stream, checklist/code/table blocks, and Korean baseline content.
3. **Show inline fixture-local editability.** Demonstrate heading/paragraph `contenteditable` fields, local block buttons, dirty-state display, and JSON operation preview. Explain that this is a browser-local preview, not the final editor toolkit or persistent storage path.
4. **Show diagnostics and safety labels.** Point to `runtime_boundary=fixture-local`, `live_external_action=false`, `network_request_enabled=false`, source fixture, and editor mode labels.
5. **Show native WebView evidence if asked.** The accepted local Linux native WebView screenshot checkpoint is recorded at [`native-webview-notion-style-evidence-checkpoint.md`](native-webview-notion-style-evidence-checkpoint.md). It demonstrates that the editable fixture-local preview rendered inside a native Tauri/WebView window on the captured host, within the documented non-claim boundary.
6. **Close with what remains gated.** Real editor toolkit adoption, live GitHub/backend, credential handling, production submission, release/installer, and final DEMO-1 acceptance remain human-gated future work.

## Evidence handles

- Root quick start: [`../../README.md`](../../README.md)
- Demo scenario MVP plan: [`notion-style-demo-scenario-mvp-plan.md`](notion-style-demo-scenario-mvp-plan.md)
- Native WebView screenshot checkpoint: [`native-webview-notion-style-evidence-checkpoint.md`](native-webview-notion-style-evidence-checkpoint.md)
- Desktop app development plan: [`desktop-app-development-plan.md`](desktop-app-development-plan.md)
- Server-backed submission roadmap: [`server-backed-submission-roadmap.md`](server-backed-submission-roadmap.md)
- SB-5 evidence validation template: [`server-backed-submission-live-canary-evidence-validation-template.md`](server-backed-submission-live-canary-evidence-validation-template.md)

## Troubleshooting

- If `npm run demo:mvp -- --dry-run` fails, treat the demo as not ready. Use the failing command output as the next local-safe debugging input.
- If `desktop:dev` or `desktop:build` reports that Tauri CLI is missing, do not install or run host-runtime tooling from Ralph/Hermes. Follow the printed user-run instruction only after human approval.
- If the generated preview opens but the native desktop launch is not available, present the HTML preview and cite the accepted WebView screenshot checkpoint as prior evidence, without claiming current-host desktop gate closure.
- If live backend, credential, GitHub, or official-submission evidence is requested, switch to the relevant user-executed runbook/template and stop before live action.

## Presenter closing statement

> Current EduOps evidence supports a fixture-local, no-live desktop MVP demonstration of the Notion-style assignment/report workspace and its safety/evidence boundaries. It does not yet claim production deployment, live GitHub/backend integration, credential handling, official submission reliance, SB-6 acceptance, or final DEMO-1 acceptance.
