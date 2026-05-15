#![forbid(unsafe_code)]

pub mod mode_gate;
pub mod privacy;

pub use mode_gate::{
    GitHubAdapterMode, GitHubModeDecision, GitHubOperation, evaluate_mode_gate, mode_gate_allows,
};
pub use privacy::{
    PrivacyNamingDecision, PrivacyNamingRequest, PrivacyNamingScope, evaluate_privacy_naming,
};
