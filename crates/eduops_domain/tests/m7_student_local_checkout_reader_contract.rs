use std::fs;
use std::path::{Path, PathBuf};

use eduops_domain::{
    STUDENT_LOCAL_CHECKOUT_READ_SCHEMA_VERSION, StudentLocalCheckoutReadRequest,
    read_student_local_checkout,
};

fn fresh_workspace(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "eduops-m7-student-local-checkout-{label}-{}",
        std::process::id()
    ));
    if root.exists() {
        fs::remove_dir_all(&root).expect("remove stale test workspace");
    }
    fs::create_dir_all(&root).expect("create fresh workspace");
    root
}

fn populate_file(root: &Path, rel: &str, contents: &[u8]) {
    let abs = root.join(rel);
    if let Some(parent) = abs.parent() {
        fs::create_dir_all(parent).expect("mkdir parent");
    }
    fs::write(&abs, contents).expect("write file");
}

fn baseline_request(
    workspace_root: &Path,
    read_id: &str,
    relative_repo_path: &str,
    expected_files: Vec<&str>,
) -> StudentLocalCheckoutReadRequest {
    StudentLocalCheckoutReadRequest {
        read_id: read_id.to_string(),
        approved_dry_run_plan_id: format!("audit_clone_readonly_plan_{read_id}"),
        approval_predecessor_mode: "student_local_checkout".to_string(),
        workspace_path_label: format!("student-local-checkout-{read_id}"),
        workspace_root_path: workspace_root.to_string_lossy().to_string(),
        relative_repo_path: relative_repo_path.to_string(),
        expected_files: expected_files.into_iter().map(String::from).collect(),
        safe_read_byte_cap: 262_144,
        requested_by_role: "student".to_string(),
        requested_at_utc: "2026-05-16T00:00:00Z".to_string(),
    }
}

#[test]
fn happy_path_reads_fixture_and_emits_deterministic_evidence() {
    let workspace = fresh_workspace("happy");
    let repo = workspace.join("local-checkouts/repo_stu001");
    populate_file(&repo, "src/main.c", b"int main(void){return 0;}\n");
    populate_file(&repo, "README.md", b"# stu001\n");

    let request = baseline_request(
        &workspace,
        "stu001",
        "local-checkouts/repo_stu001",
        vec!["src/main.c", "README.md"],
    );
    let evidence = read_student_local_checkout(&request).expect("happy path read");

    assert_eq!(
        evidence.schema_version,
        STUDENT_LOCAL_CHECKOUT_READ_SCHEMA_VERSION
    );
    assert_eq!(evidence.read_id, "stu001");
    assert_eq!(
        evidence.approved_dry_run_plan_id,
        "audit_clone_readonly_plan_stu001"
    );
    assert_eq!(evidence.requested_by_role, "student");
    assert_eq!(evidence.requested_at_utc, "2026-05-16T00:00:00Z");
    assert_eq!(evidence.accepted_file_count, 2);
    assert_eq!(evidence.rejected_file_count, 0);

    assert!(!evidence.external_call_made);
    assert!(!evidence.external_side_effect_made);
    assert!(!evidence.github_mutation_made);
    assert!(!evidence.live_external_action);
    assert!(!evidence.clone_readonly_executed);
    assert!(!evidence.network_call_made);
    assert!(!evidence.credential_resolved);
    assert!(evidence.local_checkout_read_executed);
    assert!(evidence.no_raw_secret_observed);
    assert!(evidence.no_raw_repository_url_persisted);

    assert!(evidence.workspace_path_label_hash.starts_with("fnv1a64:"));
    assert!(evidence.relative_repo_path_hash.starts_with("fnv1a64:"));

    assert_eq!(evidence.redacted_file_records.len(), 2);
    let rec0 = &evidence.redacted_file_records[0];
    assert!(rec0.path_hash.starts_with("fnv1a64:"));
    assert_eq!(rec0.content_sha256.len(), 64);
    assert_eq!(
        rec0.file_size_bytes,
        b"int main(void){return 0;}\n".len() as u64
    );
    assert_eq!(rec0.content_kind, "text-utf8");
    assert!(
        rec0.audit_event_id
            .starts_with("audit_student_local_checkout_file_stu001_0_"),
        "audit id format: {}",
        rec0.audit_event_id
    );

    let workspace_str = workspace.to_string_lossy().to_string();
    assert!(
        !evidence.canonical_json.contains(&workspace_str),
        "raw workspace path must not appear in canonical JSON"
    );
    assert!(
        !evidence.canonical_json.contains("src/main.c"),
        "raw file path must not appear in canonical JSON"
    );
    assert!(
        !evidence.canonical_json.contains("README.md"),
        "raw file path must not appear in canonical JSON"
    );
    assert!(
        !evidence
            .canonical_json
            .contains("local-checkouts/repo_stu001"),
        "raw relative repo path must not appear in canonical JSON"
    );

    let evidence2 = read_student_local_checkout(&request).expect("re-read");
    assert_eq!(evidence.canonical_json, evidence2.canonical_json);
    assert_eq!(evidence.evidence_sha256, evidence2.evidence_sha256);
}

