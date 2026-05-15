#![forbid(unsafe_code)]

pub mod mode_gate;

pub use mode_gate::{
    GitHubAdapterMode, GitHubModeDecision, GitHubOperation, evaluate_mode_gate, mode_gate_allows,
};
