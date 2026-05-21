use eduops_domain::editor_bridge::derive_journal_operations_from_fixture_json;
use eduops_domain::{
    BLOCK_SCHEMA_VERSION, BlockDocument, BlockDocumentMetadata, BlockPayload, ChecklistItem,
    EditOperationKind, OwnerScope, PrivacyClass, TableAlignment, ValidationState, replay_journal,
};

fn empty_document(document_id: &str) -> BlockDocument {
    BlockDocument {
        schema_version: BLOCK_SCHEMA_VERSION.to_string(),
        document_id: document_id.to_string(),
        assignment_instance_id: None,
        owner_scope: OwnerScope::Workspace,
        blocks: Vec::new(),
        metadata: BlockDocumentMetadata {
            created_by: "tc-003-test-fixture".to_string(),
            updated_at: "1970-01-01T00:00:00Z".to_string(),
            source_commit_sha: None,
            validation_profile: "m3-editor-bridge-tc003-baseline".to_string(),
        },
    }
}

#[test]
fn tc_003_insert_update_delete_sequence_derives_and_replays() {
    let fixture = r#"{
  "actor_id": "professor-tc003",
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-003-journal-operation-derivation-baseline",
  "editor_kind": "fixture-toolkit-neutral",
  "path_scope": "workspace",
  "schema_version": "0.1.0",
  "transactions": [
    {
      "kind": "insert",
      "op_id": "op-001",
      "payload": {
        "block_id": "blk-para-1",
        "order_key": "0001",
        "parent_block_id": null,
        "payload": { "kind": "paragraph", "text": "안녕 hello" },
        "privacy_class": "course",
        "role": "paragraph",
        "validation_state": "unchecked"
      },
      "resulting_revision_id": "rev_001",
      "sequence_index": 0,
      "timestamp": "2026-05-22T00:00:00Z"
    },
    {
      "kind": "update",
      "op_id": "op-002",
      "payload": {
        "block_id": "blk-para-1",
        "payload": { "kind": "paragraph", "text": "안녕 world" }
      },
      "resulting_revision_id": "rev_002",
      "sequence_index": 1,
      "timestamp": "2026-05-22T00:00:01Z"
    },
    {
      "kind": "delete",
      "op_id": "op-003",
      "payload": { "block_id": "blk-para-1" },
      "resulting_revision_id": "rev_003",
      "sequence_index": 2,
      "timestamp": "2026-05-22T00:00:02Z"
    }
  ]
}"#;

    let derived = derive_journal_operations_from_fixture_json(fixture)
        .expect("happy-path fixture derives without error");
    assert_eq!(derived.len(), 3);

    // Per spec §5.1.1: envelope-level fields project into each EditOperation.
    for op in &derived {
        assert_eq!(op.actor_id, "professor-tc003");
        assert_eq!(
            op.document_id,
            "doc-tc-003-journal-operation-derivation-baseline"
        );
        assert_eq!(op.path_scope, OwnerScope::Workspace);
    }

    // Per spec §5.1.1: base_revision_id chains through resulting_revision_id.
    assert_eq!(derived[0].base_revision_id, "rev_000");
    assert_eq!(derived[0].resulting_revision_id, "rev_001");
    assert_eq!(derived[1].base_revision_id, "rev_001");
    assert_eq!(derived[1].resulting_revision_id, "rev_002");
    assert_eq!(derived[2].base_revision_id, "rev_002");
    assert_eq!(derived[2].resulting_revision_id, "rev_003");

    // Per spec §5.1: kind maps directly onto canonical EditOperationKind.
    match &derived[0].kind {
        EditOperationKind::InsertBlock { block } => {
            assert_eq!(block.block_id, "blk-para-1");
            assert_eq!(block.order_key, "0001");
            assert_eq!(block.role, "paragraph");
            assert_eq!(block.privacy_class, PrivacyClass::Course);
            assert_eq!(block.validation_state, ValidationState::Unchecked);
            match &block.payload {
                BlockPayload::Paragraph { text } => assert_eq!(text, "안녕 hello"),
                other => panic!("expected paragraph payload, got {:?}", other),
            }
        }
        other => panic!("expected InsertBlock, got {:?}", other),
    }
    match &derived[1].kind {
        EditOperationKind::UpdateBlock { block_id, payload } => {
            assert_eq!(block_id, "blk-para-1");
            match payload {
                BlockPayload::Paragraph { text } => assert_eq!(text, "안녕 world"),
                other => panic!("expected paragraph payload in update, got {:?}", other),
            }
        }
        other => panic!("expected UpdateBlock, got {:?}", other),
    }
    match &derived[2].kind {
        EditOperationKind::DeleteBlock { block_id } => assert_eq!(block_id, "blk-para-1"),
        other => panic!("expected DeleteBlock, got {:?}", other),
    }

    // Per spec §5.4: replay_journal succeeds against an empty initial document.
    let initial = empty_document("doc-tc-003-journal-operation-derivation-baseline");
    let final_state = replay_journal(initial, &derived).expect("replay valid for happy path");
    assert!(final_state.document.blocks.is_empty());
    assert_eq!(final_state.tombstoned_block_ids, vec!["blk-para-1"]);
    assert_eq!(final_state.current_revision_id, "rev_003");
}

