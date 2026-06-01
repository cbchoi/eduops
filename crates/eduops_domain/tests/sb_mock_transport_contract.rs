// SB-4 mock transport adapter RED contract (parallel RLOO lane
// `rloo/sb-mock-transport`). Composes the SB-3 fake receipt validator with a
// fixture-local mock-http transport replay.
//
// Non-authoritative, dependency-free, fixture-only. Does not promote
// registry state, does not call live network, does not look up credentials,
// does not mutate GitHub, and does not run `user-executed-live-http`.
//
// Aligned with [Server-backed Submission Receipt Contract](docs/02-design-planning/server-backed-submission-receipt-contract.md)
// §3 manifest, §4 receipt, §6 validation predicates, and §7 transport modes,
// and with the SB-4 work-package items in
// [Server-backed Submission Roadmap](docs/06-implementation/server-backed-submission-roadmap.md).

use eduops_domain::{
    FakeBackendReceipt, FakeBackendReceiptStatus, FakeReceiptHoldReason,
    FakeSubmissionReceiptManifest, MOCK_SUBMISSION_TRANSPORT_MODE,
    MOCK_SUBMISSION_TRANSPORT_SCHEMA_VERSION, MockSubmissionTransportDecision,
    MockSubmissionTransportEndpoint, MockSubmissionTransportEvidence,
    MockSubmissionTransportResponse, MockSubmissionTransportResponseKind,
    MockSubmissionTransportRetryPolicy, MockSubmissionTransportScenario,
    SUBMISSION_FAKE_RECEIPT_SCHEMA_VERSION, SubmissionRecord, SubmissionRegistry, SubmissionState,
    replay_mock_submission_transport,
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
const POLICY_VERSION: &str = "mock-server-policy-v0.1";
const AUTHORITATIVE_AT: &str = "2026-05-15T02:00:05Z";
const ENDPOINT_REF: &str = "endpoint_ref_submission_intake_v1";
const CREDENTIAL_REF: &str = "credential_ref_submission_intake_v1";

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

fn deterministic_retry_policy(max_attempts: u8) -> MockSubmissionTransportRetryPolicy {
    MockSubmissionTransportRetryPolicy {
        policy_id: "mock-http-bounded-v1".to_string(),
        max_attempts,
        base_delay_ms: 250,
        multiplier_numerator: 2,
        multiplier_denominator: 1,
        max_delay_ms: 5_000,
    }
}

fn scenario_with(
    responses: Vec<MockSubmissionTransportResponse>,
    retry_policy: MockSubmissionTransportRetryPolicy,
) -> MockSubmissionTransportScenario {
    MockSubmissionTransportScenario {
        schema_version: MOCK_SUBMISSION_TRANSPORT_SCHEMA_VERSION.to_string(),
        scenario_id: "mock_scenario_submission_intake_v1".to_string(),
        transport_mode: MOCK_SUBMISSION_TRANSPORT_MODE.to_string(),
        endpoint: MockSubmissionTransportEndpoint {
            endpoint_ref_id: ENDPOINT_REF.to_string(),
            credential_ref_id: Some(CREDENTIAL_REF.to_string()),
        },
        network_request_enabled: false,
        live_external_action: false,
        github_mutation_made: false,
        retry_policy,
        responses,
    }
}

fn response(
    step: u32,
    kind: MockSubmissionTransportResponseKind,
) -> MockSubmissionTransportResponse {
    MockSubmissionTransportResponse {
        step_index: step,
        kind,
    }
}

#[test]
fn network_request_enabled_is_blocked_by_default() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::AcceptedReceipt(accepted_receipt(
                &record.submission_id,
            )),
        )],
        deterministic_retry_policy(3),
    );
    scenario.network_request_enabled = true;

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    assert_eq!(
        decision,
        MockSubmissionTransportDecision::NetworkBlockedByDefault
    );
}

#[test]
fn live_external_action_flag_is_blocked_by_default() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::AcceptedReceipt(accepted_receipt(
                &record.submission_id,
            )),
        )],
        deterministic_retry_policy(3),
    );
    scenario.live_external_action = true;

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    assert_eq!(
        decision,
        MockSubmissionTransportDecision::LiveExternalActionBlocked
    );
}

