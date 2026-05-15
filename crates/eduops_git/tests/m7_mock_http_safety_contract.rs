use eduops_git::github::{
    GitHubAdapterMode, GitHubMockReplayEvidence, GitHubMockResponseDraft, GitHubMockScenario,
    GitHubMockScenarioDraft, GitHubRetryPolicyDraft, PrivacyNamingRequest, PrivacyNamingScope,
    enforce_clone_readonly_gate, enforce_privacy_naming_safety, replay_mock_http,
    scan_evidence_for_raw_secrets,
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
        terminal_error_classes: vec!["GITHUB_MOCK_SUCCESS".to_string()],
        retriable_error_classes: vec!["GITHUB_OUTAGE_OR_TIMEOUT".to_string()],
    }
}

fn ok_response() -> GitHubMockResponseDraft {
    GitHubMockResponseDraft {
        step_index: 0,
        request_method: "GET".to_string(),
        endpoint_class: "repo_metadata".to_string(),
        http_status: 200,
        github_error_code: Some("GITHUB_MOCK_SUCCESS".to_string()),
        response_body_hash: format!("sha256:{:064x}", 1),
        rate_limit_remaining: Some(4900),
        retry_after_ms: None,
        source_commit_sha: Some("0123456789abcdef0123456789abcdef01234567".to_string()),
        redacted_body_preview: Some("repo metadata fixture".to_string()),
    }
}

fn ok_scenario() -> GitHubMockScenario {
    GitHubMockScenario::from_draft(GitHubMockScenarioDraft {
        scenario_id: "mock-fixture-safety-001".to_string(),
        adapter_mode: "mock-http".to_string(),
        operation: "plan_clone".to_string(),
        request_id: "req-mock-safety-000001".to_string(),
        source_repo_url_hash: "fnv1a64:0123456789abcdef".to_string(),
        source_ref: Some("refs/heads/main".to_string()),
        credential_ref_id: Some("cred-ref-mock-001".to_string()),
        credential_fingerprint_hint: Some("fpr-mock-1".to_string()),
        responses: vec![ok_response()],
        retry_policy: retry_policy(),
        expected_terminal_classification: "GITHUB_MOCK_SUCCESS".to_string(),
        external_call_made: false,
        github_mutation_made: false,
        live_external_action: false,
    })
    .expect("scenario constructs")
}

#[test]
fn enforce_clone_readonly_gate_blocks_when_clone_readonly_requested_without_approval() {
    let err = enforce_clone_readonly_gate(GitHubAdapterMode::CloneReadonly, false)
        .expect_err("clone-readonly without approval must be blocked");
    assert_eq!(err.code(), "GITHUB_LIVE_ACTION_BLOCKED");
}

#[test]
fn enforce_clone_readonly_gate_allows_clone_readonly_when_approved() {
    enforce_clone_readonly_gate(GitHubAdapterMode::CloneReadonly, true)
        .expect("approved clone-readonly is allowed under safety guard");
}

#[test]
fn enforce_clone_readonly_gate_allows_other_modes_unconditionally() {
    enforce_clone_readonly_gate(GitHubAdapterMode::FakeLocal, false).expect("fake-local allowed");
    enforce_clone_readonly_gate(GitHubAdapterMode::MockHttp, false).expect("mock-http allowed");
}

#[test]
fn enforce_privacy_naming_safety_blocks_pii_candidate() {
    let err = enforce_privacy_naming_safety(&PrivacyNamingRequest {
        candidate: "student-12345678".to_string(),
        denylist: vec![],
        scope: PrivacyNamingScope::Repository,
    })
    .expect_err("digit-run candidate must be blocked");
    assert_eq!(err.code(), "GITHUB_PRIVACY_POLICY_VIOLATION");
}

#[test]
fn enforce_privacy_naming_safety_blocks_email_like_candidate() {
    let err = enforce_privacy_naming_safety(&PrivacyNamingRequest {
        candidate: "alice@example.com".to_string(),
        denylist: vec![],
        scope: PrivacyNamingScope::Branch,
    })
    .expect_err("email-like candidate must be blocked");
    assert_eq!(err.code(), "GITHUB_PRIVACY_POLICY_VIOLATION");
}

