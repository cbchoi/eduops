---
title: Editor Adapter Bridge TC-006 Fixture Source Contract Specification
document_id: EDUOPS-EDITOR-ADAPTER-BRIDGE-TC-006-FIXTURE-SOURCE-CONTRACT-SPECIFICATION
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
    - EDUOPS-EDITOR-ADAPTER-BRIDGE-TC-005-FIXTURE-SOURCE-CONTRACT-SPECIFICATION
    - EDUOPS-DEC-067
    - SWENG-EDUTECH-MODULE-LAYOUT
    - SWENG-EDUTECH-BLOCK-SCHEMA
  gaps_recorded:
    - Toolkit-neutral fixture rollback-scenario JSON input shape prerequisite for the `TC-M3-EDITOR-BRIDGE-006` rollback RED test bucket
---

# Editor Adapter Bridge TC-006 Fixture Source Contract Specification

## 0. Document scope

This specification defines only the controlled HOW-level toolkit-neutral fixture rollback-scenario JSON input contract that the future [Editor Adapter Bridge Specification](editor-adapter-bridge-specification.md) §12 `TC-M3-EDITOR-BRIDGE-006` RED test bucket may consume. The target behavior is the bridge specification §10 error and rollback model: when an operation candidate is rejected, the bridge does not append it to the journal and does not mutate the canonical files; instead the editor re-renders from the last accepted canonical document revision, and the editor runtime transient state is discarded or marked unsaved. The §10 closing rule fixes the source of truth — "Rollback shall use the last accepted canonical document revision, not vendor runtime undo state as the source of truth" — and the §12 anchor states the expectation: "Rejected operation re-renders from the last accepted canonical revision."

This document does **not**:

- author any fixture JSON artifact under `fixtures/editor_adapter_bridge/`;
- author the future `TC-M3-EDITOR-BRIDGE-006` RED/GREEN test bucket at `crates/eduops_domain/tests/m3_editor_bridge_006_rollback.rs`;
- modify the existing `crates/eduops_domain/src/editor_bridge/mod.rs` module;
- modify the existing canonical `EditOperationKind`, `EditOperation`, `DocumentJournalState`, `replay_journal`, `BlockDocument`, `EditorBlock`, or `BlockPayload` types/functions;
- adopt or install any editor toolkit runtime (Tiptap, ProseMirror, Lexical, Markdown-first, Monaco, or custom);
- invoke a real Tauri runtime, desktop window, operating-system IME capture, screenshot, screen-recording, host runtime install, installer publication, Git command, credential lookup, network call, remote action, repository administration, submission/provisioning state promotion, evaluation authority, DEMO-1 acceptance, or user-managed external-repo action.

Acceptance of this specification is acceptance of the **fixture source contract only**. Fixture JSON authoring, bridge rollback implementation, RED/GREEN test authoring, GREEN implementation, companion STD/RTM addenda, and any real editor/runtime evidence remain separately gated Ralph follow-ups, and each must preserve every bridge specification §2.2 non-claim.

## 1. Purpose

The bridge specification §12 anchor `TC-M3-EDITOR-BRIDGE-006` requires that a rejected operation re-renders from the last accepted canonical revision, and §10 requires that a rejected operation is not appended to the journal, that canonical files are not mutated, and that the re-render uses the last accepted canonical document revision (not vendor runtime undo state) as the source of truth. Bridge specification §10 names the rollback behavior but does not define a deterministic fixture rollback-scenario shape. Without a pinned input contract, a future RED test could accidentally couple to a specific editor runtime undo stack, a hidden replay order, or a vendor transient-state object.

This specification closes that prerequisite gap by defining:

1. the authorized fixture-data boundary;
2. the input contract (a deterministic toolkit-neutral rollback-scenario JSON envelope carrying a base canonical-document revision and an ordered operation-candidate sequence with per-operation accept/reject verdicts);
3. the closed block object shape and the closed operation-candidate object shape;
4. the expected re-render-from-last-accepted-revision behavior and the deterministic rollback-outcome shape;
5. fixture validation rules;
6. the future test bucket / module / fixture file placement boundary;
7. acceptance and non-claim boundaries for the future RED/GREEN cycle.