#[test]
fn github_mutation_flag_is_blocked_by_default() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::AcceptedReceipt(accepted_receipt(
                &record.submission_id,
            )),
        )],
        deterministic_retry_policy(3),
    );
    scenario.github_mutation_made = true;

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    assert_eq!(decision, MockSubmissionTransportDecision::MutationBlocked);
}

#[test]
fn unsupported_transport_mode_is_rejected() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::AcceptedReceipt(accepted_receipt(
                &record.submission_id,
            )),
        )],
        deterministic_retry_policy(3),
    );
    scenario.transport_mode = "user-executed-live-http".to_string();

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    assert_eq!(
        decision,
        MockSubmissionTransportDecision::UnsupportedTransportMode
    );
}

#[test]
fn raw_pat_in_credential_ref_is_rejected() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::AcceptedReceipt(accepted_receipt(
                &record.submission_id,
            )),
        )],
        deterministic_retry_policy(3),
    );
    scenario.endpoint.credential_ref_id =
        Some("ghp_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA".to_string());

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::RawSecretRejected { field } => {
            assert_eq!(field, "credential_ref_id");
        }
        other => panic!("expected RawSecretRejected, got {other:?}"),
    }
}

#[test]
fn raw_bearer_in_endpoint_ref_is_rejected() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::AcceptedReceipt(accepted_receipt(
                &record.submission_id,
            )),
        )],
        deterministic_retry_policy(3),
    );
    scenario.endpoint.endpoint_ref_id = "Bearer abcdef0123456789".to_string();

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::RawSecretRejected { field } => {
            assert_eq!(field, "endpoint_ref_id");
        }
        other => panic!("expected RawSecretRejected(endpoint_ref_id), got {other:?}"),
    }
}

#[test]
fn synthetic_pem_block_in_endpoint_ref_is_rejected() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::AcceptedReceipt(accepted_receipt(
                &record.submission_id,
            )),
        )],
        deterministic_retry_policy(3),
    );
    // Synthetic/non-real denylist probe: intentionally malformed fixture text.
    scenario.endpoint.endpoint_ref_id =
        "fixture-only -----BEGIN EDUOPS SYNTHETIC PRIVATE KEY-----".to_string();

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::RawSecretRejected { field } => {
            assert_eq!(field, "endpoint_ref_id");
        }
        other => panic!("expected RawSecretRejected(endpoint_ref_id), got {other:?}"),
    }
}

#[test]
fn synthetic_aws_akia_style_key_in_credential_ref_is_rejected() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::AcceptedReceipt(accepted_receipt(
                &record.submission_id,
            )),
        )],
        deterministic_retry_policy(3),
    );
    // Synthetic/non-real denylist probe; not an actual AWS access key.
    scenario.endpoint.credential_ref_id = Some("AKIA000000000000TEST".to_string());

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::RawSecretRejected { field } => {
            assert_eq!(field, "credential_ref_id");
        }
        other => panic!("expected RawSecretRejected(credential_ref_id), got {other:?}"),
    }
}

#[test]
fn synthetic_slack_token_in_scenario_id_is_rejected() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::AcceptedReceipt(accepted_receipt(
                &record.submission_id,
            )),
        )],
        deterministic_retry_policy(3),
    );
    // Synthetic/non-real denylist probe; not an actual Slack token.
    scenario.scenario_id = "mock_scenario_xoxb-000000000000-000000000000-TEST".to_string();

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::RawSecretRejected { field } => {
            assert_eq!(field, "scenario_id");
        }
        other => panic!("expected RawSecretRejected(scenario_id), got {other:?}"),
    }
}

#[test]
fn unsupported_schema_version_is_rejected() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::AcceptedReceipt(accepted_receipt(
                &record.submission_id,
            )),
        )],
        deterministic_retry_policy(3),
    );
    scenario.schema_version = "9.9.9".to_string();

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    assert_eq!(
        decision,
        MockSubmissionTransportDecision::UnsupportedSchemaVersion
    );
}

#[test]
fn invalid_retry_policy_max_attempts_zero_is_rejected() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::AcceptedReceipt(accepted_receipt(
                &record.submission_id,
            )),
        )],
        deterministic_retry_policy(0),
    );

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::InvalidRetryPolicy { reason_code } => {
            assert_eq!(reason_code, "max-attempts-out-of-range");
        }
        other => panic!("expected InvalidRetryPolicy(max-attempts-out-of-range), got {other:?}"),
    }
}

