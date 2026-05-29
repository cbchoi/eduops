---
title: Editor Adapter Bridge TC-005 Fixture Source Contract Specification
document_id: EDUOPS-EDITOR-ADAPTER-BRIDGE-TC-005-FIXTURE-SOURCE-CONTRACT-SPECIFICATION
version: 0.1.0
status: draft
date: 2026-05-29
owner: develop
quality_context: ISO 9001 draft documented information
traceability:
  upstream:
    - EDUOPS-EDITOR-ADAPTER-BRIDGE-SPECIFICATION
    - EDUOPS-EDITOR-ADAPTER-BRIDGE-TC-001-FIXTURE-SOURCE-CONTRACT-SPECIFICATION
    - EDUOPS-EDITOR-ADAPTER-BRIDGE-TC-002-FIXTURE-SOURCE-CONTRACT-SPECIFICATION
    - EDUOPS-EDITOR-ADAPTER-BRIDGE-TC-003-FIXTURE-SOURCE-CONTRACT-SPECIFICATION
    - EDUOPS-EDITOR-ADAPTER-BRIDGE-TC-004-FIXTURE-SOURCE-CONTRACT-SPECIFICATION
    - EDUOPS-DEC-067
    - SWENG-EDUTECH-MODULE-LAYOUT
    - SWENG-EDUTECH-BLOCK-SCHEMA
  gaps_recorded:
    - Toolkit-neutral fixture validation-request JSON input shape prerequisite for the `TC-M3-EDITOR-BRIDGE-005` validation fail-closed RED test bucket
---

# Editor Adapter Bridge TC-005 Fixture Source Contract Specification

## 0. Document scope

This specification defines only the controlled HOW-level toolkit-neutral fixture validation-request JSON input contract that the future [Editor Adapter Bridge Specification](editor-adapter-bridge-specification.md) §12 `TC-M3-EDITOR-BRIDGE-005` RED test bucket may consume. The target behavior is the bridge specification §9 validation hooks and §10 error/rollback model: before an operation candidate is accepted, the bridge/application-core boundary runs validation hooks (schema-version, block-id uniqueness and scope-prefix, required-block presence and checklist state, privacy-class visibility, export-binding and unsupported-block warning, code/table payload, Korean NFC check, path/owner-scope, and no-live-action / adapter-mode gates), and the §12 anchor states the fail-closed expectation: "Duplicate IDs, unsupported schema, unsupported node loss, and privacy/export violations return validation errors or explicit warnings."

This document does **not**:

- author any fixture JSON artifact under `fixtures/editor_adapter_bridge/`;
- author the future `TC-M3-EDITOR-BRIDGE-005` RED/GREEN test bucket at `crates/eduops_domain/tests/m3_editor_bridge_005_validation_fail_closed.rs`;
- modify the existing `crates/eduops_domain/src/editor_bridge/mod.rs` module;
- modify the existing canonical `EditOperationKind`, `EditOperation`, `DocumentJournalState`, `replay_journal`, `BlockDocument`, `EditorBlock`, or `BlockPayload` types/functions;
- adopt or install any editor toolkit runtime (Tiptap, ProseMirror, Lexical, Markdown-first, Monaco, or custom);
- invoke a real Tauri runtime, desktop window, operating-system IME capture, screenshot, screen-recording, host runtime install, installer publication, Git command, credential lookup, network call, remote action, repository administration, submission/provisioning state promotion, evaluation authority, DEMO-1 acceptance, or user-managed external-repo action.

Acceptance of this specification is acceptance of the **fixture source contract only**. Fixture JSON authoring, bridge validation implementation, RED/GREEN test authoring, GREEN implementation, companion STD/RTM addenda, and any real editor/runtime evidence remain separately gated Ralph follow-ups, and each must preserve every bridge specification §2.2 non-claim.

## 1. Purpose

The bridge specification §12 anchor `TC-M3-EDITOR-BRIDGE-005` requires that duplicate IDs, unsupported schema, unsupported node loss, and privacy/export violations return validation errors or explicit warnings, and §10 requires fail-closed behavior (reject the operation candidate / preserve the prior canonical snapshot) for hard failures while allowing an explicit lossy warning only when the validation profile permits. Bridge specification §9 enumerates the hook points but does not define a deterministic fixture validation-request shape. Without a pinned input contract, a future RED test could accidentally couple to a specific editor runtime, a hidden validation order, or a vendor diagnostic object.

This specification closes that prerequisite gap by defining:

1. the authorized fixture-data boundary;
2. the input contract (a deterministic toolkit-neutral validation-request JSON envelope carrying a canonical-document snapshot and a validation profile);
3. the closed block object shape under validation;
4. the expected per-hook fail-closed-error vs explicit-warning behavior and the deterministic finding shape;
5. fixture validation rules;
6. the future test bucket / module / fixture file placement boundary;
7. acceptance and non-claim boundaries for the future RED/GREEN cycle.

## 2. Authorized fixture-data boundary

The only fixture root admitted by this contract v0.1.0 is:

```text
fixtures/editor_adapter_bridge/tc-005-validation-fail-closed/
```

This root is the natural sibling of the `tc-001-canonical-node-export/`, `tc-002-canonical-state-import/`, `tc-003-journal-operation-derivation/`, and `tc-004-korean-composition-suppression/` roots and is the appropriate placement for the `TC-M3-EDITOR-BRIDGE-005` anchor under the bridge fixture-data placement recorded in [Module and Package Layout](module-and-package-layout.md) §7. Adding a sibling root for `TC-M3-EDITOR-BRIDGE-006` requires a separate later contract or version bump.

Rules:

1. Every fixture JSON path shall be repo-relative and start with `fixtures/editor_adapter_bridge/`.
2. Every fixture JSON path shall use `/` separators and shall not contain `..`, absolute-path syntax, drive prefixes, NUL bytes, or shell metacharacter semantics.
3. Fixture JSON content shall be UTF-8; committed Korean text fields shall be NFC-normalized except where a fixture deliberately exercises the §9 Korean NFC check, in which case the non-NFC content is the controlled negative input and the expected finding is recorded.
4. Fixture JSON shall not contain raw credentials, raw repository URLs with credentials, raw email addresses, GitHub PAT prefixes (`ghp_`/`github_pat_`), SSH PEM material, or any other live-secret form.
5. Fixture JSON shall not contain instructions to perform a network call, a Git command, a credential lookup, a desktop launch, an OS IME capture, a screenshot, a host-runtime install, an installer publication, or any user-managed external-repo action.

The future TC-005 RED test bucket MAY take one of two equally acceptable shapes:

- **In-memory validation request:** the test constructs the fixture validation-request JSON inline as a Rust string literal and invokes the future validation function. In this shape no new fixture JSON artifact is authored under §2.
- **Committed fixture artifact:** the test loads a controlled fixture JSON at `fixtures/editor_adapter_bridge/tc-005-validation-fail-closed/<name>.json` and asserts the same finding / disposition invariants. In this shape one or more new fixture JSON artifacts are authored under §2 rules and §5 validation.

## 3. Input contract: toolkit-neutral validation-request JSON envelope

The top-level object shall use a closed-key envelope. The top-level object shall contain these keys in alphabetical order when serialized as canonical JSON:

| Key | Type | Rule |
|---|---|---|
| `blocks` | array | The canonical block snapshot under validation. Each element is a fixture block object per §3.1. May be empty to exercise required-block presence findings. |
| `document_id` | string | The target document identifier. Shall be a non-empty NFC string with no PII / no raw credential form. |
| `editor_kind` | string | Literal `fixture-toolkit-neutral`. |
| `owner_scope` | string | Closed-set token from `OwnerScope` canonical variants: one of `workspace`, `assignment`, `knowledge`. Drives the §9 path-scope / owner-scope validation. |
| `schema_version` | string | The block schema version asserted by the document. A value other than the supported canonical block schema version is the controlled negative input for the §9 schema-version hook. |
| `validation_profile` | string | Closed-set token controlling the §10 disposition: `strict` (unsupported nodes and lossy representations are fail-closed errors) or `lossy-warn` (unsupported nodes are downgraded to explicit warnings where §10 allows lossy representation). |

### 3.1 Fixture block object

Each element of `blocks[]` shall be a flat canonical block object with closed keys in alphabetical order, mirroring the TC-003 insert payload shape:

| Key | Type | Rule |
|---|---|---|
| `block_id` | string | The canonical block identifier. Duplicate `block_id` values across `blocks[]` are the controlled negative input for the §9 block-id uniqueness hook; a scope-prefix that does not match `owner_scope` is the controlled negative input for the scope-prefix hook. |
| `order_key` | string | Deterministic ordering key. |
| `parent_block_id` | string or null | Parent block reference or null. |
| `payload` | object | The canonical block payload (`{ "kind": ... }`) using one of the five M3 baseline kinds (`heading`, `paragraph`, `checklist`, `code`, `table`) or a deferred/unsupported kind token used to exercise the §9 unsupported-block hook. |
| `privacy_class` | string | Closed-set token from `PrivacyClass` canonical variants; a value inconsistent with the document/owner visibility policy is the controlled negative input for the §9 privacy-class hook. |
| `role` | string | The canonical block role string. |
| `validation_state` | string | Closed-set token from `ValidationState` canonical variants. |

