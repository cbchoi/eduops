// SB-3 hardening: fixture-local raw-secret / PII denylist scan over
// `FakeSubmissionReceiptManifest` / `FakeBackendReceipt` / `FakeReceiptCandidateEvidence`
// text-bearing fields per server-backed submission receipt contract §6 predicate 7.
//
// This test stays fully fixture-local and dependency-free. It does not perform
// any network, credential, GitHub, or live backend action. The injected
// "secret-shaped" strings are synthetic literals built so that scanners detect
// them as PAT prefix / URL-credential form / raw URL / raw email / PEM block;
// none of them is a real credential. `EDUOPS-DEC-M5-AUTH-SPEC-DEFERRED` remains
// active; this lane does not promote any official server-backed confirmation.

use eduops_domain::{
    FakeBackendReceipt, FakeBackendReceiptStatus, FakeReceiptCandidateEvidence,
    FakeReceiptDecision, FakeReceiptSecretLeakage, FakeSubmissionReceiptManifest,
    SUBMISSION_FAKE_RECEIPT_SCHEMA_VERSION, SubmissionRecord, SubmissionRegistry,
    evaluate_fake_submission_receipt, scan_fake_submission_receipt_text_fields,
};

const COURSE: &str = "course_sweng101_2026-spring";
const ASSIGNMENT: &str = "asg_lab01";
const VERSION: &str = "v1";
const STUDENT: &str = "stu_0001";
const CHECKPOINT_SHA: &str = "fake-local-checkpoint-sha-0001";
const CHECKPOINT_AT: &str = "2026-05-15T01:00:00Z";
const QUEUED_AT: &str = "2026-05-15T02:00:00Z";
const PUSHED_REF: &str = "refs/submissions/stu_0001/asg_lab01-v1";
const PUSHED_COMMIT: &str = "fake-push-commit-sha-0001";
const MANIFEST_HASH: &str =
    "sha256:0000000000000000000000000000000000000000000000000000000000000001";
const STUDENT_ID_HASH: &str =
    "sha256:1111111111111111111111111111111111111111111111111111111111111111";
const POLICY_VERSION: &str = "fake-server-policy-v0.1";
const AUTHORITATIVE_AT: &str = "2026-05-15T02:00:05Z";

// Synthetic literals; these are not real credentials. The denylist scanner
// detects them as secret-shaped by construction.
const PAT_TOKEN_SHAPED: &str = "ghp_0000000000000000000000000000000000abcd";
const URL_CRED_SHAPED: &str = "https://user:pass@example.invalid/path";
const RAW_URL_SHAPED: &str = "https://example.invalid/repo.git";
const RAW_EMAIL_SHAPED: &str = "studentcontact@example.invalid";
const PEM_BLOB_SHAPED: &str = "-----BEGIN OPENSSH PRIVATE KEY-----";

fn fresh_pushed(registry: &mut SubmissionRegistry) -> SubmissionRecord {
    let record = registry
        .checkpoint(
            COURSE,
            ASSIGNMENT,
            VERSION,
            STUDENT,
            CHECKPOINT_SHA,
            CHECKPOINT_AT,
        )
        .expect("checkpoint");
    registry
        .queue(&record.submission_id, QUEUED_AT)
        .expect("queue");
    registry
        .mark_pushed(&record.submission_id, PUSHED_REF, PUSHED_COMMIT)
        .expect("push")
}

fn matching_manifest(submission_id: &str) -> FakeSubmissionReceiptManifest {
    FakeSubmissionReceiptManifest {
        schema_version: SUBMISSION_FAKE_RECEIPT_SCHEMA_VERSION.to_string(),
        manifest_id: format!("manifest_submission_{submission_id}"),
        submission_id: submission_id.to_string(),
        course_id: COURSE.to_string(),
        assignment_id: ASSIGNMENT.to_string(),
        assignment_version_label: VERSION.to_string(),
        pushed_ref_label: PUSHED_REF.to_string(),
        pushed_commit_sha: PUSHED_COMMIT.to_string(),
        student_id_hash: STUDENT_ID_HASH.to_string(),
        manifest_canonical_hash: MANIFEST_HASH.to_string(),
    }
}