#[test]
fn invalid_retry_policy_zero_denominator_is_rejected() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut policy = deterministic_retry_policy(3);
    policy.multiplier_denominator = 0;
    let scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::AcceptedReceipt(accepted_receipt(
                &record.submission_id,
            )),
        )],
        policy,
    );

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::InvalidRetryPolicy { reason_code } => {
            assert_eq!(reason_code, "multiplier-denominator-zero");
        }
        other => panic!("expected InvalidRetryPolicy(multiplier-denominator-zero), got {other:?}"),
    }
}

#[test]
fn empty_response_sequence_exhausts_retries_immediately() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let scenario = scenario_with(vec![], deterministic_retry_policy(3));

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::RetryExhausted { evidence } => {
            assert_eq!(evidence.attempt_count, 0);
            assert_eq!(evidence.retry_count, 0);
            assert!(evidence.selected_backoff_schedule_ms.is_empty());
            assert_eq!(evidence.transport_mode, MOCK_SUBMISSION_TRANSPORT_MODE);
            assert!(!evidence.authoritative);
            assert!(!evidence.network_request_enabled);
            assert!(!evidence.live_external_action);
            assert!(!evidence.github_mutation_made);
            assert_eq!(
                evidence.terminal_classification,
                "MOCK_TRANSPORT_RETRY_EXHAUSTED"
            );
        }
        other => panic!("expected RetryExhausted, got {other:?}"),
    }
}

#[test]
fn single_accepted_receipt_yields_candidate_with_no_retry() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let receipt = accepted_receipt(&record.submission_id);
    let scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::AcceptedReceipt(receipt.clone()),
        )],
        deterministic_retry_policy(3),
    );

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::CandidateReceipt {
            receipt: r,
            evidence,
        } => {
            assert_eq!(r, receipt);
            assert_eq!(evidence.attempt_count, 1);
            assert_eq!(evidence.retry_count, 0);
            assert!(evidence.selected_backoff_schedule_ms.is_empty());
            assert_eq!(evidence.transport_mode, MOCK_SUBMISSION_TRANSPORT_MODE);
            assert!(!evidence.authoritative);
            assert!(!evidence.network_request_enabled);
            assert!(!evidence.live_external_action);
            assert!(!evidence.github_mutation_made);
            assert_eq!(
                evidence.terminal_classification,
                "MOCK_TRANSPORT_CANDIDATE_RECEIPT"
            );
            assert!(
                evidence
                    .audit_event_id
                    .starts_with("audit_mock_submission_transport_")
            );
        }
        other => panic!("expected CandidateReceipt, got {other:?}"),
    }

    // The adapter MUST NOT mutate the registry.
    let snapshot = registry.snapshot();
    assert_eq!(snapshot.len(), 1);
    assert_eq!(snapshot[0].state, SubmissionState::Pushed);
    assert!(snapshot[0].authoritative_received_at.is_none());
}

#[test]
fn two_server_errors_then_accepted_records_deterministic_backoff() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let receipt = accepted_receipt(&record.submission_id);
    let scenario = scenario_with(
        vec![
            response(
                0,
                MockSubmissionTransportResponseKind::ServerErrorRetriable { http_status: 503 },
            ),
            response(
                1,
                MockSubmissionTransportResponseKind::ServerErrorRetriable { http_status: 502 },
            ),
            response(
                2,
                MockSubmissionTransportResponseKind::AcceptedReceipt(receipt.clone()),
            ),
        ],
        deterministic_retry_policy(3),
    );

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::CandidateReceipt {
            receipt: r,
            evidence,
        } => {
            assert_eq!(r, receipt);
            assert_eq!(evidence.attempt_count, 3);
            assert_eq!(evidence.retry_count, 2);
            // base=250ms, multiplier=2/1, so backoff before attempts 2 and 3:
            // [base * (2/1)^0, base * (2/1)^1] = [250, 500].
            assert_eq!(evidence.selected_backoff_schedule_ms, vec![250, 500]);
            assert_eq!(
                evidence.terminal_classification,
                "MOCK_TRANSPORT_CANDIDATE_RECEIPT"
            );
        }
        other => panic!("expected CandidateReceipt after retries, got {other:?}"),
    }
}

