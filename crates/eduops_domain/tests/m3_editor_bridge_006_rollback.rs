//! RED/GREEN contract for `TC-M3-EDITOR-BRIDGE-006` rollback per
//! [Editor Adapter Bridge TC-006 Fixture Source Contract Specification] v0.1.0
//! and bridge specification §10 error/rollback model: a rejected operation
//! re-renders from the last accepted canonical revision, the rejected candidate
//! is never journal-appended, and the canonical files are not mutated for a
//! rejected candidate.
//!
//! In-memory rollback-scenario test-bucket shape elected per spec §2 — no new
//! fixture JSON artifact is authored.

use eduops_domain::BlockPayload;
use eduops_domain::editor_bridge::derive_rollback_outcome_from_fixture_json;

fn rendered_block_ids(blocks: &[eduops_domain::EditorBlock]) -> Vec<String> {
    blocks.iter().map(|b| b.block_id.clone()).collect()
}

#[test]
fn tc_006_rejected_operation_renders_last_accepted_revision() {
    // Base has blk-1; accept an insert of blk-2 and an update of blk-1, then
    // reject a delete of blk-1. The rendered revision is the last accepted
    // canonical revision: blk-1 (updated) + blk-2. The rejected delete is not
    // applied and not journal-appended.
    let fixture = r#"{
  "base_blocks": [
    {
      "block_id": "blk-1",
      "order_key": "0001",
      "parent_block_id": null,
      "payload": { "kind": "paragraph", "text": "original" },
      "privacy_class": "course",
      "role": "paragraph",
      "validation_state": "unchecked"
    }
  ],
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-006-rollback",
  "editor_kind": "fixture-toolkit-neutral",
  "operations": [
    {
      "expected_verdict": "accept",
      "op_id": "op-001-insert-b2",
      "operation": {
        "kind": "insert_block",
        "block": {
          "block_id": "blk-2",
          "order_key": "0002",
          "parent_block_id": null,
          "payload": { "kind": "paragraph", "text": "second" },
          "privacy_class": "course",
          "role": "paragraph",
          "validation_state": "unchecked"
        }
      },
      "rejection_rule_id": null
    },
    {
      "expected_verdict": "accept",
      "op_id": "op-002-update-b1",
      "operation": {
        "kind": "update_block",
        "block_id": "blk-1",
        "payload": { "kind": "paragraph", "text": "updated" }
      },
      "rejection_rule_id": null
    },
    {
      "expected_verdict": "reject",
      "op_id": "op-003-delete-b1",
      "operation": {
        "kind": "delete_block",
        "block_id": "blk-1"
      },
      "rejection_rule_id": "TC006_OPERATION_REPLAY_CONFLICT"
    }
  ],
  "owner_scope": "workspace",
  "schema_version": "eduops-block-schema/0.1"
}"#;

    let outcome = derive_rollback_outcome_from_fixture_json(fixture)
        .expect("structurally valid rollback scenario derives an outcome");
    assert_eq!(outcome.document_id, "doc-tc-006-rollback");
    assert_eq!(outcome.base_revision_id, "rev_000");
    assert_eq!(
        rendered_block_ids(&outcome.rendered_revision),
        vec!["blk-1".to_string(), "blk-2".to_string()],
        "rendered revision is the last accepted canonical revision (blk-1 updated + blk-2)"
    );
    // The update to blk-1 was an accepted operation and is reflected.
    match &outcome.rendered_revision[0].payload {
        BlockPayload::Paragraph { text } => assert_eq!(text, "updated"),
        other => panic!("blk-1 should remain a paragraph, got {other:?}"),
    }
    assert!(
        outcome.transient_state_discarded,
        "a rejected candidate discards transient state"
    );
    assert_eq!(
        outcome.journal_appended_op_ids,
        vec![
            "op-001-insert-b2".to_string(),
            "op-002-update-b1".to_string()
        ],
        "only accepted candidates are journal-appended, in order"
    );
    assert_eq!(outcome.rejected_operations.len(), 1);
    assert_eq!(outcome.rejected_operations[0].op_id, "op-003-delete-b1");
    assert_eq!(
        outcome.rejected_operations[0].rejection_rule_id,
        "TC006_OPERATION_REPLAY_CONFLICT"
    );
}