## 2. Authorized fixture-data boundary

The only fixture root admitted by this contract v0.1.0 is:

```text
fixtures/editor_adapter_bridge/tc-006-rollback/
```

This root is the natural sibling of the `tc-001-canonical-node-export/`, `tc-002-canonical-state-import/`, `tc-003-journal-operation-derivation/`, `tc-004-korean-composition-suppression/`, and `tc-005-validation-fail-closed/` roots and is the appropriate placement for the `TC-M3-EDITOR-BRIDGE-006` anchor under the bridge fixture-data placement recorded in [Module and Package Layout](module-and-package-layout.md) §7. `TC-M3-EDITOR-BRIDGE-006` is the sixth and final §12 anchor; no additional sibling root is contemplated by this contract.

Rules:

1. Every fixture JSON path shall be repo-relative and start with `fixtures/editor_adapter_bridge/`.
2. Every fixture JSON path shall use `/` separators and shall not contain `..`, absolute-path syntax, drive prefixes, NUL bytes, or shell metacharacter semantics.
3. Fixture JSON content shall be UTF-8; committed Korean text fields shall be NFC-normalized.
4. Fixture JSON shall not contain raw credentials, raw repository URLs with credentials, raw email addresses, GitHub PAT prefixes (`ghp_`/`github_pat_`), SSH PEM material, or any other live-secret form.
5. Fixture JSON shall not contain instructions to perform a network call, a Git command, a credential lookup, a desktop launch, an OS IME capture, a screenshot, a host-runtime install, an installer publication, or any user-managed external-repo action.

The future TC-006 RED test bucket MAY take one of two equally acceptable shapes:

- **In-memory rollback scenario:** the test constructs the fixture rollback-scenario JSON inline as a Rust string literal and invokes the future rollback function. In this shape no new fixture JSON artifact is authored under §2.
- **Committed fixture artifact:** the test loads a controlled fixture JSON at `fixtures/editor_adapter_bridge/tc-006-rollback/<name>.json` and asserts the same rollback-outcome invariants. In this shape one or more new fixture JSON artifacts are authored under §2 rules and §5 validation.

## 3. Input contract: toolkit-neutral rollback-scenario JSON envelope

The top-level object shall use a closed-key envelope. The top-level object shall contain these keys in alphabetical order when serialized as canonical JSON:

| Key | Type | Rule |
|---|---|---|
| `base_blocks` | array | The canonical block snapshot of the last persisted/accepted base revision. Each element is a fixture block object per §3.1. May be empty to model a rollback over an empty base. |
| `base_revision_id` | string | The identifier of the base canonical revision (the accepted starting state). Shall be a non-empty NFC string with no PII / no raw credential form. |
| `document_id` | string | The target document identifier. Shall be a non-empty NFC string with no PII / no raw credential form. |
| `editor_kind` | string | Literal `fixture-toolkit-neutral`. |
| `operations` | array | The ordered operation-candidate sequence applied on top of `base_blocks`. Each element is a fixture operation object per §3.2. May be empty to model the no-op rollback (no rejection occurred). |
| `owner_scope` | string | Closed-set token from `OwnerScope` canonical variants: one of `workspace`, `assignment`, `knowledge`. |
| `schema_version` | string | The block schema version asserted by the document. Shall be the supported canonical block schema version; an unsupported value is a structural fixture-authoring error (the schema-version validation hook is the subject of `TC-M3-EDITOR-BRIDGE-005`, not this rollback anchor). |

### 3.1 Fixture block object

Each element of `base_blocks[]` shall be a flat canonical block object with closed keys in alphabetical order, mirroring the TC-005 validation block shape:

| Key | Type | Rule |
|---|---|---|
| `block_id` | string | The canonical block identifier. Unique within `base_blocks[]`. |
| `order_key` | string | Deterministic ordering key. |
| `parent_block_id` | string or null | Parent block reference or null. |
| `payload` | object | The canonical block payload (`{ "kind": ... }`) using one of the five M3 baseline kinds (`heading`, `paragraph`, `checklist`, `code`, `table`). |
| `privacy_class` | string | Closed-set token from `PrivacyClass` canonical variants. |
| `role` | string | The canonical block role string. |
| `validation_state` | string | Closed-set token from `ValidationState` canonical variants. |

### 3.2 Fixture operation-candidate object

Each element of `operations[]` shall be a flat object with closed keys in alphabetical order, modeling one operation candidate together with the controlled acceptance verdict that drives the rollback scenario:

| Key | Type | Rule |
|---|---|---|
| `expected_verdict` | string | Closed-set token `accept` or `reject`. An `accept` candidate advances the canonical revision; a `reject` candidate is discarded before journal append per §10. The verdict is a controlled fixture input (it is the precondition the rollback function reacts to), not a value the rollback function recomputes. |
| `op_id` | string | The operation-candidate identifier. Unique within `operations[]`. |
| `operation` | object | The canonical edit operation candidate using one of the journal operation kinds mirrored from the TC-003 derivation contract (`{ "kind": "insert_block" | "update_block" | "move_block" | "delete_block", ... }`), carrying the canonical `block_id` and any kind-specific payload/order fields needed to apply the candidate to the snapshot. |
| `rejection_rule_id` | string or null | When `expected_verdict == "reject"`, a stable rule id naming the §9/§10 reason the candidate was rejected; `null` when `expected_verdict == "accept"`. The diagnostic shall not echo offending raw bytes. |

The envelope shall not emit vendor-only authoritative fields, browser-native undo objects, editor runtime transient state, DOM ranges, OS input-method state, document audit fields, manifest fields, or owner-scope hierarchy beyond the single `owner_scope` token. Those fields remain canonical-domain or runtime-only concepts outside this fixture contract.

## 4. Expected rollback behavior and outcome shape

### 4.1 Rollback derivation

The future function shall deterministically derive the rollback outcome by replaying the operation-candidate sequence on top of `base_blocks` in order:

- an `accept`-verdict candidate is applied to the working snapshot and advances the **last accepted canonical revision** (it is treated as journal-appended);
- a `reject`-verdict candidate is **not** applied, is **not** appended to the journal, and does **not** mutate the canonical snapshot per §10;
- after the sequence is processed, the rendered revision is the canonical document produced by applying exactly the `accept`-verdict candidates to `base_blocks` in order — i.e., the last accepted canonical revision — and never any `reject`-verdict candidate's transient effect.

The rendered revision is the source of truth for re-render; no vendor runtime undo state participates. When at least one candidate was rejected, the editor runtime transient state is reported as discarded (or markable unsaved); the canonical files remain those of the last accepted revision.

### 4.2 Rollback-outcome shape

The future function shall produce a deterministic outcome with at least:

- `rendered_revision` — the canonical `BlockDocument` snapshot equal to `base_blocks` plus every `accept`-verdict candidate applied in order (the last accepted canonical revision); block order is deterministic and order-stable for identical input;
- `rejected_operations` — an order-stable list of the rejected candidates, each carrying its `op_id`, its `rejection_rule_id`, and a `severity` marker; an empty list when no candidate was rejected;
- `transient_state_discarded` — a boolean that is `true` when at least one candidate was rejected (transient editor state is discarded / marked unsaved per §10) and `false` for the no-rejection no-op rollback;
- `journal_appended_op_ids` — an order-stable list of the `accept`-verdict `op_id` values that were appended to the journal, excluding every rejected candidate, demonstrating that rejected candidates never reach the journal.