#[test]
fn server_errors_beyond_max_attempts_exhaust_retries() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let scenario = scenario_with(
        vec![
            response(
                0,
                MockSubmissionTransportResponseKind::ServerErrorRetriable { http_status: 503 },
            ),
            response(
                1,
                MockSubmissionTransportResponseKind::ServerErrorRetriable { http_status: 503 },
            ),
            response(
                2,
                MockSubmissionTransportResponseKind::ServerErrorRetriable { http_status: 503 },
            ),
        ],
        deterministic_retry_policy(2),
    );

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::RetryExhausted { evidence } => {
            assert_eq!(evidence.attempt_count, 2);
            assert_eq!(evidence.retry_count, 1);
            assert_eq!(evidence.selected_backoff_schedule_ms, vec![250]);
            assert_eq!(
                evidence.terminal_classification,
                "MOCK_TRANSPORT_RETRY_EXHAUSTED"
            );
        }
        other => panic!("expected RetryExhausted after 2 attempts, got {other:?}"),
    }
}

#[test]
fn malformed_response_body_is_terminal_classification() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::MalformedResponseBody,
        )],
        deterministic_retry_policy(3),
    );

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::MalformedResponse { evidence } => {
            assert_eq!(evidence.attempt_count, 1);
            assert_eq!(evidence.retry_count, 0);
            assert!(evidence.selected_backoff_schedule_ms.is_empty());
            assert_eq!(
                evidence.terminal_classification,
                "MOCK_TRANSPORT_MALFORMED_RESPONSE"
            );
        }
        other => panic!("expected MalformedResponse, got {other:?}"),
    }
}

#[test]
fn terminal_client_error_propagates_reason_code() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::ClientErrorTerminal {
                http_status: 403,
                reason_code: "scope-denied".to_string(),
            },
        )],
        deterministic_retry_policy(3),
    );

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::TerminalClientError {
            reason_code,
            evidence,
        } => {
            assert_eq!(reason_code, "scope-denied");
            assert_eq!(evidence.attempt_count, 1);
            assert_eq!(evidence.retry_count, 0);
            assert_eq!(
                evidence.terminal_classification,
                "MOCK_TRANSPORT_TERMINAL_CLIENT_ERROR"
            );
        }
        other => panic!("expected TerminalClientError, got {other:?}"),
    }
}

#[test]
fn rejected_response_propagates_reason_code() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::RejectedResponse {
                reason_code: "manifest-non-canonical-json".to_string(),
            },
        )],
        deterministic_retry_policy(3),
    );

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::Rejected {
            reason_code,
            evidence,
        } => {
            assert_eq!(reason_code, "manifest-non-canonical-json");
            assert_eq!(evidence.terminal_classification, "MOCK_TRANSPORT_REJECTED");
        }
        other => panic!("expected Rejected, got {other:?}"),
    }
}

#[test]
fn manual_review_response_propagates_reason_code() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::ManualReviewResponse {
                reason_code: "server-policy-manual-review".to_string(),
            },
        )],
        deterministic_retry_policy(3),
    );

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::ManualReview {
            reason_code,
            evidence,
        } => {
            assert_eq!(reason_code, "server-policy-manual-review");
            assert_eq!(
                evidence.terminal_classification,
                "MOCK_TRANSPORT_MANUAL_REVIEW"
            );
        }
        other => panic!("expected ManualReview, got {other:?}"),
    }
}

#[test]
fn timeout_then_accepted_records_one_retry() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let receipt = accepted_receipt(&record.submission_id);
    let scenario = scenario_with(
        vec![
            response(0, MockSubmissionTransportResponseKind::TimeoutFixture),
            response(
                1,
                MockSubmissionTransportResponseKind::AcceptedReceipt(receipt.clone()),
            ),
        ],
        deterministic_retry_policy(3),
    );

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::CandidateReceipt {
            receipt: r,
            evidence,
        } => {
            assert_eq!(r, receipt);
            assert_eq!(evidence.attempt_count, 2);
            assert_eq!(evidence.retry_count, 1);
            assert_eq!(evidence.selected_backoff_schedule_ms, vec![250]);
        }
        other => panic!("expected CandidateReceipt after timeout retry, got {other:?}"),
    }
}

