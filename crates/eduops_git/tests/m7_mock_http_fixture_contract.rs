use eduops_git::github::{
    GitHubAdapterMode, GitHubMockEndpointClass, GitHubMockOperation, GitHubMockRequestMethod,
    GitHubMockResponse, GitHubMockResponseDraft, GitHubMockScenario, GitHubMockScenarioDraft,
    GitHubMockTerminalClassification, GitHubRetryPolicy, GitHubRetryPolicyDraft,
    GitHubRetryPolicyJitter, MockFixtureError,
};

fn sample_retry_policy_draft() -> GitHubRetryPolicyDraft {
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
        ],
        retriable_error_classes: vec![
            "GITHUB_RATE_LIMITED".to_string(),
            "GITHUB_OUTAGE_OR_TIMEOUT".to_string(),
        ],
    }
}

fn sample_response_draft(step: u32) -> GitHubMockResponseDraft {
    GitHubMockResponseDraft {
        step_index: step,
        request_method: "GET".to_string(),
        endpoint_class: "repo_metadata".to_string(),
        http_status: 200,
        github_error_code: None,
        response_body_hash: format!("sha256:{:064x}", step + 1),
        rate_limit_remaining: Some(4900),
        retry_after_ms: None,
        source_commit_sha: Some("0123456789abcdef0123456789abcdef01234567".to_string()),
        redacted_body_preview: Some("repo metadata fixture".to_string()),
    }
}

fn sample_scenario_draft() -> GitHubMockScenarioDraft {
    GitHubMockScenarioDraft {
        scenario_id: "mock-fixture-success-001".to_string(),
        adapter_mode: "mock-http".to_string(),
        operation: "plan_clone".to_string(),
        request_id: "req-mock-000001".to_string(),
        source_repo_url_hash: "fnv1a64:0123456789abcdef".to_string(),
        source_ref: Some("refs/heads/main".to_string()),
        credential_ref_id: Some("cred-ref-mock-001".to_string()),
        credential_fingerprint_hint: Some("fpr-mock-1".to_string()),
        responses: vec![sample_response_draft(0)],
        retry_policy: sample_retry_policy_draft(),
        expected_terminal_classification: "GITHUB_MOCK_SUCCESS".to_string(),
        external_call_made: false,
        github_mutation_made: false,
        live_external_action: false,
    }
}

#[test]
fn scenario_constructs_with_typed_enums_when_inputs_are_valid() {
    let scenario = GitHubMockScenario::from_draft(sample_scenario_draft()).expect("construct");
    assert_eq!(scenario.adapter_mode, GitHubAdapterMode::MockHttp);
    assert_eq!(scenario.operation, GitHubMockOperation::PlanClone);
    assert_eq!(
        scenario.expected_terminal_classification,
        GitHubMockTerminalClassification::MockSuccess
    );
    assert_eq!(scenario.responses.len(), 1);
    assert_eq!(
        scenario.responses[0].request_method,
        GitHubMockRequestMethod::Get
    );
    assert_eq!(
        scenario.responses[0].endpoint_class,
        GitHubMockEndpointClass::RepoMetadata
    );
    assert!(!scenario.external_call_made);
    assert!(!scenario.github_mutation_made);
    assert!(!scenario.live_external_action);
}

#[test]
fn scenario_rejects_non_mock_http_adapter_mode() {
    let mut draft = sample_scenario_draft();
    draft.adapter_mode = "fake-local".to_string();
    let err = GitHubMockScenario::from_draft(draft).expect_err("non-mock-http rejected");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
}

#[test]
fn scenario_rejects_external_call_made_true() {
    let mut draft = sample_scenario_draft();
    draft.external_call_made = true;
    let err = GitHubMockScenario::from_draft(draft).expect_err("external call must be false");
    assert_eq!(err.code(), "GITHUB_LIVE_ACTION_BLOCKED");
}

#[test]
fn scenario_rejects_github_mutation_made_true() {
    let mut draft = sample_scenario_draft();
    draft.github_mutation_made = true;
    let err = GitHubMockScenario::from_draft(draft).expect_err("mutation must be false");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
}

#[test]
fn scenario_rejects_live_external_action_true() {
    let mut draft = sample_scenario_draft();
    draft.live_external_action = true;
    let err =
        GitHubMockScenario::from_draft(draft).expect_err("live external action must be false");
    assert_eq!(err.code(), "GITHUB_LIVE_ACTION_BLOCKED");
}