#[test]
fn tc_003_insert_covers_all_five_baseline_block_payloads() {
    let fixture = r#"{
  "actor_id": "professor-tc003",
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-003-five-baseline-payloads",
  "editor_kind": "fixture-toolkit-neutral",
  "path_scope": "knowledge",
  "schema_version": "0.1.0",
  "transactions": [
    {
      "kind": "insert",
      "op_id": "op-heading",
      "payload": {
        "block_id": "blk-heading-1",
        "order_key": "0001",
        "parent_block_id": null,
        "payload": { "kind": "heading", "text": "TC-003" },
        "privacy_class": "course",
        "role": "heading-2",
        "validation_state": "unchecked"
      },
      "resulting_revision_id": "rev_001",
      "sequence_index": 0,
      "timestamp": "2026-05-22T00:00:00Z"
    },
    {
      "kind": "insert",
      "op_id": "op-checklist",
      "payload": {
        "block_id": "blk-checklist-1",
        "order_key": "0002",
        "parent_block_id": null,
        "payload": {
          "kind": "checklist",
          "items": [
            { "text": "first", "checked": false },
            { "text": "second", "checked": true }
          ]
        },
        "privacy_class": "course",
        "role": "checklist",
        "validation_state": "unchecked"
      },
      "resulting_revision_id": "rev_002",
      "sequence_index": 1,
      "timestamp": "2026-05-22T00:00:01Z"
    },
    {
      "kind": "insert",
      "op_id": "op-code",
      "payload": {
        "block_id": "blk-code-1",
        "order_key": "0003",
        "parent_block_id": null,
        "payload": { "kind": "code", "language": "rust", "source": "fn main() {}" },
        "privacy_class": "course",
        "role": "code",
        "validation_state": "unchecked"
      },
      "resulting_revision_id": "rev_003",
      "sequence_index": 2,
      "timestamp": "2026-05-22T00:00:02Z"
    },
    {
      "kind": "insert",
      "op_id": "op-table",
      "payload": {
        "block_id": "blk-table-1",
        "order_key": "0004",
        "parent_block_id": null,
        "payload": {
          "kind": "table",
          "headers": ["A", "B"],
          "alignments": ["left", "right"],
          "rows": [["1", "2"], ["3", "4"]]
        },
        "privacy_class": "course",
        "role": "table",
        "validation_state": "unchecked"
      },
      "resulting_revision_id": "rev_004",
      "sequence_index": 3,
      "timestamp": "2026-05-22T00:00:03Z"
    },
    {
      "kind": "insert",
      "op_id": "op-paragraph",
      "payload": {
        "block_id": "blk-para-1",
        "order_key": "0005",
        "parent_block_id": null,
        "payload": { "kind": "paragraph", "text": "tail" },
        "privacy_class": "course",
        "role": "paragraph",
        "validation_state": "unchecked"
      },
      "resulting_revision_id": "rev_005",
      "sequence_index": 4,
      "timestamp": "2026-05-22T00:00:04Z"
    }
  ]
}"#;

    let derived = derive_journal_operations_from_fixture_json(fixture)
        .expect("five-baseline-payload fixture derives without error");
    assert_eq!(derived.len(), 5);

    // All five inserts produce InsertBlock with the expected BlockPayload variants.
    let payloads: Vec<&BlockPayload> = derived
        .iter()
        .map(|op| match &op.kind {
            EditOperationKind::InsertBlock { block } => &block.payload,
            other => panic!("expected InsertBlock, got {:?}", other),
        })
        .collect();
    assert!(matches!(payloads[0], BlockPayload::Heading { .. }));
    assert!(matches!(payloads[1], BlockPayload::Checklist { .. }));
    assert!(matches!(payloads[2], BlockPayload::Code { .. }));
    assert!(matches!(payloads[3], BlockPayload::Table { .. }));
    assert!(matches!(payloads[4], BlockPayload::Paragraph { .. }));

    if let BlockPayload::Checklist { items } = payloads[1] {
        assert_eq!(items.len(), 2);
        assert_eq!(
            items[0],
            ChecklistItem {
                text: "first".to_string(),
                checked: false,
            }
        );
        assert_eq!(items[1].checked, true);
    } else {
        unreachable!()
    }
    if let BlockPayload::Code { language, source } = payloads[2] {
        assert_eq!(language.as_deref(), Some("rust"));
        assert_eq!(source, "fn main() {}");
    } else {
        unreachable!()
    }
    if let BlockPayload::Table {
        headers,
        alignments,
        rows,
    } = payloads[3]
    {
        assert_eq!(headers, &["A".to_string(), "B".to_string()]);
        assert_eq!(alignments, &[TableAlignment::Left, TableAlignment::Right]);
        assert_eq!(rows.len(), 2);
    } else {
        unreachable!()
    }

    // path_scope from the envelope projects onto every derived EditOperation.
    for op in &derived {
        assert_eq!(op.path_scope, OwnerScope::Knowledge);
    }

    // Replay against an empty initial document is valid.
    let initial = empty_document("doc-tc-003-five-baseline-payloads");
    let final_state = replay_journal(initial, &derived).expect("replay valid");
    assert_eq!(final_state.document.blocks.len(), 5);
}

