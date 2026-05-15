use eduops_git::github::{
    GitHubAdapterMode, GitHubMockReplayEvidence, GitHubMockResponseDraft, GitHubMockScenario,
    GitHubMockScenarioDraft, GitHubMockTerminalClassification, GitHubRetryPolicyDraft,
    replay_mock_http,
};

fn retry_policy() -> GitHubRetryPolicyDraft {
    GitHubRetryPolicyDraft {
        policy_id: "mock-http-bounded-v1".to_string(),
        max_attempts: 3,
        base_delay_ms: 100,
        multiplier_numerator: 2,
        multiplier_denominator: 1,
        max_delay_ms: 800,
        jitter: "none".to_string(),
        terminal_error_classes: vec![
            "GITHUB_AUTH_REQUIRED".to_string(),
            "GITHUB_SCOPE_DENIED".to_string(),
            "GITHUB_PRIVACY_POLICY_VIOLATION".to_string(),
            "GITHUB_NON_CLONE_OPERATION_BLOCKED".to_string(),
            "GITHUB_LIVE_ACTION_BLOCKED".to_string(),
            "GITHUB_MOCK_SUCCESS".to_string(),
        ],
        retriable_error_classes: vec![
            "GITHUB_RATE_LIMITED".to_string(),
            "GITHUB_OUTAGE_OR_TIMEOUT".to_string(),
        ],
    }
}

fn response(
    step: u32,
    status: u32,
    error_code: Option<&str>,
    retry_after_ms: Option<u32>,
) -> GitHubMockResponseDraft {
    GitHubMockResponseDraft {
        step_index: step,
        request_method: "GET".to_string(),
        endpoint_class: "repo_metadata".to_string(),
        http_status: status,
        github_error_code: error_code.map(|s| s.to_string()),
        response_body_hash: format!("sha256:{:064x}", step + 1),
        rate_limit_remaining: Some(4900 - step),
        retry_after_ms,
        source_commit_sha: Some("0123456789abcdef0123456789abcdef01234567".to_string()),
        redacted_body_preview: Some(format!("response step {step}")),
    }
}

fn build_scenario(
    classification: &str,
    responses: Vec<GitHubMockResponseDraft>,
) -> GitHubMockScenario {
    GitHubMockScenario::from_draft(GitHubMockScenarioDraft {
        scenario_id: format!("mock-fixture-{}-001", classification.to_ascii_lowercase()),
        adapter_mode: "mock-http".to_string(),
        operation: "plan_clone".to_string(),
        request_id: "req-mock-000001".to_string(),
        source_repo_url_hash: "fnv1a64:0123456789abcdef".to_string(),
        source_ref: Some("refs/heads/main".to_string()),
        credential_ref_id: Some("cred-ref-mock-001".to_string()),
        credential_fingerprint_hint: Some("fpr-mock-1".to_string()),
        responses,
        retry_policy: retry_policy(),
        expected_terminal_classification: classification.to_string(),
        external_call_made: false,
        github_mutation_made: false,
        live_external_action: false,
    })
    .expect("scenario constructs")
}

#[test]
fn replay_success_on_first_attempt_records_no_retries_or_delays() {
    let scenario = build_scenario(
        "GITHUB_MOCK_SUCCESS",
        vec![response(0, 200, Some("GITHUB_MOCK_SUCCESS"), None)],
    );
    let evidence = replay_mock_http(&scenario).expect("replay");
    assert_eq!(evidence.adapter_mode, GitHubAdapterMode::MockHttp);
    assert_eq!(evidence.operation_class, "clone-only");
    assert_eq!(
        evidence.terminal_classification,
        GitHubMockTerminalClassification::MockSuccess
    );
    assert_eq!(evidence.attempt_count, 1);
    assert_eq!(evidence.retry_count, 0);
    assert!(evidence.selected_backoff_schedule_ms.is_empty());
    assert_eq!(evidence.response_hashes.len(), 1);
    assert!(!evidence.external_call_made);
    assert!(!evidence.external_side_effect_made);
    assert!(!evidence.github_mutation_made);
    assert!(!evidence.live_external_action);
    assert!(evidence.no_raw_secret_observed);
}

#[test]
fn replay_rate_limited_then_success_records_bounded_deterministic_delay() {
    let scenario = build_scenario(
        "GITHUB_MOCK_SUCCESS",
        vec![
            response(0, 403, Some("GITHUB_RATE_LIMITED"), None),
            response(1, 200, Some("GITHUB_MOCK_SUCCESS"), None),
        ],
    );
    let evidence = replay_mock_http(&scenario).expect("replay");
    assert_eq!(
        evidence.terminal_classification,
        GitHubMockTerminalClassification::MockSuccess
    );
    assert_eq!(evidence.attempt_count, 2);
    assert_eq!(evidence.retry_count, 1);
    // delay before attempt n=2: base * mult^1 / 1^1 = 100 * 2 = 200
    assert_eq!(evidence.selected_backoff_schedule_ms, vec![200]);
}

