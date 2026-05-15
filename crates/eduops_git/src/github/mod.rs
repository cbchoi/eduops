#![forbid(unsafe_code)]

pub mod clone_evidence;
pub mod mode_gate;
pub mod privacy;

pub use clone_evidence::{
    AssembleCloneEvidenceRequest, GitHubCloneEvidence, GitHubCredentialLeakage,
    assemble_clone_evidence, scan_for_raw_credentials,
};
pub use mode_gate::{
    GitHubAdapterMode, GitHubModeDecision, GitHubOperation, evaluate_mode_gate, mode_gate_allows,
};
pub use privacy::{
    PrivacyNamingDecision, PrivacyNamingRequest, PrivacyNamingScope, evaluate_privacy_naming,
};
