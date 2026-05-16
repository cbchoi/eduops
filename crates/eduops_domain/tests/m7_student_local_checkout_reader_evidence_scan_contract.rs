use std::fs;
use std::path::{Path, PathBuf};

use eduops_domain::{
    STUDENT_LOCAL_CHECKOUT_READ_SCHEMA_VERSION, StudentLocalCheckoutReadEvidence,
    StudentLocalCheckoutReadRequest, StudentLocalCheckoutRedactedFileRecord,
    StudentLocalCheckoutRejectedFileRecord, read_student_local_checkout,
    scan_local_checkout_evidence_for_raw_secrets,
};

fn fresh_workspace(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "eduops-m7-student-local-checkout-evidence-scan-{label}-{}",
        std::process::id()
    ));
    if root.exists() {
        fs::remove_dir_all(&root).expect("remove stale workspace");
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

fn baseline_request(workspace: &Path, read_id: &str) -> StudentLocalCheckoutReadRequest {
    StudentLocalCheckoutReadRequest {
        read_id: read_id.to_string(),
        approved_dry_run_plan_id: format!("audit_clone_readonly_plan_{read_id}"),
        approval_predecessor_mode: "student_local_checkout".to_string(),
        workspace_path_label: format!("student-local-checkout-{read_id}"),
        workspace_root_path: workspace.to_string_lossy().to_string(),
        relative_repo_path: format!("local-checkouts/repo_{read_id}"),
        expected_files: vec!["src/main.c".to_string()],
        safe_read_byte_cap: 262_144,
        requested_by_role: "student".to_string(),
        requested_at_utc: "2026-05-16T00:00:00Z".to_string(),
    }
}

fn clean_evidence(id: &str) -> StudentLocalCheckoutReadEvidence {
    let ws = fresh_workspace(id);
    populate_file(
        &ws.join(format!("local-checkouts/repo_{id}")),
        "src/main.c",
        b"int main(){return 0;}\n",
    );
    let r = baseline_request(&ws, id);
    read_student_local_checkout(&r).expect("clean evidence")
}

#[test]
fn happy_path_evidence_passes_post_construction_scan() {
    let evidence = clean_evidence("happy_post_scan");
    scan_local_checkout_evidence_for_raw_secrets(&evidence)
        .expect("clean evidence must pass post-construction scan");
}

#[test]
fn reader_invokes_post_construction_scan_so_clean_read_returns_ok() {
    let ws = fresh_workspace("reader-wire");
    populate_file(
        &ws.join("local-checkouts/repo_reader_wire"),
        "src/main.c",
        b"int main(){return 0;}\n",
    );
    let r = baseline_request(&ws, "reader_wire");
    let evidence = read_student_local_checkout(&r)
        .expect("reader returns Ok for clean fixture even after scan integration");
    assert_eq!(evidence.accepted_file_count, 1);
}

#[test]
fn planted_pat_in_read_id_field_rejects() {
    let mut ev = clean_evidence("planted_read_id");
    ev.read_id = "ghp_planted_secret_xyz".to_string();
    let err = scan_local_checkout_evidence_for_raw_secrets(&ev)
        .expect_err("planted PAT in read_id must be rejected");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED");
    assert!(
        !err.message.contains("ghp_"),
        "rejection message must not echo offending bytes"
    );
}

#[test]
fn planted_url_credential_in_canonical_json_rejects() {
    let mut ev = clean_evidence("planted_canonical_json");
    ev.canonical_json
        .push_str("/* planted_url_credential_form: https://user:topsecret@host/x */");
    let err = scan_local_checkout_evidence_for_raw_secrets(&ev)
        .expect_err("planted URL credential in canonical_json must be rejected");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED");
}

#[test]
fn planted_ssh_pem_blob_in_audit_event_id_rejects() {
    let mut ev = clean_evidence("planted_audit_pem");
    ev.audit_event_ids
        .push("-----BEGIN OPENSSH PRIVATE KEY-----".to_string());
    let err = scan_local_checkout_evidence_for_raw_secrets(&ev)
        .expect_err("planted SSH PEM blob in audit id must be rejected");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED");
}

#[test]
fn planted_pat_in_redacted_file_record_field_rejects() {
    let mut ev = clean_evidence("planted_redacted_rec");
    if let Some(rec) = ev.redacted_file_records.first_mut() {
        rec.audit_event_id = "audit_with_ghp_secret_planted".to_string();
    } else {
        panic!("test setup expects at least one redacted record");
    }
    let err = scan_local_checkout_evidence_for_raw_secrets(&ev)
        .expect_err("planted PAT in redacted record must be rejected");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED");
}

#[test]
fn planted_pat_in_rejected_file_record_field_rejects() {
    let mut ev = clean_evidence("planted_rejected_rec");
    ev.rejected_file_records
        .push(StudentLocalCheckoutRejectedFileRecord {
            reason_code: "ghp_planted_in_reason".to_string(),
            redacted_path_hash: "fnv1a64:0000000000000000".to_string(),
            redacted_reason: "STUDENT_LOCAL_CHECKOUT_EXPECTED_FILE_MISSING".to_string(),
        });
    let err = scan_local_checkout_evidence_for_raw_secrets(&ev)
        .expect_err("planted PAT in rejected record reason_code must be rejected");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED");
}

#[test]
fn planted_pat_in_requested_by_role_rejects() {
    let mut ev = clean_evidence("planted_role");
    ev.requested_by_role = "student_with_ghp_planted_token".to_string();
    let err = scan_local_checkout_evidence_for_raw_secrets(&ev)
        .expect_err("planted PAT in requested_by_role must be rejected");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED");
}

#[test]
fn planted_url_credential_in_workspace_path_label_hash_rejects() {
    let mut ev = clean_evidence("planted_label_hash");
    ev.workspace_path_label_hash = "fnv1a64:0000000000000000?u=https://a:b@c/".to_string();
    let err = scan_local_checkout_evidence_for_raw_secrets(&ev)
        .expect_err("planted URL credential in workspace_path_label_hash must be rejected");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED");
}

#[test]
fn planted_schema_version_with_pat_rejects() {
    let mut ev = clean_evidence("planted_schema");
    assert_eq!(
        ev.schema_version, STUDENT_LOCAL_CHECKOUT_READ_SCHEMA_VERSION,
        "test setup sanity check"
    );
    ev.schema_version = "ghp_corrupted_schema".to_string();
    let err = scan_local_checkout_evidence_for_raw_secrets(&ev)
        .expect_err("planted PAT in schema_version must be rejected");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED");
}

#[test]
fn happy_path_with_two_records_still_passes() {
    let ws = fresh_workspace("two-files");
    populate_file(
        &ws.join("local-checkouts/repo_two_files"),
        "src/main.c",
        b"int main(){return 0;}\n",
    );
    populate_file(
        &ws.join("local-checkouts/repo_two_files"),
        "README.md",
        b"# two\n",
    );
    let mut r = baseline_request(&ws, "two_files");
    r.expected_files = vec!["src/main.c".to_string(), "README.md".to_string()];
    let evidence = read_student_local_checkout(&r).expect("two files happy path");
    scan_local_checkout_evidence_for_raw_secrets(&evidence).expect("clean two-file evidence");
    assert_eq!(evidence.accepted_file_count, 2);
}

#[test]
fn cleaned_redacted_record_path_hash_passes() {
    // Sanity check: the legitimate path_hash from a clean fixture is a benign FNV-1a 64 hex,
    // which must NOT match any raw-secret pattern.
    let ev = clean_evidence("cleaned_rec_source");
    let rec = StudentLocalCheckoutRedactedFileRecord {
        path_hash: ev.redacted_file_records[0].path_hash.clone(),
        content_sha256: ev.redacted_file_records[0].content_sha256.clone(),
        file_size_bytes: 16,
        content_kind: "text-utf8".to_string(),
        audit_event_id: "audit_student_local_checkout_file_cleaned_0_aaaaaaaaaaaa".to_string(),
    };
    let mut probe = clean_evidence("cleaned_rec_probe");
    probe.redacted_file_records = vec![rec];
    scan_local_checkout_evidence_for_raw_secrets(&probe)
        .expect("legitimate redacted record must pass");
}
