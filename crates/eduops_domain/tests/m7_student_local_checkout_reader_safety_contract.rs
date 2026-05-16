use std::fs;
use std::path::{Path, PathBuf};

use eduops_domain::{StudentLocalCheckoutReadRequest, read_student_local_checkout};

fn fresh_workspace(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "eduops-m7-student-local-checkout-safety-{label}-{}",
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

fn populate_repo(ws: &Path, repo_rel: &str, file_rel: &str, content: &[u8]) {
    populate_file(&ws.join(repo_rel), file_rel, content);
}

#[test]
fn empty_approved_dry_run_plan_id_aborts_with_approval_plan_missing() {
    let ws = fresh_workspace("plan-empty");
    populate_repo(
        &ws,
        "local-checkouts/repo_a",
        "src/main.c",
        b"int main(){return 0;}\n",
    );
    let mut r = baseline_request(&ws, "a", "local-checkouts/repo_a", vec!["src/main.c"]);
    r.approved_dry_run_plan_id = String::new();
    let err = read_student_local_checkout(&r).expect_err("must reject");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_APPROVAL_PLAN_MISSING");
}

#[test]
fn wrong_prefix_approved_dry_run_plan_id_aborts_with_approval_plan_missing() {
    let ws = fresh_workspace("plan-prefix");
    populate_repo(
        &ws,
        "local-checkouts/repo_b",
        "src/main.c",
        b"int main(){return 0;}\n",
    );
    let mut r = baseline_request(&ws, "b", "local-checkouts/repo_b", vec!["src/main.c"]);
    r.approved_dry_run_plan_id = "random_id_no_prefix".to_string();
    let err = read_student_local_checkout(&r).expect_err("must reject");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_APPROVAL_PLAN_MISSING");
}

#[test]
fn wrong_approval_predecessor_mode_aborts_with_input_mode_mismatch() {
    let ws = fresh_workspace("mode");
    populate_repo(
        &ws,
        "local-checkouts/repo_c",
        "src/main.c",
        b"int main(){return 0;}\n",
    );
    let mut r = baseline_request(&ws, "c", "local-checkouts/repo_c", vec!["src/main.c"]);
    r.approval_predecessor_mode = "clone_readonly".to_string();
    let err = read_student_local_checkout(&r).expect_err("must reject");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_INPUT_MODE_MISMATCH");
}

#[test]
fn raw_pat_in_workspace_path_label_aborts_with_raw_secret_rejected() {
    let ws = fresh_workspace("label-pat");
    populate_repo(
        &ws,
        "local-checkouts/repo_d",
        "src/main.c",
        b"int main(){return 0;}\n",
    );
    let mut r = baseline_request(&ws, "d", "local-checkouts/repo_d", vec!["src/main.c"]);
    r.workspace_path_label = "label-with-ghp_secret123".to_string();
    let err = read_student_local_checkout(&r).expect_err("must reject");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED");
    assert!(
        !err.message.contains("ghp_"),
        "rejection message must not echo offending bytes"
    );
}

#[test]
fn raw_url_credential_in_relative_repo_path_aborts_with_raw_secret_rejected() {
    let ws = fresh_workspace("relpath-url");
    populate_repo(
        &ws,
        "local-checkouts/repo_e",
        "src/main.c",
        b"int main(){return 0;}\n",
    );
    let mut r = baseline_request(&ws, "e", "local-checkouts/repo_e", vec!["src/main.c"]);
    r.relative_repo_path = "local-checkouts/://user:token@host/repo_e".to_string();
    let err = read_student_local_checkout(&r).expect_err("must reject");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED");
}

#[test]
fn raw_email_in_workspace_path_label_aborts_with_raw_secret_rejected() {
    let ws = fresh_workspace("label-email");
    populate_repo(
        &ws,
        "local-checkouts/repo_f",
        "src/main.c",
        b"int main(){return 0;}\n",
    );
    let mut r = baseline_request(&ws, "f", "local-checkouts/repo_f", vec!["src/main.c"]);
    r.workspace_path_label = "label-for-student-a@example.com".to_string();
    let err = read_student_local_checkout(&r).expect_err("must reject");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED");
}

#[test]
fn raw_https_url_in_workspace_path_label_aborts_with_raw_secret_rejected() {
    let ws = fresh_workspace("label-https");
    populate_repo(
        &ws,
        "local-checkouts/repo_g",
        "src/main.c",
        b"int main(){return 0;}\n",
    );
    let mut r = baseline_request(&ws, "g", "local-checkouts/repo_g", vec!["src/main.c"]);
    r.workspace_path_label = "label-https://github.com/x/y".to_string();
    let err = read_student_local_checkout(&r).expect_err("must reject");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED");
}

#[test]
fn dotdot_segment_in_expected_file_records_path_escape() {
    let ws = fresh_workspace("dotdot");
    populate_repo(
        &ws,
        "local-checkouts/repo_h",
        "src/main.c",
        b"int main(){return 0;}\n",
    );
    populate_file(&ws, "outside.txt", b"oops\n");
    let r = baseline_request(
        &ws,
        "h",
        "local-checkouts/repo_h",
        vec!["../../outside.txt"],
    );
    let ev = read_student_local_checkout(&r).expect("path-escape produces rejection record");
    assert_eq!(ev.accepted_file_count, 0);
    assert_eq!(ev.rejected_file_count, 1);
    let rec = &ev.rejected_file_records[0];
    assert_eq!(rec.reason_code, "STUDENT_LOCAL_CHECKOUT_PATH_ESCAPE");
    assert!(
        !rec.redacted_reason.contains("outside.txt"),
        "reason must not echo offending path"
    );
}

#[test]
fn absolute_path_in_expected_file_records_path_escape() {
    let ws = fresh_workspace("abs");
    populate_repo(
        &ws,
        "local-checkouts/repo_i",
        "src/main.c",
        b"int main(){return 0;}\n",
    );
    let r = baseline_request(&ws, "i", "local-checkouts/repo_i", vec!["/etc/passwd"]);
    let ev = read_student_local_checkout(&r).expect("absolute path produces rejection record");
    assert_eq!(ev.accepted_file_count, 0);
    assert_eq!(ev.rejected_file_count, 1);
    assert_eq!(
        ev.rejected_file_records[0].reason_code,
        "STUDENT_LOCAL_CHECKOUT_PATH_ESCAPE"
    );
}

#[test]
fn file_exceeding_safe_read_byte_cap_records_rejection_via_metadata() {
    let ws = fresh_workspace("toobig");
    let big: Vec<u8> = vec![b'x'; 1024];
    populate_repo(&ws, "local-checkouts/repo_j", "big.txt", &big);
    let mut r = baseline_request(&ws, "j", "local-checkouts/repo_j", vec!["big.txt"]);
    r.safe_read_byte_cap = 100;
    let ev = read_student_local_checkout(&r).expect("over-cap records rejection");
    assert_eq!(ev.accepted_file_count, 0);
    assert_eq!(ev.rejected_file_count, 1);
    assert_eq!(
        ev.rejected_file_records[0].reason_code,
        "STUDENT_LOCAL_CHECKOUT_FILE_SIZE_EXCEEDED"
    );
}

#[test]
fn text_classified_file_with_invalid_utf8_beyond_head_records_rejection() {
    let ws = fresh_workspace("invalid-utf8");
    // First 4096 bytes are pure ASCII (classify -> text-utf8); bytes 4096+ are invalid UTF-8.
    let mut content: Vec<u8> = vec![b'a'; 4096];
    content.extend_from_slice(&[0xff, 0xfe, 0xfd]);
    populate_repo(&ws, "local-checkouts/repo_k", "src/main.txt", &content);
    let r = baseline_request(&ws, "k", "local-checkouts/repo_k", vec!["src/main.txt"]);
    let ev = read_student_local_checkout(&r).expect("invalid UTF-8 produces rejection record");
    assert_eq!(ev.accepted_file_count, 0);
    assert_eq!(ev.rejected_file_count, 1);
    assert_eq!(
        ev.rejected_file_records[0].reason_code,
        "STUDENT_LOCAL_CHECKOUT_INVALID_UTF8"
    );
}

#[test]
fn raw_pat_in_file_content_aborts_with_raw_secret_rejected() {
    let ws = fresh_workspace("content-pat");
    populate_repo(
        &ws,
        "local-checkouts/repo_l",
        "src/main.c",
        b"// token = ghp_abcdefghijklmnopqrst\n",
    );
    let r = baseline_request(&ws, "l", "local-checkouts/repo_l", vec!["src/main.c"]);
    let err = read_student_local_checkout(&r).expect_err("content scan must abort");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED");
    assert!(
        !err.message.contains("ghp_"),
        "rejection message must not echo offending bytes"
    );
}

#[test]
fn ssh_pem_blob_in_file_content_aborts_with_raw_secret_rejected() {
    let ws = fresh_workspace("content-pem");
    let pem = b"-----BEGIN OPENSSH PRIVATE KEY-----\nAAA\n-----END OPENSSH PRIVATE KEY-----\n";
    populate_repo(&ws, "local-checkouts/repo_m", "key.pem", pem);
    let r = baseline_request(&ws, "m", "local-checkouts/repo_m", vec!["key.pem"]);
    let err = read_student_local_checkout(&r).expect_err("PEM scan must abort");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED");
    assert!(!err.message.contains("BEGIN OPENSSH"));
}

#[test]
fn url_credential_in_file_content_aborts_with_raw_secret_rejected() {
    let ws = fresh_workspace("content-urlcred");
    populate_repo(
        &ws,
        "local-checkouts/repo_n",
        "conf.txt",
        b"git remote add origin https://user:secret@github.com/x/y.git\n",
    );
    let r = baseline_request(&ws, "n", "local-checkouts/repo_n", vec!["conf.txt"]);
    let err = read_student_local_checkout(&r).expect_err("URL credential scan must abort");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED");
}

#[test]
fn unknown_requested_by_role_aborts_with_not_authorized() {
    let ws = fresh_workspace("notauth");
    populate_repo(
        &ws,
        "local-checkouts/repo_o",
        "src/main.c",
        b"int main(){return 0;}\n",
    );
    let mut r = baseline_request(&ws, "o", "local-checkouts/repo_o", vec!["src/main.c"]);
    r.requested_by_role = "intruder".to_string();
    let err = read_student_local_checkout(&r).expect_err("unknown role must abort");
    assert_eq!(err.code, "STUDENT_LOCAL_CHECKOUT_NOT_AUTHORIZED");
}

#[test]
fn authorized_non_student_role_with_valid_approval_proceeds() {
    let ws = fresh_workspace("instructor-ok");
    populate_repo(
        &ws,
        "local-checkouts/repo_p",
        "src/main.c",
        b"int main(){return 0;}\n",
    );
    let mut r = baseline_request(&ws, "p", "local-checkouts/repo_p", vec!["src/main.c"]);
    r.requested_by_role = "instructor".to_string();
    let ev =
        read_student_local_checkout(&r).expect("instructor role allowed via approval predecessor");
    assert_eq!(ev.accepted_file_count, 1);
    assert_eq!(ev.rejected_file_count, 0);
    assert_eq!(ev.requested_by_role, "instructor");
}

#[test]
fn happy_path_with_safety_guards_in_place_remains_green() {
    let ws = fresh_workspace("happy-t2");
    populate_repo(
        &ws,
        "local-checkouts/repo_q",
        "src/main.c",
        b"int main(){return 0;}\n",
    );
    populate_repo(&ws, "local-checkouts/repo_q", "README.md", b"# q\n");
    let r = baseline_request(
        &ws,
        "q",
        "local-checkouts/repo_q",
        vec!["src/main.c", "README.md"],
    );
    let ev = read_student_local_checkout(&r).expect("happy path still works");
    assert_eq!(ev.accepted_file_count, 2);
    assert_eq!(ev.rejected_file_count, 0);
    assert!(ev.local_checkout_read_executed);
    assert!(ev.no_raw_secret_observed);
}
