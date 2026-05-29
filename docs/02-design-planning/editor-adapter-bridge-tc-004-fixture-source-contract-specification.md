---
title: Editor Adapter Bridge TC-004 Fixture Source Contract Specification
document_id: EDUOPS-EDITOR-ADAPTER-BRIDGE-TC-004-FIXTURE-SOURCE-CONTRACT-SPECIFICATION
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
    - EDUOPS-DEC-067
    - SWENG-EDUTECH-MODULE-LAYOUT
    - SWENG-EDUTECH-KOREAN-TEXT
    - SWENG-EDUTECH-BLOCK-SCHEMA
  gaps_recorded:
    - Toolkit-neutral fixture Korean IME composition event JSON input shape prerequisite for the `TC-M3-EDITOR-BRIDGE-004` Korean composition autosave-suppression and undo-grouping RED test bucket
---

# Editor Adapter Bridge TC-004 Fixture Source Contract Specification

## 0. Document scope

This specification defines only the controlled HOW-level toolkit-neutral fixture Korean IME composition event JSON input contract that the future [Editor Adapter Bridge Specification](editor-adapter-bridge-specification.md) §12 `TC-M3-EDITOR-BRIDGE-004` RED test bucket may consume. The target behavior is the bridge specification §8 Korean IME, autosave, and undo contract: composition-start and composition-update events must not append partial journal evidence, composition-end emits one NFC-normalized user-meaningful update operation when content changed, autosave suppresses canonical materialization while composing, undo groups the committed composition as one semantic edit, and block split/merge during composition fails closed or defers until composition ends.

This document does **not**:

- author any fixture JSON artifact under `fixtures/editor_adapter_bridge/`;
- author the future `TC-M3-EDITOR-BRIDGE-004` RED/GREEN test bucket at `crates/eduops_domain/tests/m3_editor_bridge_004_korean_composition_suppression.rs`;
- modify the existing `crates/eduops_domain/src/editor_bridge/mod.rs` module;
- modify the existing canonical `EditOperationKind`, `EditOperation`, `DocumentJournalState`, or `replay_journal` types/functions;
- adopt or install any editor toolkit runtime (Tiptap, ProseMirror, Lexical, Markdown-first, Monaco, or custom);
- invoke a real Tauri runtime, desktop window, operating-system IME capture, screenshot, screen-recording, host runtime install, installer publication, Git command, credential lookup, network call, remote action, repository administration, submission/provisioning state promotion, evaluation authority, DEMO-1 acceptance, or user-managed external-repo action.

Acceptance of this specification is acceptance of the **fixture source contract only**. Fixture JSON authoring, bridge suppression implementation, RED/GREEN test authoring, GREEN implementation, companion STD/RTM addenda, and any real editor/IME evidence remain separately gated Ralph follow-ups, and each must preserve every bridge specification §2.2 non-claim.

## 1. Purpose

The bridge specification §12 anchor `TC-M3-EDITOR-BRIDGE-004` requires that "Korean composition events suppress partial autosave and group undo at a semantic boundary; no real OS IME capture is required." Bridge specification §8 states the behavior but does not define a deterministic fixture event shape. Without a pinned input contract, a future RED test could accidentally couple to a specific browser/editor event object, OS IME behavior, timer implementation, or hidden toolkit state.

This specification closes that prerequisite gap by defining:

1. the authorized fixture-data boundary;
2. the input contract (a deterministic toolkit-neutral composition-session JSON envelope);
3. the closed event object shape for composition-start / composition-update / composition-end / autosave-tick / undo-request / block-split-request / block-merge-request events;
4. the expected suppression and semantic grouping behavior;
5. fixture validation rules;
6. the future test bucket / module / fixture file placement boundary;
7. acceptance and non-claim boundaries for the future RED/GREEN cycle.

## 2. Authorized fixture-data boundary

The only fixture root admitted by this contract v0.1.0 is:

```text
fixtures/editor_adapter_bridge/tc-004-korean-composition-suppression/
```

This root is the natural sibling of the `tc-001-canonical-node-export/`, `tc-002-canonical-state-import/`, and `tc-003-journal-operation-derivation/` roots and is the appropriate placement for the `TC-M3-EDITOR-BRIDGE-004` anchor under the bridge fixture-data placement recorded in [Module and Package Layout](module-and-package-layout.md) §7. Adding sibling roots for `TC-M3-EDITOR-BRIDGE-005..006` requires a separate later contract or version bump.

Rules:

1. Every fixture JSON path shall be repo-relative and start with `fixtures/editor_adapter_bridge/`.
2. Every fixture JSON path shall use `/` separators and shall not contain `..`, absolute-path syntax, drive prefixes, NUL bytes, or shell metacharacter semantics.
3. Fixture JSON content shall be UTF-8; committed Korean text fields shall be NFC-normalized. Partial composition text may be represented only as volatile event data and shall never become canonical evidence before `composition_end`.
4. Fixture JSON shall not contain raw credentials, raw repository URLs with credentials, raw email addresses, GitHub PAT prefixes (`ghp_`/`github_pat_`), SSH PEM material, or any other live-secret form.
5. Fixture JSON shall not contain instructions to perform a network call, a Git command, a credential lookup, a desktop launch, an OS IME capture, a screenshot, a host-runtime install, an installer publication, or any user-managed external-repo action.

The future TC-004 RED test bucket MAY take one of two equally acceptable shapes:

- **In-memory composition session:** the test constructs the fixture composition-session JSON inline as a Rust string literal and invokes the future suppression function. In this shape no new fixture JSON artifact is authored under §2.
- **Committed fixture artifact:** the test loads a controlled fixture JSON at `fixtures/editor_adapter_bridge/tc-004-korean-composition-suppression/<name>.json` and asserts the same suppression / operation / undo invariants. In this shape one or more new fixture JSON artifacts are authored under §2 rules and §6 validation.

## 3. Input contract: toolkit-neutral composition-session JSON envelope

The top-level object shall use a closed-key envelope. The top-level object shall contain these keys in alphabetical order when serialized as canonical JSON:

| Key | Type | Rule |
|---|---|---|
| `actor_id` | string | The fixture actor identifier used as the eventual `EditOperation.actor_id` source if a committed update is emitted. Shall be a non-empty NFC string with no PII / no raw credential form. |
| `base_revision_id` | string | The revision id used by the single committed update operation when one is emitted. Mirrors the canonical journal's `rev_NNN` convention. |
| `document_id` | string | The target document identifier. Shall equal the initial canonical document supplied to the future test bucket. |
| `editor_kind` | string | Literal `fixture-toolkit-neutral`. |
| `events` | array | Sorted by `sequence_index` ascending. Each element is a fixture composition event object per §4. |
| `initial_block` | object | The canonical block snapshot before the composition session. For v0.1.0 this shall be a paragraph-style block object carrying at least `block_id`, `order_key`, `parent_block_id`, `privacy_class`, `role`, `text`, and `validation_state`. |
| `path_scope` | string | Closed-set token from `OwnerScope` canonical variants: one of `workspace`, `assignment`, `knowledge`. Drives the emitted `EditOperation.path_scope` field. |
| `schema_version` | string | Literal `0.1.0`. The fixture contract version, distinct from the bridge specification version and the canonical block schema version. |

Canonical JSON layout (illustrative envelope without event content):

```json
{
  "actor_id": "professor-tc004",
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-004-korean-composition-suppression-baseline",
  "editor_kind": "fixture-toolkit-neutral",
  "events": [],
  "initial_block": {
    "block_id": "blk-para-ime-1",
    "order_key": "0001",
    "parent_block_id": null,
    "privacy_class": "course",
    "role": "paragraph",
    "text": "초기 문장",
    "validation_state": "unchecked"
  },
  "path_scope": "knowledge",
  "schema_version": "0.1.0"
}
```

The envelope shall not emit vendor-only authoritative fields, browser-native `CompositionEvent` objects, DOM ranges, OS input-method state, document audit fields, owner-scope hierarchy, assignment binding, manifest fields, or operation journal output fields. Those fields remain canonical-domain or runtime-only concepts outside this fixture contract.

## 4. Fixture composition event object

Each element of `events[]` shall be an object with these closed-key fields in alphabetical order:

| Key | Type | Rule |
|---|---|---|
| `event_id` | string | Fixture-supplied event identifier. Shall be unique within the session. |
| `kind` | string | Closed-set token: one of `composition_start`, `composition_update`, `composition_end`, `autosave_tick`, `undo_request`, `block_split_request`, `block_merge_request`. |
| `partial_text` | string or null | Volatile composition text visible at this event. Required for composition events; null for non-composition events. Partial text shall not be canonical evidence. |
| `selection_anchor` | integer | Zero-based UTF-8 scalar boundary in the initial or current paragraph text. This is a deterministic fixture hint, not a DOM selection object. |
| `selection_focus` | integer | Zero-based UTF-8 scalar boundary in the initial or current paragraph text. Shall be equal to or greater than `selection_anchor` for v0.1.0. |
| `sequence_index` | integer | Zero-based monotonically increasing event order within the session. The `events[]` array shall be sorted by this field ascending; gaps are not permitted. |
| `timestamp` | string | NFC string passed through to any emitted operation timestamp. Format is not pinned by this contract v0.1.0. |

No additional keys are admitted at the event level. Unknown keys shall be rejected at fixture-author time with a future `M3_EDITOR_BRIDGE_TC004_*` error code. The exact code names are enumerated by the future implementation; this specification pins only the rejection categories.

