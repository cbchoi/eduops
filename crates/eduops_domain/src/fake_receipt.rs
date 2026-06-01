// Fixture-local fake backend receipt validator/simulator (SB-3 increment).
//
// This module is intentionally NON-AUTHORITATIVE: it does not promote
// SubmissionRegistry state, does not perform network/GitHub/credential/live
// actions, and only emits candidate review evidence for the
// server-backed submission receipt contract draft. The
// `EDUOPS-DEC-M5-AUTH-SPEC-DEFERRED` blocker stays in force until an
// accountable owner closes it.

use crate::{
    SubmissionRecord, SubmissionState, cell_contains_pat_prefix, cell_contains_url_credential_form,
    local_checkout_cell_contains_raw_email, local_checkout_cell_contains_raw_url_form,
    local_checkout_cell_contains_ssh_pem_blob,
};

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
    pub student_id_hash: String,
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

/// Typed denylist hit for a single text-bearing field of the SB-3 fake
/// submission receipt envelope (manifest, backend receipt, or candidate
/// evidence). The `field` label uses the `manifest.<name>` /
/// `receipt.<name>` / `evidence.<name>` namespace so callers can pinpoint the
/// offending field without inspecting raw values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FakeReceiptSecretLeakage {
    PatPrefix { field: String },
    UrlCredentialForm { field: String },
    RawUrlForm { field: String },
    RawEmail { field: String },
    PemBlock { field: String },
}

enum FakeReceiptSecretKind {
    PatPrefix,
    UrlCredentialForm,
    RawUrlForm,
    RawEmail,
    PemBlock,
}

fn classify_fake_receipt_unsafe(value: &str) -> Option<FakeReceiptSecretKind> {
    if cell_contains_pat_prefix(value) {
        return Some(FakeReceiptSecretKind::PatPrefix);
    }
    if cell_contains_url_credential_form(value) {
        return Some(FakeReceiptSecretKind::UrlCredentialForm);
    }
    if local_checkout_cell_contains_raw_url_form(value) {
        return Some(FakeReceiptSecretKind::RawUrlForm);
    }
    if local_checkout_cell_contains_raw_email(value) {
        return Some(FakeReceiptSecretKind::RawEmail);
    }
    if local_checkout_cell_contains_ssh_pem_blob(value) {
        return Some(FakeReceiptSecretKind::PemBlock);
    }
    None
}

fn fake_receipt_leakage(kind: FakeReceiptSecretKind, field: &str) -> FakeReceiptSecretLeakage {
    match kind {
        FakeReceiptSecretKind::PatPrefix => FakeReceiptSecretLeakage::PatPrefix {
            field: field.to_string(),
        },
        FakeReceiptSecretKind::UrlCredentialForm => FakeReceiptSecretLeakage::UrlCredentialForm {
            field: field.to_string(),
        },
        FakeReceiptSecretKind::RawUrlForm => FakeReceiptSecretLeakage::RawUrlForm {
            field: field.to_string(),
        },
        FakeReceiptSecretKind::RawEmail => FakeReceiptSecretLeakage::RawEmail {
            field: field.to_string(),
        },
        FakeReceiptSecretKind::PemBlock => FakeReceiptSecretLeakage::PemBlock {
            field: field.to_string(),
        },
    }
}

