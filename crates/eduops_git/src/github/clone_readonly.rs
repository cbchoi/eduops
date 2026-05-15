#![forbid(unsafe_code)]

use super::clone_evidence::{GitHubCredentialLeakage, scan_for_raw_credentials};
use super::mode_gate::{
    GitHubAdapterMode, GitHubModeDecision, GitHubOperation, evaluate_mode_gate,
};
use super::privacy::{
    PrivacyNamingDecision, PrivacyNamingRequest, PrivacyNamingScope, evaluate_privacy_naming,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneReadonlyError {
    code: String,
    message: String,
}

impl CloneReadonlyError {
    #[must_use]
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }

    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl From<GitHubCredentialLeakage> for CloneReadonlyError {
    fn from(value: GitHubCredentialLeakage) -> Self {
        let reason = match value {
            GitHubCredentialLeakage::CredentialShapedValue { reason } => reason,
            GitHubCredentialLeakage::DenylistEntryObserved { reason } => reason,
        };
        Self::new("GITHUB_RAW_SECRET_REJECTED", reason)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloneReadonlyApproverRole {
    CourseAdmin,
    PlatformAdmin,
}

impl CloneReadonlyApproverRole {
    #[must_use]
    pub fn token(self) -> &'static str {
        match self {
            Self::CourseAdmin => "course_admin",
            Self::PlatformAdmin => "platform_admin",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloneReadonlyRequestedByRole {
    Instructor,
    Ta,
    CourseAdmin,
    PlatformAdmin,
}

impl CloneReadonlyRequestedByRole {
    #[must_use]
    pub fn token(self) -> &'static str {
        match self {
            Self::Instructor => "instructor",
            Self::Ta => "ta",
            Self::CourseAdmin => "course_admin",
            Self::PlatformAdmin => "platform_admin",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloneReadonlyActorRole {
    Instructor,
    Ta,
    CourseAdmin,
    PlatformAdmin,
    Evaluator,
}

impl CloneReadonlyActorRole {
    #[must_use]
    pub fn token(self) -> &'static str {
        match self {
            Self::Instructor => "instructor",
            Self::Ta => "ta",
            Self::CourseAdmin => "course_admin",
            Self::PlatformAdmin => "platform_admin",
            Self::Evaluator => "evaluator",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloneReadonlyScopeClass {
    None,
    ClonePublic,
    ClonePrivate,
}

impl CloneReadonlyScopeClass {
    #[must_use]
    pub fn token(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::ClonePublic => "clone_public",
            Self::ClonePrivate => "clone_private",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloneReadonlyCredentialStatusKind {
    Present,
    Missing,
    Expired,
    Revoked,
}

impl CloneReadonlyCredentialStatusKind {
    #[must_use]
    pub fn token(self) -> &'static str {
        match self {
            Self::Present => "present",
            Self::Missing => "missing",
            Self::Expired => "expired",
            Self::Revoked => "revoked",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneReadonlyAllowlistEntry {
    pub allowlist_entry_id: String,
    pub source_repo_url_hash: String,
    pub allowed_refs: Vec<String>,
    pub scope_owner: String,
    pub scope_label: String,
    pub expires_at_utc: String,
    pub requested_by_role: CloneReadonlyRequestedByRole,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneReadonlyGateApproval {
    pub approval_ref: String,
    pub approver_role: CloneReadonlyApproverRole,
    pub approved_source_repo_url_hash: String,
    pub approved_operation: GitHubOperation,
    pub approved_at_utc: String,
    pub expires_at_utc: String,
    pub idempotency_key: String,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneReadonlyCredentialStatus {
    pub credential_ref_id: Option<String>,
    pub credential_fingerprint_hint: Option<String>,
    pub scope_class: CloneReadonlyScopeClass,
    pub status: CloneReadonlyCredentialStatusKind,
    pub status_observed_at_utc: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivacyNamingCandidate {
    pub candidate: String,
    pub scope: PrivacyNamingScope,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneReadonlyDryRunPlanRequest {
    pub plan_request_id: String,
    pub requested_mode: GitHubAdapterMode,
    pub requested_operation: GitHubOperation,
    pub requested_source_repo_url_hash: String,
    pub requested_ref: String,
    pub target_local_path_template: String,
    pub idempotency_key: String,
    pub actor_role: CloneReadonlyActorRole,
    pub privacy_naming_candidates: Vec<PrivacyNamingCandidate>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivacyNamingDecisionRecord {
    pub scope: String,
    pub sanitized_name: String,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneReadonlyDryRunPlan {
    pub plan_request_id: String,
    pub adapter_mode: GitHubAdapterMode,
    pub operation_class: String,
    pub source_repo_url_hash: String,
    pub planned_ref: String,
    pub expected_commit_sha: Option<String>,
    pub target_local_path_template: String,
    pub idempotency_key: String,
    pub actor_role: CloneReadonlyActorRole,
    pub approval_ref: String,
    pub approver_role: CloneReadonlyApproverRole,
    pub allowlist_entry_id: String,
    pub credential_ref_id: Option<String>,
    pub credential_fingerprint_hint: Option<String>,
    pub credential_scope_class: CloneReadonlyScopeClass,
    pub credential_status: CloneReadonlyCredentialStatusKind,
    pub privacy_decisions: Vec<PrivacyNamingDecisionRecord>,
    pub mode_decision_audit_event_id: String,
    pub audit_event_ids: Vec<String>,
    pub external_call_made: bool,
    pub external_side_effect_made: bool,
    pub github_mutation_made: bool,
    pub live_external_action: bool,
    pub clone_readonly_executed: bool,
    pub no_raw_secret_observed: bool,
    pub canonical_json: String,
    pub plan_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssembleCloneReadonlyDryRunPlanInput {
    pub request: CloneReadonlyDryRunPlanRequest,
    pub allowlist: Vec<CloneReadonlyAllowlistEntry>,
    pub approval: CloneReadonlyGateApproval,
    pub credential_status: CloneReadonlyCredentialStatus,
    pub clone_readonly_gate_approved: bool,
    pub observed_at_utc: String,
    pub privacy_naming_denylist: Vec<String>,
    pub expected_commit_sha: Option<String>,
}

pub fn evaluate_clone_readonly_allowlist<'a>(
    request: &CloneReadonlyDryRunPlanRequest,
    allowlist: &'a [CloneReadonlyAllowlistEntry],
    observed_at_utc: &str,
) -> Result<&'a CloneReadonlyAllowlistEntry, CloneReadonlyError> {
    let entry = allowlist
        .iter()
        .find(|e| e.source_repo_url_hash == request.requested_source_repo_url_hash)
        .ok_or_else(|| {
            CloneReadonlyError::new(
                "GITHUB_CLONE_READONLY_ALLOWLIST_DENIED",
                "requested source_repo_url_hash is not present in the allowlist",
            )
        })?;
    if observed_at_utc >= entry.expires_at_utc.as_str() {
        return Err(CloneReadonlyError::new(
            "GITHUB_CLONE_READONLY_ALLOWLIST_DENIED",
            "allowlist entry has expired before the observed instant",
        ));
    }
    if !entry.allowed_refs.is_empty()
        && !ref_matches_allowed(&request.requested_ref, &entry.allowed_refs)
    {
        return Err(CloneReadonlyError::new(
            "GITHUB_CLONE_READONLY_REF_DENIED",
            "requested_ref is not in the allowlist entry's allowed_refs (redacted)",
        ));
    }
    Ok(entry)
}

pub fn evaluate_clone_readonly_approval(
    request: &CloneReadonlyDryRunPlanRequest,
    allowlist_entry: &CloneReadonlyAllowlistEntry,
    approval: &CloneReadonlyGateApproval,
    observed_at_utc: &str,
) -> Result<(), CloneReadonlyError> {
    if approval.approval_ref.trim().is_empty() {
        return Err(CloneReadonlyError::new(
            "GITHUB_CLONE_READONLY_APPROVAL_DENIED",
            "approval_ref must be non-empty",
        ));
    }
    if !matches!(approval.approved_operation, GitHubOperation::Clone) {
        return Err(CloneReadonlyError::new(
            "GITHUB_NON_CLONE_OPERATION_BLOCKED",
            "approved_operation must be Clone for clone-readonly approvals",
        ));
    }
    if approval.approved_source_repo_url_hash != request.requested_source_repo_url_hash
        || approval.approved_source_repo_url_hash != allowlist_entry.source_repo_url_hash
    {
        return Err(CloneReadonlyError::new(
            "GITHUB_CLONE_READONLY_APPROVAL_DENIED",
            "approved_source_repo_url_hash does not match the request and allowlist entry",
        ));
    }
    if approval.idempotency_key != request.idempotency_key {
        return Err(CloneReadonlyError::new(
            "GITHUB_CLONE_READONLY_APPROVAL_DENIED",
            "approval idempotency_key does not match the request idempotency_key",
        ));
    }
    if approval.expires_at_utc.as_str() <= approval.approved_at_utc.as_str() {
        return Err(CloneReadonlyError::new(
            "GITHUB_CLONE_READONLY_APPROVAL_DENIED",
            "approval expires_at_utc must be greater than approved_at_utc",
        ));
    }
    if observed_at_utc >= approval.expires_at_utc.as_str() {
        return Err(CloneReadonlyError::new(
            "GITHUB_CLONE_READONLY_APPROVAL_DENIED",
            "approval has expired before the observed instant",
        ));
    }
    Ok(())
}

pub fn evaluate_clone_readonly_credential_status(
    credential_status: &CloneReadonlyCredentialStatus,
) -> Result<(), CloneReadonlyError> {
    if matches!(credential_status.scope_class, CloneReadonlyScopeClass::None)
        && credential_status.credential_ref_id.is_some()
    {
        return Err(CloneReadonlyError::new(
            "GITHUB_AUTH_REQUIRED",
            "credential_ref_id must not be set when scope_class is none",
        ));
    }
    if matches!(
        credential_status.scope_class,
        CloneReadonlyScopeClass::ClonePrivate
    ) && !matches!(
        credential_status.status,
        CloneReadonlyCredentialStatusKind::Present
    ) {
        return Err(CloneReadonlyError::new(
            "GITHUB_AUTH_REQUIRED",
            "credential status must be present when scope_class is clone_private",
        ));
    }
    Ok(())
}

pub fn assemble_clone_readonly_dry_run_plan(
    input: &AssembleCloneReadonlyDryRunPlanInput,
) -> Result<CloneReadonlyDryRunPlan, CloneReadonlyError> {
    // Defensive mode check: this layer only fires for CloneReadonly. A mis-routed caller passing
    // a non-CloneReadonly mode must not bypass the gate, so reject up front.
    if !matches!(
        input.request.requested_mode,
        GitHubAdapterMode::CloneReadonly
    ) {
        return Err(CloneReadonlyError::new(
            "GITHUB_LIVE_ACTION_BLOCKED",
            "clone-readonly integration point requires requested_mode=clone-readonly",
        ));
    }

    // Pre-construction raw-credential sweep over every text-bearing input record/request field.
    // The denylist itself is intentionally excluded because it carries raw values to detect.
    scan_inputs_for_raw_secrets(input)?;

    let mode_decision = evaluate_mode_gate(
        GitHubAdapterMode::CloneReadonly,
        input.request.requested_operation,
        input.clone_readonly_gate_approved,
    );
    let mode_decision_audit_event_id = match &mode_decision {
        GitHubModeDecision::Allowed { audit_event_id, .. } => audit_event_id.clone(),
        GitHubModeDecision::Blocked {
            code,
            audit_event_id,
        } => {
            return Err(CloneReadonlyError::new(code, audit_event_id));
        }
    };

    let allowlist_entry = evaluate_clone_readonly_allowlist(
        &input.request,
        &input.allowlist,
        &input.observed_at_utc,
    )?;

    evaluate_clone_readonly_approval(
        &input.request,
        allowlist_entry,
        &input.approval,
        &input.observed_at_utc,
    )?;

    evaluate_clone_readonly_credential_status(&input.credential_status)?;

    let mut privacy_decisions = Vec::with_capacity(input.request.privacy_naming_candidates.len());
    for candidate in &input.request.privacy_naming_candidates {
        let decision = evaluate_privacy_naming(&PrivacyNamingRequest {
            candidate: candidate.candidate.clone(),
            denylist: input.privacy_naming_denylist.clone(),
            scope: candidate.scope,
        });
        match decision {
            PrivacyNamingDecision::Accept {
                sanitized_name,
                audit_event_id,
            } => privacy_decisions.push(PrivacyNamingDecisionRecord {
                scope: candidate.scope.token().to_string(),
                sanitized_name,
                audit_event_id,
            }),
            PrivacyNamingDecision::Block { code, reason, .. } => {
                return Err(CloneReadonlyError::new(code, reason));
            }
        }
    }

    let mut audit_event_ids = vec![
        format!(
            "audit_clone_readonly_plan_{}",
            input.request.plan_request_id
        ),
        allowlist_entry.audit_event_id.clone(),
        input.approval.audit_event_id.clone(),
        mode_decision_audit_event_id.clone(),
    ];
    for decision in &privacy_decisions {
        audit_event_ids.push(decision.audit_event_id.clone());
    }

    let canonical_json = canonical_plan_json(
        &input.request,
        allowlist_entry,
        &input.approval,
        &input.credential_status,
        &privacy_decisions,
        &mode_decision_audit_event_id,
        &audit_event_ids,
        input.expected_commit_sha.as_deref(),
    );
    let plan_sha256 = sha256_hex(canonical_json.as_bytes());

    Ok(CloneReadonlyDryRunPlan {
        plan_request_id: input.request.plan_request_id.clone(),
        adapter_mode: GitHubAdapterMode::CloneReadonly,
        operation_class: "clone-only".to_string(),
        source_repo_url_hash: input.request.requested_source_repo_url_hash.clone(),
        planned_ref: input.request.requested_ref.clone(),
        expected_commit_sha: input.expected_commit_sha.clone(),
        target_local_path_template: input.request.target_local_path_template.clone(),
        idempotency_key: input.request.idempotency_key.clone(),
        actor_role: input.request.actor_role,
        approval_ref: input.approval.approval_ref.clone(),
        approver_role: input.approval.approver_role,
        allowlist_entry_id: allowlist_entry.allowlist_entry_id.clone(),
        credential_ref_id: input.credential_status.credential_ref_id.clone(),
        credential_fingerprint_hint: input.credential_status.credential_fingerprint_hint.clone(),
        credential_scope_class: input.credential_status.scope_class,
        credential_status: input.credential_status.status,
        privacy_decisions,
        mode_decision_audit_event_id,
        audit_event_ids,
        external_call_made: false,
        external_side_effect_made: false,
        github_mutation_made: false,
        live_external_action: false,
        clone_readonly_executed: false,
        no_raw_secret_observed: true,
        canonical_json,
        plan_sha256,
    })
}

pub fn scan_clone_readonly_evidence_for_raw_secrets(
    plan: &CloneReadonlyDryRunPlan,
    denylist: &[String],
) -> Result<(), CloneReadonlyError> {
    let mut texts: Vec<&str> = vec![
        plan.plan_request_id.as_str(),
        plan.operation_class.as_str(),
        plan.source_repo_url_hash.as_str(),
        plan.planned_ref.as_str(),
        plan.target_local_path_template.as_str(),
        plan.idempotency_key.as_str(),
        plan.approval_ref.as_str(),
        plan.allowlist_entry_id.as_str(),
        plan.mode_decision_audit_event_id.as_str(),
        plan.canonical_json.as_str(),
        plan.plan_sha256.as_str(),
    ];
    if let Some(s) = plan.expected_commit_sha.as_deref() {
        texts.push(s);
    }
    if let Some(s) = plan.credential_ref_id.as_deref() {
        texts.push(s);
    }
    if let Some(s) = plan.credential_fingerprint_hint.as_deref() {
        texts.push(s);
    }
    for decision in &plan.privacy_decisions {
        texts.push(decision.scope.as_str());
        texts.push(decision.sanitized_name.as_str());
        texts.push(decision.audit_event_id.as_str());
    }
    for audit in &plan.audit_event_ids {
        texts.push(audit.as_str());
    }
    for text in texts {
        scan_for_raw_credentials(text, denylist)?;
    }
    Ok(())
}

fn scan_inputs_for_raw_secrets(
    input: &AssembleCloneReadonlyDryRunPlanInput,
) -> Result<(), CloneReadonlyError> {
    // Request fields.
    let req = &input.request;
    scan_for_raw_credentials(&req.plan_request_id, &[])?;
    scan_for_raw_credentials(&req.requested_source_repo_url_hash, &[])?;
    scan_for_raw_credentials(&req.requested_ref, &[])?;
    scan_for_raw_credentials(&req.target_local_path_template, &[])?;
    scan_for_raw_credentials(&req.idempotency_key, &[])?;
    // Privacy candidates are intentionally NOT scanned here. They are enumerations of strings
    // submitted to the privacy evaluator, which classifies PAT-shaped/email/SSN/denylist hits
    // as GITHUB_PRIVACY_POLICY_VIOLATION. Pre-scanning them would shadow the privacy
    // classification with a generic raw-secret rejection.

    // Allowlist entries.
    for entry in &input.allowlist {
        scan_for_raw_credentials(&entry.allowlist_entry_id, &[])?;
        scan_for_raw_credentials(&entry.source_repo_url_hash, &[])?;
        for r in &entry.allowed_refs {
            scan_for_raw_credentials(r, &[])?;
        }
        scan_for_raw_credentials(&entry.scope_owner, &[])?;
        scan_for_raw_credentials(&entry.scope_label, &[])?;
        scan_for_raw_credentials(&entry.expires_at_utc, &[])?;
        scan_for_raw_credentials(&entry.audit_event_id, &[])?;
    }

    // Approval.
    let appr = &input.approval;
    scan_for_raw_credentials(&appr.approval_ref, &[])?;
    scan_for_raw_credentials(&appr.approved_source_repo_url_hash, &[])?;
    scan_for_raw_credentials(&appr.approved_at_utc, &[])?;
    scan_for_raw_credentials(&appr.expires_at_utc, &[])?;
    scan_for_raw_credentials(&appr.idempotency_key, &[])?;
    scan_for_raw_credentials(&appr.audit_event_id, &[])?;

    // Credential status.
    let cred = &input.credential_status;
    if let Some(s) = cred.credential_ref_id.as_deref() {
        scan_for_raw_credentials(s, &[])?;
    }
    if let Some(s) = cred.credential_fingerprint_hint.as_deref() {
        scan_for_raw_credentials(s, &[])?;
    }
    scan_for_raw_credentials(&cred.status_observed_at_utc, &[])?;

    // Observed instant.
    scan_for_raw_credentials(&input.observed_at_utc, &[])?;

    // Expected commit SHA.
    if let Some(s) = input.expected_commit_sha.as_deref() {
        scan_for_raw_credentials(s, &[])?;
    }

    Ok(())
}

fn ref_matches_allowed(requested_ref: &str, allowed_refs: &[String]) -> bool {
    for pattern in allowed_refs {
        if pattern == requested_ref {
            return true;
        }
        if let Some(prefix) = pattern.strip_suffix('*')
            && requested_ref.starts_with(prefix)
        {
            return true;
        }
    }
    false
}

fn canonical_plan_json(
    request: &CloneReadonlyDryRunPlanRequest,
    allowlist_entry: &CloneReadonlyAllowlistEntry,
    approval: &CloneReadonlyGateApproval,
    credential_status: &CloneReadonlyCredentialStatus,
    privacy_decisions: &[PrivacyNamingDecisionRecord],
    mode_decision_audit_event_id: &str,
    audit_event_ids: &[String],
    expected_commit_sha: Option<&str>,
) -> String {
    // Sorted-key canonical JSON; excludes `canonical_json` and `plan_sha256` fields by construction.
    let mut out = String::new();
    out.push('{');
    push_kv_str(&mut out, "actor_role", request.actor_role.token(), false);
    push_kv_str(
        &mut out,
        "adapter_mode",
        GitHubAdapterMode::CloneReadonly.token(),
        false,
    );
    push_kv_str(
        &mut out,
        "allowlist_entry_id",
        &allowlist_entry.allowlist_entry_id,
        false,
    );
    push_kv_str(&mut out, "approval_ref", &approval.approval_ref, false);
    push_kv_str(
        &mut out,
        "approver_role",
        approval.approver_role.token(),
        false,
    );
    push_kv_string_array(&mut out, "audit_event_ids", audit_event_ids);
    push_kv_bool(&mut out, "clone_readonly_executed", false);
    push_kv_opt_str(
        &mut out,
        "credential_fingerprint_hint",
        credential_status.credential_fingerprint_hint.as_deref(),
    );
    push_kv_opt_str(
        &mut out,
        "credential_ref_id",
        credential_status.credential_ref_id.as_deref(),
    );
    push_kv_str(
        &mut out,
        "credential_scope_class",
        credential_status.scope_class.token(),
        false,
    );
    push_kv_str(
        &mut out,
        "credential_status",
        credential_status.status.token(),
        false,
    );
    push_kv_opt_str(&mut out, "expected_commit_sha", expected_commit_sha);
    push_kv_bool(&mut out, "external_call_made", false);
    push_kv_bool(&mut out, "external_side_effect_made", false);
    push_kv_bool(&mut out, "github_mutation_made", false);
    push_kv_str(&mut out, "idempotency_key", &request.idempotency_key, false);
    push_kv_bool(&mut out, "live_external_action", false);
    push_kv_str(
        &mut out,
        "mode_decision_audit_event_id",
        mode_decision_audit_event_id,
        false,
    );
    push_kv_bool(&mut out, "no_raw_secret_observed", true);
    push_kv_str(&mut out, "operation_class", "clone-only", false);
    push_kv_str(&mut out, "plan_request_id", &request.plan_request_id, false);
    push_kv_str(&mut out, "planned_ref", &request.requested_ref, false);
    push_kv_privacy_decisions(&mut out, "privacy_decisions", privacy_decisions);
    push_kv_str(
        &mut out,
        "source_repo_url_hash",
        &request.requested_source_repo_url_hash,
        false,
    );
    push_kv_str(
        &mut out,
        "target_local_path_template",
        &request.target_local_path_template,
        true,
    );
    out.push('}');
    out
}

fn push_kv_str(out: &mut String, key: &str, value: &str, is_last: bool) {
    out.push('"');
    out.push_str(key);
    out.push_str("\":");
    push_json_string(out, value);
    if !is_last {
        out.push(',');
    }
}

fn push_kv_opt_str(out: &mut String, key: &str, value: Option<&str>) {
    out.push('"');
    out.push_str(key);
    out.push_str("\":");
    match value {
        Some(v) => push_json_string(out, v),
        None => out.push_str("null"),
    }
    out.push(',');
}

fn push_kv_bool(out: &mut String, key: &str, value: bool) {
    out.push('"');
    out.push_str(key);
    out.push_str("\":");
    out.push_str(if value { "true" } else { "false" });
    out.push(',');
}

fn push_kv_string_array(out: &mut String, key: &str, values: &[String]) {
    out.push('"');
    out.push_str(key);
    out.push_str("\":[");
    for (idx, v) in values.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        push_json_string(out, v);
    }
    out.push(']');
    out.push(',');
}

fn push_kv_privacy_decisions(
    out: &mut String,
    key: &str,
    decisions: &[PrivacyNamingDecisionRecord],
) {
    out.push('"');
    out.push_str(key);
    out.push_str("\":[");
    for (idx, d) in decisions.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('{');
        out.push_str("\"audit_event_id\":");
        push_json_string(out, &d.audit_event_id);
        out.push(',');
        out.push_str("\"sanitized_name\":");
        push_json_string(out, &d.sanitized_name);
        out.push(',');
        out.push_str("\"scope\":");
        push_json_string(out, &d.scope);
        out.push('}');
    }
    out.push(']');
    out.push(',');
}

fn push_json_string(out: &mut String, value: &str) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn sha256_hex(bytes: &[u8]) -> String {
    sha256(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    const H0: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut message = bytes.to_vec();
    let bit_len = (message.len() as u64) * 8;
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());

    let mut h = H0;
    for chunk in message.chunks(64) {
        let mut w = [0_u32; 64];
        for (idx, word) in chunk.chunks(4).take(16).enumerate() {
            w[idx] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for idx in 16..64 {
            let s0 =
                w[idx - 15].rotate_right(7) ^ w[idx - 15].rotate_right(18) ^ (w[idx - 15] >> 3);
            let s1 = w[idx - 2].rotate_right(17) ^ w[idx - 2].rotate_right(19) ^ (w[idx - 2] >> 10);
            w[idx] = w[idx - 16]
                .wrapping_add(s0)
                .wrapping_add(w[idx - 7])
                .wrapping_add(s1);
        }

        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];

        for idx in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[idx])
                .wrapping_add(w[idx]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0_u8; 32];
    for (idx, value) in h.iter().enumerate() {
        out[idx * 4..idx * 4 + 4].copy_from_slice(&value.to_be_bytes());
    }
    out
}
