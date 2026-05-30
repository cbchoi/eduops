# Notion-Style Demo Scenario MVP Plan

**Status:** approved for local-safe RLOO execution by user request on 2026-05-30 KST.

**Goal:** make the EduOps Notion-style demo scenario visibly demonstrable as a fixture-local MVP screen, with a reproducible execution/screenshot artifact that can be shown during a demo. The current local-safe extension adds a fixture-local inline/block editing preview so the demo can show direct text mutation without adopting a real editor runtime.

**Architecture:** keep the existing pure renderer `apps/desktop-ui/src/notionStyleDemoSliceRender.mjs` as the public seam. Add a small demo-scenario presentation layer that wraps the renderer output with Notion-like CSS, a deterministic fixture selection path, and an opt-in `fixture-local-inline-block` editor mode. The editor mode uses built-in browser `contenteditable` on heading/paragraph blocks, block-level control buttons, an in-page dirty marker, and a JSON operation preview textarea; it does not persist, sync, call external services, or replace the future toolkit-governed editor bridge. Keep all output local and inert: no editor toolkit dependency adoption, no Tauri runtime invocation, no network, no credential lookup, no filesystem mutation outside controlled generated preview/evidence paths.

**Tech Stack:** Node ESM scripts, existing desktop-ui renderer/tests, committed JSON fixtures, local static HTML preview, optional headless/browser screenshot evidence generated from the local preview.

**Context Packet:**
- Renderer: `apps/desktop-ui/src/notionStyleDemoSliceRender.mjs`
- Baseline fixture: `apps/desktop-ui/tests/fixtures/notion-style-demo-slice/baseline.json`
- R2/R3 fixtures: `apps/desktop-ui/tests/fixtures/notion-style-demo-slice/*.json`
- Current Tauri frontend dist: `apps/desktop-ui/dist/index.html`
- Prior readiness boundary: `docs/06-implementation/notion-style-demo-slice-live-action-readiness.md`
- Controlled spec: `docs/02-design-planning/notion-style-desktop-demo-slice-specification.md`
- Validation handles: `node apps/desktop-ui/tests/notion-style-demo-slice-fixture-load.test.mjs`, `npm run m0:check`, `git diff --check`

**Boundary Record:** local fixture/demo-preview work may be implemented, validated, and locally committed. This plan does not authorize dependency installation, real editor toolkit adoption, real Tauri desktop launch, live GitHub/API/network actions, credential/keychain/SSH lookup or mutation, remote push, installer/release/publication, or DEMO-1 acceptance. A visible execution screen or screenshot must be produced and reported for every RLOO progress report.

---

## MVP Scope

The MVP is the smallest demoable path that answers: “What will EduOps look like when showing a Notion-style assignment/report workspace?”

Included:
1. **Scenario page:** a Notion-like document screen generated from committed fixtures.
2. **Demo narrative:** visible title, no-live-action banner, content blocks, checklist, code/table, diagnostics, and fixture boundary labels.
3. **Execution artifact:** deterministic local preview HTML and a screenshot/media path generated during RLOO or immediately after RLOO starts.
4. **Fixture-local inline/block editing preview:** opt-in local browser mode with `contenteditable` heading/paragraph fields, block action buttons, dirty-state display, and JSON operation preview evidence.
5. **Traceability:** plan and Ralph reflection record link the scenario to existing Notion-style spec and tests.

Explicitly deferred:
- real rich-text editor runtime;
- real image/asset loading;
- real Tauri desktop window capture;
- real course/user data;
- live GitHub clone/push/API;
- credential resolution;
- installer/public release.

## Demonstration Scenario

1. Instructor opens EduOps Desktop.
2. The demo shows a Notion-style document page for a report/assignment template.
3. The page contains fixture-local blocks: heading, paragraph, checklist, code, table, and optionally inert R2/R3 metadata blocks.
4. A yellow no-live-action banner explains that the preview is local and inert.
5. Diagnostics show `runtime_boundary=fixture-local`, `live_external_action=false`, and source fixture identifiers.
6. The presenter can point to the screenshot as the current MVP execution screen.