fn accepted_receipt(submission_id: &str) -> FakeBackendReceipt {
    FakeBackendReceipt {
        schema_version: SUBMISSION_FAKE_RECEIPT_SCHEMA_VERSION.to_string(),
        receipt_id: format!("receipt_submission_{submission_id}"),
        submission_id: submission_id.to_string(),
        accepted_manifest_hash: MANIFEST_HASH.to_string(),
        authoritative_received_at: AUTHORITATIVE_AT.to_string(),
        server_policy_version: POLICY_VERSION.to_string(),
        status: FakeBackendReceiptStatus::Accepted,
        reason_code: None,
        audit_event_ids: vec![format!("audit_backend_receipt_{submission_id}")],
    }
}

fn assert_raw_secret_reject(decision: FakeReceiptDecision) {
    match decision {
        FakeReceiptDecision::Reject { reason_code } => {
            assert_eq!(
                reason_code, "manifest-raw-secret-rejected",
                "expected raw-secret reject reason code"
            );
        }
        other => panic!("expected Reject(manifest-raw-secret-rejected), got {other:?}"),
    }
}

// ---------- evaluate-level rejects ----------

#[test]
fn manifest_pat_prefix_in_manifest_id_is_rejected_before_other_checks() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let mut manifest = matching_manifest(&record.submission_id);
    manifest.manifest_id = format!("manifest_submission_{PAT_TOKEN_SHAPED}");
    let receipt = accepted_receipt(&record.submission_id);
    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    assert_raw_secret_reject(decision);
}

#[test]
fn manifest_url_credential_form_in_assignment_version_label_is_rejected() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let mut manifest = matching_manifest(&record.submission_id);
    manifest.assignment_version_label = URL_CRED_SHAPED.to_string();
    let receipt = accepted_receipt(&record.submission_id);
    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    assert_raw_secret_reject(decision);
}

#[test]
fn manifest_raw_url_form_in_course_id_is_rejected() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let mut manifest = matching_manifest(&record.submission_id);
    manifest.course_id = RAW_URL_SHAPED.to_string();
    let receipt = accepted_receipt(&record.submission_id);
    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    assert_raw_secret_reject(decision);
}

#[test]
fn receipt_pat_prefix_in_receipt_id_is_rejected() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut receipt = accepted_receipt(&record.submission_id);
    receipt.receipt_id = format!("receipt_submission_{PAT_TOKEN_SHAPED}");
    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    assert_raw_secret_reject(decision);
}

#[test]
fn receipt_url_credential_form_in_server_policy_version_is_rejected() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut receipt = accepted_receipt(&record.submission_id);
    receipt.server_policy_version = URL_CRED_SHAPED.to_string();
    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    assert_raw_secret_reject(decision);
}

#[test]
fn receipt_raw_email_in_reason_code_is_rejected() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut receipt = accepted_receipt(&record.submission_id);
    receipt.status = FakeBackendReceiptStatus::Rejected;
    receipt.reason_code = Some(RAW_EMAIL_SHAPED.to_string());
    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    assert_raw_secret_reject(decision);
}

#[test]
fn receipt_pem_block_in_audit_event_ids_is_rejected() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut receipt = accepted_receipt(&record.submission_id);
    receipt.audit_event_ids = vec![format!(
        "audit_backend_receipt_{}{PEM_BLOB_SHAPED}",
        record.submission_id
    )];
    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    assert_raw_secret_reject(decision);
}

#[test]
fn clean_inputs_still_produce_candidate_confirm_regression() {
    // Sanity guard: the hardening scan must NOT regress the happy path.
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let receipt = accepted_receipt(&record.submission_id);
    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    match decision {
        FakeReceiptDecision::CandidateConfirm(evidence) => {
            assert_eq!(evidence.transport_mode, "fake-local");
            assert!(!evidence.live_external_action);
            assert!(!evidence.network_request_enabled);
            assert!(!evidence.github_mutation_made);
            assert!(!evidence.authoritative);
        }
        other => panic!("expected CandidateConfirm on clean inputs, got {other:?}"),
    }
}

// ---------- scan-only helper ----------

#[test]
fn scan_helper_reports_pat_prefix_field_label_for_manifest() {
    let submission_id = "sub_stu_0001_asg_lab01_v1";
    let mut manifest = matching_manifest(submission_id);
    manifest.pushed_commit_sha = PAT_TOKEN_SHAPED.to_string();
    let receipt = accepted_receipt(submission_id);

    let err = scan_fake_submission_receipt_text_fields(&manifest, Some(&receipt), None)
        .expect_err("scan should reject PAT prefix in manifest.pushed_commit_sha");

    match err {
        FakeReceiptSecretLeakage::PatPrefix { field } => {
            assert_eq!(field, "manifest.pushed_commit_sha");
        }
        other => panic!("expected PatPrefix on manifest.pushed_commit_sha, got {other:?}"),
    }
}

