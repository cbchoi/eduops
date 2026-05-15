use eduops_git::github::{
    AssembleCloneReadonlyDryRunPlanInput, CloneReadonlyActorRole, CloneReadonlyAllowlistEntry,
    CloneReadonlyApproverRole, CloneReadonlyCredentialStatus, CloneReadonlyCredentialStatusKind,
    CloneReadonlyDryRunPlan, CloneReadonlyDryRunPlanRequest, CloneReadonlyError,
    CloneReadonlyGateApproval, CloneReadonlyRequestedByRole, CloneReadonlyScopeClass,
    GitHubAdapterMode, GitHubOperation, PrivacyNamingCandidate, PrivacyNamingScope,
    assemble_clone_readonly_dry_run_plan, evaluate_clone_readonly_allowlist,
    evaluate_clone_readonly_approval, evaluate_clone_readonly_credential_status,
};

fn valid_input() -> AssembleCloneReadonlyDryRunPlanInput {
    AssembleCloneReadonlyDryRunPlanInput {
        request: CloneReadonlyDryRunPlanRequest {
            plan_request_id: "plan-req-001".to_string(),
            requested_mode: GitHubAdapterMode::CloneReadonly,
            requested_operation: GitHubOperation::Clone,
            requested_source_repo_url_hash: "fnv1a64:1111111111111111".to_string(),
            requested_ref: "main".to_string(),
            target_local_path_template: "courses/cs101/assignments/hw01".to_string(),
            idempotency_key: "idem-001".to_string(),
            actor_role: CloneReadonlyActorRole::Instructor,
            privacy_naming_candidates: vec![PrivacyNamingCandidate {
                candidate: "cs101-hw01-source".to_string(),
                scope: PrivacyNamingScope::Repository,
            }],
        },
        allowlist: vec![CloneReadonlyAllowlistEntry {
            allowlist_entry_id: "allow-001".to_string(),
            source_repo_url_hash: "fnv1a64:1111111111111111".to_string(),
            allowed_refs: vec!["main".to_string(), "release/*".to_string()],
            scope_owner: "course:cs101".to_string(),
            scope_label: "cs101-hw01".to_string(),
            expires_at_utc: "2027-01-01T00:00:00Z".to_string(),
            requested_by_role: CloneReadonlyRequestedByRole::CourseAdmin,
            audit_event_id: "audit_clone_readonly_allowlist_allow-001".to_string(),
        }],
        approval: CloneReadonlyGateApproval {
            approval_ref: "approval-001".to_string(),
            approver_role: CloneReadonlyApproverRole::CourseAdmin,
            approved_source_repo_url_hash: "fnv1a64:1111111111111111".to_string(),
            approved_operation: GitHubOperation::Clone,
            approved_at_utc: "2026-05-15T00:00:00Z".to_string(),
            expires_at_utc: "2026-08-15T00:00:00Z".to_string(),
            idempotency_key: "idem-001".to_string(),
            audit_event_id: "audit_clone_readonly_approval_approval-001".to_string(),
        },
        credential_status: CloneReadonlyCredentialStatus {
            credential_ref_id: Some("cred-ref-001".to_string()),
            credential_fingerprint_hint: Some("fp:abcd".to_string()),
            scope_class: CloneReadonlyScopeClass::ClonePrivate,
            status: CloneReadonlyCredentialStatusKind::Present,
            status_observed_at_utc: "2026-05-15T00:00:00Z".to_string(),
        },
        clone_readonly_gate_approved: true,
        observed_at_utc: "2026-05-15T00:00:00Z".to_string(),
        privacy_naming_denylist: vec!["roster-1234".to_string()],
        expected_commit_sha: Some("0000000000000000000000000000000000000000".to_string()),
    }
}