#[test]
fn scenario_rejects_unknown_operation_token() {
    let mut draft = sample_scenario_draft();
    draft.operation = "force_push".to_string();
    let err = GitHubMockScenario::from_draft(draft).expect_err("unknown op rejected");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
}

#[test]
fn scenario_rejects_unknown_terminal_classification_token() {
    let mut draft = sample_scenario_draft();
    draft.expected_terminal_classification = "GITHUB_TOTALLY_FINE".to_string();
    let err = GitHubMockScenario::from_draft(draft).expect_err("unknown classification rejected");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
}

#[test]
fn scenario_rejects_empty_required_text_fields() {
    let mut draft = sample_scenario_draft();
    draft.scenario_id = "".to_string();
    let err = GitHubMockScenario::from_draft(draft).expect_err("empty scenario_id rejected");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");

    let mut draft = sample_scenario_draft();
    draft.request_id = "".to_string();
    let err = GitHubMockScenario::from_draft(draft).expect_err("empty request_id rejected");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");

    let mut draft = sample_scenario_draft();
    draft.source_repo_url_hash = "".to_string();
    let err = GitHubMockScenario::from_draft(draft).expect_err("empty url hash rejected");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
}

#[test]
fn scenario_requires_at_least_one_response() {
    let mut draft = sample_scenario_draft();
    draft.responses.clear();
    let err = GitHubMockScenario::from_draft(draft).expect_err("empty responses rejected");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
}