#[test]
fn tc_006_no_rejection_scenario_keeps_transient_state() {
    // No rejected candidate: every accept is applied, transient state is not
    // discarded, and rejected_operations is empty.
    let fixture = r#"{
  "base_blocks": [
    {
      "block_id": "blk-1",
      "order_key": "0001",
      "parent_block_id": null,
      "payload": { "kind": "heading", "text": "TC-006" },
      "privacy_class": "course",
      "role": "heading-2",
      "validation_state": "unchecked"
    }
  ],
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-006-no-rejection",
  "editor_kind": "fixture-toolkit-neutral",
  "operations": [
    {
      "expected_verdict": "accept",
      "op_id": "op-001-insert-b2",
      "operation": {
        "kind": "insert_block",
        "block": {
          "block_id": "blk-2",
          "order_key": "0002",
          "parent_block_id": null,
          "payload": { "kind": "paragraph", "text": "body" },
          "privacy_class": "course",
          "role": "paragraph",
          "validation_state": "unchecked"
        }
      },
      "rejection_rule_id": null
    }
  ],
  "owner_scope": "workspace",
  "schema_version": "eduops-block-schema/0.1"
}"#;

    let outcome = derive_rollback_outcome_from_fixture_json(fixture)
        .expect("structurally valid rollback scenario derives an outcome");
    assert_eq!(
        rendered_block_ids(&outcome.rendered_revision),
        vec!["blk-1".to_string(), "blk-2".to_string()]
    );
    assert!(outcome.rejected_operations.is_empty());
    assert!(
        !outcome.transient_state_discarded,
        "no rejection means transient state is not discarded"
    );
    assert_eq!(
        outcome.journal_appended_op_ids,
        vec!["op-001-insert-b2".to_string()]
    );
}

#[test]
fn tc_006_rejected_insert_is_absent_from_render_and_journal() {
    // A rejected insert candidate must never appear in the rendered revision or
    // in journal_appended_op_ids (re-render uses the last accepted canonical
    // revision, not the rejected transient effect, per §10).
    let fixture = r#"{
  "base_blocks": [
    {
      "block_id": "blk-1",
      "order_key": "0001",
      "parent_block_id": null,
      "payload": { "kind": "paragraph", "text": "kept" },
      "privacy_class": "course",
      "role": "paragraph",
      "validation_state": "unchecked"
    }
  ],
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-006-rejected-insert",
  "editor_kind": "fixture-toolkit-neutral",
  "operations": [
    {
      "expected_verdict": "reject",
      "op_id": "op-001-insert-evil",
      "operation": {
        "kind": "insert_block",
        "block": {
          "block_id": "blk-evil",
          "order_key": "0002",
          "parent_block_id": null,
          "payload": { "kind": "paragraph", "text": "should not survive" },
          "privacy_class": "course",
          "role": "paragraph",
          "validation_state": "unchecked"
        }
      },
      "rejection_rule_id": "TC006_UNSUPPORTED_NODE"
    }
  ],
  "owner_scope": "workspace",
  "schema_version": "eduops-block-schema/0.1"
}"#;

    let outcome = derive_rollback_outcome_from_fixture_json(fixture)
        .expect("structurally valid rollback scenario derives an outcome");
    assert_eq!(
        rendered_block_ids(&outcome.rendered_revision),
        vec!["blk-1".to_string()],
        "the rejected insert's block never appears in the rendered revision"
    );
    assert!(
        !outcome
            .journal_appended_op_ids
            .iter()
            .any(|id| id == "op-001-insert-evil"),
        "a rejected candidate is never journal-appended"
    );
    assert!(outcome.transient_state_discarded);
    assert_eq!(outcome.rejected_operations.len(), 1);
    assert_eq!(outcome.rejected_operations[0].op_id, "op-001-insert-evil");
}

#[test]
fn tc_006_unknown_top_level_envelope_key_is_a_fixture_authoring_error() {
    let fixture = r#"{
  "base_blocks": [],
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-006-unknown-key",
  "editor_kind": "fixture-toolkit-neutral",
  "extra_field": "not_allowed",
  "operations": [],
  "owner_scope": "workspace",
  "schema_version": "eduops-block-schema/0.1"
}"#;

    let err = derive_rollback_outcome_from_fixture_json(fixture)
        .expect_err("unknown top-level envelope key is a fixture-authoring error");
    assert!(
        err.code.starts_with("M3_EDITOR_BRIDGE_TC006_"),
        "rejection code shall use the TC-006 prefix, got {}",
        err.code
    );
    assert!(err.code.contains("ENVELOPE_UNKNOWN_KEY"));
}