#[test]
fn scan_helper_reports_url_credential_form_field_label_for_receipt() {
    let submission_id = "sub_stu_0001_asg_lab01_v1";
    let manifest = matching_manifest(submission_id);
    let mut receipt = accepted_receipt(submission_id);
    receipt.authoritative_received_at = URL_CRED_SHAPED.to_string();

    let err = scan_fake_submission_receipt_text_fields(&manifest, Some(&receipt), None)
        .expect_err("scan should reject URL-credential form in receipt.authoritative_received_at");

    match err {
        FakeReceiptSecretLeakage::UrlCredentialForm { field } => {
            assert_eq!(field, "receipt.authoritative_received_at");
        }
        other => {
            panic!("expected UrlCredentialForm on receipt.authoritative_received_at, got {other:?}")
        }
    }
}

#[test]
fn scan_helper_reports_raw_email_field_label_for_candidate_evidence() {
    let submission_id = "sub_stu_0001_asg_lab01_v1";
    let manifest = matching_manifest(submission_id);
    let receipt = accepted_receipt(submission_id);
    let candidate = FakeReceiptCandidateEvidence {
        submission_id: submission_id.to_string(),
        receipt_id: receipt.receipt_id.clone(),
        accepted_manifest_hash: receipt.accepted_manifest_hash.clone(),
        authoritative_received_at: receipt.authoritative_received_at.clone(),
        // Inject a raw email into a candidate-evidence text field that would
        // normally be a closed policy/version token. This emulates a future
        // adapter accidentally piping a non-canonical value into the evidence.
        server_policy_version: RAW_EMAIL_SHAPED.to_string(),
        transport_mode: "fake-local".to_string(),
        live_external_action: false,
        network_request_enabled: false,
        github_mutation_made: false,
        authoritative: false,
        audit_event_id: format!("audit_fake_submission_receipt_candidate_{submission_id}"),
    };

    let err = scan_fake_submission_receipt_text_fields(&manifest, Some(&receipt), Some(&candidate))
        .expect_err("scan should reject raw email in evidence.server_policy_version");

    match err {
        FakeReceiptSecretLeakage::RawEmail { field } => {
            assert_eq!(field, "evidence.server_policy_version");
        }
        other => panic!("expected RawEmail on evidence.server_policy_version, got {other:?}"),
    }
}

#[test]
fn scan_helper_reports_pem_block_field_label_for_manifest() {
    let submission_id = "sub_stu_0001_asg_lab01_v1";
    let mut manifest = matching_manifest(submission_id);
    manifest.assignment_id = format!("asg_{PEM_BLOB_SHAPED}");

    let err = scan_fake_submission_receipt_text_fields(&manifest, None, None)
        .expect_err("scan should reject PEM block in manifest.assignment_id");

    match err {
        FakeReceiptSecretLeakage::PemBlock { field } => {
            assert_eq!(field, "manifest.assignment_id");
        }
        other => panic!("expected PemBlock on manifest.assignment_id, got {other:?}"),
    }
}

#[test]
fn scan_helper_clean_inputs_return_ok() {
    let submission_id = "sub_stu_0001_asg_lab01_v1";
    let manifest = matching_manifest(submission_id);
    let receipt = accepted_receipt(submission_id);
    let candidate = FakeReceiptCandidateEvidence {
        submission_id: submission_id.to_string(),
        receipt_id: receipt.receipt_id.clone(),
        accepted_manifest_hash: receipt.accepted_manifest_hash.clone(),
        authoritative_received_at: receipt.authoritative_received_at.clone(),
        server_policy_version: receipt.server_policy_version.clone(),
        transport_mode: "fake-local".to_string(),
        live_external_action: false,
        network_request_enabled: false,
        github_mutation_made: false,
        authoritative: false,
        audit_event_id: format!("audit_fake_submission_receipt_candidate_{submission_id}"),
    };
    scan_fake_submission_receipt_text_fields(&manifest, Some(&receipt), Some(&candidate))
        .expect("clean inputs must scan clean");
}