#[test]
fn scenario_rejects_raw_credential_in_text_fields() {
    let mut draft = sample_scenario_draft();
    draft.credential_fingerprint_hint = Some("ghp_abcdef1234567890".to_string());
    let err = GitHubMockScenario::from_draft(draft)
        .expect_err("raw credential in fingerprint must be rejected");
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");

    let mut draft = sample_scenario_draft();
    draft.scenario_id = "https://x-access-token:secrettoken@github.com/owner/repo".to_string();
    let err =
        GitHubMockScenario::from_draft(draft).expect_err("URL credential form must be rejected");
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn response_constructs_with_typed_enums_when_inputs_are_valid() {
    let response = GitHubMockResponse::from_draft(sample_response_draft(0)).expect("construct");
    assert_eq!(response.step_index, 0);
    assert_eq!(response.request_method, GitHubMockRequestMethod::Get);
    assert_eq!(
        response.endpoint_class,
        GitHubMockEndpointClass::RepoMetadata
    );
    assert_eq!(response.http_status, 200);
}

#[test]
fn response_rejects_write_method() {
    for write_method in ["POST", "PUT", "PATCH", "DELETE"] {
        let mut draft = sample_response_draft(0);
        draft.request_method = write_method.to_string();
        let err = GitHubMockResponse::from_draft(draft)
            .expect_err("write method must be rejected before replay");
        assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
    }
}

#[test]
fn response_rejects_unknown_endpoint_class() {
    let mut draft = sample_response_draft(0);
    draft.endpoint_class = "admin_console".to_string();
    let err = GitHubMockResponse::from_draft(draft).expect_err("unknown endpoint rejected");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
}

#[test]
fn response_rejects_negative_or_invalid_status() {
    let mut draft = sample_response_draft(0);
    draft.http_status = 0;
    let err = GitHubMockResponse::from_draft(draft).expect_err("zero status rejected");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");

    let mut draft = sample_response_draft(0);
    draft.http_status = 700;
    let err = GitHubMockResponse::from_draft(draft).expect_err("status >= 600 rejected");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
}

#[test]
fn response_rejects_raw_credential_in_redacted_preview() {
    let mut draft = sample_response_draft(0);
    draft.redacted_body_preview = Some("body preview includes ghp_secrettoken123456".to_string());
    let err = GitHubMockResponse::from_draft(draft)
        .expect_err("raw credential in redacted body preview must be rejected");
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn retry_policy_constructs_when_inputs_are_valid() {
    let policy = GitHubRetryPolicy::from_draft(sample_retry_policy_draft()).expect("construct");
    assert_eq!(policy.policy_id, "mock-http-bounded-v1");
    assert_eq!(policy.max_attempts, 3);
    assert_eq!(policy.base_delay_ms, 100);
    assert_eq!(policy.multiplier_numerator, 2);
    assert_eq!(policy.multiplier_denominator, 1);
    assert_eq!(policy.max_delay_ms, 800);
    assert_eq!(policy.jitter, GitHubRetryPolicyJitter::None);
    assert!(
        policy
            .terminal_error_classes
            .contains(&"GITHUB_AUTH_REQUIRED".to_string())
    );
    assert!(
        policy
            .retriable_error_classes
            .contains(&"GITHUB_RATE_LIMITED".to_string())
    );
}

#[test]
fn retry_policy_rejects_max_attempts_out_of_range() {
    let mut draft = sample_retry_policy_draft();
    draft.max_attempts = 0;
    let err = GitHubRetryPolicy::from_draft(draft).expect_err("zero max_attempts rejected");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");

    let mut draft = sample_retry_policy_draft();
    draft.max_attempts = 6;
    let err = GitHubRetryPolicy::from_draft(draft).expect_err("max_attempts > 5 rejected");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
}

#[test]
fn retry_policy_rejects_zero_multiplier_denominator() {
    let mut draft = sample_retry_policy_draft();
    draft.multiplier_denominator = 0;
    let err = GitHubRetryPolicy::from_draft(draft).expect_err("zero denom rejected");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
}

#[test]
fn retry_policy_rejects_non_none_jitter_under_fixture_replay() {
    let mut draft = sample_retry_policy_draft();
    draft.jitter = "uniform".to_string();
    let err = GitHubRetryPolicy::from_draft(draft)
        .expect_err("non-none jitter rejected under fixture-only replay");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
}

#[test]
fn enum_tokens_round_trip() {
    assert_eq!(GitHubAdapterMode::MockHttp.token(), "mock-http");
    assert_eq!(GitHubMockOperation::PlanClone.token(), "plan_clone");
    assert_eq!(
        GitHubMockOperation::ValidateCloneConfiguration.token(),
        "validate_clone_configuration"
    );
    assert_eq!(
        GitHubMockOperation::CloneRepositoryReadOnly.token(),
        "clone_repository_read_only"
    );
    assert_eq!(
        GitHubMockOperation::QueryCloneEvidence.token(),
        "query_clone_evidence"
    );
    assert_eq!(GitHubMockRequestMethod::Get.token(), "GET");
    assert_eq!(GitHubMockRequestMethod::Head.token(), "HEAD");
    assert_eq!(
        GitHubMockRequestMethod::LocalFixture.token(),
        "LOCAL_FIXTURE"
    );
    assert_eq!(
        GitHubMockEndpointClass::RepoMetadata.token(),
        "repo_metadata"
    );
    assert_eq!(GitHubMockEndpointClass::CloneRef.token(), "clone_ref");
    assert_eq!(GitHubMockEndpointClass::RateLimit.token(), "rate_limit");
    assert_eq!(
        GitHubMockEndpointClass::CredentialProbe.token(),
        "credential_probe"
    );
    assert_eq!(
        GitHubMockEndpointClass::LocalFixture.token(),
        "local_fixture"
    );
    assert_eq!(
        GitHubMockTerminalClassification::MockSuccess.token(),
        "GITHUB_MOCK_SUCCESS"
    );
    assert_eq!(
        GitHubMockTerminalClassification::AuthRequired.token(),
        "GITHUB_AUTH_REQUIRED"
    );
    assert_eq!(
        GitHubMockTerminalClassification::ScopeDenied.token(),
        "GITHUB_SCOPE_DENIED"
    );
    assert_eq!(
        GitHubMockTerminalClassification::RateLimited.token(),
        "GITHUB_RATE_LIMITED"
    );
    assert_eq!(
        GitHubMockTerminalClassification::OutageOrTimeout.token(),
        "GITHUB_OUTAGE_OR_TIMEOUT"
    );
    assert_eq!(
        GitHubMockTerminalClassification::PrivacyPolicyViolation.token(),
        "GITHUB_PRIVACY_POLICY_VIOLATION"
    );
    assert_eq!(
        GitHubMockTerminalClassification::NonCloneOperationBlocked.token(),
        "GITHUB_NON_CLONE_OPERATION_BLOCKED"
    );
    assert_eq!(
        GitHubMockTerminalClassification::LiveActionBlocked.token(),
        "GITHUB_LIVE_ACTION_BLOCKED"
    );
    assert_eq!(
        GitHubMockTerminalClassification::RawSecretRejected.token(),
        "GITHUB_RAW_SECRET_REJECTED"
    );
    assert_eq!(GitHubRetryPolicyJitter::None.token(), "none");
}

#[test]
fn fixture_error_renders_github_namespace_code() {
    let err = MockFixtureError::new("GITHUB_NON_CLONE_OPERATION_BLOCKED", "details (redacted)");
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
    assert!(err.message().contains("redacted"));
}
