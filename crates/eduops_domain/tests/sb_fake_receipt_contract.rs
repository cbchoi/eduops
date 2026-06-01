use eduops_domain::{
    FakeBackendReceipt, FakeBackendReceiptStatus, FakeReceiptDecision, FakeReceiptHoldReason,
    FakeSubmissionReceiptManifest, SUBMISSION_FAKE_RECEIPT_SCHEMA_VERSION, SubmissionRecord,
    SubmissionRegistry, SubmissionState, evaluate_fake_submission_receipt,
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

fn fresh_queued(registry: &mut SubmissionRegistry) -> SubmissionRecord {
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
        .expect("queue")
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

#[test]
fn pushed_without_receipt_holds_for_review() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let decision = evaluate_fake_submission_receipt(&record, &manifest, None);
    match decision {
        FakeReceiptDecision::HoldNoReceipt(reason) => {
            assert_eq!(reason, FakeReceiptHoldReason::MissingBackendReceipt);
        }
        other => panic!("expected HoldNoReceipt, got {other:?}"),
    }
    assert_eq!(record.state, SubmissionState::Pushed);
}

#[test]
fn queued_without_receipt_holds_for_review() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_queued(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let decision = evaluate_fake_submission_receipt(&record, &manifest, None);
    match decision {
        FakeReceiptDecision::HoldNoReceipt(reason) => {
            assert_eq!(reason, FakeReceiptHoldReason::MissingBackendReceipt);
        }
        other => panic!("expected HoldNoReceipt, got {other:?}"),
    }
}

#[test]
fn queued_with_receipt_still_holds_because_state_too_early() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_queued(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let receipt = accepted_receipt(&record.submission_id);
    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    match decision {
        FakeReceiptDecision::HoldNoReceipt(reason) => {
            assert_eq!(reason, FakeReceiptHoldReason::LocalStateNotPushed);
        }
        other => panic!("expected HoldNoReceipt(LocalStateNotPushed), got {other:?}"),
    }
}

#[test]
fn accepted_receipt_with_matching_envelope_yields_candidate_confirm() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let receipt = accepted_receipt(&record.submission_id);

    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));

    let evidence = match decision {
        FakeReceiptDecision::CandidateConfirm(e) => e,
        other => panic!("expected CandidateConfirm, got {other:?}"),
    };
    assert_eq!(evidence.submission_id, record.submission_id);
    assert_eq!(evidence.receipt_id, receipt.receipt_id);
    assert_eq!(evidence.accepted_manifest_hash, MANIFEST_HASH);
    assert_eq!(evidence.authoritative_received_at, AUTHORITATIVE_AT);
    assert_eq!(evidence.server_policy_version, POLICY_VERSION);
    assert_eq!(evidence.transport_mode, "fake-local");
    assert!(!evidence.live_external_action);
    assert!(!evidence.network_request_enabled);
    assert!(!evidence.github_mutation_made);
    assert!(!evidence.authoritative);
    assert!(
        evidence
            .audit_event_id
            .starts_with("audit_fake_submission_receipt_candidate_")
    );

    // The simulator MUST NOT mutate the registry's state. Local state alone
    // cannot promote pushed -> confirmed; only an explicit registry.confirm()
    // call (driven by human-approved evidence) can do that.
    let snapshot = registry.snapshot();
    assert_eq!(snapshot.len(), 1);
    assert_eq!(snapshot[0].state, SubmissionState::Pushed);
    assert!(snapshot[0].authoritative_received_at.is_none());
}

#[test]
fn accepted_receipt_requires_clean_student_id_hash() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let receipt = accepted_receipt(&record.submission_id);

    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));

    match decision {
        FakeReceiptDecision::CandidateConfirm(evidence) => {
            assert_eq!(evidence.submission_id, record.submission_id);
        }
        other => panic!("expected CandidateConfirm for sha256 student_id_hash, got {other:?}"),
    }
}

fn assert_student_id_hash_rejects_fail_closed(student_id_hash: &str) {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let mut manifest = matching_manifest(&record.submission_id);
    manifest.student_id_hash = student_id_hash.to_string();
    let receipt = accepted_receipt(&record.submission_id);

    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));

    match decision {
        FakeReceiptDecision::Reject { reason_code } => {
            assert_eq!(reason_code, "manifest-raw-student-id-rejected");
        }
        other => panic!("expected Reject(manifest-raw-student-id-rejected), got {other:?}"),
    }
}

#[test]
fn raw_short_student_id_in_hash_field_rejects_fail_closed() {
    assert_student_id_hash_rejects_fail_closed(STUDENT);
}

#[test]
fn visible_student_token_in_hash_field_rejects_fail_closed() {
    assert_student_id_hash_rejects_fail_closed(&format!(
        "sha256:{STUDENT}:1111111111111111111111111111111111111111111111111111111111111111"
    ));
}

#[test]
fn uppercase_hex_student_id_hashes_reject_fail_closed() {
    for student_id_hash in [
        "sha256:ABCDEF0123456789abcdef0123456789abcdef0123456789abcdef0123456789",
        "fnv1a64:0123456789ABCDEF",
    ] {
        assert_student_id_hash_rejects_fail_closed(student_id_hash);
    }
}

