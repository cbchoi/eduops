use eduops_git::github::{
    GitHubAdapterMode, GitHubModeDecision, GitHubOperation, evaluate_mode_gate,
};

#[test]
fn clone_op_in_fake_local_or_mock_http_returns_allowed_without_external_call() {
    for mode in [GitHubAdapterMode::FakeLocal, GitHubAdapterMode::MockHttp] {
        let decision = evaluate_mode_gate(mode, GitHubOperation::Clone, false);
        match decision {
            GitHubModeDecision::Allowed {
                external_call_made,
                external_side_effect_made,
                github_mutation_made,
                ..
            } => {
                assert!(!external_call_made);
                assert!(!external_side_effect_made);
                assert!(!github_mutation_made);
            }
            other => panic!("clone op in {mode:?} must be allowed; got {other:?}"),
        }
    }
}

#[test]
fn clone_readonly_requires_gate_approval_before_allowed() {
    let blocked = evaluate_mode_gate(
        GitHubAdapterMode::CloneReadonly,
        GitHubOperation::Clone,
        false,
    );
    assert_eq!(
        blocked,
        GitHubModeDecision::Blocked {
            code: "GITHUB_LIVE_ACTION_BLOCKED".to_string(),
            audit_event_id: "audit_github_mode_blocked_live_action_clone-readonly".to_string(),
        }
    );

    let allowed = evaluate_mode_gate(
        GitHubAdapterMode::CloneReadonly,
        GitHubOperation::Clone,
        true,
    );
    assert!(matches!(allowed, GitHubModeDecision::Allowed { .. }));
}

#[test]
fn non_clone_operations_blocked_in_every_mode() {
    let non_clone_ops = [
        (GitHubOperation::Push, "push"),
        (GitHubOperation::CreateRepository, "create-repo"),
        (GitHubOperation::DeleteRepository, "delete-repo"),
    ];
    for mode in [
        GitHubAdapterMode::FakeLocal,
        GitHubAdapterMode::MockHttp,
        GitHubAdapterMode::CloneReadonly,
    ] {
        for (op, _name) in non_clone_ops {
            let decision = evaluate_mode_gate(mode, op, true);
            assert!(
                matches!(
                    decision,
                    GitHubModeDecision::Blocked { ref code, .. }
                        if code == "GITHUB_NON_CLONE_OPERATION_BLOCKED"
                ),
                "op {op:?} in mode {mode:?} must be blocked with GITHUB_NON_CLONE_OPERATION_BLOCKED, got {decision:?}"
            );
        }
    }
}

#[test]
fn mode_decision_audit_event_id_encodes_mode_and_operation() {
    let decision = evaluate_mode_gate(GitHubAdapterMode::FakeLocal, GitHubOperation::Push, false);
    if let GitHubModeDecision::Blocked { audit_event_id, .. } = decision {
        assert!(audit_event_id.starts_with("audit_github_mode_blocked_non_clone_"));
        assert!(audit_event_id.contains("fake-local"));
        assert!(audit_event_id.contains("push"));
    } else {
        panic!("expected blocked decision");
    }
}

#[test]
fn mode_token_renders_kebab_case_for_each_mode() {
    assert_eq!(GitHubAdapterMode::FakeLocal.token(), "fake-local");
    assert_eq!(GitHubAdapterMode::MockHttp.token(), "mock-http");
    assert_eq!(GitHubAdapterMode::CloneReadonly.token(), "clone-readonly");
}

#[test]
fn legacy_mode_gate_allows_remains_clone_only() {
    // Backwards compatibility with the M0 baseline check
    assert!(eduops_git::github::mode_gate_allows(GitHubOperation::Clone));
    assert!(!eduops_git::github::mode_gate_allows(GitHubOperation::Push));
}