## RLOO Task Queue Seed

### MVP-DEMO-SCENARIO-PREP

**Objective:** reconcile this plan with `ralph.md`, existing Notion-style renderer fixtures, and the live-action readiness boundary.

**Files:**
- Read: `ralph.md`
- Read: `docs/02-design-planning/notion-style-desktop-demo-slice-specification.md`
- Read: `docs/06-implementation/notion-style-demo-slice-live-action-readiness.md`
- Read: `apps/desktop-ui/src/notionStyleDemoSliceRender.mjs`
- Read: `apps/desktop-ui/tests/fixtures/notion-style-demo-slice/*.json`

**Acceptance:** identify the first local-safe implementation task without crossing deferred boundaries.

### MVP-DEMO-SCENARIO-T1

**Objective:** add a deterministic Notion-style demo scenario preview generator and a focused test that exercises the real renderer seam.

**Candidate files:**
- Create or modify: `apps/desktop-ui/scripts/render-notion-style-demo-scenario.mjs`
- Create: `apps/desktop-ui/tests/notion-style-demo-scenario-preview.test.mjs`
- Optional generated output path for evidence only: `build/evidence/notion-style-demo-scenario/<run-id>/index.html`

**RED:** a test invokes the script or exported generator and expects a Notion-like full HTML document that includes:
- `Notion-Style Desktop Demo Slice` title;
- `data-runtime-boundary="fixture-local"`;
- no-live-action banner;
- at least one block-stream section;
- no raw URL/credential tokens;
- deterministic repeated output.

**GREEN:** implement the minimal generator using committed fixtures and the existing `renderNotionStyleDemoSliceScreen(model)` function.

**Validation:** focused test, related Notion-style tests, `npm run m0:check`, `git diff --check`.

### MVP-DEMO-SCENARIO-EDITABLE-PREVIEW-T1

**Objective:** add an opt-in fixture-local inline/block editor preview to the demo scenario generator without adopting a real editor toolkit or Tauri runtime.

**Candidate files:**
- Modify: `apps/desktop-ui/scripts/render-notion-style-demo-scenario.mjs`
- Create: `apps/desktop-ui/tests/notion-style-demo-scenario-editable-preview.test.mjs`
- Generated evidence only: `build/evidence/notion-style-demo-scenario/<run-id>/index.baseline.html`

**RED:** a focused test requests `{ editorMode: "fixture-local-inline-block" }` or CLI `--editable` and expects `data-editor-mode="fixture-local-inline-block"`, editable heading/paragraph textboxes, block control buttons, a visible `editor_dirty=false` status line, a JSON operation preview textarea, and no raw URL/credential tokens.

**GREEN:** implement the minimal generator-side wrapper that decorates the existing renderer output with `contenteditable` fields, fixture-local action buttons, a dirty-state panel, and a small inline script that records local-only edit operations in `window.__eduopsNotionStyleEditableState`.

**Validation:** focused editable-preview test, existing static preview and fixture-selection tests, local browser DOM/input verification, `npm run m0:check`, `git diff --check`.

### MVP-DEMO-SCENARIO-GATE

**Objective:** record constrained acceptance and produce a visible execution screen.

**Required evidence:**
- focused and repository validation results;
- generated local preview path;
- screenshot/media path or explicit browser-capture blocker;
- no-live/no-network/no-credential boundary statement;
- commit hash.

**Stop condition:** if screenshot capture fails, still generate the preview HTML and a fallback static screenshot artifact, then report the blocker and artifact paths.

## Definition of Done

The MVP plan is complete when:
- a deterministic preview generator exists or a RLOO checkpoint records why it cannot be added safely;
- tests exercise the real renderer seam;
- validation passes;
- `ralph.md` has a resume/checkpoint entry;
- a screenshot/media artifact is provided in the Discord report.