#[test]
fn missing_expected_file_records_a_rejection_without_offending_path() {
    let workspace = fresh_workspace("missing");
    let repo = workspace.join("local-checkouts/repo_stu002");
    populate_file(&repo, "src/main.c", b"int main(void){return 0;}\n");
    // README.md intentionally omitted

    let request = baseline_request(
        &workspace,
        "stu002",
        "local-checkouts/repo_stu002",
        vec!["src/main.c", "README.md"],
    );
    let evidence =
        read_student_local_checkout(&request).expect("read tolerates missing expected file");

    assert_eq!(evidence.accepted_file_count, 1);
    assert_eq!(evidence.rejected_file_count, 1);
    let rejection = &evidence.rejected_file_records[0];
    assert_eq!(
        rejection.reason_code,
        "STUDENT_LOCAL_CHECKOUT_EXPECTED_FILE_MISSING"
    );
    assert!(rejection.redacted_path_hash.starts_with("fnv1a64:"));
    assert!(
        !rejection.redacted_reason.contains("README.md"),
        "rejection reason must not echo offending path"
    );
}

#[test]
fn binary_file_is_classified_as_binary_opaque() {
    let workspace = fresh_workspace("binary");
    let repo = workspace.join("local-checkouts/repo_stu003");
    populate_file(&repo, "bin/data.bin", &[0u8, 1, 2, 3, 4, 5, 6, 7]);

    let request = baseline_request(
        &workspace,
        "stu003",
        "local-checkouts/repo_stu003",
        vec!["bin/data.bin"],
    );
    let evidence = read_student_local_checkout(&request).expect("binary read");

    assert_eq!(evidence.accepted_file_count, 1);
    let rec = &evidence.redacted_file_records[0];
    assert_eq!(rec.content_kind, "binary-opaque");
    assert_eq!(rec.file_size_bytes, 8);
}

#[test]
fn audit_event_ids_include_per_file_and_per_read_entries() {
    let workspace = fresh_workspace("audit");
    let repo = workspace.join("local-checkouts/repo_stu004");
    populate_file(&repo, "src/main.c", b"int main(){return 0;}\n");

    let request = baseline_request(
        &workspace,
        "stu004",
        "local-checkouts/repo_stu004",
        vec!["src/main.c"],
    );
    let evidence = read_student_local_checkout(&request).expect("audit ids");
    assert!(
        evidence
            .audit_event_ids
            .iter()
            .any(|a| a == "audit_student_local_checkout_read_stu004"),
        "expected per-read audit id; got: {:?}",
        evidence.audit_event_ids
    );
    assert!(
        evidence
            .audit_event_ids
            .iter()
            .any(|a| a.starts_with("audit_student_local_checkout_file_stu004_0_")),
        "expected per-file audit id; got: {:?}",
        evidence.audit_event_ids
    );
}

#[test]
fn canonical_json_keys_are_sorted_lexicographically() {
    let workspace = fresh_workspace("sorted");
    let repo = workspace.join("local-checkouts/repo_stu005");
    populate_file(&repo, "a.txt", b"a\n");

    let request = baseline_request(
        &workspace,
        "stu005",
        "local-checkouts/repo_stu005",
        vec!["a.txt"],
    );
    let evidence = read_student_local_checkout(&request).expect("sorted keys");
    assert!(
        evidence
            .canonical_json
            .starts_with("{\"accepted_file_count\":"),
        "canonical_json must start with the lexicographically-first top-level key; got: {}",
        &evidence.canonical_json[..evidence.canonical_json.len().min(64)]
    );
    assert!(
        evidence
            .canonical_json
            .contains("\"external_call_made\":false"),
        "hardcoded literal must appear"
    );
    assert!(
        evidence
            .canonical_json
            .contains("\"local_checkout_read_executed\":true"),
        "hardcoded literal must appear"
    );
    assert!(
        evidence
            .canonical_json
            .contains("\"no_raw_repository_url_persisted\":true"),
        "hardcoded literal must appear"
    );
}

#[test]
fn evidence_sha256_changes_when_content_changes() {
    let ws_a = fresh_workspace("contentA");
    let repo_a = ws_a.join("local-checkouts/repo_stu006");
    populate_file(&repo_a, "src/main.c", b"int main(void){return 0;}\n");
    let request_a = baseline_request(
        &ws_a,
        "stu006",
        "local-checkouts/repo_stu006",
        vec!["src/main.c"],
    );
    let ev_a = read_student_local_checkout(&request_a).expect("read A");

    let ws_b = fresh_workspace("contentB");
    let repo_b = ws_b.join("local-checkouts/repo_stu006");
    populate_file(&repo_b, "src/main.c", b"int main(void){return 1;}\n");
    let request_b = baseline_request(
        &ws_b,
        "stu006",
        "local-checkouts/repo_stu006",
        vec!["src/main.c"],
    );
    let ev_b = read_student_local_checkout(&request_b).expect("read B");

    assert_ne!(
        ev_a.redacted_file_records[0].content_sha256, ev_b.redacted_file_records[0].content_sha256,
        "different content must produce different per-file SHA-256"
    );
    assert_ne!(
        ev_a.evidence_sha256, ev_b.evidence_sha256,
        "different content must produce different evidence SHA-256"
    );
}
