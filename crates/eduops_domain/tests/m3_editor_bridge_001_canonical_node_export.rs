use std::fs;
use std::path::PathBuf;

use eduops_domain::editor_bridge::project_fixture_json;
use eduops_domain::{BLOCK_SCHEMA_VERSION, BlockPayload, OwnerScope};

const FIXTURE_RELATIVE: &str =
    "fixtures/editor_adapter_bridge/tc-001-canonical-node-export/baseline.json";

fn workspace_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root resolvable from CARGO_MANIFEST_DIR")
        .to_path_buf()
}

fn load_fixture_json() -> String {
    let path = workspace_root().join(FIXTURE_RELATIVE);
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("fixture not readable at {}: {}", path.display(), e))
}

#[test]
fn tc_001_baseline_fixture_projects_to_block_document() {
    let json = load_fixture_json();
    let document = project_fixture_json(&json).expect("fixture projects without error");

    assert_eq!(
        document.document_id,
        "doc-tc-001-canonical-node-export-baseline"
    );
    assert_eq!(document.schema_version, BLOCK_SCHEMA_VERSION);
    assert_eq!(document.owner_scope, OwnerScope::Workspace);
    assert_eq!(document.assignment_instance_id, None);
    assert_eq!(document.blocks.len(), 5);

    let block_ids: Vec<&str> = document
        .blocks
        .iter()
        .map(|b| b.block_id.as_str())
        .collect();
    assert_eq!(
        block_ids,
        vec![
            "blk-heading-1",
            "blk-para-1",
            "blk-checklist-1",
            "blk-code-1",
            "blk-table-1",
        ]
    );

    let order_keys: Vec<&str> = document
        .blocks
        .iter()
        .map(|b| b.order_key.as_str())
        .collect();
    assert_eq!(order_keys, vec!["0001", "0002", "0003", "0004", "0005"]);

    for block in &document.blocks {
        assert_eq!(block.parent_block_id, None);
    }

    match &document.blocks[0].payload {
        BlockPayload::Heading { text } => {
            assert_eq!(text, "TC-M3-EDITOR-BRIDGE-001 fixture document");
        }
        _ => panic!("blocks[0] is not Heading"),
    }
    assert_eq!(document.blocks[0].role, "heading-2");

    match &document.blocks[1].payload {
        BlockPayload::Paragraph { text } => {
            assert_eq!(
                text,
                "이 문서는 캐노니컬 노드 익스포트 (canonical node export) 테스트를 위한 fixture입니다."
            );
        }
        _ => panic!("blocks[1] is not Paragraph"),
    }

    match &document.blocks[2].payload {
        BlockPayload::Checklist { items } => {
            assert_eq!(items.len(), 2);
            assert_eq!(items[0].text, "최상위 항목 (top-level item)");
            assert_eq!(items[0].checked, false);
            assert_eq!(items[1].text, "Nested sub-item already checked");
            assert_eq!(items[1].checked, true);
        }
        _ => panic!("blocks[2] is not Checklist"),
    }

    match &document.blocks[3].payload {
        BlockPayload::Code { language, source } => {
            assert_eq!(language.as_deref(), Some("rust"));
            assert_eq!(
                source,
                "fn main() {\n    println!(\"안녕하세요, EduOps!\");\n}"
            );
        }
        _ => panic!("blocks[3] is not Code"),
    }

    match &document.blocks[4].payload {
        BlockPayload::Table {
            headers,
            alignments,
            rows,
        } => {
            assert_eq!(headers, &["Block kind".to_string(), "Notes".to_string()]);
            assert_eq!(alignments.len(), 2);
            assert_eq!(rows.len(), 2);
            assert_eq!(
                rows[0],
                vec!["헤딩 (heading)".to_string(), "Stable block id".to_string()]
            );
            assert_eq!(
                rows[1],
                vec![
                    "체크리스트 (checklist)".to_string(),
                    "Items sorted by order_key".to_string(),
                ]
            );
        }
        _ => panic!("blocks[4] is not Table"),
    }
}

#[test]
fn tc_001_projection_is_deterministic_across_calls() {
    let json = load_fixture_json();
    let first = project_fixture_json(&json).expect("first projection");
    let second = project_fixture_json(&json).expect("second projection");
    assert_eq!(first, second);
}

#[test]
fn tc_001_projection_rejects_unknown_envelope_key() {
    let bad = r#"{
  "document_id": "doc-x",
  "editor_kind": "fixture-toolkit-neutral",
  "extra_key": "nope",
  "nodes": [],
  "schema_version": "0.1.0"
}"#;
    let err = project_fixture_json(bad).expect_err("unknown envelope key rejected");
    assert!(err.code.contains("UNKNOWN_KEY") || err.code.contains("UNKNOWN"));
}

#[test]
fn tc_001_projection_rejects_wrong_editor_kind() {
    let bad = r#"{
  "document_id": "doc-x",
  "editor_kind": "tiptap",
  "nodes": [],
  "schema_version": "0.1.0"
}"#;
    let err = project_fixture_json(bad).expect_err("non-neutral editor_kind rejected");
    assert!(err.code.contains("EDITOR_KIND"));
}