## 5. Expected suppression and semantic grouping behavior

### 5.1 Composition window

A composition window begins at `kind: "composition_start"` and ends at the next `kind: "composition_end"` event for the same session. Nested composition windows are invalid in v0.1.0 and shall be rejected by fixture validation.

During an open composition window:

- `composition_start` records that the selected block/range is composing and emits no `EditOperation` candidate.
- `composition_update` updates volatile editor-state only and emits no `EditOperation` candidate.
- `autosave_tick` emits a suppressed-autosave observation and emits no canonical materialization or journal candidate for the composing range.
- `block_split_request` and `block_merge_request` shall fail closed or be deferred until composition ends; v0.1.0 test fixtures shall expect a deterministic rejection/defer observation rather than a canonical block split/merge operation.

### 5.2 Composition end

At `kind: "composition_end"`, the bridge shall compare the NFC-normalized final text against the current canonical block text:

- If final text differs, emit exactly one user-meaningful canonical update candidate for the composing block. The update shall preserve `block_id`, `order_key`, parent, privacy class, role, and validation state while replacing only the paragraph text payload with the final NFC-normalized Korean/English mixed text.
- If final text is identical to the current canonical text after NFC normalization, emit no update candidate and record a deterministic no-op observation.

For the fixture-local implementation, the update candidate may be represented as the same canonical `EditOperationKind::UpdateBlock { block_id, payload }` shape used by TC-003, or by a small TC-004 result envelope that contains this candidate. The future RED/GREEN row pins the exact public function signature; this contract pins the behavior and acceptance criteria.

### 5.3 Autosave suppression

Autosave ticks occurring while composition is open shall not materialize canonical evidence, append journal entries, update `.eduops.json`, write Markdown projection output, or create export manifests. The future test bucket shall assert a count or list of suppressed autosave observations and an empty operation-candidate list before `composition_end`.

Autosave ticks occurring after `composition_end` may observe the committed canonical update but shall not themselves emit a second duplicate journal entry.

### 5.4 Undo grouping

An `undo_request` immediately after a committed composition shall be modeled as one semantic undo boundary for the full committed composition text, not as several partial text removals. In v0.1.0 the fixture expected result may assert either:

1. a single undo-group observation tied to the emitted update operation id; or
2. a deterministic reverse update candidate that restores the `initial_block.text` in one operation.

The future RED/GREEN row shall choose one shape and keep it local/fixture-only. Real editor undo stack integration remains out of scope.

### 5.5 Invalid event sequences

The future test bucket shall include at least one fail-closed fixture for an invalid event sequence, such as:

- `composition_update` before `composition_start`;
- nested `composition_start`;
- `composition_end` without an open composition window;
- duplicate `sequence_index` or non-contiguous sequence indices;
- `block_split_request` during composition when the chosen result profile requires fail-closed rather than defer.

Invalid fixtures shall not emit partial canonical evidence.

## 6. Validation rules for fixture JSON authoring

Whether the future test bucket adopts the in-memory or committed-artifact shape, the fixture content shall pass these author-time checks:

1. Closed top-level key set per §3 (`actor_id`, `base_revision_id`, `document_id`, `editor_kind`, `events`, `initial_block`, `path_scope`, `schema_version`); top-level keys appear in alphabetical order; no unknown top-level keys.
2. Closed event key set per §4 (`event_id`, `kind`, `partial_text`, `selection_anchor`, `selection_focus`, `sequence_index`, `timestamp`); event keys appear in alphabetical order; no unknown event keys.
3. `editor_kind == "fixture-toolkit-neutral"` and `schema_version == "0.1.0"` literals.
4. `path_scope` is one of `workspace`, `assignment`, `knowledge`.
5. `events[]` is sorted by `sequence_index` ascending, starts at zero, and has no gaps; no duplicate `sequence_index` value.
6. Every `kind` value is one of the seven in-scope tokens listed in §4.
7. Composition event ordering is valid: start before update/end, no nested windows, no dangling open composition window at fixture end unless the expected result is an explicit open-window rejection.
8. `partial_text` is non-null for composition events and null for autosave/undo/block-structure request events.
9. `selection_anchor` and `selection_focus` are non-negative integers; `selection_anchor <= selection_focus`; both fall on deterministic scalar boundaries for the relevant text string.
10. `initial_block.text`, committed final text, and all text-bearing event fields are UTF-8 and NFC-normalized where they represent committed text. Partial composition data may be fixture-visible but shall never be used as canonical evidence before `composition_end`.
11. No raw credential, raw repository URL with credential, raw email, GitHub PAT prefix, SSH PEM blob, or other live-secret form anywhere in the document.
12. No event contains instructions to launch a desktop runtime, capture OS IME events, install host packages, call network/Git/GitHub, resolve credentials, or mutate a user-managed external repository.
13. The validation output does not echo offending bytes when a rejection is raised; rejection codes and field paths are sufficient.

