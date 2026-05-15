use std::fs;
use std::path::PathBuf;

use eduops_domain::{
    IdentityBinding, IdentityBindingRegistry, IdentityBindingStatus, ROSTER_SCHEMA_VERSION,
    RosterImportRequest, RosterRecord, RosterRecordInput, RosterRecordStatus,
    import_roster_records,
};
use eduops_storage::{LocalStorageAdapter, ProvisionWorkspaceRequest};

fn fresh_workspace(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("eduops-m4-t4-{label}-{}", std::process::id()));
    if root.exists() {
        fs::remove_dir_all(&root).expect("remove stale test workspace");
    }
    root
}

fn sample_record() -> RosterRecord {
    let request = RosterImportRequest {
        course_id: "course_sweng101_2026-spring".to_string(),
        source_path: "fixtures/roster/section_a.csv".to_string(),
        file_content: b"header\n".to_vec(),
        records: vec![RosterRecordInput {
            course_id: "course_sweng101_2026-spring".to_string(),
            section_id: "section_a".to_string(),
            student_internal_id: "stu_0001".to_string(),
            student_display_name: "김민준".to_string(),
            email: Some("minjun@example.ac.kr".to_string()),
            github_username_claimed: Some("minjun-kim".to_string()),
            status: RosterRecordStatus::Imported,
            privacy_flags: Vec::new(),
        }],
    };
    import_roster_records(&request)
        .expect("import")
        .accepted
        .into_iter()
        .next()
        .expect("one record")
}

fn bound_binding(record: &RosterRecord) -> IdentityBinding {
    let mut registry = IdentityBindingRegistry::new();
    registry.invite(record, "instructor").expect("invite");
    registry
        .bind(record, "minjun-kim", "instructor")
        .expect("bind")
}

fn invited_binding(record: &RosterRecord) -> IdentityBinding {
    let mut registry = IdentityBindingRegistry::new();
    registry.invite(record, "instructor").expect("invite")
}

#[test]
fn provision_creates_per_student_workspace_for_bound_binding() {
    let workspace_root = fresh_workspace("primary");
    let adapter = LocalStorageAdapter::default();
    let record = sample_record();
    let binding = bound_binding(&record);

    let evidence = adapter
        .provision_workspace(ProvisionWorkspaceRequest {
            workspace_root: workspace_root.clone(),
            binding: binding.clone(),
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect("provision");

    let expected_path = workspace_root
        .join("students")
        .join(&record.course_id)
        .join(&record.student_internal_id);
    assert_eq!(evidence.student_workspace_path, expected_path);
    assert!(expected_path.join("assignment").is_dir());
    assert!(expected_path.join("workspace").is_dir());
    assert!(expected_path.join("knowledge").is_dir());
    let manifest_path = expected_path.join(".provision-manifest.json");
    assert!(manifest_path.exists());
    let manifest = fs::read_to_string(&manifest_path).expect("read manifest");
    assert!(manifest.contains("\"course_id\":\"course_sweng101_2026-spring\""));
    assert!(manifest.contains("\"student_internal_id\":\"stu_0001\""));
    assert!(manifest.contains("\"status\":\"bound\""));
    assert!(manifest.contains(&format!("\"schema_version\":\"{}\"", ROSTER_SCHEMA_VERSION)));
    assert!(!manifest.contains("minjun-kim"));
    assert!(manifest.contains("\"github_username_sha256\":"));
    assert!(evidence.created);
    assert_eq!(evidence.binding_status, IdentityBindingStatus::Bound);
    assert!(
        evidence
            .audit_event_id
            .starts_with("audit_workspace_provision_")
    );

    fs::remove_dir_all(&workspace_root).expect("cleanup");
}

#[test]
fn provision_is_idempotent_for_existing_workspace() {
    let workspace_root = fresh_workspace("idem");
    let adapter = LocalStorageAdapter::default();
    let record = sample_record();
    let binding = bound_binding(&record);

    let first = adapter
        .provision_workspace(ProvisionWorkspaceRequest {
            workspace_root: workspace_root.clone(),
            binding: binding.clone(),
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect("provision first");
    assert!(first.created);

    let second = adapter
        .provision_workspace(ProvisionWorkspaceRequest {
            workspace_root: workspace_root.clone(),
            binding,
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect("provision second");
    assert!(!second.created);
    assert_eq!(second.student_workspace_path, first.student_workspace_path);

    fs::remove_dir_all(&workspace_root).expect("cleanup");
}

#[test]
fn provision_rejects_invited_binding() {
    let workspace_root = fresh_workspace("invited");
    let adapter = LocalStorageAdapter::default();
    let record = sample_record();
    let binding = invited_binding(&record);

    let error = adapter
        .provision_workspace(ProvisionWorkspaceRequest {
            workspace_root: workspace_root.clone(),
            binding,
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect_err("must reject invited binding");
    assert_eq!(error.code, "EDUOPS_ACCESS_BINDING_NOT_ACCEPTED");
    assert!(
        !workspace_root.join("students").exists(),
        "no workspace tree should be created when provisioning is rejected"
    );
}

#[test]
fn provision_rejects_live_external_action() {
    let workspace_root = fresh_workspace("live");
    let adapter = LocalStorageAdapter::default();
    let record = sample_record();
    let binding = bound_binding(&record);

    let error = adapter
        .provision_workspace(ProvisionWorkspaceRequest {
            workspace_root: workspace_root.clone(),
            binding,
            adapter_mode: "local".to_string(),
            live_external_action: true,
        })
        .expect_err("must reject live external action");
    assert_eq!(error.code, "EDUOPS_GATE_LOCAL_STORAGE_ONLY");
}

#[test]
fn provision_rejects_non_local_adapter_mode() {
    let workspace_root = fresh_workspace("mode");
    let adapter = LocalStorageAdapter::default();
    let record = sample_record();
    let binding = bound_binding(&record);

    let error = adapter
        .provision_workspace(ProvisionWorkspaceRequest {
            workspace_root: workspace_root.clone(),
            binding,
            adapter_mode: "remote".to_string(),
            live_external_action: false,
        })
        .expect_err("must reject non-local mode");
    assert_eq!(error.code, "EDUOPS_GATE_LOCAL_STORAGE_ONLY");
}

#[test]
fn provision_rejects_path_escape_in_identifiers() {
    let workspace_root = fresh_workspace("escape");
    let adapter = LocalStorageAdapter::default();
    let mut record = sample_record();
    record.course_id = "course/../escape".to_string();
    let binding = bound_binding(&record);

    let error = adapter
        .provision_workspace(ProvisionWorkspaceRequest {
            workspace_root: workspace_root.clone(),
            binding,
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect_err("must reject path-escape course id");
    assert_eq!(error.code, "EDUOPS_VALIDATION_PATH_SCOPE");
}
