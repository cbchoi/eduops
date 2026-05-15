use eduops_git::github::{
    PrivacyNamingDecision, PrivacyNamingRequest, PrivacyNamingScope, evaluate_privacy_naming,
};

fn req(candidate: &str, denylist: &[&str], scope: PrivacyNamingScope) -> PrivacyNamingRequest {
    PrivacyNamingRequest {
        candidate: candidate.to_string(),
        denylist: denylist.iter().map(|s| (*s).to_string()).collect(),
        scope,
    }
}

#[test]
fn accept_pseudonymous_repository_name() {
    let decision = evaluate_privacy_naming(&req(
        "course-2026spring-asg01-stu-0001",
        &[],
        PrivacyNamingScope::Repository,
    ));
    match decision {
        PrivacyNamingDecision::Accept {
            sanitized_name,
            audit_event_id,
        } => {
            assert_eq!(sanitized_name, "course-2026spring-asg01-stu-0001");
            assert!(audit_event_id.starts_with("audit_github_privacy_accept_repository_"));
        }
        other => panic!("expected accept, got {other:?}"),
    }
}

#[test]
fn reject_raw_student_internal_id_from_denylist() {
    let decision = evaluate_privacy_naming(&req(
        "course-asg01-20251234",
        &["20251234"],
        PrivacyNamingScope::Repository,
    ));
    if let PrivacyNamingDecision::Block { code, reason, .. } = decision {
        assert_eq!(code, "GITHUB_PRIVACY_POLICY_VIOLATION");
        assert!(reason.contains("denylist"));
    } else {
        panic!("denylist hit must be rejected");
    }
}

#[test]
fn reject_email_like_candidate() {
    let decision = evaluate_privacy_naming(&req(
        "student.kim@university.ac.kr",
        &[],
        PrivacyNamingScope::Team,
    ));
    if let PrivacyNamingDecision::Block { code, reason, .. } = decision {
        assert_eq!(code, "GITHUB_PRIVACY_POLICY_VIOLATION");
        assert!(reason.contains("email"));
    } else {
        panic!("email-like candidate must be rejected");
    }
}

#[test]
fn reject_github_pat_shaped_string() {
    for pat in ["ghp_abcdef1234567890", "github_pat_11ABCDEFG_xyz"] {
        let decision = evaluate_privacy_naming(&req(pat, &[], PrivacyNamingScope::Branch));
        if let PrivacyNamingDecision::Block { code, .. } = decision {
            assert_eq!(code, "GITHUB_PRIVACY_POLICY_VIOLATION");
        } else {
            panic!("PAT-shaped {pat} must be rejected");
        }
    }
}

#[test]
fn reject_ssn_like_pattern() {
    let decision = evaluate_privacy_naming(&req(
        "branch-123-45-6789-result",
        &[],
        PrivacyNamingScope::Branch,
    ));
    if let PrivacyNamingDecision::Block { code, .. } = decision {
        assert_eq!(code, "GITHUB_PRIVACY_POLICY_VIOLATION");
    } else {
        panic!("SSN-like pattern must be rejected");
    }
}

#[test]
fn reject_long_consecutive_digit_run_as_potential_institutional_id() {
    let decision = evaluate_privacy_naming(&req("ref-987654321", &[], PrivacyNamingScope::Ref));
    if let PrivacyNamingDecision::Block { code, .. } = decision {
        assert_eq!(code, "GITHUB_PRIVACY_POLICY_VIOLATION");
    } else {
        panic!("long digit run must be rejected as potential institutional id");
    }
}

#[test]
fn reject_empty_candidate() {
    let decision = evaluate_privacy_naming(&req("", &[], PrivacyNamingScope::Repository));
    if let PrivacyNamingDecision::Block { code, reason, .. } = decision {
        assert_eq!(code, "GITHUB_PRIVACY_POLICY_VIOLATION");
        assert!(reason.contains("empty"));
    } else {
        panic!("empty candidate must be rejected");
    }
}

#[test]
fn audit_event_id_encodes_scope_for_each_decision() {
    for scope in [
        PrivacyNamingScope::Repository,
        PrivacyNamingScope::Branch,
        PrivacyNamingScope::Team,
        PrivacyNamingScope::Ref,
    ] {
        let decision = evaluate_privacy_naming(&req("ok-name", &[], scope));
        if let PrivacyNamingDecision::Accept { audit_event_id, .. } = decision {
            assert!(audit_event_id.contains(scope.token()));
        } else {
            panic!("expected accept for benign name in scope {scope:?}");
        }
    }
}

#[test]
fn reject_reports_redacted_reason_without_echoing_raw_value() {
    let decision = evaluate_privacy_naming(&req(
        "secret-ghp_abcdef1234567890-tail",
        &[],
        PrivacyNamingScope::Repository,
    ));
    if let PrivacyNamingDecision::Block { reason, .. } = decision {
        assert!(
            !reason.contains("ghp_abcdef1234567890"),
            "block reason must not echo the raw credential-shaped substring; got {reason}"
        );
    } else {
        panic!("expected block");
    }
}
