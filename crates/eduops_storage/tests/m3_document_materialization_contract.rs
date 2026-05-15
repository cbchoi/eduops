use std::fs;
use std::path::PathBuf;

use eduops_domain::{
    BLOCK_SCHEMA_VERSION, BlockDocument, BlockDocumentMetadata, EditorBlock, OwnerScope,
    PrivacyClass, ValidationState, project_document,
};
use eduops_storage::{LocalStorageAdapter, MaterializeDocumentRequest};

fn sample_assignment_document() -> BlockDocument {
    BlockDocument {
        schema_version: BLOCK_SCHEMA_VERSION.to_string(),
        document_id: "doc_assignment_brief_0003".to_string(),
        assignment_instance_id: Some("asg_inst_0003".to_string()),
        owner_scope: OwnerScope::Assignment,
        blocks: vec![
            EditorBlock::heading(
                "asg_blk_100",
                None,
                "0001",
                "instruction",
                "재료화 안내",
                PrivacyClass::Course,
                ValidationState::Pass,
            ),
            EditorBlock::paragraph(
                "asg_blk_101",
                None,
                "0002",
                "instruction",
                "이 문서는 직렬화 검증 대상입니다.",
                PrivacyClass::Course,
                ValidationState::Unchecked,
            ),
        ],
        metadata: BlockDocumentMetadata {
            created_by: "instructor".to_string(),
            updated_at: "1970-01-01T00:00:00Z".to_string(),
            source_commit_sha: None,
            validation_profile: "eduops-validation/0.1".to_string(),
        },
    }
}

fn fresh_workspace(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("eduops-m3-t4-{label}-{}", std::process::id()));
    if root.exists() {
        fs::remove_dir_all(&root).expect("remove stale test workspace");
    }
    root
}

#[test]
fn materialize_writes_source_markdown_and_manifest_for_assignment_scope() {
    let workspace_root = fresh_workspace("primary");
    let adapter = LocalStorageAdapter::default();
    let document = sample_assignment_document();
    let projection = project_document(&document).expect("projection");

    let evidence = adapter
        .materialize_document(MaterializeDocumentRequest {
            workspace_root: workspace_root.clone(),
            document: document.clone(),
            relative_path: "documents/main".to_string(),
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect("materialize succeeds");

    let scope_root = workspace_root.join("assignment");
    let source_path = scope_root.join("documents/main.eduops.json");
    let markdown_path = scope_root.join("documents/main.md");
    let manifest_path = scope_root.join("documents/main.manifest.json");

    assert_eq!(evidence.source_json_path, source_path);
    assert_eq!(evidence.markdown_path, markdown_path);
    assert_eq!(evidence.manifest_path, manifest_path);
    assert!(source_path.exists());
    assert!(markdown_path.exists());
    assert!(manifest_path.exists());

    let source_bytes = fs::read(&source_path).expect("read source");
    let markdown_bytes = fs::read(&markdown_path).expect("read markdown");
    assert_eq!(source_bytes, projection.canonical_json.as_bytes());
    assert_eq!(markdown_bytes, projection.markdown_projection.as_bytes());
    assert_eq!(
        evidence.source_json_sha256,
        projection.canonical_json_sha256
    );
    assert_eq!(
        evidence.markdown_projection_sha256,
        projection.markdown_projection_sha256
    );
    assert_eq!(evidence.projection_profile, "eduops-projection/0.1");
    assert!(evidence.warnings.is_empty());
    assert!(
        evidence
            .audit_event_id
            .starts_with("audit_storage_materialize_document_")
    );

    let manifest = fs::read_to_string(&manifest_path).expect("read manifest");
    assert!(manifest.contains(&format!(
        "\"source_json_sha256\":\"{}\"",
        projection.canonical_json_sha256
    )));
    assert!(manifest.contains(&format!(
        "\"markdown_projection_sha256\":\"{}\"",
        projection.markdown_projection_sha256
    )));
    assert!(manifest.contains("\"projection_profile\":\"eduops-projection/0.1\""));
    assert!(manifest.contains("\"owner_scope\":\"assignment\""));
    assert!(manifest.contains("\"document_id\":\"doc_assignment_brief_0003\""));
    assert!(manifest.contains("\"warnings\":[]"));

    fs::remove_dir_all(&workspace_root).expect("cleanup");
}

#[test]
fn materialize_is_deterministic_for_identical_inputs() {
    let workspace_a = fresh_workspace("det-a");
    let workspace_b = fresh_workspace("det-b");
    let adapter = LocalStorageAdapter::default();
    let document = sample_assignment_document();

    let evidence_a = adapter
        .materialize_document(MaterializeDocumentRequest {
            workspace_root: workspace_a.clone(),
            document: document.clone(),
            relative_path: "documents/main".to_string(),
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect("materialize a");
    let evidence_b = adapter
        .materialize_document(MaterializeDocumentRequest {
            workspace_root: workspace_b.clone(),
            document,
            relative_path: "documents/main".to_string(),
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect("materialize b");

    assert_eq!(evidence_a.source_json_sha256, evidence_b.source_json_sha256);
    assert_eq!(
        evidence_a.markdown_projection_sha256,
        evidence_b.markdown_projection_sha256
    );

    fs::remove_dir_all(&workspace_a).expect("cleanup a");
    fs::remove_dir_all(&workspace_b).expect("cleanup b");
}

#[test]
fn materialize_rejects_live_external_action() {
    let workspace_root = fresh_workspace("live-fail");
    let adapter = LocalStorageAdapter::default();

    let error = adapter
        .materialize_document(MaterializeDocumentRequest {
            workspace_root: workspace_root.clone(),
            document: sample_assignment_document(),
            relative_path: "documents/main".to_string(),
            adapter_mode: "local".to_string(),
            live_external_action: true,
        })
        .expect_err("must reject live external action");
    assert_eq!(error.code, "EDUOPS_GATE_LOCAL_STORAGE_ONLY");
    assert!(!workspace_root.exists() || !workspace_root.join("assignment").exists());
}

#[test]
fn materialize_rejects_non_local_adapter_mode() {
    let workspace_root = fresh_workspace("mode-fail");
    let adapter = LocalStorageAdapter::default();

    let error = adapter
        .materialize_document(MaterializeDocumentRequest {
            workspace_root: workspace_root.clone(),
            document: sample_assignment_document(),
            relative_path: "documents/main".to_string(),
            adapter_mode: "remote".to_string(),
            live_external_action: false,
        })
        .expect_err("must reject non-local adapter mode");
    assert_eq!(error.code, "EDUOPS_GATE_LOCAL_STORAGE_ONLY");
}

#[test]
fn materialize_rejects_path_escape_attempt() {
    let workspace_root = fresh_workspace("path-escape");
    let adapter = LocalStorageAdapter::default();

    let error = adapter
        .materialize_document(MaterializeDocumentRequest {
            workspace_root: workspace_root.clone(),
            document: sample_assignment_document(),
            relative_path: "../escape/main".to_string(),
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect_err("must reject path escape");
    assert_eq!(error.code, "EDUOPS_VALIDATION_PATH_SCOPE");
}

#[test]
fn materialize_rejects_absolute_relative_path() {
    let workspace_root = fresh_workspace("abs-path");
    let adapter = LocalStorageAdapter::default();

    let error = adapter
        .materialize_document(MaterializeDocumentRequest {
            workspace_root: workspace_root.clone(),
            document: sample_assignment_document(),
            relative_path: "/etc/main".to_string(),
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect_err("must reject absolute path");
    assert_eq!(error.code, "EDUOPS_VALIDATION_PATH_SCOPE");
}