#[test]
fn accepted_receipt_with_hash_mismatch_delegates_to_fake_validator_reject() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut receipt = accepted_receipt(&record.submission_id);
    receipt.accepted_manifest_hash =
        "sha256:1111111111111111111111111111111111111111111111111111111111111111".to_string();
    let scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::AcceptedReceipt(receipt),
        )],
        deterministic_retry_policy(3),
    );

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::Rejected { reason_code, .. } => {
            assert_eq!(reason_code, "manifest-hash-mismatch");
        }
        other => panic!("expected Rejected(manifest-hash-mismatch), got {other:?}"),
    }
}

#[test]
fn accepted_receipt_when_record_still_queued_holds_local_state_not_pushed() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_queued(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let receipt = accepted_receipt(&record.submission_id);
    let scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::AcceptedReceipt(receipt),
        )],
        deterministic_retry_policy(3),
    );

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::HoldNoReceipt(reason) => {
            assert_eq!(reason, FakeReceiptHoldReason::LocalStateNotPushed);
        }
        other => panic!("expected HoldNoReceipt(LocalStateNotPushed), got {other:?}"),
    }
}

#[test]
fn mock_transport_evidence_has_canonical_json_shape() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let receipt = accepted_receipt(&record.submission_id);
    let scenario = scenario_with(
        vec![
            response(0, MockSubmissionTransportResponseKind::TimeoutFixture),
            response(
                1,
                MockSubmissionTransportResponseKind::AcceptedReceipt(receipt),
            ),
        ],
        deterministic_retry_policy(3),
    );

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::CandidateReceipt { evidence, .. } => {
            assert_eq!(
                evidence.to_canonical_json(),
                concat!(
                    "{",
                    "\"attempt_count\":2,",
                    "\"audit_event_id\":\"audit_mock_submission_transport_mock_scenario_submission_intake_v1\",",
                    "\"authoritative\":false,",
                    "\"github_mutation_made\":false,",
                    "\"live_external_action\":false,",
                    "\"network_request_enabled\":false,",
                    "\"retry_count\":1,",
                    "\"scenario_id\":\"mock_scenario_submission_intake_v1\",",
                    "\"selected_backoff_schedule_ms\":[250],",
                    "\"terminal_classification\":\"MOCK_TRANSPORT_CANDIDATE_RECEIPT\",",
                    "\"terminal_reason_code\":null,",
                    "\"transport_mode\":\"mock-http\"",
                    "}"
                )
            );
        }
        other => panic!("expected CandidateReceipt for canonical evidence JSON, got {other:?}"),
    }
}

#[test]
fn mock_transport_evidence_escapes_json_string_fields() {
    let evidence = MockSubmissionTransportEvidence {
        scenario_id: "scenario_\\\"quote\nline\rtab\tcontrol\u{0001}".to_string(),
        transport_mode: "mock-http".to_string(),
        attempt_count: 0,
        retry_count: 0,
        selected_backoff_schedule_ms: vec![],
        terminal_classification: "MOCK_TRANSPORT_RETRY_EXHAUSTED".to_string(),
        terminal_reason_code: Some("reason_\\\"quote\nline\rtab\tcontrol\u{0002}".to_string()),
        authoritative: false,
        network_request_enabled: false,
        live_external_action: false,
        github_mutation_made: false,
        audit_event_id: "audit_mock_submission_transport_\\slash".to_string(),
    };

    assert_eq!(
        evidence.to_canonical_json(),
        concat!(
            "{",
            "\"attempt_count\":0,",
            "\"audit_event_id\":\"audit_mock_submission_transport_\\\\slash\",",
            "\"authoritative\":false,",
            "\"github_mutation_made\":false,",
            "\"live_external_action\":false,",
            "\"network_request_enabled\":false,",
            "\"retry_count\":0,",
            "\"scenario_id\":\"scenario_\\\\\\\"quote\\nline\\rtab\\tcontrol\\u0001\",",
            "\"selected_backoff_schedule_ms\":[],",
            "\"terminal_classification\":\"MOCK_TRANSPORT_RETRY_EXHAUSTED\",",
            "\"terminal_reason_code\":\"reason_\\\\\\\"quote\\nline\\rtab\\tcontrol\\u0002\",",
            "\"transport_mode\":\"mock-http\"",
            "}"
        )
    );
}