#[test]
fn replay_uses_retry_after_ms_when_lower_than_max_delay() {
    let scenario = build_scenario(
        "GITHUB_MOCK_SUCCESS",
        vec![
            response(0, 403, Some("GITHUB_RATE_LIMITED"), Some(75)),
            response(1, 200, Some("GITHUB_MOCK_SUCCESS"), None),
        ],
    );
    let evidence = replay_mock_http(&scenario).expect("replay");
    // retry_after_ms 75 < max_delay_ms 800, override applied
    assert_eq!(evidence.selected_backoff_schedule_ms, vec![75]);
}

#[test]
fn replay_ignores_retry_after_ms_when_not_lower_than_max_delay() {
    let scenario = build_scenario(
        "GITHUB_MOCK_SUCCESS",
        vec![
            response(0, 403, Some("GITHUB_RATE_LIMITED"), Some(900)),
            response(1, 200, Some("GITHUB_MOCK_SUCCESS"), None),
        ],
    );
    let evidence = replay_mock_http(&scenario).expect("replay");
    // retry_after_ms 900 not lower than max_delay_ms 800; formula applies
    assert_eq!(evidence.selected_backoff_schedule_ms, vec![200]);
}

#[test]
fn replay_caps_delay_at_max_delay_ms() {
    let scenario = build_scenario(
        "GITHUB_MOCK_SUCCESS",
        vec![
            response(0, 403, Some("GITHUB_RATE_LIMITED"), None),
            response(1, 503, Some("GITHUB_OUTAGE_OR_TIMEOUT"), None),
            response(2, 200, Some("GITHUB_MOCK_SUCCESS"), None),
        ],
    );
    let evidence = replay_mock_http(&scenario).expect("replay");
    // delays: n=1 → 100*2^1=200; n=2 → 100*2^2=400; both below max 800
    assert_eq!(evidence.selected_backoff_schedule_ms, vec![200, 400]);
}

#[test]
fn replay_terminates_on_auth_required() {
    let scenario = build_scenario(
        "GITHUB_AUTH_REQUIRED",
        vec![response(0, 401, Some("GITHUB_AUTH_REQUIRED"), None)],
    );
    let evidence = replay_mock_http(&scenario).expect("replay");
    assert_eq!(
        evidence.terminal_classification,
        GitHubMockTerminalClassification::AuthRequired
    );
    assert_eq!(evidence.attempt_count, 1);
    assert_eq!(evidence.retry_count, 0);
}

#[test]
fn replay_terminates_on_scope_denied() {
    let scenario = build_scenario(
        "GITHUB_SCOPE_DENIED",
        vec![response(0, 403, Some("GITHUB_SCOPE_DENIED"), None)],
    );
    let evidence = replay_mock_http(&scenario).expect("replay");
    assert_eq!(
        evidence.terminal_classification,
        GitHubMockTerminalClassification::ScopeDenied
    );
}

#[test]
fn replay_records_outage_terminal_when_retries_exhausted() {
    let scenario = build_scenario(
        "GITHUB_OUTAGE_OR_TIMEOUT",
        vec![
            response(0, 504, Some("GITHUB_OUTAGE_OR_TIMEOUT"), None),
            response(1, 504, Some("GITHUB_OUTAGE_OR_TIMEOUT"), None),
            response(2, 504, Some("GITHUB_OUTAGE_OR_TIMEOUT"), None),
        ],
    );
    let evidence = replay_mock_http(&scenario).expect("replay");
    assert_eq!(
        evidence.terminal_classification,
        GitHubMockTerminalClassification::OutageOrTimeout
    );
    assert_eq!(evidence.attempt_count, 3);
    assert_eq!(evidence.retry_count, 2);
    assert_eq!(evidence.selected_backoff_schedule_ms, vec![200, 400]);
}

#[test]
fn replay_rejects_when_responses_exceed_max_attempts() {
    let scenario = build_scenario(
        "GITHUB_OUTAGE_OR_TIMEOUT",
        vec![
            response(0, 504, Some("GITHUB_OUTAGE_OR_TIMEOUT"), None),
            response(1, 504, Some("GITHUB_OUTAGE_OR_TIMEOUT"), None),
            response(2, 504, Some("GITHUB_OUTAGE_OR_TIMEOUT"), None),
            response(3, 200, Some("GITHUB_MOCK_SUCCESS"), None),
        ],
    );
    let err =
        replay_mock_http(&scenario).expect_err("scenario exceeds max_attempts must be rejected");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
}