## 7. Future test bucket boundary

The future `TC-M3-EDITOR-BRIDGE-004` RED/GREEN test bucket shall be placed at:

```text
crates/eduops_domain/tests/m3_editor_bridge_004_korean_composition_suppression.rs
```

The future GREEN suppression/coalescing function shall be added to the existing `crates/eduops_domain/src/editor_bridge/mod.rs` module per the module placement note at `dd710a6`. The function shape is illustrative only; the GREEN PREP/T/GATE cycle pins the exact signature:

```rust
pub fn derive_korean_composition_outcome_from_fixture_json(
    fixture_json: &str,
) -> Result<KoreanCompositionOutcome, BlockDocumentError>;
```

The future test bucket SHALL NOT:

- adopt a Cargo dependency for JSON parsing unless a separate controlled dependency decision authorizes it;
- modify or extend the existing canonical `EditOperationKind` enum;
- modify or extend the existing `EditOperation` struct;
- modify or extend the existing `replay_journal` function;
- invoke a real Tauri runtime, desktop window, OS IME capture, or any live editor toolkit;
- read or write any file outside the explicit `fixtures/editor_adapter_bridge/tc-004-korean-composition-suppression/` path and `crates/eduops_domain/tests/` directory;
- perform a network call, a Git command, a credential lookup, an installer publication, or any user-managed external-repo action.

## 8. Relationship to controlled documents

- Upstream specification: [Editor Adapter Bridge Specification](editor-adapter-bridge-specification.md) v0.1.0 §8 (Korean IME, autosave, and undo contract) and §12 anchor `TC-M3-EDITOR-BRIDGE-004`.
- Sibling import/export contracts: [Editor Adapter Bridge TC-001 Fixture Source Contract Specification](editor-adapter-bridge-tc-001-fixture-source-contract-specification.md), [Editor Adapter Bridge TC-002 Fixture Source Contract Specification](editor-adapter-bridge-tc-002-fixture-source-contract-specification.md), and [Editor Adapter Bridge TC-003 Fixture Source Contract Specification](editor-adapter-bridge-tc-003-fixture-source-contract-specification.md).
- Korean text profile: [Korean Text Handling Profile](korean-text-handling-profile.md) — pins NFC normalization and the rule that IME composition events must not create partial operation journal entries that split Hangul syllable composition incorrectly.
- Block model: [Editor block schema baseline](block-schema.md) — defines the paragraph block and canonical payload fields used by `initial_block` and the eventual update candidate.
- Module placement: [Module and Package Layout](module-and-package-layout.md) §7 — authorizes `crates/eduops_domain/src/editor_bridge/mod.rs` and `fixtures/editor_adapter_bridge/`.
- Local-safe authority: [M3 editor bridge local-safe specification authority](../05-decisions/m3-editor-bridge-local-safe-spec-authority-2026-05-21.md) (`EDUOPS-DEC-067`) — authorizes Ralph to author this specification under the fixture-local docs/control increment boundary.

## 9. Acceptance boundary

Acceptance of this specification:

- pins the TC-004 composition-session JSON envelope shape per §3;
- pins the closed event object shape and event-kind set per §4;
- pins suppression behavior during composition, single final update emission at composition end, autosave suppression, undo grouping, and invalid-sequence rejection expectations per §5;
- pins fixture validation rules per §6;
- pins the future test bucket placement and module placement boundary per §7;
- preserves every bridge specification §2.2 non-claim and every prior TC-001/TC-002/TC-003 acceptance-boundary item.

Acceptance of this specification does **not**:

- author any fixture JSON artifact;
- author the future RED test bucket;
- author the future GREEN suppression/coalescing function;
- adopt a Cargo dependency;
- modify the existing canonical `EditOperationKind`, `EditOperation`, `DocumentJournalState`, or `replay_journal`;
- adopt an editor toolkit runtime;
- invoke a real Tauri runtime, desktop window, OS IME capture, screenshot, screen-recording, host runtime install, installer publication, Git command, credential lookup, network call, remote action, repository administration, submission/provisioning state promotion, evaluation authority, DEMO-1 acceptance, or user-managed external-repo action;
- close any user-observed Korean IME evidence gate.

## 10. Change log

| Version | Date | Change |
|---|---|---|
| 0.1.0 | 2026-05-29 | Initial draft authored under `EDUOPS-DEC-067` for the `TC-M3-EDITOR-BRIDGE-004` Korean composition autosave-suppression and undo-grouping fixture source contract. Defines the composition-session envelope, closed event shape, suppression / composition-end / autosave / undo grouping expectations, future test bucket boundary, validation rules, and non-claims. |