#[test]
fn terminal_client_error_evidence_canonical_json_includes_escaped_reason_and_audit() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let mut scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::ClientErrorTerminal {
                http_status: 403,
                reason_code: "scope-\"denied\nmanual\tcheck".to_string(),
            },
        )],
        deterministic_retry_policy(3),
    );
    scenario.scenario_id = "mock_terminal_\"audit\nscenario".to_string();

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::TerminalClientError {
            reason_code,
            evidence,
        } => {
            assert_eq!(reason_code, "scope-\"denied\nmanual\tcheck");
            assert_eq!(
                evidence.to_canonical_json(),
                concat!(
                    "{",
                    "\"attempt_count\":1,",
                    "\"audit_event_id\":\"audit_mock_submission_transport_mock_terminal_\\\"audit\\nscenario\",",
                    "\"authoritative\":false,",
                    "\"github_mutation_made\":false,",
                    "\"live_external_action\":false,",
                    "\"network_request_enabled\":false,",
                    "\"retry_count\":0,",
                    "\"scenario_id\":\"mock_terminal_\\\"audit\\nscenario\",",
                    "\"selected_backoff_schedule_ms\":[],",
                    "\"terminal_classification\":\"MOCK_TRANSPORT_TERMINAL_CLIENT_ERROR\",",
                    "\"terminal_reason_code\":\"scope-\\\"denied\\nmanual\\tcheck\",",
                    "\"transport_mode\":\"mock-http\"",
                    "}"
                )
            );
        }
        other => panic!("expected TerminalClientError canonical JSON evidence, got {other:?}"),
    }
}

#[test]
fn rejected_response_evidence_canonical_json_includes_reason() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);
    let scenario = scenario_with(
        vec![response(
            0,
            MockSubmissionTransportResponseKind::RejectedResponse {
                reason_code: "manifest-non-canonical-json".to_string(),
            },
        )],
        deterministic_retry_policy(3),
    );

    let decision = replay_mock_submission_transport(&record, &manifest, &scenario);
    match decision {
        MockSubmissionTransportDecision::Rejected { evidence, .. } => {
            assert!(evidence.to_canonical_json().contains(
                "\"terminal_classification\":\"MOCK_TRANSPORT_REJECTED\",\"terminal_reason_code\":\"manifest-non-canonical-json\""
            ));
        }
        other => panic!("expected Rejected canonical JSON evidence, got {other:?}"),
    }
}

#[test]
fn manual_review_and_malformed_evidence_canonical_json_reason_shape_is_stable() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_pushed(&mut registry);
    let manifest = matching_manifest(&record.submission_id);

    let manual_review = replay_mock_submission_transport(
        &record,
        &manifest,
        &scenario_with(
            vec![response(
                0,
                MockSubmissionTransportResponseKind::ManualReviewResponse {
                    reason_code: "server-policy-manual-review".to_string(),
                },
            )],
            deterministic_retry_policy(3),
        ),
    );
    match manual_review {
        MockSubmissionTransportDecision::ManualReview { evidence, .. } => {
            assert!(evidence.to_canonical_json().contains(
                "\"terminal_classification\":\"MOCK_TRANSPORT_MANUAL_REVIEW\",\"terminal_reason_code\":\"server-policy-manual-review\""
            ));
        }
        other => panic!("expected ManualReview canonical JSON evidence, got {other:?}"),
    }

    let malformed = replay_mock_submission_transport(
        &record,
        &manifest,
        &scenario_with(
            vec![response(
                0,
                MockSubmissionTransportResponseKind::MalformedResponseBody,
            )],
            deterministic_retry_policy(3),
        ),
    );
    match malformed {
        MockSubmissionTransportDecision::MalformedResponse { evidence } => {
            assert!(evidence.to_canonical_json().contains(
                "\"terminal_classification\":\"MOCK_TRANSPORT_MALFORMED_RESPONSE\",\"terminal_reason_code\":null"
            ));
        }
        other => panic!("expected MalformedResponse canonical JSON evidence, got {other:?}"),
    }
}
