#![forbid(unsafe_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitHubOperation {
    Clone,
    Push,
    CreateRepository,
    DeleteRepository,
}

#[must_use]
pub fn mode_gate_allows(operation: GitHubOperation) -> bool {
    matches!(operation, GitHubOperation::Clone)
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
