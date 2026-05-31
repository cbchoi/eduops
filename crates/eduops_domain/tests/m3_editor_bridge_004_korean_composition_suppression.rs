//! RED/GREEN contract for `TC-M3-EDITOR-BRIDGE-004` Korean composition
//! autosave-suppression and undo-grouping per
//! [Editor Adapter Bridge TC-004 Fixture Source Contract Specification] v0.1.0.
//!
//! In-memory composition-session test-bucket shape elected per spec §2 — no new
//! fixture JSON artifact is authored. Each fixture is an inline `&str` literal
//! carrying the spec §3 envelope and §4 composition events.

use eduops_domain::editor_bridge::derive_korean_composition_outcome_from_fixture_json;
use eduops_domain::{BlockPayload, EditOperationKind, OwnerScope};

#[test]
fn tc_004_composition_window_suppresses_autosave_and_emits_single_update_at_end() {
    // Per spec §5.1/§5.3: composition_start/update emit no candidate; an
    // autosave_tick during the open window is suppressed. Per spec §5.2: a
    // composition_end with changed text emits exactly one UpdateBlock candidate.
    let fixture = r#"{
  "actor_id": "professor-tc004",
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-004-korean-composition-suppression-baseline",
  "editor_kind": "fixture-toolkit-neutral",
  "events": [
    {
      "event_id": "ev-start",
      "kind": "composition_start",
      "partial_text": "초기 문장ㄱ",
      "selection_anchor": 4,
      "selection_focus": 4,
      "sequence_index": 0,
      "timestamp": "2026-05-29T00:00:00Z"
    },
    {
      "event_id": "ev-update-1",
      "kind": "composition_update",
      "partial_text": "초기 문장가",
      "selection_anchor": 4,
      "selection_focus": 5,
      "sequence_index": 1,
      "timestamp": "2026-05-29T00:00:01Z"
    },
    {
      "event_id": "ev-autosave",
      "kind": "autosave_tick",
      "partial_text": null,
      "selection_anchor": 5,
      "selection_focus": 5,
      "sequence_index": 2,
      "timestamp": "2026-05-29T00:00:02Z"
    },
    {
      "event_id": "ev-end",
      "kind": "composition_end",
      "partial_text": "초기 문장가나다",
      "selection_anchor": 7,
      "selection_focus": 7,
      "sequence_index": 3,
      "timestamp": "2026-05-29T00:00:03Z"
    }
  ],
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
}"#;

    let outcome = derive_korean_composition_outcome_from_fixture_json(fixture)
        .expect("happy-path composition session derives without error");

    assert_eq!(
        outcome.document_id,
        "doc-tc-004-korean-composition-suppression-baseline"
    );
    assert_eq!(outcome.block_id, "blk-para-ime-1");

    // Per spec §5.3: the in-window autosave_tick is recorded as suppressed.
    assert_eq!(
        outcome.suppressed_autosave_event_ids,
        vec!["ev-autosave".to_string()]
    );

    // Per spec §5.2: exactly one update candidate is emitted at composition_end.
    assert_eq!(outcome.operation_candidates.len(), 1);
    assert!(outcome.no_op_composition_end_event_ids.is_empty());

    let op = &outcome.operation_candidates[0];
    assert_eq!(op.op_id, "ev-end");
    assert_eq!(op.actor_id, "professor-tc004");
    assert_eq!(
        op.document_id,
        "doc-tc-004-korean-composition-suppression-baseline"
    );
    assert_eq!(op.path_scope, OwnerScope::Knowledge);
    assert_eq!(op.base_revision_id, "rev_000");
    assert_eq!(op.resulting_revision_id, "rev_001");
    assert_eq!(op.timestamp, "2026-05-29T00:00:03Z");
    match &op.kind {
        EditOperationKind::UpdateBlock { block_id, payload } => {
            assert_eq!(block_id, "blk-para-ime-1");
            match payload {
                BlockPayload::Paragraph { text } => assert_eq!(text, "초기 문장가나다"),
                other => panic!("expected paragraph payload in update, got {:?}", other),
            }
        }
        other => panic!("expected UpdateBlock, got {:?}", other),
    }

    // No undo_request in this fixture.
    assert!(outcome.undo_groups.is_empty());
}

