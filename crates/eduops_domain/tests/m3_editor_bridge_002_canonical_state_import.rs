use std::fs;
use std::path::PathBuf;

use eduops_domain::BlockPayload;
use eduops_domain::editor_bridge::{export_block_document_to_fixture_json, project_fixture_json};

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
fn tc_002_export_round_trips_tc_001_fixture_canonical_document() {
    let tc001_json = load_fixture_json();
    let tc001_document = project_fixture_json(&tc001_json).expect("TC-001 fixture projects");

    let tc002_json = export_block_document_to_fixture_json(&tc001_document)
        .expect("canonical BlockDocument exports to fixture JSON");
    let tc002_document = project_fixture_json(&tc002_json).expect("TC-002 export re-projects");

    assert_eq!(tc002_document, tc001_document);
}

#[test]
fn tc_002_export_emits_closed_fixture_envelope_and_expected_baseline_shapes() {
    let tc001_json = load_fixture_json();
    let document = project_fixture_json(&tc001_json).expect("TC-001 fixture projects");

    let exported = export_block_document_to_fixture_json(&document)
        .expect("canonical BlockDocument exports to fixture JSON");

    assert!(exported.starts_with("{\n  \"document_id\": \"doc-tc-001-canonical-node-export-baseline\",\n  \"editor_kind\": \"fixture-toolkit-neutral\",\n  \"nodes\": ["));
    assert!(exported.contains("\n  \"schema_version\": \"0.1.0\"\n}"));
    assert!(exported.contains("\"kind\": \"heading\""));
    assert!(exported.contains("\"kind\": \"paragraph\""));
    assert!(exported.contains("\"kind\": \"checklist\""));
    assert!(exported.contains("\"kind\": \"code\""));
    assert!(exported.contains("\"kind\": \"table\""));
    assert!(exported.contains("\"indent\": 0"));
    assert!(!exported.contains("\"indent\": 1"));
    assert!(exported.contains("\"order_key\": \"0002\""));
}

#[test]
fn tc_002_export_rejects_unsupported_heading_role() {
    let tc001_json = load_fixture_json();
    let mut document = project_fixture_json(&tc001_json).expect("TC-001 fixture projects");
    document.blocks[0].role = "heading-seven".to_string();

    let err = export_block_document_to_fixture_json(&document)
        .expect_err("unsupported heading role rejected");
    assert!(err.code.contains("HEADING_ROLE"));
}

#[test]
fn tc_002_export_rejects_crlf_code_source() {
    let tc001_json = load_fixture_json();
    let mut document = project_fixture_json(&tc001_json).expect("TC-001 fixture projects");
    match &mut document.blocks[3].payload {
        BlockPayload::Code { source, .. } => *source = "fn main() {\r\n}".to_string(),
        _ => panic!("fixture block 3 is not code"),
    }

    let err = export_block_document_to_fixture_json(&document)
        .expect_err("CRLF code source rejected for deterministic v0.1 export");
    assert!(err.code.contains("CODE_SOURCE"));
}
