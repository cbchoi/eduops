// Fixture-local fake backend receipt validator/simulator (SB-3 increment).
//
// This module is intentionally NON-AUTHORITATIVE: it does not promote
// SubmissionRegistry state, does not perform network/GitHub/credential/live
// actions, and only emits candidate review evidence for the
// server-backed submission receipt contract draft. The
// `EDUOPS-DEC-M5-AUTH-SPEC-DEFERRED` blocker stays in force until an
// accountable owner closes it.

use crate::{SubmissionRecord, SubmissionState};

pub const SUBMISSION_FAKE_RECEIPT_SCHEMA_VERSION: &str = "0.1.0";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeSubmissionReceiptManifest {
    pub schema_version: String,
    pub manifest_id: String,
    pub submission_id: String,
    pub course_id: String,
    pub assignment_id: String,
    pub assignment_version_label: String,
    pub pushed_ref_label: String,
    pub pushed_commit_sha: String,
    pub manifest_canonical_hash: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FakeBackendReceiptStatus {
    Accepted,
    ManualReview,
    Rejected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeBackendReceipt {
    pub schema_version: String,
    pub receipt_id: String,
    pub submission_id: String,
    pub accepted_manifest_hash: String,
    pub authoritative_received_at: String,
    pub server_policy_version: String,
    pub status: FakeBackendReceiptStatus,
    pub reason_code: Option<String>,
    pub audit_event_ids: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FakeReceiptHoldReason {
    MissingBackendReceipt,
    LocalStateNotPushed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeReceiptCandidateEvidence {
    pub submission_id: String,
    pub receipt_id: String,
    pub accepted_manifest_hash: String,
    pub authoritative_received_at: String,
    pub server_policy_version: String,
    pub transport_mode: String,
    pub live_external_action: bool,
    pub network_request_enabled: bool,
    pub github_mutation_made: bool,
    pub authoritative: bool,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FakeReceiptDecision {
    HoldNoReceipt(FakeReceiptHoldReason),
    CandidateConfirm(FakeReceiptCandidateEvidence),
    Reject { reason_code: String },
    ManualReview { reason_code: String },
}

#[must_use]
pub fn evaluate_fake_submission_receipt(
    record: &SubmissionRecord,
    manifest: &FakeSubmissionReceiptManifest,
    receipt: Option<&FakeBackendReceipt>,
) -> FakeReceiptDecision {
    let Some(receipt) = receipt else {
        return FakeReceiptDecision::HoldNoReceipt(FakeReceiptHoldReason::MissingBackendReceipt);
    };
    if record.state != SubmissionState::Pushed {
        return FakeReceiptDecision::HoldNoReceipt(FakeReceiptHoldReason::LocalStateNotPushed);
    }

    if receipt.schema_version != SUBMISSION_FAKE_RECEIPT_SCHEMA_VERSION
        || manifest.schema_version != SUBMISSION_FAKE_RECEIPT_SCHEMA_VERSION
    {
        return FakeReceiptDecision::Reject {
            reason_code: "manifest-schema-version-unsupported".to_string(),
        };
    }

    let local_ref = record.pushed_ref.as_deref().unwrap_or("");
    let local_commit = record.pushed_commit_sha.as_deref().unwrap_or("");
    if manifest.submission_id != record.submission_id
        || receipt.submission_id != record.submission_id
        || manifest.pushed_ref_label != local_ref
        || manifest.pushed_commit_sha != local_commit
    {
        return FakeReceiptDecision::ManualReview {
            reason_code: "submission-ref-conflict-manual-review".to_string(),
        };
    }

    if manifest.manifest_canonical_hash != receipt.accepted_manifest_hash {
        return FakeReceiptDecision::Reject {
            reason_code: "manifest-hash-mismatch".to_string(),
        };
    }

    if receipt.authoritative_received_at.trim().is_empty()
        || receipt.server_policy_version.trim().is_empty()
        || receipt.audit_event_ids.is_empty()
        || !receipt
            .audit_event_ids
            .iter()
            .all(|id| id.starts_with("audit_backend_receipt_"))
    {
        return FakeReceiptDecision::Reject {
            reason_code: "manifest-required-field-missing".to_string(),
        };
    }

    match receipt.status {
        FakeBackendReceiptStatus::Rejected => FakeReceiptDecision::Reject {
            reason_code: receipt
                .reason_code
                .clone()
                .unwrap_or_else(|| "manifest-required-field-missing".to_string()),
        },
        FakeBackendReceiptStatus::ManualReview => FakeReceiptDecision::ManualReview {
            reason_code: receipt
                .reason_code
                .clone()
                .unwrap_or_else(|| "server-policy-manual-review".to_string()),
        },
        FakeBackendReceiptStatus::Accepted => {
            FakeReceiptDecision::CandidateConfirm(FakeReceiptCandidateEvidence {
                submission_id: record.submission_id.clone(),
                receipt_id: receipt.receipt_id.clone(),
                accepted_manifest_hash: receipt.accepted_manifest_hash.clone(),
                authoritative_received_at: receipt.authoritative_received_at.clone(),
                server_policy_version: receipt.server_policy_version.clone(),
                transport_mode: "fake-local".to_string(),
                live_external_action: false,
                network_request_enabled: false,
                github_mutation_made: false,
                authoritative: false,
                audit_event_id: format!(
                    "audit_fake_submission_receipt_candidate_{}",
                    record.submission_id
                ),
            })
        }
    }
}