#[test]
fn happy_path_assembles_dry_run_plan_with_hardcoded_non_mutation_literals() {
    let input = valid_input();
    let plan: CloneReadonlyDryRunPlan = assemble_clone_readonly_dry_run_plan(&input).unwrap();

    assert_eq!(plan.plan_request_id, "plan-req-001");
    assert_eq!(plan.adapter_mode, GitHubAdapterMode::CloneReadonly);
    assert_eq!(plan.operation_class, "clone-only");
    assert_eq!(plan.source_repo_url_hash, "fnv1a64:1111111111111111");
    assert_eq!(plan.planned_ref, "main");
    assert_eq!(plan.allowlist_entry_id, "allow-001");
    assert_eq!(plan.approval_ref, "approval-001");
    assert_eq!(plan.approver_role, CloneReadonlyApproverRole::CourseAdmin);
    assert_eq!(plan.idempotency_key, "idem-001");

    // Hardcoded non-mutation literals.
    assert!(!plan.external_call_made);
    assert!(!plan.external_side_effect_made);
    assert!(!plan.github_mutation_made);
    assert!(!plan.live_external_action);
    assert!(!plan.clone_readonly_executed);
    assert!(plan.no_raw_secret_observed);

    // Privacy decisions recorded.
    assert_eq!(plan.privacy_decisions.len(), 1);
    assert!(!plan.privacy_decisions[0].sanitized_name.is_empty());

    // Canonical JSON and sha256 produced.
    assert!(!plan.canonical_json.is_empty());
    assert!(!plan.plan_sha256.is_empty());
    assert_eq!(plan.plan_sha256.len(), 64);

    // Canonical JSON contains all hardcoded literal flag pairs.
    assert!(plan.canonical_json.contains("\"external_call_made\":false"));
    assert!(
        plan.canonical_json
            .contains("\"external_side_effect_made\":false")
    );
    assert!(
        plan.canonical_json
            .contains("\"github_mutation_made\":false")
    );
    assert!(
        plan.canonical_json
            .contains("\"live_external_action\":false")
    );
    assert!(
        plan.canonical_json
            .contains("\"clone_readonly_executed\":false")
    );
    assert!(
        plan.canonical_json
            .contains("\"no_raw_secret_observed\":true")
    );
    assert!(
        plan.canonical_json
            .contains("\"operation_class\":\"clone-only\"")
    );
}

#[test]
fn requested_mode_non_clone_readonly_is_defensively_rejected() {
    let mut input = valid_input();
    input.request.requested_mode = GitHubAdapterMode::MockHttp;
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_LIVE_ACTION_BLOCKED");
}

#[test]
fn gate_not_approved_is_rejected_with_live_action_blocked() {
    let mut input = valid_input();
    input.clone_readonly_gate_approved = false;
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_LIVE_ACTION_BLOCKED");
}

#[test]
fn requested_operation_non_clone_is_rejected_with_non_clone_operation_blocked() {
    let mut input = valid_input();
    input.request.requested_operation = GitHubOperation::Push;
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
}

#[test]
fn unknown_source_repo_url_hash_is_rejected_with_allowlist_denied() {
    let mut input = valid_input();
    input.request.requested_source_repo_url_hash = "fnv1a64:deadbeefdeadbeef".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_CLONE_READONLY_ALLOWLIST_DENIED");
}

#[test]
fn expired_allowlist_entry_is_rejected_with_allowlist_denied() {
    let mut input = valid_input();
    input.allowlist[0].expires_at_utc = "2025-01-01T00:00:00Z".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_CLONE_READONLY_ALLOWLIST_DENIED");
}

#[test]
fn requested_ref_outside_allowed_refs_is_rejected_with_ref_denied() {
    let mut input = valid_input();
    input.request.requested_ref = "feature/secret-branch".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_CLONE_READONLY_REF_DENIED");
}

#[test]
fn empty_allowed_refs_treats_any_ref_as_allowed() {
    let mut input = valid_input();
    input.allowlist[0].allowed_refs = vec![];
    input.request.requested_ref = "feature/any-branch".to_string();
    let plan = assemble_clone_readonly_dry_run_plan(&input).unwrap();
    assert_eq!(plan.planned_ref, "feature/any-branch");
}

#[test]
fn glob_ref_pattern_with_trailing_star_matches_prefix() {
    let mut input = valid_input();
    input.request.requested_ref = "release/v1".to_string();
    let plan = assemble_clone_readonly_dry_run_plan(&input).unwrap();
    assert_eq!(plan.planned_ref, "release/v1");
}

#[test]
fn approval_idempotency_key_mismatch_is_rejected_with_approval_denied() {
    let mut input = valid_input();
    input.approval.idempotency_key = "idem-other".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_CLONE_READONLY_APPROVAL_DENIED");
}

#[test]
fn approval_source_hash_mismatch_is_rejected_with_approval_denied() {
    let mut input = valid_input();
    input.approval.approved_source_repo_url_hash = "fnv1a64:beefbeefbeefbeef".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_CLONE_READONLY_APPROVAL_DENIED");
}

#[test]
fn approval_with_non_clone_operation_is_rejected_with_non_clone_operation_blocked() {
    let mut input = valid_input();
    input.approval.approved_operation = GitHubOperation::Push;
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_NON_CLONE_OPERATION_BLOCKED");
}

#[test]
fn approval_empty_ref_is_rejected_with_approval_denied() {
    let mut input = valid_input();
    input.approval.approval_ref = String::new();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_CLONE_READONLY_APPROVAL_DENIED");
}

#[test]
fn approval_observed_after_expiry_is_rejected_with_approval_denied() {
    let mut input = valid_input();
    input.observed_at_utc = "2026-09-01T00:00:00Z".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_CLONE_READONLY_APPROVAL_DENIED");
}