#[test]
fn tc_004_composition_end_with_unchanged_text_is_noop() {
    // Per spec §5.2: when final text equals the current canonical text after NFC,
    // emit no update candidate and record a deterministic no-op observation.
    let fixture = r#"{
  "actor_id": "professor-tc004",
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-004-noop",
  "editor_kind": "fixture-toolkit-neutral",
  "events": [
    {
      "event_id": "ev-start",
      "kind": "composition_start",
      "partial_text": "초기 문장",
      "selection_anchor": 4,
      "selection_focus": 4,
      "sequence_index": 0,
      "timestamp": "2026-05-29T00:00:00Z"
    },
    {
      "event_id": "ev-end",
      "kind": "composition_end",
      "partial_text": "초기 문장",
      "selection_anchor": 4,
      "selection_focus": 4,
      "sequence_index": 1,
      "timestamp": "2026-05-29T00:00:01Z"
    }
  ],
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
}"#;

    let outcome = derive_korean_composition_outcome_from_fixture_json(fixture)
        .expect("no-op composition session derives without error");
    assert!(outcome.operation_candidates.is_empty());
    assert!(outcome.suppressed_autosave_event_ids.is_empty());
    assert_eq!(
        outcome.no_op_composition_end_event_ids,
        vec!["ev-end".to_string()]
    );
    assert!(outcome.undo_groups.is_empty());
}

#[test]
fn tc_004_undo_request_after_committed_composition_groups_to_update() {
    // Per spec §5.4: an undo_request after a committed composition is one semantic
    // undo boundary tied to the emitted update operation id.
    let fixture = r#"{
  "actor_id": "professor-tc004",
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-004-undo",
  "editor_kind": "fixture-toolkit-neutral",
  "events": [
    {
      "event_id": "ev-start",
      "kind": "composition_start",
      "partial_text": "초기 문장ㅎ",
      "selection_anchor": 4,
      "selection_focus": 4,
      "sequence_index": 0,
      "timestamp": "2026-05-29T00:00:00Z"
    },
    {
      "event_id": "ev-end",
      "kind": "composition_end",
      "partial_text": "초기 문장하",
      "selection_anchor": 5,
      "selection_focus": 5,
      "sequence_index": 1,
      "timestamp": "2026-05-29T00:00:01Z"
    },
    {
      "event_id": "ev-undo",
      "kind": "undo_request",
      "partial_text": null,
      "selection_anchor": 5,
      "selection_focus": 5,
      "sequence_index": 2,
      "timestamp": "2026-05-29T00:00:02Z"
    }
  ],
  "initial_block": {
    "block_id": "blk-para-ime-1",
    "order_key": "0001",
    "parent_block_id": null,
    "privacy_class": "course",
    "role": "paragraph",
    "text": "초기 문장",
    "validation_state": "unchecked"
  },
  "path_scope": "workspace",
  "schema_version": "0.1.0"
}"#;

    let outcome = derive_korean_composition_outcome_from_fixture_json(fixture)
        .expect("undo composition session derives without error");
    assert_eq!(outcome.operation_candidates.len(), 1);
    assert_eq!(outcome.undo_groups.len(), 1);
    assert_eq!(outcome.undo_groups[0].undo_event_id, "ev-undo");
    assert_eq!(
        outcome.undo_groups[0].target_op_id,
        outcome.operation_candidates[0].op_id
    );
}

#[test]
fn tc_004_composition_update_before_start_is_rejected() {
    // Per spec §5.5: composition_update before composition_start fails closed.
    let fixture = r#"{
  "actor_id": "professor-tc004",
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-004-update-before-start",
  "editor_kind": "fixture-toolkit-neutral",
  "events": [
    {
      "event_id": "ev-update",
      "kind": "composition_update",
      "partial_text": "초기 문장가",
      "selection_anchor": 4,
      "selection_focus": 5,
      "sequence_index": 0,
      "timestamp": "2026-05-29T00:00:00Z"
    }
  ],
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
}"#;

    let err = derive_korean_composition_outcome_from_fixture_json(fixture)
        .expect_err("update before start rejected per spec §5.5");
    assert!(
        err.code.starts_with("M3_EDITOR_BRIDGE_TC004_"),
        "rejection code shall use the TC-004 prefix per spec §4, got {}",
        err.code
    );
    assert!(
        err.code.contains("UPDATE_BEFORE_START") || err.code.contains("NO_OPEN_COMPOSITION"),
        "rejection code shall convey the invalid-sequence reason, got {}",
        err.code
    );
}