#[test]
fn tc_001_projection_rejects_duplicate_block_id() {
    let bad = r#"{
  "document_id": "doc-x",
  "editor_kind": "fixture-toolkit-neutral",
  "nodes": [
    {"block_id": "dup", "kind": "paragraph", "order_key": "0001", "text": "a"},
    {"block_id": "dup", "kind": "paragraph", "order_key": "0002", "text": "b"}
  ],
  "schema_version": "0.1.0"
}"#;
    let err = project_fixture_json(bad).expect_err("duplicate block_id rejected");
    assert!(err.code.contains("BLOCK_ID"));
}

#[test]
fn tc_001_projection_sorts_nodes_by_order_key() {
    let json = r#"{
  "document_id": "doc-x",
  "editor_kind": "fixture-toolkit-neutral",
  "nodes": [
    {"block_id": "b", "kind": "paragraph", "order_key": "0002", "text": "b"},
    {"block_id": "a", "kind": "paragraph", "order_key": "0001", "text": "a"}
  ],
  "schema_version": "0.1.0"
}"#;
    let document = project_fixture_json(json).expect("unsorted fixture nodes canonicalized");
    let block_ids: Vec<&str> = document
        .blocks
        .iter()
        .map(|b| b.block_id.as_str())
        .collect();
    assert_eq!(block_ids, vec!["a", "b"]);
}

#[test]
fn tc_001_projection_sorts_checklist_items_by_order_key() {
    let json = r#"{
  "document_id": "doc-x",
  "editor_kind": "fixture-toolkit-neutral",
  "nodes": [
    {"block_id": "todo", "items": [
      {"checked": true, "indent": 1, "order_key": "0002", "text": "second"},
      {"checked": false, "indent": 0, "order_key": "0001", "text": "first"}
    ], "kind": "checklist", "order_key": "0001"}
  ],
  "schema_version": "0.1.0"
}"#;
    let document = project_fixture_json(json).expect("unsorted checklist items canonicalized");
    match &document.blocks[0].payload {
        BlockPayload::Checklist { items } => {
            assert_eq!(items[0].text, "first");
            assert_eq!(items[1].text, "second");
        }
        _ => panic!("blocks[0] is not Checklist"),
    }
}

#[test]
fn tc_001_projection_rejects_duplicate_json_keys() {
    let bad = r#"{
  "document_id": "doc-x",
  "document_id": "doc-y",
  "editor_kind": "fixture-toolkit-neutral",
  "nodes": [],
  "schema_version": "0.1.0"
}"#;
    let err = project_fixture_json(bad).expect_err("duplicate JSON key rejected");
    assert!(err.code.contains("DUPLICATE_KEY"));
}

#[test]
fn tc_001_projection_rejects_unescaped_control_character_in_json_string() {
    let bad = "{\n  \"document_id\": \"doc-x\",\n  \"editor_kind\": \"fixture-toolkit-neutral\",\n  \"nodes\": [\n    {\"block_id\": \"a\", \"kind\": \"paragraph\", \"order_key\": \"0001\", \"text\": \"line\nbreak\"}\n  ],\n  \"schema_version\": \"0.1.0\"\n}";
    let err = project_fixture_json(bad).expect_err("invalid JSON string rejected");
    assert!(err.code.contains("CONTROL"));
}

#[test]
fn tc_001_projection_rejects_malformed_json_numbers() {
    let leading_zero = r#"{
  "document_id": "doc-x",
  "editor_kind": "fixture-toolkit-neutral",
  "nodes": [
    {"block_id": "a", "kind": "heading", "level": 01, "order_key": "0001", "text": "bad"}
  ],
  "schema_version": "0.1.0"
}"#;
    let err = project_fixture_json(leading_zero).expect_err("leading-zero number rejected");
    assert!(err.code.contains("NUMBER"));

    let trailing_decimal = r#"{
  "document_id": "doc-x",
  "editor_kind": "fixture-toolkit-neutral",
  "nodes": [
    {"block_id": "a", "kind": "heading", "level": 1., "order_key": "0001", "text": "bad"}
  ],
  "schema_version": "0.1.0"
}"#;
    let err = project_fixture_json(trailing_decimal).expect_err("trailing-decimal number rejected");
    assert!(err.code.contains("NUMBER"));
}

#[test]
fn tc_001_projection_decodes_json_surrogate_pairs() {
    let json = r#"{
  "document_id": "doc-x",
  "editor_kind": "fixture-toolkit-neutral",
  "nodes": [
    {"block_id": "a", "kind": "paragraph", "order_key": "0001", "text": "emoji: \uD83D\uDE00"}
  ],
  "schema_version": "0.1.0"
}"#;
    let document = project_fixture_json(json).expect("valid surrogate pair decoded");
    match &document.blocks[0].payload {
        BlockPayload::Paragraph { text } => assert_eq!(text, "emoji: 😀"),
        _ => panic!("blocks[0] is not Paragraph"),
    }
}
