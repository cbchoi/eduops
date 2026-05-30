---
title: Notion-Style Desktop Demo Slice Specification
document_id: EDUOPS-NOTION-STYLE-DESKTOP-DEMO-SLICE-SPECIFICATION
version: 0.3.0
status: draft
date: 2026-05-30
owner: develop
quality_context: ISO 9001 draft documented information
traceability:
  upstream:
    - EDUOPS-DEC-NOTION-STYLE-DEMO-SLICE-R3
    - EDUOPS-DEC-NOTION-STYLE-DEMO-SLICE-R2
    - EDUOPS-DEC-NOTION-DEMO-SLICE-R1
    - EDUOPS-DEC-067
    - EDUOPS-DEC-064
    - EDUOPS-DEC-065
    - EDUOPS-DEC-066
    - SWENG-EDUTECH-EDITING-PROFILE
    - SWENG-EDUTECH-DOCUMENT-STORAGE
    - SWENG-EDUTECH-BLOCK-SCHEMA
    - EDUOPS-EDITOR-ADAPTER-BRIDGE-SPECIFICATION
    - EDUOPS-EDITOR-ADAPTER-BRIDGE-TC-001-FIXTURE-SOURCE-CONTRACT-SPECIFICATION
    - EDUOPS-EDITOR-ADAPTER-BRIDGE-TC-002-FIXTURE-SOURCE-CONTRACT-SPECIFICATION
    - SWENG-EDUTECH-MODULE-LAYOUT
  gaps_recorded:
    - Toolkit-neutral fixture-local Notion-style desktop demo slice render contract prerequisite for any future desktop-ui fixture-local RED/GREEN cycle authorized by `EDUOPS-DEC-NOTION-DEMO-SLICE-R1`
    - Conservative text-only extended-kinds widening of the demo slice render contract authorized by `EDUOPS-DEC-NOTION-STYLE-DEMO-SLICE-R2` (Mermaid, decision, reflection, report-placeholder, reference); image / asset / experiment kinds were explicitly deferred at v0.2.0/R2
    - Conservative inert metadata-only widening of the demo slice render contract authorized by `EDUOPS-DEC-NOTION-STYLE-DEMO-SLICE-R3` (image, asset, experiment) — strictly fixture-local inert metadata text only, no `src`/`url`/`path` keys admitted, no asset/binary load, no remote/local file read, no Mermaid renderer adoption, no asset loader runtime adoption
---

# Notion-Style Desktop Demo Slice Specification

## 0. Document scope

This specification defines the controlled HOW-level **fixture-local render and local preview contract** for a Notion-style desktop demo slice that the existing `apps/desktop-ui` fixture-local render harness (per [Desktop home render](../../apps/desktop-ui/src/desktopHomeRender.mjs), [Approval workflow render](../../apps/desktop-ui/src/approvalWorkflowRender.mjs), and the existing `apps/desktop-ui/tests/` test buckets) may consume. The target audience is a future Ralph PREP/RED/GREEN/GATE cycle that builds a deterministic, dependency-free, Notion-style block-document preview screen from a toolkit-neutral fixture model emitted by the existing canonical `BlockDocument` family in `crates/eduops_domain/src/editor_bridge/mod.rs`. A bounded `fixture-local-inline-block` browser-preview mode may decorate generated HTML with native `contenteditable` fields and local operation-state evidence, but this is explicitly a demo preview seam, not editor toolkit adoption.

This document does **not**:

- author any fixture JSON artifact under `fixtures/` or `apps/desktop-ui/`;
- author the future RED/GREEN test bucket;
- modify `apps/desktop-ui/src/desktopHomeRender.mjs`, `apps/desktop-ui/src/approvalWorkflowRender.mjs`, `apps/desktop-ui/src/approvalWorkflow.mjs`, `apps/desktop-ui/src/main.ts`, or any `crates/**` source/test file;
- adopt or install any editor toolkit runtime (Tiptap, ProseMirror, Lexical, Markdown-first, Monaco, custom WYSIWYG, or any rich-text/contenteditable library); bounded native-browser `contenteditable` attributes in a generated fixture-local preview are allowed only as local demo evidence and do not constitute toolkit selection or editor bridge adoption;
- add or modify any Cargo dependency, npm dependency, lockfile, package script, or build step;
- invoke a real Tauri runtime, desktop window, operating-system IME capture, screenshot, screen-recording, host runtime install, installer publication, Git command, credential lookup, network call, remote action, repository administration, submission/provisioning state promotion, evaluation authority, DEMO-1 acceptance, or user-managed external-repo action;
- close any open milestone gate, blocker, or human-authority item (in particular: the editor toolkit selection authority and the M3 bridge §7 supersession items recorded in [M3 editor adapter bridge specification gap closure](../06-implementation/m3-bridge-spec-blocker.md) §9 remain non-delegable and out of Ralph scope);
- supersede [Editor Adapter Bridge Specification](editor-adapter-bridge-specification.md) §2.2 non-claims, [Editor Stack Trade Study](editor-stack-trade-study.md) toolkit-selection authority, or the `EDUOPS-DEC-064`/`EDUOPS-DEC-065`/`EDUOPS-DEC-066`/`EDUOPS-DEC-067` non-claim boundaries.

