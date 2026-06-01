# EduOps

EduOps is a local-first desktop EduTech development repository for a Git-backed, Notion-style programming-assignment workflow. The current repository is managed as a controlled local develop repo; live GitHub/backend/credential actions, remote mutation, release, deployment, installer publication, and official grading/submission claims remain human-gated unless explicitly approved.

## Current MVP direction

The immediate demonstration target is a **fixture-local desktop MVP**:

1. show a Notion-style assignment/report workspace from committed fixtures;
2. show fake/local evidence and no-live-action boundaries on screen;
3. exercise roster, assignment/submission, advisory runner, export, GitHub/mock, and server-backed submission evidence paths through local fixtures or controlled templates;
4. produce reviewable local evidence without live network, credentials, GitHub mutation, or production student data.

This is not yet a production system and does not claim live server-backed submission, SB-6 acceptance, DEMO-1 final acceptance, or release readiness.

## Quick start checks

From the repository root:

```bash
npm run demo:mvp
npm run m0:check
```

`npm run demo:mvp` bundles the focused presenter-facing checks: Notion-style preview tests, editable preview tests, dry-run desktop smoke evidence, and fixture-local preview generation.

Useful direct local preview generation:

```bash
node apps/desktop-ui/scripts/render-notion-style-demo-scenario.mjs --run-id local-mvp --editable
```

The generated preview is fixture-local HTML. It is safe for local review, but it is not a live Tauri launch claim by itself.

## Desktop launch boundary

The configured desktop commands are:

```bash
npm run desktop:prepare
npm run desktop:smoke
npm run desktop:dev
npm run desktop:build
```

`desktop:dev` and `desktop:build` are guarded preflight commands. They check for the Tauri CLI and report the exact user-run command for a real launch/build when host prerequisites are present. Real desktop launch evidence and final desktop gate closure require user-observed capture/attestation.

## Main documentation handles

- Documentation package index: [`docs/README.md`](docs/README.md)
- Controlled document index: [`docs/INDEX.md`](docs/INDEX.md)
- Implementation milestones: [`docs/06-implementation/implementation-milestones.md`](docs/06-implementation/implementation-milestones.md)
- Demo scenario MVP plan: [`docs/06-implementation/notion-style-demo-scenario-mvp-plan.md`](docs/06-implementation/notion-style-demo-scenario-mvp-plan.md)
- Demo MVP presenter checklist: [`docs/06-implementation/demo-mvp-presenter-checklist.md`](docs/06-implementation/demo-mvp-presenter-checklist.md)
- Native WebView screenshot checkpoint: [`docs/06-implementation/native-webview-notion-style-evidence-checkpoint.md`](docs/06-implementation/native-webview-notion-style-evidence-checkpoint.md)
- Desktop app development plan: [`docs/06-implementation/desktop-app-development-plan.md`](docs/06-implementation/desktop-app-development-plan.md)
- Server-backed submission roadmap: [`docs/06-implementation/server-backed-submission-roadmap.md`](docs/06-implementation/server-backed-submission-roadmap.md)
- SB-5 evidence validation template: [`docs/06-implementation/server-backed-submission-live-canary-evidence-validation-template.md`](docs/06-implementation/server-backed-submission-live-canary-evidence-validation-template.md)

## Development rule of thumb

Work in small Ralph/RLOO checkpoints. Use RED/GREEN tests for behavior changes, run focused validation before repository validation, update `ralph.md` with resume evidence, and commit only local-safe changes after gates pass. Do not push, publish, deploy, call live services, read credentials, or mutate remotes from automation without an explicit human approval gate.