#[test]
fn credential_missing_under_clone_private_is_rejected_with_auth_required() {
    let mut input = valid_input();
    input.credential_status.status = CloneReadonlyCredentialStatusKind::Missing;
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_AUTH_REQUIRED");
}

#[test]
fn credential_revoked_under_clone_private_is_rejected_with_auth_required() {
    let mut input = valid_input();
    input.credential_status.status = CloneReadonlyCredentialStatusKind::Revoked;
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_AUTH_REQUIRED");
}

#[test]
fn credential_missing_under_clone_public_is_allowed() {
    let mut input = valid_input();
    input.credential_status.credential_ref_id = None;
    input.credential_status.credential_fingerprint_hint = None;
    input.credential_status.scope_class = CloneReadonlyScopeClass::ClonePublic;
    input.credential_status.status = CloneReadonlyCredentialStatusKind::Missing;
    let plan = assemble_clone_readonly_dry_run_plan(&input).unwrap();
    assert_eq!(
        plan.credential_scope_class,
        CloneReadonlyScopeClass::ClonePublic
    );
    assert_eq!(plan.credential_ref_id, None);
}

#[test]
fn canonical_json_is_deterministic_across_repeated_calls() {
    let input = valid_input();
    let p1 = assemble_clone_readonly_dry_run_plan(&input).unwrap();
    let p2 = assemble_clone_readonly_dry_run_plan(&input).unwrap();
    assert_eq!(p1.canonical_json, p2.canonical_json);
    assert_eq!(p1.plan_sha256, p2.plan_sha256);
}

#[test]
fn canonical_json_excludes_canonical_json_and_plan_sha256_fields() {
    let input = valid_input();
    let plan = assemble_clone_readonly_dry_run_plan(&input).unwrap();
    assert!(!plan.canonical_json.contains("\"canonical_json\""));
    assert!(!plan.canonical_json.contains("\"plan_sha256\""));
}

#[test]
fn plan_sha256_changes_when_a_canonical_field_changes() {
    let input = valid_input();
    let p1 = assemble_clone_readonly_dry_run_plan(&input).unwrap();

    let mut input2 = valid_input();
    input2.request.idempotency_key = "idem-other".to_string();
    input2.approval.idempotency_key = "idem-other".to_string();
    let p2 = assemble_clone_readonly_dry_run_plan(&input2).unwrap();

    assert_ne!(p1.plan_sha256, p2.plan_sha256);
    assert_ne!(p1.canonical_json, p2.canonical_json);
}

#[test]
fn audit_event_ids_are_deterministic_and_redacted() {
    let input = valid_input();
    let plan = assemble_clone_readonly_dry_run_plan(&input).unwrap();
    assert!(
        plan.audit_event_ids
            .iter()
            .any(|id| id == "audit_clone_readonly_plan_plan-req-001"),
    );
    assert!(
        plan.audit_event_ids
            .iter()
            .any(|id| id == "audit_clone_readonly_allowlist_allow-001"),
    );
    assert!(
        plan.audit_event_ids
            .iter()
            .any(|id| id == "audit_clone_readonly_approval_approval-001"),
    );
}

#[test]
fn evaluate_allowlist_returns_matching_entry() {
    let input = valid_input();
    let entry =
        evaluate_clone_readonly_allowlist(&input.request, &input.allowlist, &input.observed_at_utc)
            .unwrap();
    assert_eq!(entry.allowlist_entry_id, "allow-001");
}

#[test]
fn evaluate_approval_accepts_matching_approval() {
    let input = valid_input();
    let entry =
        evaluate_clone_readonly_allowlist(&input.request, &input.allowlist, &input.observed_at_utc)
            .unwrap();
    evaluate_clone_readonly_approval(
        &input.request,
        entry,
        &input.approval,
        &input.observed_at_utc,
    )
    .unwrap();
}

#[test]
fn evaluate_credential_status_rejects_revoked_private_credential() {
    let mut status = valid_input().credential_status;
    status.status = CloneReadonlyCredentialStatusKind::Revoked;
    let err = evaluate_clone_readonly_credential_status(&status).unwrap_err();
    assert_eq!(err.code(), "GITHUB_AUTH_REQUIRED");
}

#[test]
fn credential_ref_id_with_scope_class_none_is_rejected() {
    let mut input = valid_input();
    input.credential_status.scope_class = CloneReadonlyScopeClass::None;
    // credential_ref_id remains Some, which violates §4.3 invariant.
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_AUTH_REQUIRED");
}

#[test]
fn error_type_exposes_code_and_message() {
    let err = CloneReadonlyError::new("GITHUB_LIVE_ACTION_BLOCKED", "reason text");
    assert_eq!(err.code(), "GITHUB_LIVE_ACTION_BLOCKED");
    assert_eq!(err.message(), "reason text");
}