fn is_lower_hex(value: &str) -> bool {
    value
        .bytes()
        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn fake_receipt_manifest_has_valid_student_id_hash(
    manifest: &FakeSubmissionReceiptManifest,
) -> bool {
    let value = manifest.student_id_hash.as_str();
    if let Some(hex) = value.strip_prefix("sha256:") {
        return hex.len() == 64 && is_lower_hex(hex);
    }
    if let Some(hex) = value.strip_prefix("fnv1a64:") {
        return hex.len() == 16 && is_lower_hex(hex);
    }
    false
}

/// SB-3 fail-closed denylist scan over every text-bearing String of the fake
/// submission receipt envelope per server-backed submission receipt contract
/// §6 predicate 7. Detects PAT prefix, URL credential form, raw URL/SSH form,
/// raw email, and SSH PEM block. Returns the first offending field as a typed
/// `FakeReceiptSecretLeakage`. The scan is fixture-local and does not perform
/// any network, GitHub, credential, or live backend action.
pub fn scan_fake_submission_receipt_text_fields(
    manifest: &FakeSubmissionReceiptManifest,
    receipt: Option<&FakeBackendReceipt>,
    candidate: Option<&FakeReceiptCandidateEvidence>,
) -> Result<(), FakeReceiptSecretLeakage> {
    let mut entries: Vec<(&'static str, &str)> = vec![
        ("manifest.schema_version", manifest.schema_version.as_str()),
        ("manifest.manifest_id", manifest.manifest_id.as_str()),
        ("manifest.submission_id", manifest.submission_id.as_str()),
        ("manifest.course_id", manifest.course_id.as_str()),
        ("manifest.assignment_id", manifest.assignment_id.as_str()),
        (
            "manifest.assignment_version_label",
            manifest.assignment_version_label.as_str(),
        ),
        (
            "manifest.pushed_ref_label",
            manifest.pushed_ref_label.as_str(),
        ),
        (
            "manifest.pushed_commit_sha",
            manifest.pushed_commit_sha.as_str(),
        ),
        (
            "manifest.student_id_hash",
            manifest.student_id_hash.as_str(),
        ),
        (
            "manifest.manifest_canonical_hash",
            manifest.manifest_canonical_hash.as_str(),
        ),
    ];
    if let Some(r) = receipt {
        entries.push(("receipt.schema_version", r.schema_version.as_str()));
        entries.push(("receipt.receipt_id", r.receipt_id.as_str()));
        entries.push(("receipt.submission_id", r.submission_id.as_str()));
        entries.push((
            "receipt.accepted_manifest_hash",
            r.accepted_manifest_hash.as_str(),
        ));
        entries.push((
            "receipt.authoritative_received_at",
            r.authoritative_received_at.as_str(),
        ));
        entries.push((
            "receipt.server_policy_version",
            r.server_policy_version.as_str(),
        ));
        if let Some(reason) = r.reason_code.as_deref() {
            entries.push(("receipt.reason_code", reason));
        }
        for audit in &r.audit_event_ids {
            entries.push(("receipt.audit_event_ids", audit.as_str()));
        }
    }
    if let Some(c) = candidate {
        entries.push(("evidence.submission_id", c.submission_id.as_str()));
        entries.push(("evidence.receipt_id", c.receipt_id.as_str()));
        entries.push((
            "evidence.accepted_manifest_hash",
            c.accepted_manifest_hash.as_str(),
        ));
        entries.push((
            "evidence.authoritative_received_at",
            c.authoritative_received_at.as_str(),
        ));
        entries.push((
            "evidence.server_policy_version",
            c.server_policy_version.as_str(),
        ));
        entries.push(("evidence.transport_mode", c.transport_mode.as_str()));
        entries.push(("evidence.audit_event_id", c.audit_event_id.as_str()));
    }
    for (field, value) in entries {
        if let Some(kind) = classify_fake_receipt_unsafe(value) {
            return Err(fake_receipt_leakage(kind, field));
        }
    }
    Ok(())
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

    if !fake_receipt_manifest_has_valid_student_id_hash(manifest) {
        return FakeReceiptDecision::Reject {
            reason_code: "manifest-raw-student-id-rejected".to_string(),
        };
    }

    // SB-3 fail-closed denylist scan over text-bearing manifest/receipt fields
    // per server-backed submission receipt contract §6 predicate 7. Runs
    // before the existing schema/ref/hash/required-field checks so that any
    // raw-secret-shaped value is rejected with the dedicated reason code
    // rather than masked by a downstream field-level mismatch.
    if scan_fake_submission_receipt_text_fields(manifest, Some(receipt), None).is_err() {
        return FakeReceiptDecision::Reject {
            reason_code: "manifest-raw-secret-rejected".to_string(),
        };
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
            let candidate = FakeReceiptCandidateEvidence {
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
            };
            // Belt-and-suspenders: re-scan the constructed candidate evidence
            // alongside the source manifest/receipt. The candidate fields are
            // derived from inputs we already cleared, but this guards future
            // refactors that might inject a non-input value into the evidence.
            if scan_fake_submission_receipt_text_fields(manifest, Some(receipt), Some(&candidate))
                .is_err()
            {
                return FakeReceiptDecision::Reject {
                    reason_code: "manifest-raw-secret-rejected".to_string(),
                };
            }
            FakeReceiptDecision::CandidateConfirm(candidate)
        }
    }
}