#[test]
fn tc_004_block_split_request_during_composition_fails_closed() {
    // Per spec §5.1/§5.5: a block_split_request during an open composition window
    // fails closed rather than producing a canonical split.
    let fixture = r#"{
  "actor_id": "professor-tc004",
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-004-split-during-composition",
  "editor_kind": "fixture-toolkit-neutral",
  "events": [
    {
      "event_id": "ev-start",
      "kind": "composition_start",
      "partial_text": "초기 문장ㄱ",
      "selection_anchor": 4,
      "selection_focus": 4,
      "sequence_index": 0,
      "timestamp": "2026-05-29T00:00:00Z"
    },
    {
      "event_id": "ev-split",
      "kind": "block_split_request",
      "partial_text": null,
      "selection_anchor": 4,
      "selection_focus": 4,
      "sequence_index": 1,
      "timestamp": "2026-05-29T00:00:01Z"
    }
  ],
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
}"#;

    let err = derive_korean_composition_outcome_from_fixture_json(fixture)
        .expect_err("block_split_request during composition fails closed per spec §5.1");
    assert!(
        err.code.starts_with("M3_EDITOR_BRIDGE_TC004_"),
        "rejection code shall use the TC-004 prefix, got {}",
        err.code
    );
    assert!(
        err.code.contains("BLOCK_STRUCTURE") || err.code.contains("DURING_COMPOSITION"),
        "rejection code shall convey the block-structure-during-composition reason, got {}",
        err.code
    );
}

#[test]
fn tc_004_unknown_top_level_envelope_key_is_rejected() {
    // Per spec §6 rule 1: closed top-level key set; unknown keys rejected.
    let fixture = r#"{
  "actor_id": "professor-tc004",
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-004-unknown-envelope-key",
  "editor_kind": "fixture-toolkit-neutral",
  "events": [],
  "extra_field": "not_allowed",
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
}"#;

    let err = derive_korean_composition_outcome_from_fixture_json(fixture)
        .expect_err("unknown top-level envelope key rejected per spec §6 rule 1");
    assert!(
        err.code.starts_with("M3_EDITOR_BRIDGE_TC004_"),
        "rejection code shall use the TC-004 prefix, got {}",
        err.code
    );
    assert!(
        err.code.contains("ENVELOPE_UNKNOWN_KEY"),
        "rejection code shall convey the unknown-envelope-key reason, got {}",
        err.code
    );
}

#[test]
fn tc_004_unknown_event_key_is_rejected() {
    // Per spec §6 rule 2: closed event key set; unknown event keys rejected.
    let fixture = r#"{
  "actor_id": "professor-tc004",
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-004-unknown-event-key",
  "editor_kind": "fixture-toolkit-neutral",
  "events": [
    {
      "event_id": "ev-start",
      "extra_event_field": "not_allowed",
      "kind": "composition_start",
      "partial_text": "초기 문장ㄱ",
      "selection_anchor": 4,
      "selection_focus": 4,
      "sequence_index": 0,
      "timestamp": "2026-05-29T00:00:00Z"
    }
  ],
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
}"#;

    let err = derive_korean_composition_outcome_from_fixture_json(fixture)
        .expect_err("unknown event key rejected per spec §6 rule 2");
    assert!(
        err.code.starts_with("M3_EDITOR_BRIDGE_TC004_"),
        "rejection code shall use the TC-004 prefix, got {}",
        err.code
    );
    assert!(
        err.code.contains("EVENT_UNKNOWN_KEY"),
        "rejection code shall convey the unknown-event-key reason, got {}",
        err.code
    );
}