#[test]
fn tc_003_derivation_passes_through_fixtures_that_replay_journal_rejects() {
    // Per spec §5.4 negative-fixture rule: derivation succeeds, replay_journal rejects.
    // This fixture inserts blk-para-1 twice (duplicate insert).
    let fixture = r#"{
  "actor_id": "professor-tc003",
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-003-duplicate-insert",
  "editor_kind": "fixture-toolkit-neutral",
  "path_scope": "workspace",
  "schema_version": "0.1.0",
  "transactions": [
    {
      "kind": "insert",
      "op_id": "op-001",
      "payload": {
        "block_id": "blk-para-1",
        "order_key": "0001",
        "parent_block_id": null,
        "payload": { "kind": "paragraph", "text": "first" },
        "privacy_class": "course",
        "role": "paragraph",
        "validation_state": "unchecked"
      },
      "resulting_revision_id": "rev_001",
      "sequence_index": 0,
      "timestamp": "2026-05-22T00:00:00Z"
    },
    {
      "kind": "insert",
      "op_id": "op-002",
      "payload": {
        "block_id": "blk-para-1",
        "order_key": "0002",
        "parent_block_id": null,
        "payload": { "kind": "paragraph", "text": "duplicate" },
        "privacy_class": "course",
        "role": "paragraph",
        "validation_state": "unchecked"
      },
      "resulting_revision_id": "rev_002",
      "sequence_index": 1,
      "timestamp": "2026-05-22T00:00:01Z"
    }
  ]
}"#;

    let derived = derive_journal_operations_from_fixture_json(fixture)
        .expect("derivation passes through the duplicate-insert fixture per spec §5.4");
    assert_eq!(derived.len(), 2);

    let initial = empty_document("doc-tc-003-duplicate-insert");
    let err = replay_journal(initial, &derived)
        .expect_err("replay_journal rejects the duplicate insert per existing M3-T3 contract");
    assert_eq!(err.code, "EDUOPS_DOMAIN_JOURNAL_DUPLICATE_INSERT");
}

#[test]
fn tc_003_derivation_rejects_deferred_move_kind() {
    // Per spec §5.2: move / attach_asset / validate_block / bind_export are deferred
    // and shall fail validation at fixture-author time with an M3_EDITOR_BRIDGE_TC003_* code.
    let fixture = r#"{
  "actor_id": "professor-tc003",
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-003-deferred-move",
  "editor_kind": "fixture-toolkit-neutral",
  "path_scope": "workspace",
  "schema_version": "0.1.0",
  "transactions": [
    {
      "kind": "move",
      "op_id": "op-001",
      "payload": { "block_id": "blk-para-1", "new_order_key": "0002" },
      "resulting_revision_id": "rev_001",
      "sequence_index": 0,
      "timestamp": "2026-05-22T00:00:00Z"
    }
  ]
}"#;

    let err = derive_journal_operations_from_fixture_json(fixture)
        .expect_err("deferred kind rejected per spec §5.2");
    assert!(
        err.code.starts_with("M3_EDITOR_BRIDGE_TC003_"),
        "rejection code shall use the TC-003 prefix per spec §4, got {}",
        err.code
    );
    assert!(
        err.code.contains("DEFERRED") || err.code.contains("UNSUPPORTED"),
        "rejection code shall convey the deferred-kind reason, got {}",
        err.code
    );
}

#[test]
fn tc_003_derivation_rejects_unknown_top_level_envelope_key() {
    // Per spec §6 rule 1: closed top-level key set; unknown keys rejected.
    let fixture = r#"{
  "actor_id": "professor-tc003",
  "base_revision_id": "rev_000",
  "document_id": "doc-tc-003-unknown-envelope-key",
  "editor_kind": "fixture-toolkit-neutral",
  "extra_field": "not_allowed",
  "path_scope": "workspace",
  "schema_version": "0.1.0",
  "transactions": []
}"#;

    let err = derive_journal_operations_from_fixture_json(fixture)
        .expect_err("unknown top-level envelope key rejected per spec §6 rule 1");
    assert!(
        err.code.starts_with("M3_EDITOR_BRIDGE_TC003_"),
        "rejection code shall use the TC-003 prefix, got {}",
        err.code
    );
}