#[test]
fn malformed_student_id_hash_length_and_prefix_reject_fail_closed() {
    for student_id_hash in [
        "sha256:111111111111111111111111111111111111111111111111111111111111111",
        "sha256:11111111111111111111111111111111111111111111111111111111111111111",
        "fnv1a64:0123456789abcde",
        "fnv1a64:0123456789abcdef0",
        "sha-256:1111111111111111111111111111111111111111111111111111111111111111",
        "fnv64:0123456789abcdef",
    ] {
        assert_student_id_hash_rejects_fail_closed(student_id_hash);
    }
}

#[test]
fn manifest_hash_mismatch_rejects() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut receipt = accepted_receipt(&record.submission_id);
    receipt.accepted_manifest_hash =
        "sha256:1111111111111111111111111111111111111111111111111111111111111111".to_string();

    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    match decision {
        FakeReceiptDecision::Reject { reason_code } => {
            assert_eq!(reason_code, "manifest-hash-mismatch");
        }
        other => panic!("expected Reject(manifest-hash-mismatch), got {other:?}"),
    }
}

#[test]
fn submission_id_mismatch_routes_to_manual_review() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut receipt = accepted_receipt(&record.submission_id);
    receipt.submission_id = "sub_other_student_other_assignment_v1".to_string();

    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    match decision {
        FakeReceiptDecision::ManualReview { reason_code } => {
            assert_eq!(reason_code, "submission-ref-conflict-manual-review");
        }
        other => {
            panic!("expected ManualReview(submission-ref-conflict-manual-review), got {other:?}")
        }
    }
}

#[test]
fn pushed_ref_mismatch_routes_to_manual_review() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let mut manifest = matching_manifest(&record.submission_id);
    manifest.pushed_ref_label = "refs/submissions/different/branch".to_string();
    let receipt = accepted_receipt(&record.submission_id);

    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    match decision {
        FakeReceiptDecision::ManualReview { reason_code } => {
            assert_eq!(reason_code, "submission-ref-conflict-manual-review");
        }
        other => panic!("expected ManualReview, got {other:?}"),
    }
}

#[test]
fn pushed_commit_mismatch_routes_to_manual_review() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let mut manifest = matching_manifest(&record.submission_id);
    manifest.pushed_commit_sha = "different-commit-sha".to_string();
    let receipt = accepted_receipt(&record.submission_id);

    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    match decision {
        FakeReceiptDecision::ManualReview { reason_code } => {
            assert_eq!(reason_code, "submission-ref-conflict-manual-review");
        }
        other => panic!("expected ManualReview, got {other:?}"),
    }
}

#[test]
fn rejected_receipt_propagates_reason_code() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut receipt = accepted_receipt(&record.submission_id);
    receipt.status = FakeBackendReceiptStatus::Rejected;
    receipt.reason_code = Some("manifest-non-canonical-json".to_string());

    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    match decision {
        FakeReceiptDecision::Reject { reason_code } => {
            assert_eq!(reason_code, "manifest-non-canonical-json");
        }
        other => panic!("expected Reject(manifest-non-canonical-json), got {other:?}"),
    }
}

#[test]
fn manual_review_receipt_propagates_reason_code() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut receipt = accepted_receipt(&record.submission_id);
    receipt.status = FakeBackendReceiptStatus::ManualReview;
    receipt.reason_code = Some("server-policy-manual-review".to_string());

    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    match decision {
        FakeReceiptDecision::ManualReview { reason_code } => {
            assert_eq!(reason_code, "server-policy-manual-review");
        }
        other => panic!("expected ManualReview(server-policy-manual-review), got {other:?}"),
    }
}

#[test]
fn unsupported_schema_version_rejects() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut receipt = accepted_receipt(&record.submission_id);
    receipt.schema_version = "9.9.9".to_string();

    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    match decision {
        FakeReceiptDecision::Reject { reason_code } => {
            assert_eq!(reason_code, "manifest-schema-version-unsupported");
        }
        other => panic!("expected Reject(manifest-schema-version-unsupported), got {other:?}"),
    }
}

#[test]
fn rejected_status_without_reason_uses_required_field_missing() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut receipt = accepted_receipt(&record.submission_id);
    receipt.status = FakeBackendReceiptStatus::Rejected;
    receipt.reason_code = None;

    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    match decision {
        FakeReceiptDecision::Reject { reason_code } => {
            assert_eq!(reason_code, "manifest-required-field-missing");
        }
        other => panic!("expected Reject(manifest-required-field-missing), got {other:?}"),
    }
}

#[test]
fn audit_event_id_without_backend_prefix_rejects() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut receipt = accepted_receipt(&record.submission_id);
    receipt.audit_event_ids = vec!["audit_submission_pushed_xxx".to_string()];

    let decision = evaluate_fake_submission_receipt(&record, &manifest, Some(&receipt));
    match decision {
        FakeReceiptDecision::Reject { reason_code } => {
            assert_eq!(reason_code, "manifest-required-field-missing");
        }
        other => panic!("expected Reject(manifest-required-field-missing), got {other:?}"),
    }
}
