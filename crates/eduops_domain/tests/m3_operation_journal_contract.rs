use eduops_domain::{
    BLOCK_SCHEMA_VERSION, BlockDocument, BlockDocumentMetadata, BlockPayload, EditOperation,
    EditOperationKind, EditorBlock, OwnerScope, PrivacyClass, ValidationState, project_document,
    replay_journal,
};

fn empty_assignment_document() -> BlockDocument {
    BlockDocument {
        schema_version: BLOCK_SCHEMA_VERSION.to_string(),
        document_id: "doc_assignment_brief_0002".to_string(),
        assignment_instance_id: Some("asg_inst_0002".to_string()),
        owner_scope: OwnerScope::Assignment,
        blocks: Vec::new(),
        metadata: BlockDocumentMetadata {
            created_by: "instructor".to_string(),
            updated_at: "1970-01-01T00:00:00Z".to_string(),
            source_commit_sha: None,
            validation_profile: "eduops-validation/0.1".to_string(),
        },
    }
}

fn insert_op(op_id: &str, base_rev: &str, next_rev: &str, block: EditorBlock) -> EditOperation {
    EditOperation {
        op_id: op_id.to_string(),
        document_id: "doc_assignment_brief_0002".to_string(),
        base_revision_id: base_rev.to_string(),
        actor_id: "instructor".to_string(),
        timestamp: "1970-01-01T00:00:00Z".to_string(),
        path_scope: OwnerScope::Assignment,
        kind: EditOperationKind::InsertBlock { block },
        resulting_revision_id: next_rev.to_string(),
    }
}

fn update_op(
    op_id: &str,
    base_rev: &str,
    next_rev: &str,
    block_id: &str,
    payload: BlockPayload,
) -> EditOperation {
    EditOperation {
        op_id: op_id.to_string(),
        document_id: "doc_assignment_brief_0002".to_string(),
        base_revision_id: base_rev.to_string(),
        actor_id: "instructor".to_string(),
        timestamp: "1970-01-01T00:00:00Z".to_string(),
        path_scope: OwnerScope::Assignment,
        kind: EditOperationKind::UpdateBlock {
            block_id: block_id.to_string(),
            payload,
        },
        resulting_revision_id: next_rev.to_string(),
    }
}

fn delete_op(op_id: &str, base_rev: &str, next_rev: &str, block_id: &str) -> EditOperation {
    EditOperation {
        op_id: op_id.to_string(),
        document_id: "doc_assignment_brief_0002".to_string(),
        base_revision_id: base_rev.to_string(),
        actor_id: "instructor".to_string(),
        timestamp: "1970-01-01T00:00:00Z".to_string(),
        path_scope: OwnerScope::Assignment,
        kind: EditOperationKind::DeleteBlock {
            block_id: block_id.to_string(),
        },
        resulting_revision_id: next_rev.to_string(),
    }
}

#[test]
fn replay_inserts_match_directly_built_document() {
    let blocks = vec![
        EditorBlock::heading(
            "asg_blk_010",
            None,
            "0001",
            "instruction",
            "안내",
            PrivacyClass::Course,
            ValidationState::Unchecked,
        ),
        EditorBlock::paragraph(
            "asg_blk_011",
            None,
            "0002",
            "instruction",
            "본문 텍스트",
            PrivacyClass::Course,
            ValidationState::Unchecked,
        ),
    ];

    let mut direct = empty_assignment_document();
    direct.blocks = blocks.clone();
    let direct_projection = project_document(&direct).expect("direct projection");

    let operations = vec![
        insert_op("op_001", "rev_000", "rev_001", blocks[0].clone()),
        insert_op("op_002", "rev_001", "rev_002", blocks[1].clone()),
    ];
    let state = replay_journal(empty_assignment_document(), &operations).expect("replay succeeds");
    let replay_projection = project_document(&state.document).expect("replay projection");

    assert_eq!(
        direct_projection.canonical_json,
        replay_projection.canonical_json
    );
    assert_eq!(
        direct_projection.canonical_json_sha256,
        replay_projection.canonical_json_sha256
    );
    assert_eq!(state.current_revision_id, "rev_002");
    assert!(state.tombstoned_block_ids.is_empty());
}

#[test]
fn replay_update_preserves_block_id_and_order_key() {
    let initial_block = EditorBlock::paragraph(
        "asg_blk_020",
        None,
        "0005",
        "instruction",
        "초안 문장",
        PrivacyClass::Course,
        ValidationState::Unchecked,
    );

    let operations = vec![
        insert_op("op_010", "rev_000", "rev_001", initial_block.clone()),
        update_op(
            "op_011",
            "rev_001",
            "rev_002",
            "asg_blk_020",
            BlockPayload::Paragraph {
                text: "수정된 문장".to_string(),
            },
        ),
    ];

    let state = replay_journal(empty_assignment_document(), &operations).expect("replay succeeds");

    assert_eq!(state.document.blocks.len(), 1);
    let updated = &state.document.blocks[0];
    assert_eq!(updated.block_id, "asg_blk_020");
    assert_eq!(updated.order_key, "0005");
    match &updated.payload {
        BlockPayload::Paragraph { text } => assert_eq!(text, "수정된 문장"),
        other => panic!("expected paragraph, got {other:?}"),
    }
    assert_eq!(state.current_revision_id, "rev_002");
}