The outcome shall be deterministic and order-stable for identical input. A `reject`-verdict candidate shall never appear in `rendered_revision` or `journal_appended_op_ids`. The future RED/GREEN row pins the exact public function signature and the exact field/token names; this contract pins the categories, the re-render-from-last-accepted-revision invariant, and the no-journal-append-for-rejected invariant.

## 5. Validation rules for fixture JSON authoring

Whether the future test bucket adopts the in-memory or committed-artifact shape, the fixture content shall pass these author-time checks:

1. Closed top-level key set per §3 (`base_blocks`, `base_revision_id`, `document_id`, `editor_kind`, `operations`, `owner_scope`, `schema_version`); top-level keys appear in alphabetical order; no unknown top-level keys.
2. Closed block key set per §3.1 (`block_id`, `order_key`, `parent_block_id`, `payload`, `privacy_class`, `role`, `validation_state`); block keys appear in alphabetical order; no unknown block keys.
3. Closed operation key set per §3.2 (`expected_verdict`, `op_id`, `operation`, `rejection_rule_id`); operation keys appear in alphabetical order; no unknown operation keys.
4. `editor_kind == "fixture-toolkit-neutral"`.
5. `owner_scope` is one of `workspace`, `assignment`, `knowledge`.
6. `schema_version` is the supported canonical block schema version.
7. `expected_verdict` is one of `accept`, `reject`; a `reject` candidate carries a non-null `rejection_rule_id`; an `accept` candidate carries a `null` `rejection_rule_id`.
8. `block_id` values within `base_blocks[]` are unique; `op_id` values within `operations[]` are unique.
9. Each scenario isolates the rollback intent clearly: a positive scenario contains at least one `reject` candidate and asserts the rendered revision equals the last accepted revision; the no-op scenario contains zero `reject` candidates and asserts `transient_state_discarded == false`.
10. No raw credential, raw repository URL with credential, raw email, GitHub PAT prefix, SSH PEM blob, or other live-secret form anywhere in the document.
11. No operation contains instructions to launch a desktop runtime, capture OS IME events, install host packages, call network/Git/GitHub, resolve credentials, or mutate a user-managed external repository.
12. The rollback output does not echo offending bytes when a candidate is rejected; `op_id`, `rejection_rule_id`, and `severity` are sufficient.

## 6. Future test bucket boundary

The future `TC-M3-EDITOR-BRIDGE-006` RED/GREEN test bucket shall be placed at:

```text
crates/eduops_domain/tests/m3_editor_bridge_006_rollback.rs
```

The future GREEN rollback function shall be added to the existing `crates/eduops_domain/src/editor_bridge/mod.rs` module per the module placement note at `dd710a6`. The function shape is illustrative only; the GREEN PREP/T/GATE cycle pins the exact signature:

```rust
pub fn derive_rollback_outcome_from_fixture_json(
    fixture_json: &str,
) -> Result<RollbackOutcome, BlockDocumentError>;
```

The future test bucket SHALL NOT:

- adopt a Cargo dependency for JSON parsing unless a separate controlled dependency decision authorizes it;
- modify or extend the existing canonical `EditOperationKind`, `EditOperation`, `DocumentJournalState`, `replay_journal`, `BlockDocument`, `EditorBlock`, or `BlockPayload` types;
- invoke a real Tauri runtime, desktop window, OS IME capture, or any live editor toolkit;
- read or write any file outside the explicit `fixtures/editor_adapter_bridge/tc-006-rollback/` path and `crates/eduops_domain/tests/` directory;
- perform a network call, a Git command, a credential lookup, an installer publication, or any user-managed external-repo action.

## 7. Relationship to controlled documents

