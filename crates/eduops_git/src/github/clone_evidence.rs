#![forbid(unsafe_code)]

use super::mode_gate::GitHubAdapterMode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssembleCloneEvidenceRequest {
    pub adapter_mode: GitHubAdapterMode,
    pub request_id: String,
    pub credential_ref_id: String,
    pub credential_fingerprint_hint: String,
    pub source_repo_url: String,
    pub source_ref: String,
    pub source_commit_sha: Option<String>,
    pub rate_limit_remaining: Option<u32>,
    pub retry_count: u32,
    pub idempotency_key: String,
    pub audit_event_ids: Vec<String>,
    pub redaction_profile: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubCloneEvidence {
    pub adapter_mode: GitHubAdapterMode,
    pub operation_class: String,
    pub external_call_made: bool,
    pub external_side_effect_made: bool,
    pub github_mutation_made: bool,
    pub credential_ref_id: String,
    pub credential_fingerprint_hint: String,
    pub request_id: String,
    pub source_repo_url_hash: String,
    pub source_ref: String,
    pub source_commit_sha: Option<String>,
    pub rate_limit_remaining: Option<u32>,
    pub retry_count: u32,
    pub idempotency_key: String,
    pub audit_event_ids: Vec<String>,
    pub redaction_profile: String,
    pub no_raw_secret_observed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitHubCredentialLeakage {
    CredentialShapedValue { reason: String },
    DenylistEntryObserved { reason: String },
}

pub fn assemble_clone_evidence(
    request: &AssembleCloneEvidenceRequest,
) -> Result<GitHubCloneEvidence, GitHubCredentialLeakage> {
    let fields_to_scan = [
        request.request_id.as_str(),
        request.credential_ref_id.as_str(),
        request.credential_fingerprint_hint.as_str(),
        request.source_repo_url.as_str(),
        request.source_ref.as_str(),
        request.idempotency_key.as_str(),
        request.redaction_profile.as_str(),
    ];
    for field in fields_to_scan {
        scan_for_raw_credentials(field, &[])?;
    }
    if let Some(sha) = request.source_commit_sha.as_deref() {
        scan_for_raw_credentials(sha, &[])?;
    }
    for audit in &request.audit_event_ids {
        scan_for_raw_credentials(audit, &[])?;
    }

    let source_repo_url_hash = source_repo_url_hash(&request.source_repo_url);

    Ok(GitHubCloneEvidence {
        adapter_mode: request.adapter_mode,
        operation_class: "clone-only".to_string(),
        external_call_made: false,
        external_side_effect_made: false,
        github_mutation_made: false,
        credential_ref_id: request.credential_ref_id.clone(),
        credential_fingerprint_hint: request.credential_fingerprint_hint.clone(),
        request_id: request.request_id.clone(),
        source_repo_url_hash,
        source_ref: request.source_ref.clone(),
        source_commit_sha: request.source_commit_sha.clone(),
        rate_limit_remaining: request.rate_limit_remaining,
        retry_count: request.retry_count,
        idempotency_key: request.idempotency_key.clone(),
        audit_event_ids: request.audit_event_ids.clone(),
        redaction_profile: request.redaction_profile.clone(),
        no_raw_secret_observed: true,
    })
}

pub fn scan_for_raw_credentials(
    text: &str,
    denylist: &[String],
) -> Result<(), GitHubCredentialLeakage> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("ghp_") || lower.contains("github_pat_") {
        return Err(GitHubCredentialLeakage::CredentialShapedValue {
            reason: "text contains a GitHub PAT-shaped prefix (redacted)".to_string(),
        });
    }
    if let Some(at_idx) = text.find('@') {
        // URL credential form like https://user:token@host/path
        let before = &text[..at_idx];
        if before.contains("://") && before.contains(':') {
            return Err(GitHubCredentialLeakage::CredentialShapedValue {
                reason: "text contains a URL credential segment user:token@host (redacted)"
                    .to_string(),
            });
        }
    }
    for raw in denylist {
        if raw.is_empty() {
            continue;
        }
        if lower.contains(&raw.to_ascii_lowercase()) {
            return Err(GitHubCredentialLeakage::DenylistEntryObserved {
                reason: "text contains a known raw-value denylist entry (redacted)".to_string(),
            });
        }
    }
    Ok(())
}

fn source_repo_url_hash(url: &str) -> String {
    // FNV-1a 64 over normalized lowercase URL bytes; the envelope must not store the raw URL.
    let normalized = url.to_ascii_lowercase();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in normalized.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100_0000_01b3);
    }
    format!("fnv1a64:{hash:016x}")
}