Acceptance of this specification is acceptance of the **fixture-local render contract only**. Future fixture model authoring, the demo-slice render module, RED/GREEN test authoring, GREEN render implementation, companion STD/RTM addenda, and any real desktop/runtime evidence remain separately gated Ralph follow-ups, and each must preserve every bridge specification §2.2 non-claim and every `EDUOPS-DEC-064`/`EDUOPS-DEC-065`/`EDUOPS-DEC-066`/`EDUOPS-DEC-067` non-claim.

## 1. Purpose

The owner R1 decision `EDUOPS-DEC-NOTION-DEMO-SLICE-R1` (2026-05-30) authorizes Ralph to seed a Notion-style desktop demo slice direction strictly as fixture-local render, mirroring the existing `renderDesktopHomeScreen(model)` and `renderApprovalWorkflowScreen(viewModel)` pattern in `apps/desktop-ui/src/`. The demo slice surfaces a small, deterministic Notion-style preview built from the canonical `BlockDocument` types already implemented under `EDUOPS-DEC-067` (`crates/eduops_domain/src/editor_bridge/mod.rs`, all six bridge anchors `TC-M3-EDITOR-BRIDGE-001..006` at `fdc62d0`/`076ecb9`/`e58b238`/`e10d5aa`/`cb7f5ce`/`3bf3c99`).

The bridge specification anchor family pins the **data direction** (toolkit-neutral fixture JSON ↔ canonical `BlockDocument`). This specification pins the **render direction** for a Notion-style preview produced from that canonical structure, scoped to a fixture-local read-only preview screen — not an editor. Without a pinned render contract, a future RED test could accidentally couple to a specific editor runtime, a `contenteditable` substrate, an IME capture, a Tauri-runtime invocation, or a real assets/fonts/image network fetch.

This specification closes that prerequisite gap by defining:

1. the authorized fixture-local render boundary;
2. the input contract (a deterministic toolkit-neutral demo-slice view model whose `blocks[]` mirror the canonical `BlockDocument`/`EditorBlock` shape implemented by TC-001/TC-002);
3. the closed block-render rules for the five M3 baseline `BlockPayload` kinds (heading, paragraph, checklist, code, table); under v0.2.0/R2, five additional text-only fixture-local extended kinds (Mermaid, decision, reflection, report-placeholder, reference) admitted strictly as inert text-only rendering with no runtime dependency, no remote/local asset load, and no executable behavior; and, under v0.3.0/R3, three additional inert metadata-only fixture-local kinds (image, asset, experiment) admitted strictly as escaped metadata text rendering with no `src`/`url`/`path`/binary key admitted, no asset/image/font/file load, no remote/local read, and no executable behavior;
4. the expected deterministic HTML render output shape per block class (containers, ARIA labels, `data-*` attributes, and the no-live-action / no-network / no-credential structural invariants);
5. fixture validation rules and the redaction policy;
6. the future render-module / test bucket / fixture file placement boundary;
7. acceptance and non-claim boundaries for the future RED/GREEN cycle.

## 2. Authorized fixture-local render boundary

The future demo slice render shall live under the existing `apps/desktop-ui/` boundary. The only render module path admitted by this contract v0.1.0 is:

```text
apps/desktop-ui/src/notionStyleDemoSliceRender.mjs
```

The only test bucket path admitted by this contract v0.1.0 is:

```text
apps/desktop-ui/tests/notion-style-demo-slice-render.test.mjs
```

This placement is the natural sibling of `apps/desktop-ui/src/desktopHomeRender.mjs` plus `apps/desktop-ui/tests/desktop-home-render.test.mjs` and `apps/desktop-ui/src/approvalWorkflowRender.mjs` plus `apps/desktop-ui/tests/m7-approval-ux-render.test.mjs`. No additional sibling root is contemplated by this contract.

Rules:

