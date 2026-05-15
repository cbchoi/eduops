use eduops_domain::{
    BLOCK_SCHEMA_VERSION, BlockDocument, BlockDocumentMetadata, BlockPayload, EditorBlock,
    OwnerScope, PrivacyClass, TableAlignment, ValidationState, project_document,
};

fn fixture_document(blocks: Vec<EditorBlock>) -> BlockDocument {
    BlockDocument {
        schema_version: BLOCK_SCHEMA_VERSION.to_string(),
        document_id: "doc_korean_fixture_0001".to_string(),
        assignment_instance_id: None,
        owner_scope: OwnerScope::Knowledge,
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
fn korean_paragraph_projection_is_deterministic() {
    let blocks = vec![
        EditorBlock::heading(
            "kn_blk_001",
            None,
            "0001",
            "knowledge",
            "한국어 문서 검증",
            PrivacyClass::Course,
            ValidationState::Unchecked,
        ),
        EditorBlock::paragraph(
            "kn_blk_002",
            None,
            "0002",
            "knowledge",
            "본 문서는 한국어 텍스트 결정성을 검증합니다.",
            PrivacyClass::Course,
            ValidationState::Unchecked,
        ),
    ];
    let doc = fixture_document(blocks);
    let projection = project_document(&doc).expect("projection");

    assert!(
        projection
            .markdown_projection
            .contains("# 한국어 문서 검증")
    );
    assert!(
        projection
            .markdown_projection
            .contains("본 문서는 한국어 텍스트 결정성을 검증합니다.")
    );
    let again = project_document(&doc).expect("re-projection");
    assert_eq!(projection.canonical_json, again.canonical_json);
    assert_eq!(
        projection.markdown_projection_sha256,
        again.markdown_projection_sha256
    );
}

#[test]
fn code_block_emits_fenced_markdown_with_language() {
    let blocks = vec![EditorBlock {
        block_id: "kn_blk_010".to_string(),
        parent_block_id: None,
        order_key: "0001".to_string(),
        role: "knowledge".to_string(),
        payload: BlockPayload::Code {
            language: Some("cpp".to_string()),
            source: "int main() {\n    return 0;\n}".to_string(),
        },
        privacy_class: PrivacyClass::Course,
        validation_state: ValidationState::Unchecked,
    }];
    let doc = fixture_document(blocks);
    let projection = project_document(&doc).expect("projection");

    let expected = "```cpp\nint main() {\n    return 0;\n}\n```\n";
    assert_eq!(projection.markdown_projection, expected);
    assert!(
        projection.canonical_json.contains("\"language\":\"cpp\""),
        "canonical JSON should include code language: {}",
        projection.canonical_json
    );
    assert!(
        projection.canonical_json.contains("\"type\":\"code\""),
        "canonical JSON should include type=code: {}",
        projection.canonical_json
    );
}

#[test]
fn code_block_without_language_emits_plain_fence() {
    let blocks = vec![EditorBlock {
        block_id: "kn_blk_011".to_string(),
        parent_block_id: None,
        order_key: "0001".to_string(),
        role: "knowledge".to_string(),
        payload: BlockPayload::Code {
            language: None,
            source: "echo 안녕".to_string(),
        },
        privacy_class: PrivacyClass::Course,
        validation_state: ValidationState::Unchecked,
    }];
    let projection = project_document(&fixture_document(blocks)).expect("projection");
    assert_eq!(projection.markdown_projection, "```\necho 안녕\n```\n");
}

#[test]
fn table_block_emits_gfm_table_with_alignment_row() {
    let blocks = vec![EditorBlock {
        block_id: "kn_blk_020".to_string(),
        parent_block_id: None,
        order_key: "0001".to_string(),
        role: "knowledge".to_string(),
        payload: BlockPayload::Table {
            headers: vec!["항목".to_string(), "값".to_string(), "비고".to_string()],
            alignments: vec![
                TableAlignment::Left,
                TableAlignment::Center,
                TableAlignment::Right,
            ],
            rows: vec![
                vec!["행 1".to_string(), "100".to_string(), "안전".to_string()],
                vec!["행 2".to_string(), "200".to_string(), "보류".to_string()],
            ],
        },
        privacy_class: PrivacyClass::Course,
        validation_state: ValidationState::Unchecked,
    }];
    let doc = fixture_document(blocks);
    let projection = project_document(&doc).expect("projection");

    let expected = "| 항목 | 값 | 비고 |\n| :--- | :---: | ---: |\n| 행 1 | 100 | 안전 |\n| 행 2 | 200 | 보류 |\n";
    assert_eq!(projection.markdown_projection, expected);
    assert!(projection.canonical_json.contains("\"type\":\"table\""));
}

#[test]
fn table_with_column_mismatch_is_rejected() {
    let blocks = vec![EditorBlock {
        block_id: "kn_blk_030".to_string(),
        parent_block_id: None,
        order_key: "0001".to_string(),
        role: "knowledge".to_string(),
        payload: BlockPayload::Table {
            headers: vec!["A".to_string(), "B".to_string()],
            alignments: vec![TableAlignment::Left, TableAlignment::Left],
            rows: vec![vec!["only-one-cell".to_string()]],
        },
        privacy_class: PrivacyClass::Course,
        validation_state: ValidationState::Unchecked,
    }];
    let error =
        project_document(&fixture_document(blocks)).expect_err("must reject column mismatch");
    assert_eq!(error.code, "EDUOPS_DOMAIN_TABLE_COLUMN_MISMATCH");
}

#[test]
fn table_with_alignment_count_mismatch_is_rejected() {
    let blocks = vec![EditorBlock {
        block_id: "kn_blk_031".to_string(),
        parent_block_id: None,
        order_key: "0001".to_string(),
        role: "knowledge".to_string(),
        payload: BlockPayload::Table {
            headers: vec!["A".to_string(), "B".to_string()],
            alignments: vec![TableAlignment::Left],
            rows: vec![vec!["1".to_string(), "2".to_string()]],
        },
        privacy_class: PrivacyClass::Course,
        validation_state: ValidationState::Unchecked,
    }];
    let error =
        project_document(&fixture_document(blocks)).expect_err("must reject alignment mismatch");
    assert_eq!(error.code, "EDUOPS_DOMAIN_TABLE_COLUMN_MISMATCH");
}

#[test]
fn mixed_korean_code_and_table_projection_is_stable() {
    let blocks = vec![
        EditorBlock::heading(
            "kn_blk_040",
            None,
            "0001",
            "knowledge",
            "혼합 문서",
            PrivacyClass::Course,
            ValidationState::Unchecked,
        ),
        EditorBlock {
            block_id: "kn_blk_041".to_string(),
            parent_block_id: None,
            order_key: "0002".to_string(),
            role: "knowledge".to_string(),
            payload: BlockPayload::Code {
                language: Some("cpp".to_string()),
                source: "// 한글 주석\nint x = 1;".to_string(),
            },
            privacy_class: PrivacyClass::Course,
            validation_state: ValidationState::Unchecked,
        },
        EditorBlock {
            block_id: "kn_blk_042".to_string(),
            parent_block_id: None,
            order_key: "0003".to_string(),
            role: "knowledge".to_string(),
            payload: BlockPayload::Table {
                headers: vec!["키".to_string(), "값".to_string()],
                alignments: vec![TableAlignment::Left, TableAlignment::Left],
                rows: vec![vec!["a".to_string(), "1".to_string()]],
            },
            privacy_class: PrivacyClass::Course,
            validation_state: ValidationState::Unchecked,
        },
    ];

    let doc = fixture_document(blocks);
    let first = project_document(&doc).expect("first");
    let second = project_document(&doc).expect("second");
    assert_eq!(first.canonical_json, second.canonical_json);
    assert_eq!(first.markdown_projection, second.markdown_projection);
    assert_eq!(
        first.markdown_projection_sha256,
        second.markdown_projection_sha256
    );
    assert!(first.markdown_projection.contains("# 혼합 문서"));
    assert!(first.markdown_projection.contains("```cpp"));
    assert!(first.markdown_projection.contains("| 키 | 값 |"));
}
