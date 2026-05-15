#![forbid(unsafe_code)]

pub mod clone_evidence;
pub mod mock_http;
pub mod mode_gate;
pub mod privacy;

pub use clone_evidence::{
    AssembleCloneEvidenceRequest, GitHubCloneEvidence, GitHubCredentialLeakage,
    assemble_clone_evidence, scan_for_raw_credentials,
};
pub use mock_http::{
    GitHubMockEndpointClass, GitHubMockOperation, GitHubMockRequestMethod, GitHubMockResponse,
    GitHubMockResponseDraft, GitHubMockScenario, GitHubMockScenarioDraft,
    GitHubMockTerminalClassification, GitHubRetryPolicy, GitHubRetryPolicyDraft,
    GitHubRetryPolicyJitter, MockFixtureError,
};
pub use mode_gate::{
    GitHubAdapterMode, GitHubModeDecision, GitHubOperation, evaluate_mode_gate, mode_gate_allows,
};
pub use privacy::{
    PrivacyNamingDecision, PrivacyNamingRequest, PrivacyNamingScope, evaluate_privacy_naming,
};
