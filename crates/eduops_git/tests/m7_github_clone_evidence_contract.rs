use eduops_git::github::{
    AssembleCloneEvidenceRequest, GitHubAdapterMode, GitHubCredentialLeakage,
    assemble_clone_evidence, scan_for_raw_credentials,
};

fn sample_request() -> AssembleCloneEvidenceRequest {
    AssembleCloneEvidenceRequest {
        adapter_mode: GitHubAdapterMode::FakeLocal,
        request_id: "req-20260515-000001".to_string(),
        credential_ref_id: "cred-ref-fake-001".to_string(),
        credential_fingerprint_hint: "fpr-abcd".to_string(),
        source_repo_url: "https://github.com/fixture-owner/fixture-repo".to_string(),
        source_ref: "refs/heads/main".to_string(),
        source_commit_sha: Some("0123456789abcdef0123456789abcdef01234567".to_string()),
        rate_limit_remaining: Some(4900),
        retry_count: 0,
        idempotency_key: "idem-001".to_string(),
        audit_event_ids: vec!["audit_github_clone_request_001".to_string()],
        redaction_profile: "fixture-redacted".to_string(),
    }
}

#[test]
fn assemble_clone_evidence_returns_envelope_with_hardcoded_non_mutation_literals() {
    let evidence = assemble_clone_evidence(&sample_request()).expect("assemble");
    assert_eq!(evidence.adapter_mode, GitHubAdapterMode::FakeLocal);
    assert_eq!(evidence.operation_class, "clone-only");
    assert!(!evidence.external_call_made);
    assert!(!evidence.external_side_effect_made);
    assert!(!evidence.github_mutation_made);
    assert!(evidence.no_raw_secret_observed);
    assert_eq!(evidence.credential_ref_id, "cred-ref-fake-001");
    assert_eq!(evidence.credential_fingerprint_hint, "fpr-abcd");
    assert_eq!(evidence.source_ref, "refs/heads/main");
    assert!(!evidence.source_repo_url_hash.is_empty());
    assert!(
        !evidence
            .source_repo_url_hash
            .contains("github.com/fixture-owner/fixture-repo"),
        "envelope must store a hash of the source URL, not the raw URL"
    );
}

#[test]
fn assemble_clone_evidence_rejects_raw_credential_in_input_text() {
    let mut req = sample_request();
    req.credential_fingerprint_hint = "ghp_secret_raw_token_value".to_string();
    let error = assemble_clone_evidence(&req)
        .expect_err("raw credential-shaped value in fingerprint must be rejected");
    assert!(matches!(
        error,
        GitHubCredentialLeakage::CredentialShapedValue { .. }
    ));
}

#[test]
fn scan_for_raw_credentials_blocks_pat_prefix() {
    let leakage = scan_for_raw_credentials("log line includes ghp_abcdef1234567890 oops", &[])
        .expect_err("PAT prefix must be detected");
    if let GitHubCredentialLeakage::CredentialShapedValue { reason } = leakage {
        assert!(reason.contains("PAT"));
    } else {
        panic!("expected CredentialShapedValue");
    }
}

#[test]
fn scan_for_raw_credentials_blocks_denylist_entry() {
    let leakage = scan_for_raw_credentials(
        "exporting evidence containing rotated-secret-001",
        &["rotated-secret-001".to_string()],
    )
    .expect_err("denylist entry must be detected");
    assert!(matches!(
        leakage,
        GitHubCredentialLeakage::DenylistEntryObserved { .. }
    ));
}

#[test]
fn scan_for_raw_credentials_accepts_redacted_text() {
    scan_for_raw_credentials("evidence references fpr-abcd and idem-001 only", &[])
        .expect("redacted text must pass");
}

#[test]
fn source_repo_url_hash_is_deterministic_across_calls() {
    let a = assemble_clone_evidence(&sample_request()).expect("a");
    let b = assemble_clone_evidence(&sample_request()).expect("b");
    assert_eq!(a.source_repo_url_hash, b.source_repo_url_hash);
}

#[test]
fn assemble_clone_evidence_rejects_raw_url_credential_segment() {
    let mut req = sample_request();
    req.source_repo_url =
        "https://x-access-token:ghp_abcdef1234567890@github.com/owner/repo".to_string();
    let error = assemble_clone_evidence(&req).expect_err("raw url credential must be rejected");
    assert!(matches!(
        error,
        GitHubCredentialLeakage::CredentialShapedValue { .. }
    ));
}