1. Every render-relevant fixture path shall be repo-relative and stay inside `apps/desktop-ui/`. No filesystem write or read shall escape the desktop-ui boundary.
2. The render module shall be a pure `.mjs` ECMAScript module with no `import` other than `node:` built-ins and existing `apps/desktop-ui/src/*.mjs` siblings. No npm dependency may be added.
3. The render module shall not call `fetch`, `XMLHttpRequest`, `WebSocket`, `navigator.*`, `process.*`, the Tauri IPC bridge, the filesystem, `Date.now`, `Math.random`, or any clock/RNG source.
4. The render module shall not embed raw credentials, raw repository URLs, raw email addresses, GitHub PAT prefixes (`ghp_`/`github_pat_`), SSH PEM material, URL credential form (`://<authority-with-@>`), or any other live-secret form.
5. The render module shall not load remote images, remote fonts, remote stylesheets, or any remote asset. The five M3 baseline payload kinds, the v0.2.0/R2 extended kinds (Mermaid, decision, reflection, report-placeholder, reference), and the v0.3.0/R3 inert metadata-only kinds (image, asset, experiment) shall render as text-only HTML. The v0.3.0/R3 image and asset kinds are explicitly inert metadata-only: their payloads MUST NOT carry any `src`/`url`/`path`/`href`/`data`/`bytes`/`blob` key, MUST NOT trigger any filesystem read, MUST NOT trigger any remote/local image, font, asset, or binary load, and MUST NOT emit an `<img>`/`<picture>`/`<source>`/`<video>`/`<audio>`/`<embed>`/`<object>`/`<iframe>` element or any other element that would direct the consumer to fetch a resource; their HTML output is restricted to escaped metadata text inside `<section>`/`<p>` containers. The v0.3.0/R3 experiment kind is similarly inert metadata-only: it carries no executable behavior, no live run, and no remote attestation.

The future RED test bucket MAY take one of two equally acceptable shapes:

- **Inline view model:** the test constructs the demo-slice view model inline as a JavaScript object literal and invokes `renderNotionStyleDemoSliceScreen(model)`. In this shape no new fixture JSON artifact is authored under §2.
- **Committed fixture artifact:** the test loads a controlled JSON fixture under `apps/desktop-ui/tests/fixtures/notion-style-demo-slice/<name>.json` and asserts the same render invariants. In this shape one or more new fixture JSON artifacts are authored under §2 rules and §5 validation.

## 3. Input contract: toolkit-neutral demo-slice view model

The input is a closed-key JavaScript object literal called the **demo-slice view model**. The view model shall contain these keys (alphabetical order when serialized as canonical JSON):

| Key | Type | Required | Meaning |
|---|---|---|---|
| `auditEventId` | string | yes | Stable audit reference produced by an upstream fixture; must be redaction-clean per §5. |
| `blocks` | array | yes | Ordered list of demo-slice blocks per §3.1. The list mirrors the canonical `BlockDocument.blocks` slice produced by the bridge family. |
| `documentId` | string | yes | Stable document identifier; must be redaction-clean per §5. |
| `liveExternalAction` | boolean | yes | Must be the hardcoded literal `false`. |
| `networkRequestEnabled` | boolean | yes | Must be the hardcoded literal `false`. |
| `noLiveActionBannerText` | string | yes | Short fixture text rendered in the `data-section="no-live-action"` banner. |
| `ownerScope` | string | yes | One of `assignment` / `workspace` / `knowledge` / `report_templates` (mirrors the canonical `BlockDocument.owner_scope` token set). |
| `productName` | string | yes | Fixture product label rendered in the header; default `"EduOps Desktop"`. |
| `runtimeBoundary` | string | yes | Must be the literal `"fixture-local"`. |
| `schemaVersion` | string | yes | Must be the canonical `BLOCK_SCHEMA_VERSION` token (`"0.1.0"` — unchanged across the v0.1.0 and v0.2.0/R2 cycles because the envelope itself is a strict superset extension that only widens the `kind` enum). |
| `screenTitle` | string | yes | Short fixture title rendered as `<h1>` content of the demo slice. |

Any other top-level key shall be a **fixture authoring error** and shall be rejected by the future RED test (no silent extension).

### 3.1 Block object shape

Each entry in `blocks[]` is a flat object (no nested arrays except the structural list members defined per block kind). The object shall contain these keys (alphabetical order when serialized as canonical JSON):

| Key | Type | Required | Meaning |
|---|---|---|---|
| `blockId` | string | yes | Mirrors canonical `EditorBlock.block_id`; redaction-clean per §5. |
| `kind` | string | yes | One of `heading` / `paragraph` / `checklist` / `code` / `table` (the five M3 baseline payload kinds); or, under v0.2.0/R2, one of `mermaid` / `decision` / `reflection` / `report-placeholder` / `reference` (the five text-only extended kinds — see §3.2 and §3.3); or, under v0.3.0/R3, one of `image` / `asset` / `experiment` (the three inert metadata-only kinds — see §3.4). |
| `orderKey` | string | yes | Zero-padded decimal string (mirrors the TC-002 export convention). |
| `payload` | object | yes | Closed-key per-kind payload per §3.2. |

Any other key on a block object shall be a **fixture authoring error** and shall be rejected by the future RED test.

### 3.2 Per-kind payload shape