#[test]
fn replay_delete_tombstones_block_without_erasing_evidence() {
    let block_a = EditorBlock::paragraph(
        "asg_blk_030",
        None,
        "0001",
        "instruction",
        "보존되는 본문",
        PrivacyClass::Course,
        ValidationState::Unchecked,
    );
    let block_b = EditorBlock::paragraph(
        "asg_blk_031",
        None,
        "0002",
        "instruction",
        "삭제 대상 본문",
        PrivacyClass::Course,
        ValidationState::Unchecked,
    );

    let operations = vec![
        insert_op("op_020", "rev_000", "rev_001", block_a.clone()),
        insert_op("op_021", "rev_001", "rev_002", block_b.clone()),
        delete_op("op_022", "rev_002", "rev_003", "asg_blk_031"),
    ];
    let state = replay_journal(empty_assignment_document(), &operations).expect("replay succeeds");

    assert_eq!(state.document.blocks.len(), 1);
    assert_eq!(state.document.blocks[0].block_id, "asg_blk_030");
    assert_eq!(state.tombstoned_block_ids, vec!["asg_blk_031".to_string()]);
    assert_eq!(state.current_revision_id, "rev_003");
}

#[test]
fn replay_is_deterministic_across_repeats() {
    let block = EditorBlock::heading(
        "asg_blk_040",
        None,
        "0001",
        "instruction",
        "표제",
        PrivacyClass::Course,
        ValidationState::Unchecked,
    );
    let operations = vec![
        insert_op("op_030", "rev_000", "rev_001", block),
        update_op(
            "op_031",
            "rev_001",
            "rev_002",
            "asg_blk_040",
            BlockPayload::Heading {
                text: "수정된 표제".to_string(),
            },
        ),
    ];

    let first = replay_journal(empty_assignment_document(), &operations).expect("first replay");
    let second = replay_journal(empty_assignment_document(), &operations).expect("second replay");

    let first_projection = project_document(&first.document).expect("first projection");
    let second_projection = project_document(&second.document).expect("second projection");

    assert_eq!(
        first_projection.canonical_json,
        second_projection.canonical_json
    );
    assert_eq!(
        first_projection.canonical_json_sha256,
        second_projection.canonical_json_sha256
    );
    assert_eq!(first.current_revision_id, second.current_revision_id);
    assert_eq!(first.tombstoned_block_ids, second.tombstoned_block_ids);
}

#[test]
fn replay_rejects_duplicate_insert() {
    let block = EditorBlock::paragraph(
        "asg_blk_050",
        None,
        "0001",
        "instruction",
        "본문",
        PrivacyClass::Course,
        ValidationState::Unchecked,
    );
    let operations = vec![
        insert_op("op_040", "rev_000", "rev_001", block.clone()),
        insert_op("op_041", "rev_001", "rev_002", block),
    ];

    let error = replay_journal(empty_assignment_document(), &operations)
        .expect_err("must reject duplicate insert");
    assert_eq!(error.code, "EDUOPS_DOMAIN_JOURNAL_DUPLICATE_INSERT");
}

#[test]
fn replay_rejects_update_on_missing_block() {
    let operations = vec![update_op(
        "op_050",
        "rev_000",
        "rev_001",
        "asg_blk_999",
        BlockPayload::Paragraph {
            text: "없는 블록".to_string(),
        },
    )];

    let error = replay_journal(empty_assignment_document(), &operations)
        .expect_err("must reject update on missing block");
    assert_eq!(error.code, "EDUOPS_DOMAIN_JOURNAL_UNKNOWN_BLOCK");
}

#[test]
fn replay_rejects_update_on_tombstoned_block() {
    let block = EditorBlock::paragraph(
        "asg_blk_060",
        None,
        "0001",
        "instruction",
        "삭제 예정",
        PrivacyClass::Course,
        ValidationState::Unchecked,
    );
    let operations = vec![
        insert_op("op_060", "rev_000", "rev_001", block),
        delete_op("op_061", "rev_001", "rev_002", "asg_blk_060"),
        update_op(
            "op_062",
            "rev_002",
            "rev_003",
            "asg_blk_060",
            BlockPayload::Paragraph {
                text: "되살리기 시도".to_string(),
            },
        ),
    ];

    let error = replay_journal(empty_assignment_document(), &operations)
        .expect_err("must reject update on tombstoned block");
    assert_eq!(error.code, "EDUOPS_DOMAIN_JOURNAL_TOMBSTONED_BLOCK");
}

#[test]
fn replay_rejects_revision_chain_mismatch() {
    let block = EditorBlock::paragraph(
        "asg_blk_070",
        None,
        "0001",
        "instruction",
        "본문",
        PrivacyClass::Course,
        ValidationState::Unchecked,
    );
    let operations = vec![insert_op("op_070", "rev_unexpected", "rev_001", block)];

    let error = replay_journal(empty_assignment_document(), &operations)
        .expect_err("must reject revision chain mismatch");
    assert_eq!(error.code, "EDUOPS_DOMAIN_JOURNAL_REVISION_CHAIN");
}
