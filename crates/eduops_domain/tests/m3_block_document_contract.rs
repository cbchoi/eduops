use eduops_domain::{
    BLOCK_SCHEMA_VERSION, BlockDocument, BlockDocumentMetadata, EditorBlock, OwnerScope,
    PrivacyClass, ValidationState, project_document,
};

fn sample_blocks_canonical() -> Vec<EditorBlock> {
    vec![
        EditorBlock::heading(
            "asg_blk_001",
            None,
            "0001",
            "instruction",
            "과제 안내",
            PrivacyClass::Course,
            ValidationState::Pass,
        ),
        EditorBlock::paragraph(
            "asg_blk_002",
            None,
            "0002",
            "instruction",
            "다음 과제를 수행하세요. Solve the following.",
            PrivacyClass::Course,
            ValidationState::Unchecked,
        ),
        EditorBlock::checklist(
            "asg_blk_003",
            None,
            "0003",
            "instruction",
            vec![
                ("코드 작성", false),
                ("테스트 통과", false),
                ("회고 작성", false),
            ],
            PrivacyClass::Course,
            ValidationState::Unchecked,
        ),
    ]
}

fn sample_document(blocks: Vec<EditorBlock>) -> BlockDocument {
    BlockDocument {
        schema_version: BLOCK_SCHEMA_VERSION.to_string(),
        document_id: "doc_assignment_brief_0001".to_string(),
        assignment_instance_id: Some("asg_inst_0001".to_string()),
        owner_scope: OwnerScope::Assignment,
        blocks,
        metadata: BlockDocumentMetadata {
            created_by: "instructor".to_string(),
            updated_at: "1970-01-01T00:00:00Z".to_string(),
            source_commit_sha: None,
            validation_profile: "eduops-validation/0.1".to_string(),
        },
    }
}

#[test]
fn projection_is_deterministic_for_canonical_block_order() {
    let document_a = sample_document(sample_blocks_canonical());
    let document_b = sample_document(sample_blocks_canonical());

    let projection_a = project_document(&document_a).expect("projection succeeds");
    let projection_b = project_document(&document_b).expect("projection succeeds");

    assert_eq!(projection_a.canonical_json, projection_b.canonical_json);
    assert_eq!(
        projection_a.canonical_json_sha256,
        projection_b.canonical_json_sha256
    );
    assert_eq!(
        projection_a.markdown_projection,
        projection_b.markdown_projection
    );
    assert_eq!(
        projection_a.markdown_projection_sha256,
        projection_b.markdown_projection_sha256
    );
    assert_eq!(projection_a.canonical_json_sha256.len(), 64);
    assert_eq!(projection_a.markdown_projection_sha256.len(), 64);
    assert_eq!(projection_a.schema_version, BLOCK_SCHEMA_VERSION);
    assert!(
        projection_a
            .canonical_json
            .contains("\"schema_version\":\"eduops-block-schema/0.1\"")
    );
    assert!(
        projection_a
            .canonical_json
            .contains("\"document_id\":\"doc_assignment_brief_0001\"")
    );
}

#[test]
fn projection_input_field_order_does_not_change_canonical_output() {
    let direct = sample_document(sample_blocks_canonical());

    let mut shuffled_blocks = sample_blocks_canonical();
    shuffled_blocks.reverse();
    let shuffled = sample_document(shuffled_blocks);

    let projection_direct = project_document(&direct).expect("projection succeeds");
    let projection_shuffled = project_document(&shuffled).expect("projection succeeds");

    assert_eq!(
        projection_direct.canonical_json, projection_shuffled.canonical_json,
        "blocks must be canonically ordered by stable order_key"
    );
    assert_eq!(
        projection_direct.canonical_json_sha256,
        projection_shuffled.canonical_json_sha256
    );
    assert_eq!(
        projection_direct.markdown_projection,
        projection_shuffled.markdown_projection
    );
    assert_eq!(
        projection_direct.markdown_projection_sha256,
        projection_shuffled.markdown_projection_sha256
    );
}

#[test]
fn markdown_projection_emits_heading_paragraph_and_checklist_with_lf_endings() {
    let document = sample_document(sample_blocks_canonical());
    let projection = project_document(&document).expect("projection succeeds");

    let expected = "# 과제 안내\n\n다음 과제를 수행하세요. Solve the following.\n\n- [ ] 코드 작성\n- [ ] 테스트 통과\n- [ ] 회고 작성\n";

    assert_eq!(projection.markdown_projection, expected);
    assert!(
        !projection.markdown_projection.contains('\r'),
        "markdown projection must use LF line endings only"
    );
}

#[test]
fn projection_rejects_unsupported_schema_version() {
    let mut document = sample_document(sample_blocks_canonical());
    document.schema_version = "eduops-block-schema/0.0".to_string();

    let error = project_document(&document).expect_err("must reject unsupported schema");
    assert_eq!(error.code, "EDUOPS_DOMAIN_BLOCK_SCHEMA_VERSION");
}

#[test]
fn projection_rejects_duplicate_block_ids() {
    let mut blocks = sample_blocks_canonical();
    blocks.push(EditorBlock::paragraph(
        "asg_blk_002",
        None,
        "0099",
        "instruction",
        "중복 ID는 허용되지 않습니다.",
        PrivacyClass::Course,
        ValidationState::Unchecked,
    ));
    let document = sample_document(blocks);

    let error = project_document(&document).expect_err("must reject duplicate block_id");
    assert_eq!(error.code, "EDUOPS_DOMAIN_BLOCK_ID_DUPLICATE");
}