| Kind | Required payload keys | Render behavior (per §4) |
|---|---|---|
| `heading` | `level` (integer 1..6), `text` (string) | Renders as `<h{level}>` inside a `<section data-block-kind="heading">` wrapper. |
| `paragraph` | `text` (string) | Renders as `<p>` inside a `<section data-block-kind="paragraph">` wrapper. |
| `checklist` | `items` (array of `{ checked: boolean, text: string }`) | Renders as `<ul data-block-kind="checklist">` with one `<li>` per item; `aria-checked="true"`/`"false"` mirrors `checked`; checkbox glyph is text-only (`[x]` / `[ ]`). |
| `code` | `language` (string), `lines` (array of strings) | Renders as `<pre data-block-kind="code" data-language="<lang>"><code>`…`</code></pre>` with one `<span data-line>` per line; no syntax highlighting and no executable behavior. |
| `table` | `header` (array of strings), `rows` (array of arrays of strings) | Renders as `<table data-block-kind="table">` with one `<thead><tr><th>` row and one `<tbody><tr><td>` row per `rows[i]`. |

Any other key on a payload object shall be a **fixture authoring error**. Any block whose `payload` does not match its `kind` shall be a **fixture authoring error**.

### 3.3 v0.2.0/R2 extended text-only payload shapes

Under `EDUOPS-DEC-NOTION-STYLE-DEMO-SLICE-R2` (owner-authority 2026-05-30), five additional text-only block kinds are admitted. Each extended kind is rendered strictly as inert HTML text with no runtime dependency, no external library invocation, no diagram/graph/highlight processing, no asset/image/font load, and no executable behavior. The same redaction policy in §5 applies to every text field.

| Kind | Required payload keys | Render behavior |
|---|---|---|
| `mermaid` | `source` (string) | Renders as `<section data-block-kind="mermaid">` containing `<pre data-block-kind="mermaid" data-inert="true"><code>{escaped source}</code></pre>`. The diagram source is held only as escaped text; no Mermaid library is loaded or invoked. The contract explicitly forbids any "render as diagram" behavior. |
| `decision` | `title` (string), `status` (string in `{proposed, accepted, rejected, superseded}`), `summary` (string) | Renders as `<section data-block-kind="decision">` with `<h2 data-decision-title>{escaped title}</h2>`, `<p data-decision-status>decision_status={status}</p>`, and `<p data-decision-summary>{escaped summary}</p>`. Any other `status` token shall be rejected as `NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN`. |
| `reflection` | `prompt` (string), `body` (string) | Renders as `<section data-block-kind="reflection">` with `<p data-reflection-prompt>{escaped prompt}</p>` and `<p data-reflection-body>{escaped body}</p>`. |
| `report-placeholder` | `label` (string), `placeholder` (string) | Renders as `<section data-block-kind="report-placeholder">` with `<p data-report-placeholder-label>{escaped label}</p>` and `<p data-report-placeholder-text>{escaped placeholder}</p>`. The block represents a typed slot reserved for future report content; no actual report fetch is performed. |
| `reference` | `label` (string), `target` (string) | Renders as `<section data-block-kind="reference">` with `<p data-reference-label>{escaped label}</p>` and `<p data-reference-target>reference_target={escaped target}</p>`. The `target` field shall be a non-URL identifier (e.g., a block-id, knowledge-node id, or local doc id). Any raw HTTPS/HTTP/SSH URL form, raw email, GitHub PAT prefix, URL credential form, or SSH PEM blob in `target` (or in any other R2 text field) shall be rejected as `NOTION_DEMO_SLICE_RAW_SECRET_REJECTED` per §5. |

Image, asset, and experiment block kinds enumerated in [Notion-Style Editing Requirements Profile](notion-style-editing-requirements-profile.md) §3 are admitted under v0.3.0/R3 strictly as inert metadata-only kinds per §3.4 — no binary/asset/remote-load semantics are authorized by this fixture-local contract.

### 3.4 v0.3.0/R3 inert metadata-only payload shapes

Under `EDUOPS-DEC-NOTION-STYLE-DEMO-SLICE-R3` (owner-authority 2026-05-30), three additional inert metadata-only block kinds are admitted. Each kind is rendered strictly as escaped metadata text inside `<section>` and `<p>` containers, with NO `<img>`/`<picture>`/`<source>`/`<video>`/`<audio>`/`<embed>`/`<object>`/`<iframe>` element emitted, NO `src`/`url`/`path`/`href`/`data`/`bytes`/`blob` payload key admitted, NO asset/image/font/binary loader runtime adopted, NO Mermaid renderer adopted, NO filesystem read, NO remote/local read, NO live attestation, and NO executable behavior. The same redaction policy in §5 applies to every text field.

