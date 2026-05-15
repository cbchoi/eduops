use std::fs;
use std::path::PathBuf;

use eduops_domain::{
    IdentityBinding, IdentityBindingRegistry, RosterImportRequest, RosterRecord, RosterRecordInput,
    RosterRecordStatus, import_roster_records,
};
use eduops_storage::{
    ApplyAssignmentUpdateRequest, AssignmentUpdateEntry, LocalStorageAdapter,
    ProvisionWorkspaceRequest,
};

const COURSE_ID: &str = "course_sweng101_2026-spring";
const STUDENT_ID: &str = "stu_0001";

fn fresh_workspace(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("eduops-m5-t4-{label}-{}", std::process::id()));
    if root.exists() {
        fs::remove_dir_all(&root).expect("remove stale test workspace");
    }
    root
}

fn sample_record() -> RosterRecord {
    let request = RosterImportRequest {
        course_id: COURSE_ID.to_string(),
        source_path: "fixtures/roster/section_a.csv".to_string(),
        file_content: b"header\n".to_vec(),
        records: vec![RosterRecordInput {
            course_id: COURSE_ID.to_string(),
            section_id: "section_a".to_string(),
            student_internal_id: STUDENT_ID.to_string(),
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

fn provision(adapter: &LocalStorageAdapter, workspace_root: &PathBuf) -> PathBuf {
    let record = sample_record();
    let binding = bound_binding(&record);
    let evidence = adapter
        .provision_workspace(ProvisionWorkspaceRequest {
            workspace_root: workspace_root.clone(),
            binding,
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect("provision");
    evidence.student_workspace_path
}

fn entry(path: &str, content: &[u8]) -> AssignmentUpdateEntry {
    AssignmentUpdateEntry {
        relative_path: path.to_string(),
        content: content.to_vec(),
    }
}

#[test]
fn apply_assignment_update_writes_assignment_scope_entries() {
    let workspace_root = fresh_workspace("apply");
    let adapter = LocalStorageAdapter::default();
    let student_root = provision(&adapter, &workspace_root);

    let evidence = adapter
        .apply_assignment_update(ApplyAssignmentUpdateRequest {
            workspace_root: workspace_root.clone(),
            course_id: COURSE_ID.to_string(),
            student_internal_id: STUDENT_ID.to_string(),
            assignment_version_label: "v1.1".to_string(),
            entries: vec![
                entry("assignment/instructions.md", b"# Instructions v1.1\n"),
                entry("assignment/rubric.md", b"# Rubric v1.1\n"),
            ],
            actor: "system".to_string(),
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect("apply ok");

    assert!(!evidence.blocked);
    assert!(evidence.conflicts.is_empty());
    assert_eq!(evidence.applied_paths.len(), 2);
    let instructions = student_root.join("assignment").join("instructions.md");
    let rubric = student_root.join("assignment").join("rubric.md");
    assert!(instructions.is_file());
    assert!(rubric.is_file());
    assert_eq!(
        fs::read_to_string(&instructions).expect("read"),
        "# Instructions v1.1\n"
    );
    assert_eq!(evidence.assignment_version_label, "v1.1");
    assert!(
        evidence
            .audit_event_id
            .starts_with("audit_repo_assignment_update_apply_")
    );

    fs::remove_dir_all(&workspace_root).expect("cleanup");
}

#[test]
fn apply_assignment_update_blocks_workspace_scope_entries() {
    let workspace_root = fresh_workspace("ws-scope");
    let adapter = LocalStorageAdapter::default();
    let student_root = provision(&adapter, &workspace_root);

    let prior_workspace_file = student_root.join("workspace").join("submission.md");
    fs::write(&prior_workspace_file, b"# Student work\n").expect("seed workspace file");

    let evidence = adapter
        .apply_assignment_update(ApplyAssignmentUpdateRequest {
            workspace_root: workspace_root.clone(),
            course_id: COURSE_ID.to_string(),
            student_internal_id: STUDENT_ID.to_string(),
            assignment_version_label: "v1.1".to_string(),
            entries: vec![
                entry("assignment/instructions.md", b"# Instructions v1.1\n"),
                entry("workspace/submission.md", b"# Overwrite attempt\n"),
            ],
            actor: "system".to_string(),
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect("blocked outcome is Ok");

    assert!(evidence.blocked);
    assert!(evidence.applied_paths.is_empty());
    assert_eq!(evidence.conflicts.len(), 1);
    let conflict = &evidence.conflicts[0];
    assert_eq!(conflict.affected_path, "workspace/submission.md");
    assert_eq!(conflict.scope, "workspace");
    assert_eq!(conflict.reason, "EDUOPS_REPO_CONFLICT_SCOPE_VIOLATION");
    assert_eq!(conflict.decision, "block");
    assert!(conflict.audit_event_id.starts_with("audit_repo_conflict_"));

    let preserved = fs::read_to_string(&prior_workspace_file).expect("read workspace");
    assert_eq!(
        preserved, "# Student work\n",
        "blocked update must not touch workspace/**"
    );
    assert!(
        !student_root
            .join("assignment")
            .join("instructions.md")
            .exists(),
        "blocked update must not partially apply assignment entries"
    );

    fs::remove_dir_all(&workspace_root).expect("cleanup");
}

#[test]
fn apply_assignment_update_blocks_knowledge_scope_entries() {
    let workspace_root = fresh_workspace("kn-scope");
    let adapter = LocalStorageAdapter::default();
    let student_root = provision(&adapter, &workspace_root);

    let prior_knowledge_file = student_root.join("knowledge").join("private-note.md");
    fs::write(&prior_knowledge_file, b"# Private note\n").expect("seed knowledge file");

    let evidence = adapter
        .apply_assignment_update(ApplyAssignmentUpdateRequest {
            workspace_root: workspace_root.clone(),
            course_id: COURSE_ID.to_string(),
            student_internal_id: STUDENT_ID.to_string(),
            assignment_version_label: "v1.1".to_string(),
            entries: vec![entry(
                "knowledge/private-note.md",
                b"# Knowledge overwrite\n",
            )],
            actor: "system".to_string(),
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect("blocked outcome is Ok");

    assert!(evidence.blocked);
    assert!(evidence.applied_paths.is_empty());
    assert_eq!(evidence.conflicts.len(), 1);
    let conflict = &evidence.conflicts[0];
    assert_eq!(conflict.scope, "knowledge");
    assert_eq!(conflict.reason, "EDUOPS_REPO_CONFLICT_SCOPE_VIOLATION");

    let preserved = fs::read_to_string(&prior_knowledge_file).expect("read knowledge");
    assert_eq!(
        preserved, "# Private note\n",
        "blocked update must not touch knowledge/**"
    );

    fs::remove_dir_all(&workspace_root).expect("cleanup");
}

#[test]
fn apply_assignment_update_blocks_entry_with_path_escape() {
    let workspace_root = fresh_workspace("escape");
    let adapter = LocalStorageAdapter::default();
    provision(&adapter, &workspace_root);

    let evidence = adapter
        .apply_assignment_update(ApplyAssignmentUpdateRequest {
            workspace_root: workspace_root.clone(),
            course_id: COURSE_ID.to_string(),
            student_internal_id: STUDENT_ID.to_string(),
            assignment_version_label: "v1.1".to_string(),
            entries: vec![entry(
                "assignment/../workspace/submission.md",
                b"escape attempt",
            )],
            actor: "system".to_string(),
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect("blocked outcome is Ok");

    assert!(evidence.blocked);
    assert_eq!(evidence.conflicts.len(), 1);
    let conflict = &evidence.conflicts[0];
    assert_eq!(conflict.scope, "unknown");
    assert_eq!(conflict.reason, "EDUOPS_VALIDATION_PATH_SCOPE");

    fs::remove_dir_all(&workspace_root).expect("cleanup");
}

#[test]
fn apply_assignment_update_records_existing_assignment_hash_when_updating() {
    let workspace_root = fresh_workspace("hash");
    let adapter = LocalStorageAdapter::default();
    let student_root = provision(&adapter, &workspace_root);

    let assignment_file = student_root.join("assignment").join("instructions.md");
    fs::write(&assignment_file, b"# Instructions v1.0\n").expect("seed assignment baseline");

    let evidence = adapter
        .apply_assignment_update(ApplyAssignmentUpdateRequest {
            workspace_root: workspace_root.clone(),
            course_id: COURSE_ID.to_string(),
            student_internal_id: STUDENT_ID.to_string(),
            assignment_version_label: "v1.1".to_string(),
            entries: vec![entry(
                "assignment/instructions.md",
                b"# Instructions v1.1\n",
            )],
            actor: "system".to_string(),
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect("apply ok");

    assert!(!evidence.blocked);
    assert_eq!(evidence.applied_paths.len(), 1);
    let written = fs::read_to_string(&assignment_file).expect("read updated");
    assert_eq!(written, "# Instructions v1.1\n");

    fs::remove_dir_all(&workspace_root).expect("cleanup");
}

#[test]
fn apply_assignment_update_rejects_live_external_action() {
    let workspace_root = fresh_workspace("live");
    let adapter = LocalStorageAdapter::default();
    provision(&adapter, &workspace_root);

    let error = adapter
        .apply_assignment_update(ApplyAssignmentUpdateRequest {
            workspace_root: workspace_root.clone(),
            course_id: COURSE_ID.to_string(),
            student_internal_id: STUDENT_ID.to_string(),
            assignment_version_label: "v1.1".to_string(),
            entries: vec![entry("assignment/instructions.md", b"# v1.1\n")],
            actor: "system".to_string(),
            adapter_mode: "local".to_string(),
            live_external_action: true,
        })
        .expect_err("must reject live external action");
    assert_eq!(error.code, "EDUOPS_GATE_LOCAL_STORAGE_ONLY");

    fs::remove_dir_all(&workspace_root).expect("cleanup");
}

#[test]
fn apply_assignment_update_rejects_non_local_adapter_mode() {
    let workspace_root = fresh_workspace("mode");
    let adapter = LocalStorageAdapter::default();
    provision(&adapter, &workspace_root);

    let error = adapter
        .apply_assignment_update(ApplyAssignmentUpdateRequest {
            workspace_root: workspace_root.clone(),
            course_id: COURSE_ID.to_string(),
            student_internal_id: STUDENT_ID.to_string(),
            assignment_version_label: "v1.1".to_string(),
            entries: vec![entry("assignment/instructions.md", b"# v1.1\n")],
            actor: "system".to_string(),
            adapter_mode: "remote".to_string(),
            live_external_action: false,
        })
        .expect_err("must reject non-local mode");
    assert_eq!(error.code, "EDUOPS_GATE_LOCAL_STORAGE_ONLY");

    fs::remove_dir_all(&workspace_root).expect("cleanup");
}

#[test]
fn apply_assignment_update_rejects_invalid_course_id() {
    let workspace_root = fresh_workspace("course-id");
    let adapter = LocalStorageAdapter::default();
    provision(&adapter, &workspace_root);

    let error = adapter
        .apply_assignment_update(ApplyAssignmentUpdateRequest {
            workspace_root: workspace_root.clone(),
            course_id: "course/../escape".to_string(),
            student_internal_id: STUDENT_ID.to_string(),
            assignment_version_label: "v1.1".to_string(),
            entries: vec![entry("assignment/instructions.md", b"# v1.1\n")],
            actor: "system".to_string(),
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect_err("must reject invalid course id");
    assert_eq!(error.code, "EDUOPS_VALIDATION_PATH_SCOPE");

    fs::remove_dir_all(&workspace_root).expect("cleanup");
}

#[test]
fn apply_assignment_update_rejects_empty_entries() {
    let workspace_root = fresh_workspace("empty");
    let adapter = LocalStorageAdapter::default();
    provision(&adapter, &workspace_root);

    let error = adapter
        .apply_assignment_update(ApplyAssignmentUpdateRequest {
            workspace_root: workspace_root.clone(),
            course_id: COURSE_ID.to_string(),
            student_internal_id: STUDENT_ID.to_string(),
            assignment_version_label: "v1.1".to_string(),
            entries: Vec::new(),
            actor: "system".to_string(),
            adapter_mode: "local".to_string(),
            live_external_action: false,
        })
        .expect_err("must reject empty entries");
    assert_eq!(error.code, "EDUOPS_VALIDATION_ASSIGNMENT_UPDATE_EMPTY");

    fs::remove_dir_all(&workspace_root).expect("cleanup");
}
