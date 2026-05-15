use eduops_git::github::{
    AssembleCloneReadonlyDryRunPlanInput, CloneReadonlyActorRole, CloneReadonlyAllowlistEntry,
    CloneReadonlyApproverRole, CloneReadonlyCredentialStatus, CloneReadonlyCredentialStatusKind,
    CloneReadonlyDryRunPlanRequest, CloneReadonlyGateApproval, CloneReadonlyRequestedByRole,
    CloneReadonlyScopeClass, GitHubAdapterMode, GitHubOperation, PrivacyNamingCandidate,
    PrivacyNamingScope, assemble_clone_readonly_dry_run_plan,
    scan_clone_readonly_evidence_for_raw_secrets,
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
            allowed_refs: vec!["main".to_string()],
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

// Privacy-naming pre-check rejections

#[test]
fn privacy_candidate_pat_prefix_is_rejected_with_privacy_policy_violation() {
    let mut input = valid_input();
    input.request.privacy_naming_candidates[0].candidate = "ghp_TESTTESTTESTTEST".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_PRIVACY_POLICY_VIOLATION");
}

#[test]
fn privacy_candidate_email_like_is_rejected_with_privacy_policy_violation() {
    let mut input = valid_input();
    input.request.privacy_naming_candidates[0].candidate = "student@example.edu".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_PRIVACY_POLICY_VIOLATION");
}

#[test]
fn privacy_candidate_ssn_like_is_rejected_with_privacy_policy_violation() {
    let mut input = valid_input();
    input.request.privacy_naming_candidates[0].candidate = "abc-123-45-6789-end".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_PRIVACY_POLICY_VIOLATION");
}

#[test]
fn privacy_candidate_long_digit_run_is_rejected_with_privacy_policy_violation() {
    let mut input = valid_input();
    input.request.privacy_naming_candidates[0].candidate = "stu-987654-x".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_PRIVACY_POLICY_VIOLATION");
}

#[test]
fn privacy_candidate_denylist_match_is_rejected_with_privacy_policy_violation() {
    let mut input = valid_input();
    input.request.privacy_naming_candidates[0].candidate = "roster-1234-suffix".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_PRIVACY_POLICY_VIOLATION");
}

// Pre-construction raw-credential rejection on input record fields

#[test]
fn raw_pat_in_plan_request_id_is_rejected_with_raw_secret_rejected() {
    let mut input = valid_input();
    input.request.plan_request_id = "ghp_AAAAAAAAAAAAAAAA".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn url_credential_form_in_target_local_path_template_is_rejected() {
    let mut input = valid_input();
    input.request.target_local_path_template = "https://user:token@host/path".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn raw_pat_in_idempotency_key_is_rejected() {
    let mut input = valid_input();
    input.request.idempotency_key = "github_pat_AAAA".to_string();
    input.approval.idempotency_key = "github_pat_AAAA".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn raw_pat_in_allowlist_scope_owner_is_rejected() {
    let mut input = valid_input();
    input.allowlist[0].scope_owner = "course:ghp_LEAKEDTOKENXYZ".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn raw_pat_in_approval_ref_is_rejected() {
    let mut input = valid_input();
    input.approval.approval_ref = "ghp_APPROVALTOKEN".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn raw_pat_in_credential_ref_id_is_rejected() {
    let mut input = valid_input();
    input.credential_status.credential_ref_id = Some("ghp_REALTOKENNOTAREF".to_string());
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn raw_pat_in_credential_fingerprint_hint_is_rejected() {
    let mut input = valid_input();
    input.credential_status.credential_fingerprint_hint = Some("fp:ghp_THISISATOKEN".to_string());
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn raw_pat_in_expected_commit_sha_is_rejected() {
    let mut input = valid_input();
    input.expected_commit_sha = Some("ghp_FAKECOMMITSHA".to_string());
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn raw_pat_in_allowlist_audit_event_id_is_rejected() {
    let mut input = valid_input();
    input.allowlist[0].audit_event_id = "audit_ghp_LEAKEDTOKEN".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn raw_pat_in_approval_audit_event_id_is_rejected() {
    let mut input = valid_input();
    input.approval.audit_event_id = "audit_ghp_LEAKEDTOKEN".to_string();
    let err = assemble_clone_readonly_dry_run_plan(&input).unwrap_err();
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

// scan_clone_readonly_evidence_for_raw_secrets layered on a constructed plan

#[test]
fn scan_evidence_passes_clean_plan() {
    let input = valid_input();
    let plan = assemble_clone_readonly_dry_run_plan(&input).unwrap();
    scan_clone_readonly_evidence_for_raw_secrets(&plan, &[]).unwrap();
}

#[test]
fn scan_evidence_rejects_pat_prefix_in_audit_event_ids() {
    let input = valid_input();
    let mut plan = assemble_clone_readonly_dry_run_plan(&input).unwrap();
    plan.audit_event_ids
        .push("audit_ghp_INJECTEDLEAK".to_string());
    let err = scan_clone_readonly_evidence_for_raw_secrets(&plan, &[]).unwrap_err();
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn scan_evidence_rejects_url_credential_form_in_target_local_path_template() {
    let input = valid_input();
    let mut plan = assemble_clone_readonly_dry_run_plan(&input).unwrap();
    plan.target_local_path_template = "https://user:t0k3n@host/x".to_string();
    let err = scan_clone_readonly_evidence_for_raw_secrets(&plan, &[]).unwrap_err();
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn scan_evidence_rejects_denylist_match_in_canonical_json() {
    let input = valid_input();
    let mut plan = assemble_clone_readonly_dry_run_plan(&input).unwrap();
    plan.canonical_json
        .push_str(",\"injected\":\"roster-1234\"");
    let err = scan_clone_readonly_evidence_for_raw_secrets(&plan, &["roster-1234".to_string()])
        .unwrap_err();
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn scan_evidence_rejects_pat_prefix_in_credential_ref_id() {
    let input = valid_input();
    let mut plan = assemble_clone_readonly_dry_run_plan(&input).unwrap();
    plan.credential_ref_id = Some("ghp_INJECTED".to_string());
    let err = scan_clone_readonly_evidence_for_raw_secrets(&plan, &[]).unwrap_err();
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}

#[test]
fn scan_evidence_walks_privacy_decision_records() {
    let input = valid_input();
    let mut plan = assemble_clone_readonly_dry_run_plan(&input).unwrap();
    plan.privacy_decisions[0].sanitized_name = "ghp_TAMPERED".to_string();
    let err = scan_clone_readonly_evidence_for_raw_secrets(&plan, &[]).unwrap_err();
    assert_eq!(err.code(), "GITHUB_RAW_SECRET_REJECTED");
}