| Kind | Required payload keys | Render behavior |
|---|---|---|
| `image` | `assetId` (string), `alt` (string), `caption` (string), `status` (string in `{placeholder, pending-asset-authority, redacted}`) | Renders as `<section data-block-kind="image" data-inert="true">` with `<p data-image-asset-id>image_asset_id={escaped assetId}</p>`, `<p data-image-alt>{escaped alt}</p>`, `<p data-image-caption>{escaped caption}</p>`, and `<p data-image-status>image_status={escaped status}</p>`. The block represents an inert image metadata placeholder; no image is fetched, loaded, decoded, or rendered as a bitmap/vector. `assetId` shall be a non-URL identifier (e.g., a content-addressed hash slug, a local block-id, or a fixture-id). Any other `status` token shall be rejected as `NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN`. |
| `asset` | `assetId` (string), `label` (string), `mediaKind` (string in `{pdf, document, spreadsheet, archive, other}`), `status` (string in `{placeholder, pending-asset-authority, redacted}`) | Renders as `<section data-block-kind="asset" data-inert="true">` with `<p data-asset-id>asset_id={escaped assetId}</p>`, `<p data-asset-label>{escaped label}</p>`, `<p data-asset-media-kind>asset_media_kind={escaped mediaKind}</p>`, and `<p data-asset-status>asset_status={escaped status}</p>`. The block represents an inert asset reference placeholder; no file is opened, read, downloaded, parsed, or rendered. `assetId` shall be a non-URL identifier. Any other `mediaKind` or `status` token shall be rejected as `NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN`. |
| `experiment` | `experimentId` (string), `title` (string), `status` (string in `{planned, running, completed, abandoned}`), `summary` (string) | Renders as `<section data-block-kind="experiment" data-inert="true">` with `<h2 data-experiment-title>{escaped title}</h2>`, `<p data-experiment-id>experiment_id={escaped experimentId}</p>`, `<p data-experiment-status>experiment_status={escaped status}</p>`, and `<p data-experiment-summary>{escaped summary}</p>`. The block represents an inert experiment metadata placeholder; no run is launched, no scheduler is invoked, no attestation is fetched, and no runtime is contacted. Any other `status` token shall be rejected as `NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN`. |

Image, asset, and experiment payload objects shall be closed-key per §5 rule 1 — any `src`/`url`/`path`/`href`/`data`/`bytes`/`blob` key, or any other key outside the per-kind required-key set listed above, shall be rejected as `NOTION_DEMO_SLICE_UNKNOWN_KEY`. Any raw HTTPS/HTTP/SSH URL, raw email, GitHub PAT prefix, URL credential form, or SSH PEM blob in any v0.3.0/R3 text field shall be rejected as `NOTION_DEMO_SLICE_RAW_SECRET_REJECTED` per §5.

## 4. Expected deterministic render output

The future `renderNotionStyleDemoSliceScreen(model)` function shall produce a deterministic string of HTML following the existing `desktopHomeRender.mjs` style. The render output shall obey these invariants:

1. **Top wrapper.** The root element shall be `<main id="notion-style-demo-slice" data-live-external-action="false" data-runtime-boundary="fixture-local" data-owner-scope="<ownerScope>">`. The closing `</main>` tag shall appear exactly once.
2. **Sections present exactly once.** The render shall contain exactly one of each `data-section` marker: `header`, `no-live-action`, `block-stream`, `diagnostics-panel`.
3. **Header section.** The header section shall include `<h1>` with the HTML-escaped `screenTitle`, a paragraph line `product_name=<productName>`, and a paragraph line `schema_version=<schemaVersion>`. The header section shall carry `aria-label`.
4. **No-live-action banner.** The no-live-action section shall carry `role="status"`, `aria-label`, the literal substrings `live_external_action=false`, `runtime_boundary=fixture-local`, `network_request_enabled=false`, and the HTML-escaped `noLiveActionBannerText`.
5. **Block stream.** The block stream section shall contain one immediate-child `<section data-block-kind="<kind>" data-block-id="<blockId>" data-order-key="<orderKey>">` per entry in `blocks[]`, in the order they appear in `blocks[]` (no re-sort). Block-kind specific structural rules per §3.2 (M3 baseline kinds), §3.3 (v0.2.0/R2 extended text-only kinds), and §3.4 (v0.3.0/R3 inert metadata-only kinds). For every v0.3.0/R3 inert metadata-only block (`image` / `asset` / `experiment`), the block wrapper shall additionally carry `data-inert="true"`, and the wrapper shall NOT contain any `<img>`/`<picture>`/`<source>`/`<video>`/`<audio>`/`<embed>`/`<object>`/`<iframe>` descendant.
6. **Diagnostics panel.** The diagnostics panel section shall include `<dl>` rows for `document_id=<documentId>`, `owner_scope=<ownerScope>`, `audit_event_id=<auditEventId>`, `block_count=<blocks.length>`, and `runtime_boundary=fixture-local`.
7. **HTML escaping.** Every dynamic value emitted into HTML text or attribute content shall pass through the same HTML escape helper used by `desktopHomeRender.mjs` (`&` → `&amp;`, `<` → `&lt;`, `>` → `&gt;`, `"` → `&quot;`). No raw user-supplied bytes shall be interpolated unescaped.
8. **Determinism.** Two invocations with identical view models shall produce byte-identical output. The function shall not depend on insertion order beyond array order, on Map iteration, on clocks, or on RNG sources.
9. **No raw secret or PII surface.** The rendered output shall not contain any substring matching the redaction patterns in §5.
10. **No live action.** The rendered output shall hardcode the literal substring `live_external_action=false`. The function shall not import, call, or depend on any Tauri IPC, network, filesystem, credential, or remote API.