#[test]
fn replay_rejects_terminal_class_inside_retriable_list() {
    let scenario = GitHubMockScenario::from_draft(GitHubMockScenarioDraft {
        scenario_id: "mock-fixture-mismatch-001".to_string(),
        adapter_mode: "mock-http".to_string(),
        operation: "plan_clone".to_string(),
        request_id: "req-mock-000002".to_string(),
        source_repo_url_hash: "fnv1a64:0123456789abcdef".to_string(),
        source_ref: None,
        credential_ref_id: None,
        credential_fingerprint_hint: None,
        responses: vec![response(0, 200, Some("GITHUB_RATE_LIMITED"), None)],
        retry_policy: GitHubRetryPolicyDraft {
            policy_id: "mock-http-bounded-v1".to_string(),
            max_attempts: 1,
            base_delay_ms: 100,
            multiplier_numerator: 2,
            multiplier_denominator: 1,
            max_delay_ms: 800,
            jitter: "none".to_string(),
            terminal_error_classes: vec!["GITHUB_MOCK_SUCCESS".to_string()],
            retriable_error_classes: vec!["GITHUB_RATE_LIMITED".to_string()],
        },
        expected_terminal_classification: "GITHUB_MOCK_SUCCESS".to_string(),
        external_call_made: false,
        github_mutation_made: false,
        live_external_action: false,
    })
    .expect("scenario constructs");
    let err = replay_mock_http(&scenario).expect_err("retriable-only with no terminal rejected");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
}

#[test]
fn replay_rejects_when_terminal_classification_does_not_match_expected() {
    let scenario = build_scenario(
        "GITHUB_MOCK_SUCCESS",
        vec![response(0, 401, Some("GITHUB_AUTH_REQUIRED"), None)],
    );
    let err = replay_mock_http(&scenario)
        .expect_err("expected_terminal_classification mismatch must be rejected");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
}

#[test]
fn replay_evidence_is_deterministic_across_repeated_calls() {
    let scenario = build_scenario(
        "GITHUB_MOCK_SUCCESS",
        vec![
            response(0, 403, Some("GITHUB_RATE_LIMITED"), None),
            response(1, 200, Some("GITHUB_MOCK_SUCCESS"), None),
        ],
    );
    let a: GitHubMockReplayEvidence = replay_mock_http(&scenario).expect("a");
    let b: GitHubMockReplayEvidence = replay_mock_http(&scenario).expect("b");
    assert_eq!(a, b);
    assert_eq!(a.evidence_sha256.len(), 64);
    assert_ne!(a.evidence_sha256, "0".repeat(64));
}

#[test]
fn replay_evidence_sha256_excludes_self_field() {
    let scenario = build_scenario(
        "GITHUB_MOCK_SUCCESS",
        vec![response(0, 200, Some("GITHUB_MOCK_SUCCESS"), None)],
    );
    let evidence = replay_mock_http(&scenario).expect("replay");
    assert!(!evidence.canonical_json.contains("\"evidence_sha256\""));
    assert!(evidence.canonical_json.contains("\"scenario_id\""));
    assert!(
        evidence
            .canonical_json
            .contains("\"terminal_classification\"")
    );
}

#[test]
fn replay_records_audit_event_ids_per_attempt() {
    let scenario = build_scenario(
        "GITHUB_MOCK_SUCCESS",
        vec![
            response(0, 403, Some("GITHUB_RATE_LIMITED"), None),
            response(1, 200, Some("GITHUB_MOCK_SUCCESS"), None),
        ],
    );
    let evidence = replay_mock_http(&scenario).expect("replay");
    assert_eq!(evidence.audit_event_ids.len(), 2);
    assert!(
        evidence
            .audit_event_ids
            .iter()
            .any(|id| id.starts_with("audit_github_mock_attempt_"))
    );
}

#[test]
fn replay_carries_final_rate_limit_and_response_metadata() {
    let scenario = build_scenario(
        "GITHUB_MOCK_SUCCESS",
        vec![
            response(0, 403, Some("GITHUB_RATE_LIMITED"), None),
            response(1, 200, Some("GITHUB_MOCK_SUCCESS"), None),
        ],
    );
    let evidence = replay_mock_http(&scenario).expect("replay");
    assert_eq!(evidence.rate_limit_remaining, Some(4899));
    assert_eq!(
        evidence.source_commit_sha.as_deref(),
        Some("0123456789abcdef0123456789abcdef01234567")
    );
    assert_eq!(evidence.response_hashes.len(), 2);
    assert_eq!(evidence.response_hashes[0], format!("sha256:{:064x}", 1));
}
