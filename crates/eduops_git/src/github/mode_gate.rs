#![forbid(unsafe_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitHubOperation {
    Clone,
    Push,
    CreateRepository,
    DeleteRepository,
}

impl GitHubOperation {
    #[must_use]
    pub fn token(self) -> &'static str {
        match self {
            Self::Clone => "clone",
            Self::Push => "push",
            Self::CreateRepository => "create-repo",
            Self::DeleteRepository => "delete-repo",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitHubAdapterMode {
    FakeLocal,
    MockHttp,
    CloneReadonly,
}

impl GitHubAdapterMode {
    #[must_use]
    pub fn token(self) -> &'static str {
        match self {
            Self::FakeLocal => "fake-local",
            Self::MockHttp => "mock-http",
            Self::CloneReadonly => "clone-readonly",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitHubModeDecision {
    Allowed {
        mode: GitHubAdapterMode,
        operation: GitHubOperation,
        external_call_made: bool,
        external_side_effect_made: bool,
        github_mutation_made: bool,
        audit_event_id: String,
    },
    Blocked {
        code: String,
        audit_event_id: String,
    },
}

#[must_use]
pub fn mode_gate_allows(operation: GitHubOperation) -> bool {
    matches!(operation, GitHubOperation::Clone)
}

#[must_use]
pub fn evaluate_mode_gate(
    mode: GitHubAdapterMode,
    operation: GitHubOperation,
    clone_readonly_gate_approved: bool,
) -> GitHubModeDecision {
    if !matches!(operation, GitHubOperation::Clone) {
        return GitHubModeDecision::Blocked {
            code: "GITHUB_NON_CLONE_OPERATION_BLOCKED".to_string(),
            audit_event_id: format!(
                "audit_github_mode_blocked_non_clone_{}_{}",
                mode.token(),
                operation.token(),
            ),
        };
    }
    if matches!(mode, GitHubAdapterMode::CloneReadonly) && !clone_readonly_gate_approved {
        return GitHubModeDecision::Blocked {
            code: "GITHUB_LIVE_ACTION_BLOCKED".to_string(),
            audit_event_id: format!("audit_github_mode_blocked_live_action_{}", mode.token()),
        };
    }
    GitHubModeDecision::Allowed {
        mode,
        operation,
        external_call_made: false,
        external_side_effect_made: false,
        github_mutation_made: false,
        audit_event_id: format!(
            "audit_github_mode_allowed_{}_{}",
            mode.token(),
            operation.token(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m0_github_mode_gate_is_clone_only() {
        assert!(mode_gate_allows(GitHubOperation::Clone));
        assert!(!mode_gate_allows(GitHubOperation::Push));
        assert!(!mode_gate_allows(GitHubOperation::CreateRepository));
        assert!(!mode_gate_allows(GitHubOperation::DeleteRepository));
    }
}