## 5. Fixture authoring validation rules and redaction policy

The future RED test shall reject every fixture that violates any of these rules before any render invocation:

1. **Closed-key envelope.** Any unknown top-level key on the view model or on a block object shall be rejected as `NOTION_DEMO_SLICE_UNKNOWN_KEY`.
2. **Required keys present.** Any missing required key shall be rejected as `NOTION_DEMO_SLICE_REQUIRED_KEY_MISSING`.
3. **Token enums.** Any token outside the admitted sets (`ownerScope`; `kind`; the v0.2.0/R2 `decision.status` enum `{proposed, accepted, rejected, superseded}`; the v0.3.0/R3 `image.status` enum `{placeholder, pending-asset-authority, redacted}`; the v0.3.0/R3 `asset.mediaKind` enum `{pdf, document, spreadsheet, archive, other}`; the v0.3.0/R3 `asset.status` enum `{placeholder, pending-asset-authority, redacted}`; and the v0.3.0/R3 `experiment.status` enum `{planned, running, completed, abandoned}`) shall be rejected as `NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN`.
4. **No-live invariants.** Any non-`false` value for `liveExternalAction` or `networkRequestEnabled` shall be rejected as `NOTION_DEMO_SLICE_NO_LIVE_INVARIANT_VIOLATED`. Any non-`"fixture-local"` value for `runtimeBoundary` shall be rejected as `NOTION_DEMO_SLICE_RUNTIME_BOUNDARY_VIOLATED`.
5. **Schema version.** Any `schemaVersion` other than the canonical `BLOCK_SCHEMA_VERSION` shall be rejected as `NOTION_DEMO_SLICE_UNSUPPORTED_SCHEMA_VERSION`.
6. **Redaction scan.** Any text-bearing field (`screenTitle`, `noLiveActionBannerText`, `auditEventId`, `documentId`, `productName`, every block `blockId`, every payload `text` / `language` / `lines[i]` / `items[i].text` / `header[i]` / `rows[i][j]`; under v0.2.0/R2 every `source` / `title` / `summary` / `prompt` / `body` / `label` / `placeholder` / `target`; and under v0.3.0/R3 every `assetId` / `alt` / `caption` / `label` / `experimentId` / `summary`) shall be scanned for raw GitHub PAT prefix (`ghp_`/`github_pat_`), URL credential form (`://<authority-with-@>`), raw HTTPS/HTTP/SSH URL, raw email (`<local>@<host>.<tld>`), SSH PEM blob (`-----BEGIN`), and any hit shall be rejected as `NOTION_DEMO_SLICE_RAW_SECRET_REJECTED`. Korean text shall be NFC-normalized at the fixture-authoring layer (no full-Unicode NFC dependency adopted by this spec).
7. **Block kind / payload coherence.** A block whose `payload` shape does not match its `kind` per §3.2, §3.3, or §3.4 shall be rejected as `NOTION_DEMO_SLICE_KIND_PAYLOAD_MISMATCH`.
8. **Heading level range.** Any `level` outside `1..6` on a `heading` block shall be rejected as `NOTION_DEMO_SLICE_HEADING_LEVEL_OUT_OF_RANGE`.
9. **Determinism.** Two identical fixtures shall produce byte-identical render output (asserted by the future RED test).

Diagnostics shall never echo offending raw bytes back to the caller; rejection messages shall reuse the rejection code only, mirroring the `BlockDocumentError::new(code)` pattern used by the bridge family (per [M7 student local-checkout reader STD addendum]() pattern, rejection messages are code-only).

## 6. Future test bucket / module / fixture file placement boundary

| Artifact | Placement |
|---|---|
| Render module | `apps/desktop-ui/src/notionStyleDemoSliceRender.mjs` |
| RED/GREEN test bucket | `apps/desktop-ui/tests/notion-style-demo-slice-render.test.mjs` |
| Optional committed fixture JSON | `apps/desktop-ui/tests/fixtures/notion-style-demo-slice/` |
| Optional companion state module | not contemplated by v0.1.0 |