#[test]
fn enforce_privacy_naming_safety_accepts_pseudonymous_candidate() {
    enforce_privacy_naming_safety(&PrivacyNamingRequest {
        candidate: "course-spring-asg-alpha".to_string(),
        denylist: vec![],
        scope: PrivacyNamingScope::Repository,
    })
    .expect("pseudonymous candidate accepted");
}

#[test]
fn scan_evidence_for_raw_secrets_accepts_clean_evidence() {
    let evidence: GitHubMockReplayEvidence = replay_mock_http(&ok_scenario()).expect("replay");
    scan_evidence_for_raw_secrets(&evidence, &[]).expect("clean evidence accepted");
}

#[test]
fn scan_evidence_for_raw_secrets_rejects_pat_prefix_in_canonical_json() {
    let mut evidence: GitHubMockReplayEvidence = replay_mock_http(&ok_scenario()).expect("replay");
    evidence.canonical_json.push_str("ghp_secret_token_xyz");
    let err = scan_evidence_for_raw_secrets(&evidence, &[])
        .expect_err("PAT prefix in canonical_json must be rejected");
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn scan_evidence_for_raw_secrets_rejects_denylist_match_in_audit_id() {
    let mut evidence: GitHubMockReplayEvidence = replay_mock_http(&ok_scenario()).expect("replay");
    evidence
        .audit_event_ids
        .push("audit_with_rotated-secret-001".to_string());
    let err = scan_evidence_for_raw_secrets(&evidence, &["rotated-secret-001".to_string()])
        .expect_err("denylist match in audit must be rejected");
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn scan_evidence_for_raw_secrets_rejects_url_credential_in_response_hash() {
    let mut evidence: GitHubMockReplayEvidence = replay_mock_http(&ok_scenario()).expect("replay");
    evidence
        .response_hashes
        .push("https://x:secrettoken@example.com/path".to_string());
    let err = scan_evidence_for_raw_secrets(&evidence, &[])
        .expect_err("URL credential in response_hashes must be rejected");
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn replay_already_rejects_write_method_at_construction() {
    // T1 rejection path: construction fails before any replay can begin.
    let draft = GitHubMockScenarioDraft {
        scenario_id: "mock-write-method-001".to_string(),
        adapter_mode: "mock-http".to_string(),
        operation: "plan_clone".to_string(),
        request_id: "req-write-001".to_string(),
        source_repo_url_hash: "fnv1a64:0123456789abcdef".to_string(),
        source_ref: None,
        credential_ref_id: None,
        credential_fingerprint_hint: None,
        responses: vec![GitHubMockResponseDraft {
            request_method: "POST".to_string(),
            ..ok_response()
        }],
        retry_policy: retry_policy(),
        expected_terminal_classification: "GITHUB_MOCK_SUCCESS".to_string(),
        external_call_made: false,
        github_mutation_made: false,
        live_external_action: false,
    };
    let err = GitHubMockScenario::from_draft(draft)
        .expect_err("write method must be rejected before replay");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
}

#[test]
fn replay_already_rejects_raw_secret_in_scenario_at_construction() {
    let draft = GitHubMockScenarioDraft {
        scenario_id: "mock-raw-secret-001".to_string(),
        adapter_mode: "mock-http".to_string(),
        operation: "plan_clone".to_string(),
        request_id: "req-secret-001".to_string(),
        source_repo_url_hash: "fnv1a64:0123456789abcdef".to_string(),
        source_ref: Some("ghp_abcdef1234567890".to_string()),
        credential_ref_id: None,
        credential_fingerprint_hint: None,
        responses: vec![ok_response()],
        retry_policy: retry_policy(),
        expected_terminal_classification: "GITHUB_MOCK_SUCCESS".to_string(),
        external_call_made: false,
        github_mutation_made: false,
        live_external_action: false,
    };
    let err = GitHubMockScenario::from_draft(draft)
        .expect_err("raw credential in source_ref must be rejected at construction");
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}