#[test]
fn tc_006_reject_without_rejection_rule_id_is_a_fixture_authoring_error() {
    let fixture = r#"{
  "base_blocks": [
    {
      "block_id": "blk-1",
      "order_key": "0001",
      "parent_block_id": null,
      "payload": { "kind": "paragraph", "text": "kept" },
      "privacy_class": "course",
      "role": "paragraph",
      "validation_state": "unchecked"
    }
  ],
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-006-reject-no-rule",
  "editor_kind": "fixture-toolkit-neutral",
  "operations": [
    {
      "expected_verdict": "reject",
      "op_id": "op-001-delete",
      "operation": {
        "kind": "delete_block",
        "block_id": "blk-1"
      },
      "rejection_rule_id": null
    }
  ],
  "owner_scope": "workspace",
  "schema_version": "eduops-block-schema/0.1"
}"#;

    let err = derive_rollback_outcome_from_fixture_json(fixture)
        .expect_err("a reject candidate without a rejection_rule_id is a fixture-authoring error");
    assert!(
        err.code.starts_with("M3_EDITOR_BRIDGE_TC006_"),
        "got {}",
        err.code
    );
    assert!(err.code.contains("REJECT_MISSING_RULE_ID"));
}

#[test]
fn tc_006_accept_with_rejection_rule_id_is_a_fixture_authoring_error() {
    let fixture = r#"{
  "base_blocks": [
    {
      "block_id": "blk-1",
      "order_key": "0001",
      "parent_block_id": null,
      "payload": { "kind": "paragraph", "text": "kept" },
      "privacy_class": "course",
      "role": "paragraph",
      "validation_state": "unchecked"
    }
  ],
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-006-accept-with-rule",
  "editor_kind": "fixture-toolkit-neutral",
  "operations": [
    {
      "expected_verdict": "accept",
      "op_id": "op-001-update",
      "operation": {
        "kind": "update_block",
        "block_id": "blk-1",
        "payload": { "kind": "paragraph", "text": "updated" }
      },
      "rejection_rule_id": "TC006_SHOULD_BE_NULL"
    }
  ],
  "owner_scope": "workspace",
  "schema_version": "eduops-block-schema/0.1"
}"#;

    let err = derive_rollback_outcome_from_fixture_json(fixture).expect_err(
        "an accept candidate with a non-null rejection_rule_id is a fixture-authoring error",
    );
    assert!(
        err.code.starts_with("M3_EDITOR_BRIDGE_TC006_"),
        "got {}",
        err.code
    );
    assert!(err.code.contains("ACCEPT_HAS_REJECTION_RULE_ID"));
}

#[test]
fn tc_006_unsupported_verdict_token_is_a_fixture_authoring_error() {
    let fixture = r#"{
  "base_blocks": [
    {
      "block_id": "blk-1",
      "order_key": "0001",
      "parent_block_id": null,
      "payload": { "kind": "paragraph", "text": "kept" },
      "privacy_class": "course",
      "role": "paragraph",
      "validation_state": "unchecked"
    }
  ],
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-006-bad-verdict",
  "editor_kind": "fixture-toolkit-neutral",
  "operations": [
    {
      "expected_verdict": "maybe",
      "op_id": "op-001-update",
      "operation": {
        "kind": "update_block",
        "block_id": "blk-1",
        "payload": { "kind": "paragraph", "text": "updated" }
      },
      "rejection_rule_id": null
    }
  ],
  "owner_scope": "workspace",
  "schema_version": "eduops-block-schema/0.1"
}"#;

    let err = derive_rollback_outcome_from_fixture_json(fixture)
        .expect_err("an unsupported expected_verdict token is a fixture-authoring error");
    assert!(
        err.code.starts_with("M3_EDITOR_BRIDGE_TC006_"),
        "got {}",
        err.code
    );
    assert!(err.code.contains("EXPECTED_VERDICT_UNSUPPORTED"));
}