The future RED test shall invoke `renderNotionStyleDemoSliceScreen(model)` directly. The future module shall be exposed via `export function renderNotionStyleDemoSliceScreen(model)` mirroring the `renderDesktopHomeScreen(model)` export pattern in `desktopHomeRender.mjs`.

The future module shall not modify `apps/desktop-ui/src/desktopHomeRender.mjs`, `apps/desktop-ui/src/approvalWorkflowRender.mjs`, `apps/desktop-ui/src/approvalWorkflow.mjs`, `apps/desktop-ui/src/main.ts`, `apps/desktop-ui/package.json`, `apps/desktop-ui/scripts/`, or any `crates/**` source/test file. No npm dependency, no Cargo dependency, no lockfile, and no build script change is admitted.

## 7. Acceptance and non-claim boundaries

Acceptance of this v0.3.0 specification:

- pins the toolkit-neutral fixture-local demo-slice view model envelope per §3;
- pins the closed per-kind payload shape for the five M3 baseline `BlockPayload` kinds per §3.2;
- pins the closed per-kind payload shape for the five v0.2.0/R2 extended text-only kinds (Mermaid, decision, reflection, report-placeholder, reference) per §3.3;
- pins the closed per-kind payload shape for the three v0.3.0/R3 inert metadata-only kinds (image, asset, experiment) per §3.4;
- pins the deterministic render output invariants per §4 (including extended-kind structural rules and the v0.3.0/R3 `data-inert="true"` wrapper marker plus the forbidden-descendant invariant covering `<img>`/`<picture>`/`<source>`/`<video>`/`<audio>`/`<embed>`/`<object>`/`<iframe>`);
- pins the fixture authoring validation rules and redaction policy per §5 (including the v0.2.0/R2 `decision.status` enum, the v0.3.0/R3 `image.status` / `asset.status` / `asset.mediaKind` / `experiment.status` enums, and the redaction scan over every extended and inert text-bearing field);
- pins the render-module / test bucket / fixture file placement boundary per §6;
- preserves every bridge specification §2.2 non-claim and every prior TC-001..006 acceptance-boundary item;
- records the owner R1 decision `EDUOPS-DEC-NOTION-DEMO-SLICE-R1` (2026-05-30), the owner R2 decision `EDUOPS-DEC-NOTION-STYLE-DEMO-SLICE-R2` (2026-05-30), and the owner R3 decision `EDUOPS-DEC-NOTION-STYLE-DEMO-SLICE-R3` (2026-05-30) authorizing this conservative inert metadata-only widening under existing local-safe `EDUOPS-DEC-067` boundary.

Acceptance of this specification does **not**:

- author additional fixture JSON artifacts beyond those required by an admitted kind-set;
- author additional RED test buckets beyond those required by an admitted kind-set;
- adopt any npm package, Cargo dependency, lockfile entry, or build/script step;
- adopt an editor toolkit runtime (Tiptap, ProseMirror, Lexical, Markdown-first, Monaco, custom WYSIWYG, contenteditable substrate, or any rich-text framework) — the editor toolkit selection authority recorded in [M3 editor adapter bridge specification gap closure](../06-implementation/m3-bridge-spec-blocker.md) §2 and [Editor Stack Trade Study](editor-stack-trade-study.md) remains non-delegable;
- adopt a Mermaid renderer library, syntax highlighter, DOM/contenteditable substrate, asset/image loader, image decoder, font loader, video/audio player, file dialog, filesystem-reader runtime, network client, or any other runtime dependency — Mermaid block content under §3.3 is held strictly as escaped inert text, and v0.3.0/R3 image / asset / experiment block content under §3.4 is held strictly as escaped inert metadata text with no `src`/`url`/`path`/`href`/`data`/`bytes`/`blob` key admitted and no `<img>`/`<picture>`/`<source>`/`<video>`/`<audio>`/`<embed>`/`<object>`/`<iframe>` element emitted;
- invoke a real Tauri runtime, desktop window, OS IME capture, screenshot, screen-recording, host runtime install, installer publication, Git command, credential lookup, network call, remote action, repository administration, submission/provisioning state promotion, evaluation authority, DEMO-1 acceptance, or user-managed external-repo action;
- enumerate any additional block kind beyond the five M3 baseline payload kinds, the five v0.2.0/R2 text-only extended kinds, and the three v0.3.0/R3 inert metadata-only kinds (image / asset / experiment under v0.3.0/R3 are explicitly held to escaped metadata text only — any further widening that would admit real asset loading, real image decoding, real experiment execution, or any binary/remote behavior remains deferred to a later `EDUOPS-DEC-NOTION-STYLE-DEMO-SLICE-R*` ≥ R4 owner-authority cycle, which would also need separate dependency/runtime authority);
- enumerate any editor-action (insert / update / delete / move / journal / validate / rollback) behavior — this specification is the **render direction only**; the editor-action data direction is already pinned by the bridge anchor family (TC-001..006).