The envelope shall not emit vendor-only authoritative fields, browser-native validation objects, DOM ranges, OS input-method state, document audit fields, owner-scope hierarchy beyond the single `owner_scope` token, assignment binding, manifest fields, or operation journal output fields. Those fields remain canonical-domain or runtime-only concepts outside this fixture contract.

## 4. Expected validation behavior and finding shape

### 4.1 Validation hook coverage

The future function shall evaluate the bridge specification §9 hooks deterministically over the supplied document snapshot:

- **schema-version** — an unsupported `schema_version` yields a fail-closed error (open read-only / fail closed; never silently migrate per §10);
- **block-id uniqueness and scope-prefix** — a duplicate `block_id` or a scope-prefix inconsistent with `owner_scope` yields a fail-closed error (reject before journal append per §10);
- **required-block presence and checklist state** — a missing required block or invalid checklist state yields a finding per the profile;
- **privacy-class visibility** — a privacy-class violation yields a validation error or explicit warning per the §12 anchor;
- **export-binding and unsupported-block** — an unsupported/deferred block kind yields a fail-closed error under `strict` or an explicit unsupported-block warning under `lossy-warn` per §10;
- **code/table payload** — a malformed code/table payload yields a finding;
- **Korean NFC check** — a text-bearing field that is not NFC-normalized yields a finding;
- **path-scope and owner-scope** — an out-of-scope materialization request yields a fail-closed error.

### 4.2 Finding shape and disposition

For each triggered hook the future function shall produce a deterministic finding with at least:

- a stable `rule_id` identifying the §9 hook;
- a `severity` ∈ {`error`, `warning`};
- a `target_block_id` (or a document-level marker when the finding is not block-scoped);
- a deterministic, byte-stable diagnostic reference that does not echo offending raw bytes.

The overall outcome shall record a deterministic `disposition` ∈ {`accepted`, `accepted-with-warnings`, `rejected`}:

- any `error`-severity finding yields `rejected` and the prior canonical snapshot is preserved (no canonical file mutation, no journal append) per §10;
- only `warning`-severity findings under a `lossy-warn` profile yield `accepted-with-warnings`;
- no triggered findings yields `accepted`.

The finding list and disposition shall be deterministic and order-stable for identical input. The future RED/GREEN row pins the exact public function signature and the exact `rule_id` token set; this contract pins the categories, severities, and dispositions.

## 5. Validation rules for fixture JSON authoring

Whether the future test bucket adopts the in-memory or committed-artifact shape, the fixture content shall pass these author-time checks:

1. Closed top-level key set per §3 (`blocks`, `document_id`, `editor_kind`, `owner_scope`, `schema_version`, `validation_profile`); top-level keys appear in alphabetical order; no unknown top-level keys.
2. Closed block key set per §3.1 (`block_id`, `order_key`, `parent_block_id`, `payload`, `privacy_class`, `role`, `validation_state`); block keys appear in alphabetical order; no unknown block keys.
3. `editor_kind == "fixture-toolkit-neutral"`.
4. `owner_scope` is one of `workspace`, `assignment`, `knowledge`.
5. `validation_profile` is one of `strict`, `lossy-warn`.
6. Each positive (expected-`accepted`) fixture uses a supported `schema_version`, unique `block_id` values with scope-consistent prefixes, supported payload kinds, and NFC-normalized text.
7. Each negative fixture isolates a single controlled violation category where practical so the expected finding set is unambiguous; multi-violation fixtures shall enumerate every expected finding.
8. No raw credential, raw repository URL with credential, raw email, GitHub PAT prefix, SSH PEM blob, or other live-secret form anywhere in the document.
9. No block contains instructions to launch a desktop runtime, capture OS IME events, install host packages, call network/Git/GitHub, resolve credentials, or mutate a user-managed external repository.
10. The validation output does not echo offending bytes when a finding is raised; `rule_id`, `severity`, and field paths are sufficient.

## 6. Future test bucket boundary

The future `TC-M3-EDITOR-BRIDGE-005` RED/GREEN test bucket shall be placed at:

```text
crates/eduops_domain/tests/m3_editor_bridge_005_validation_fail_closed.rs
```

The future GREEN validation function shall be added to the existing `crates/eduops_domain/src/editor_bridge/mod.rs` module per the module placement note at `dd710a6`. The function shape is illustrative only; the GREEN PREP/T/GATE cycle pins the exact signature:

```rust
pub fn validate_block_document_from_fixture_json(
    fixture_json: &str,
) -> Result<ValidationOutcome, BlockDocumentError>;
```

The future test bucket SHALL NOT:

- adopt a Cargo dependency for JSON parsing unless a separate controlled dependency decision authorizes it;
- modify or extend the existing canonical `EditOperationKind`, `EditOperation`, `DocumentJournalState`, `replay_journal`, `BlockDocument`, `EditorBlock`, or `BlockPayload` types;
- invoke a real Tauri runtime, desktop window, OS IME capture, or any live editor toolkit;
- read or write any file outside the explicit `fixtures/editor_adapter_bridge/tc-005-validation-fail-closed/` path and `crates/eduops_domain/tests/` directory;
- perform a network call, a Git command, a credential lookup, an installer publication, or any user-managed external-repo action.

## 7. Relationship to controlled documents

- Upstream specification: [Editor Adapter Bridge Specification](editor-adapter-bridge-specification.md) v0.1.0 §9 (validation hooks), §10 (error and rollback model), and §12 anchor `TC-M3-EDITOR-BRIDGE-005`.
- Sibling import/export/derivation/composition contracts: [Editor Adapter Bridge TC-001 Fixture Source Contract Specification](editor-adapter-bridge-tc-001-fixture-source-contract-specification.md), [Editor Adapter Bridge TC-002 Fixture Source Contract Specification](editor-adapter-bridge-tc-002-fixture-source-contract-specification.md), [Editor Adapter Bridge TC-003 Fixture Source Contract Specification](editor-adapter-bridge-tc-003-fixture-source-contract-specification.md), and [Editor Adapter Bridge TC-004 Fixture Source Contract Specification](editor-adapter-bridge-tc-004-fixture-source-contract-specification.md).
- Block model: [Editor block schema baseline](block-schema.md) — defines the canonical block payload fields, privacy classes, and validation states used by `blocks[]`.
- Module placement: [Module and Package Layout](module-and-package-layout.md) §7 — authorizes `crates/eduops_domain/src/editor_bridge/mod.rs` and `fixtures/editor_adapter_bridge/`.
- Local-safe authority: [M3 editor bridge local-safe specification authority](../05-decisions/m3-editor-bridge-local-safe-spec-authority-2026-05-21.md) (`EDUOPS-DEC-067`) — authorizes Ralph to author this specification under the fixture-local docs/control increment boundary.

## 8. Acceptance boundary

Acceptance of this specification:

- pins the TC-005 validation-request JSON envelope shape per §3 and the block object shape per §3.1;
- pins the validation-hook coverage, finding shape (`rule_id` / `severity` / `target_block_id` / diagnostic reference), and disposition set (`accepted` / `accepted-with-warnings` / `rejected`) per §4;
- pins the fail-closed-error vs explicit-warning behavior under the `strict` / `lossy-warn` validation profiles per §4.2 and bridge specification §10;
- pins fixture validation rules per §5;
- pins the future test bucket placement and module placement boundary per §6;
- preserves every bridge specification §2.2 non-claim and every prior TC-001/TC-002/TC-003/TC-004 acceptance-boundary item.

Acceptance of this specification does **not**:

- author any fixture JSON artifact;
- author the future RED test bucket;
- author the future GREEN validation function;
- adopt a Cargo dependency;
- modify the existing canonical `EditOperationKind`, `EditOperation`, `DocumentJournalState`, `replay_journal`, `BlockDocument`, `EditorBlock`, or `BlockPayload`;
- adopt an editor toolkit runtime;
- invoke a real Tauri runtime, desktop window, OS IME capture, screenshot, screen-recording, host runtime install, installer publication, Git command, credential lookup, network call, remote action, repository administration, submission/provisioning state promotion, evaluation authority, DEMO-1 acceptance, or user-managed external-repo action;
- enumerate the exact `rule_id` token set or finalize the validation function signature (each deferred to the future RED/GREEN PREP/T/GATE cycle).

## 9. Change log

| Version | Date | Change |
|---|---|---|
| 0.1.0 | 2026-05-29 | Initial draft authored under `EDUOPS-DEC-067` for the `TC-M3-EDITOR-BRIDGE-005` validation fail-closed fixture source contract. Defines the validation-request envelope, block object shape, validation-hook coverage, finding shape and severities, fail-closed vs explicit-warning disposition under `strict`/`lossy-warn` profiles, future test bucket boundary, validation rules, and non-claims. |