- Upstream specification: [Editor Adapter Bridge Specification](editor-adapter-bridge-specification.md) v0.1.0 §10 (error and rollback model) and §12 anchor `TC-M3-EDITOR-BRIDGE-006`.
- Sibling import/export/derivation/composition/validation contracts: [Editor Adapter Bridge TC-001 Fixture Source Contract Specification](editor-adapter-bridge-tc-001-fixture-source-contract-specification.md), [Editor Adapter Bridge TC-002 Fixture Source Contract Specification](editor-adapter-bridge-tc-002-fixture-source-contract-specification.md), [Editor Adapter Bridge TC-003 Fixture Source Contract Specification](editor-adapter-bridge-tc-003-fixture-source-contract-specification.md), [Editor Adapter Bridge TC-004 Fixture Source Contract Specification](editor-adapter-bridge-tc-004-fixture-source-contract-specification.md), and [Editor Adapter Bridge TC-005 Fixture Source Contract Specification](editor-adapter-bridge-tc-005-fixture-source-contract-specification.md).
- Block model: [Editor block schema baseline](block-schema.md) — defines the canonical block payload fields, privacy classes, and validation states used by `base_blocks[]`.
- Journal operation kinds: the operation-candidate `operation` object mirrors the journal operation kinds pinned by the [Editor Adapter Bridge TC-003 Fixture Source Contract Specification](editor-adapter-bridge-tc-003-fixture-source-contract-specification.md).
- Module placement: [Module and Package Layout](module-and-package-layout.md) §7 — authorizes `crates/eduops_domain/src/editor_bridge/mod.rs` and `fixtures/editor_adapter_bridge/`.
- Local-safe authority: [M3 editor bridge local-safe specification authority](../05-decisions/m3-editor-bridge-local-safe-spec-authority-2026-05-21.md) (`EDUOPS-DEC-067`) — authorizes Ralph to author this specification under the fixture-local docs/control increment boundary.

## 8. Acceptance boundary

Acceptance of this specification:

- pins the TC-006 rollback-scenario JSON envelope shape per §3, the block object shape per §3.1, and the operation-candidate object shape per §3.2;
- pins the rollback derivation (apply `accept`-verdict candidates in order; discard `reject`-verdict candidates before journal append; never mutate canonical files for a rejected candidate) and the re-render-from-last-accepted-canonical-revision invariant per §4 and bridge specification §10;
- pins the rollback-outcome shape (`rendered_revision`, `rejected_operations`, `transient_state_discarded`, `journal_appended_op_ids`) per §4.2;
- pins fixture validation rules per §5;
- pins the future test bucket placement and module placement boundary per §6;
- preserves every bridge specification §2.2 non-claim and every prior TC-001/TC-002/TC-003/TC-004/TC-005 acceptance-boundary item.

Acceptance of this specification does **not**:

- author any fixture JSON artifact;
- author the future RED test bucket;
- author the future GREEN rollback function;
- adopt a Cargo dependency;
- modify the existing canonical `EditOperationKind`, `EditOperation`, `DocumentJournalState`, `replay_journal`, `BlockDocument`, `EditorBlock`, or `BlockPayload`;
- adopt an editor toolkit runtime;
- invoke a real Tauri runtime, desktop window, OS IME capture, screenshot, screen-recording, host runtime install, installer publication, Git command, credential lookup, network call, remote action, repository administration, submission/provisioning state promotion, evaluation authority, DEMO-1 acceptance, or user-managed external-repo action;
- enumerate the exact `rejection_rule_id` token set or finalize the rollback function signature (each deferred to the future RED/GREEN PREP/T/GATE cycle).

## 9. Change log

| Version | Date | Change |
|---|---|---|
| 0.1.0 | 2026-05-29 | Initial draft authored under `EDUOPS-DEC-067` for the `TC-M3-EDITOR-BRIDGE-006` rollback fixture source contract. Defines the rollback-scenario envelope, base block object shape, operation-candidate object shape with accept/reject verdicts, re-render-from-last-accepted-canonical-revision behavior, rollback-outcome shape, future test bucket boundary, validation rules, and non-claims. This is the sixth and final §12 bridge anchor fixture source contract. |