## 8. Change log

| Version | Date | Change |
|---|---|---|
| 0.1.0 | 2026-05-30 | Initial draft authored under `EDUOPS-DEC-NOTION-DEMO-SLICE-R1` (owner R1 decision 2026-05-30) and `EDUOPS-DEC-067` local-safe authority for the future Notion-style desktop demo slice fixture-local render contract. Defines the demo-slice view model envelope, the five M3 baseline per-kind payload shapes (heading / paragraph / checklist / code / table), the deterministic HTML render invariants, the redaction policy, the future render-module / test bucket / fixture file placement boundary, and explicit non-claims. Mirrors the toolkit-neutral fixture pattern established by [Editor Adapter Bridge TC-001 Fixture Source Contract Specification](editor-adapter-bridge-tc-001-fixture-source-contract-specification.md) v0.1.0 onward. This is a docs/control specification only — no fixture artifact authored, no render module authored, no test bucket authored, no source/test/dependency file modified, and no human-authority item closed. |
| 0.2.0 | 2026-05-30 | Conservative R2 widening authored under `EDUOPS-DEC-NOTION-STYLE-DEMO-SLICE-R2` (owner R2 decision 2026-05-30) and existing `EDUOPS-DEC-067` local-safe authority. Adds §3.3 enumerating five additional text-only extended block kinds (`mermaid`, `decision`, `reflection`, `report-placeholder`, `reference`) with closed per-kind payload shapes and inert text-only render behavior. Extends §5 to admit the `decision.status` token enum (`{proposed, accepted, rejected, superseded}`) and to apply the same redaction scan to every R2 text-bearing payload field. Preserves the canonical `BLOCK_SCHEMA_VERSION` token at `"0.1.0"` because the envelope itself is a strict superset extension (only the `kind` enum is widened; no closed-key envelope key added, removed, or retyped). Image / asset / experiment kinds remain explicitly deferred to a later `EDUOPS-DEC-NOTION-STYLE-DEMO-SLICE-R*` ≥ R3 owner-authority cycle. No editor toolkit runtime adopted, no Mermaid renderer adopted, no syntax highlighter adopted, no asset/image loader adopted, no npm/Cargo dependency adopted, no lockfile entry, no build/script step, no DOM/contenteditable substrate, no real Tauri runtime invocation, no DEMO-1 acceptance, no credential resolution, no network call, no remote action, no `crates/**` source/test file modified. |
| 0.3.0 | 2026-05-30 | Conservative R3 widening authored under `EDUOPS-DEC-NOTION-STYLE-DEMO-SLICE-R3` (owner R3 decision 2026-05-30) and existing `EDUOPS-DEC-067` local-safe authority. Adds §3.4 enumerating three additional inert metadata-only block kinds (`image`, `asset`, `experiment`) with closed per-kind payload shapes (image: `assetId` / `alt` / `caption` / `status`; asset: `assetId` / `label` / `mediaKind` / `status`; experiment: `experimentId` / `title` / `status` / `summary`) and inert metadata-only render behavior. Each v0.3.0/R3 block wrapper carries `data-inert="true"` and emits no `<img>`/`<picture>`/`<source>`/`<video>`/`<audio>`/`<embed>`/`<object>`/`<iframe>` descendant. No `src`/`url`/`path`/`href`/`data`/`bytes`/`blob` payload key is admitted (those are rejected as `NOTION_DEMO_SLICE_UNKNOWN_KEY`). Extends §5 to admit the `image.status` enum `{placeholder, pending-asset-authority, redacted}`, the `asset.mediaKind` enum `{pdf, document, spreadsheet, archive, other}`, the `asset.status` enum `{placeholder, pending-asset-authority, redacted}`, and the `experiment.status` enum `{planned, running, completed, abandoned}`; extends the redaction scan to every R3 text-bearing payload field (`assetId` / `alt` / `caption` / `label` / `experimentId` / `summary`). Preserves the canonical `BLOCK_SCHEMA_VERSION` token at `"0.1.0"` because the envelope itself is a strict superset extension (only the `kind` enum is widened; no closed-key envelope key added, removed, or retyped). Real asset loading, real image decoding, real experiment execution, and any binary/remote behavior remain explicitly deferred to a later `EDUOPS-DEC-NOTION-STYLE-DEMO-SLICE-R*` ≥ R4 owner-authority cycle. No editor toolkit runtime adopted, no Mermaid renderer adopted, no syntax highlighter adopted, no asset/image loader runtime adopted, no image decoder adopted, no file dialog adopted, no filesystem-reader runtime adopted, no network client adopted, no npm/Cargo dependency adopted, no lockfile entry, no build/script step, no DOM/contenteditable substrate, no real Tauri runtime invocation, no DEMO-1 acceptance, no credential resolution, no network call, no remote action, no `crates/**` source/test file modified. |
