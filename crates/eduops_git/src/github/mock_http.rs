#![forbid(unsafe_code)]

use super::clone_evidence::{GitHubCredentialLeakage, scan_for_raw_credentials};
use super::mode_gate::GitHubAdapterMode;
use super::privacy::{PrivacyNamingDecision, PrivacyNamingRequest, evaluate_privacy_naming};

pub fn enforce_clone_readonly_gate(
    requested_mode: GitHubAdapterMode,
    clone_readonly_gate_approved: bool,
) -> Result<(), MockFixtureError> {
    if matches!(requested_mode, GitHubAdapterMode::CloneReadonly) && !clone_readonly_gate_approved {
        return Err(MockFixtureError::new(
            "GITHUB_LIVE_ACTION_BLOCKED",
            "clone-readonly mode requested without separate gate approval",
        ));
    }
    Ok(())
}

pub fn enforce_privacy_naming_safety(
    request: &PrivacyNamingRequest,
) -> Result<(), MockFixtureError> {
    match evaluate_privacy_naming(request) {
        PrivacyNamingDecision::Accept { .. } => Ok(()),
        PrivacyNamingDecision::Block { code, reason, .. } => {
            Err(MockFixtureError::new(code, reason))
        }
    }
}

pub fn scan_evidence_for_raw_secrets(
    evidence: &GitHubMockReplayEvidence,
    denylist: &[String],
) -> Result<(), MockFixtureError> {
    let mut texts: Vec<&str> = vec![
        evidence.scenario_id.as_str(),
        evidence.operation_class.as_str(),
        evidence.request_id.as_str(),
        evidence.source_repo_url_hash.as_str(),
        evidence.canonical_json.as_str(),
        evidence.evidence_sha256.as_str(),
    ];
    if let Some(s) = evidence.source_ref.as_deref() {
        texts.push(s);
    }
    if let Some(s) = evidence.source_commit_sha.as_deref() {
        texts.push(s);
    }
    if let Some(s) = evidence.credential_ref_id.as_deref() {
        texts.push(s);
    }
    if let Some(s) = evidence.credential_fingerprint_hint.as_deref() {
        texts.push(s);
    }
    for hash in &evidence.response_hashes {
        texts.push(hash.as_str());
    }
    for audit in &evidence.audit_event_ids {
        texts.push(audit.as_str());
    }
    for text in texts {
        scan_for_raw_credentials(text, denylist)?;
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MockFixtureError {
    code: String,
    message: String,
}

impl MockFixtureError {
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

impl From<GitHubCredentialLeakage> for MockFixtureError {
    fn from(value: GitHubCredentialLeakage) -> Self {
        let reason = match value {
            GitHubCredentialLeakage::CredentialShapedValue { reason } => reason,
            GitHubCredentialLeakage::DenylistEntryObserved { reason } => reason,
        };
        Self::new("GITHUB_RAW_SECRET_REJECTED", reason)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitHubMockOperation {
    ValidateCloneConfiguration,
    PlanClone,
    CloneRepositoryReadOnly,
    QueryCloneEvidence,
}

impl GitHubMockOperation {
    #[must_use]
    pub fn token(self) -> &'static str {
        match self {
            Self::ValidateCloneConfiguration => "validate_clone_configuration",
            Self::PlanClone => "plan_clone",
            Self::CloneRepositoryReadOnly => "clone_repository_read_only",
            Self::QueryCloneEvidence => "query_clone_evidence",
        }
    }

    fn parse(token: &str) -> Result<Self, MockFixtureError> {
        match token {
            "validate_clone_configuration" => Ok(Self::ValidateCloneConfiguration),
            "plan_clone" => Ok(Self::PlanClone),
            "clone_repository_read_only" => Ok(Self::CloneRepositoryReadOnly),
            "query_clone_evidence" => Ok(Self::QueryCloneEvidence),
            other => Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                format!("unknown mock operation token: {other}"),
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitHubMockRequestMethod {
    Get,
    Head,
    LocalFixture,
}

impl GitHubMockRequestMethod {
    #[must_use]
    pub fn token(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Head => "HEAD",
            Self::LocalFixture => "LOCAL_FIXTURE",
        }
    }

    fn parse(token: &str) -> Result<Self, MockFixtureError> {
        match token {
            "GET" => Ok(Self::Get),
            "HEAD" => Ok(Self::Head),
            "LOCAL_FIXTURE" => Ok(Self::LocalFixture),
            other => Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                format!("write or unknown HTTP method rejected before replay: {other}"),
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitHubMockEndpointClass {
    RepoMetadata,
    CloneRef,
    RateLimit,
    CredentialProbe,
    LocalFixture,
}

impl GitHubMockEndpointClass {
    #[must_use]
    pub fn token(self) -> &'static str {
        match self {
            Self::RepoMetadata => "repo_metadata",
            Self::CloneRef => "clone_ref",
            Self::RateLimit => "rate_limit",
            Self::CredentialProbe => "credential_probe",
            Self::LocalFixture => "local_fixture",
        }
    }

    fn parse(token: &str) -> Result<Self, MockFixtureError> {
        match token {
            "repo_metadata" => Ok(Self::RepoMetadata),
            "clone_ref" => Ok(Self::CloneRef),
            "rate_limit" => Ok(Self::RateLimit),
            "credential_probe" => Ok(Self::CredentialProbe),
            "local_fixture" => Ok(Self::LocalFixture),
            other => Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                format!("unknown endpoint class token: {other}"),
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitHubMockTerminalClassification {
    MockSuccess,
    AuthRequired,
    ScopeDenied,
    RateLimited,
    OutageOrTimeout,
    PrivacyPolicyViolation,
    NonCloneOperationBlocked,
    LiveActionBlocked,
    RawSecretRejected,
}

impl GitHubMockTerminalClassification {
    #[must_use]
    pub fn token(self) -> &'static str {
        match self {
            Self::MockSuccess => "GITHUB_MOCK_SUCCESS",
            Self::AuthRequired => "GITHUB_AUTH_REQUIRED",
            Self::ScopeDenied => "GITHUB_SCOPE_DENIED",
            Self::RateLimited => "GITHUB_RATE_LIMITED",
            Self::OutageOrTimeout => "GITHUB_OUTAGE_OR_TIMEOUT",
            Self::PrivacyPolicyViolation => "GITHUB_PRIVACY_POLICY_VIOLATION",
            Self::NonCloneOperationBlocked => "GITHUB_NON_CLONE_OPERATION_BLOCKED",
            Self::LiveActionBlocked => "GITHUB_LIVE_ACTION_BLOCKED",
            Self::RawSecretRejected => "GITHUB_RAW_SECRET_REJECTED",
        }
    }

    fn parse(token: &str) -> Result<Self, MockFixtureError> {
        match token {
            "GITHUB_MOCK_SUCCESS" => Ok(Self::MockSuccess),
            "GITHUB_AUTH_REQUIRED" => Ok(Self::AuthRequired),
            "GITHUB_SCOPE_DENIED" => Ok(Self::ScopeDenied),
            "GITHUB_RATE_LIMITED" => Ok(Self::RateLimited),
            "GITHUB_OUTAGE_OR_TIMEOUT" => Ok(Self::OutageOrTimeout),
            "GITHUB_PRIVACY_POLICY_VIOLATION" => Ok(Self::PrivacyPolicyViolation),
            "GITHUB_NON_CLONE_OPERATION_BLOCKED" => Ok(Self::NonCloneOperationBlocked),
            "GITHUB_LIVE_ACTION_BLOCKED" => Ok(Self::LiveActionBlocked),
            "GITHUB_RAW_SECRET_REJECTED" => Ok(Self::RawSecretRejected),
            other => Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                format!("unknown terminal classification token: {other}"),
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitHubRetryPolicyJitter {
    None,
}

impl GitHubRetryPolicyJitter {
    #[must_use]
    pub fn token(self) -> &'static str {
        match self {
            Self::None => "none",
        }
    }

    fn parse(token: &str) -> Result<Self, MockFixtureError> {
        match token {
            "none" => Ok(Self::None),
            other => Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                format!("non-`none` jitter rejected under fixture-only replay: {other}"),
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubRetryPolicyDraft {
    pub policy_id: String,
    pub max_attempts: u32,
    pub base_delay_ms: u32,
    pub multiplier_numerator: u32,
    pub multiplier_denominator: u32,
    pub max_delay_ms: u32,
    pub jitter: String,
    pub terminal_error_classes: Vec<String>,
    pub retriable_error_classes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubRetryPolicy {
    pub policy_id: String,
    pub max_attempts: u32,
    pub base_delay_ms: u32,
    pub multiplier_numerator: u32,
    pub multiplier_denominator: u32,
    pub max_delay_ms: u32,
    pub jitter: GitHubRetryPolicyJitter,
    pub terminal_error_classes: Vec<String>,
    pub retriable_error_classes: Vec<String>,
}

impl GitHubRetryPolicy {
    pub fn from_draft(draft: GitHubRetryPolicyDraft) -> Result<Self, MockFixtureError> {
        if draft.policy_id.is_empty() {
            return Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                "policy_id must be non-empty",
            ));
        }
        if draft.max_attempts < 1 || draft.max_attempts > 5 {
            return Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                "max_attempts must be in 1..=5",
            ));
        }
        if draft.multiplier_numerator == 0 || draft.multiplier_denominator == 0 {
            return Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                "multiplier_numerator and multiplier_denominator must be positive",
            ));
        }
        if draft.max_delay_ms < draft.base_delay_ms {
            return Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                "max_delay_ms must be >= base_delay_ms",
            ));
        }
        let jitter = GitHubRetryPolicyJitter::parse(&draft.jitter)?;
        scan_for_raw_credentials(&draft.policy_id, &[])?;
        for class in &draft.terminal_error_classes {
            scan_for_raw_credentials(class, &[])?;
        }
        for class in &draft.retriable_error_classes {
            scan_for_raw_credentials(class, &[])?;
        }
        Ok(Self {
            policy_id: draft.policy_id,
            max_attempts: draft.max_attempts,
            base_delay_ms: draft.base_delay_ms,
            multiplier_numerator: draft.multiplier_numerator,
            multiplier_denominator: draft.multiplier_denominator,
            max_delay_ms: draft.max_delay_ms,
            jitter,
            terminal_error_classes: draft.terminal_error_classes,
            retriable_error_classes: draft.retriable_error_classes,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubMockResponseDraft {
    pub step_index: u32,
    pub request_method: String,
    pub endpoint_class: String,
    pub http_status: u32,
    pub github_error_code: Option<String>,
    pub response_body_hash: String,
    pub rate_limit_remaining: Option<u32>,
    pub retry_after_ms: Option<u32>,
    pub source_commit_sha: Option<String>,
    pub redacted_body_preview: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubMockResponse {
    pub step_index: u32,
    pub request_method: GitHubMockRequestMethod,
    pub endpoint_class: GitHubMockEndpointClass,
    pub http_status: u32,
    pub github_error_code: Option<String>,
    pub response_body_hash: String,
    pub rate_limit_remaining: Option<u32>,
    pub retry_after_ms: Option<u32>,
    pub source_commit_sha: Option<String>,
    pub redacted_body_preview: Option<String>,
}

impl GitHubMockResponse {
    pub fn from_draft(draft: GitHubMockResponseDraft) -> Result<Self, MockFixtureError> {
        let request_method = GitHubMockRequestMethod::parse(&draft.request_method)?;
        let endpoint_class = GitHubMockEndpointClass::parse(&draft.endpoint_class)?;
        if draft.http_status < 100 || draft.http_status >= 600 {
            return Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                "http_status must be a valid HTTP status code in [100, 600)",
            ));
        }
        if draft.response_body_hash.is_empty() {
            return Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                "response_body_hash must be non-empty",
            ));
        }
        scan_for_raw_credentials(&draft.response_body_hash, &[])?;
        if let Some(error) = &draft.github_error_code {
            scan_for_raw_credentials(error, &[])?;
        }
        if let Some(sha) = &draft.source_commit_sha {
            scan_for_raw_credentials(sha, &[])?;
        }
        if let Some(preview) = &draft.redacted_body_preview {
            scan_for_raw_credentials(preview, &[])?;
        }
        Ok(Self {
            step_index: draft.step_index,
            request_method,
            endpoint_class,
            http_status: draft.http_status,
            github_error_code: draft.github_error_code,
            response_body_hash: draft.response_body_hash,
            rate_limit_remaining: draft.rate_limit_remaining,
            retry_after_ms: draft.retry_after_ms,
            source_commit_sha: draft.source_commit_sha,
            redacted_body_preview: draft.redacted_body_preview,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubMockScenarioDraft {
    pub scenario_id: String,
    pub adapter_mode: String,
    pub operation: String,
    pub request_id: String,
    pub source_repo_url_hash: String,
    pub source_ref: Option<String>,
    pub credential_ref_id: Option<String>,
    pub credential_fingerprint_hint: Option<String>,
    pub responses: Vec<GitHubMockResponseDraft>,
    pub retry_policy: GitHubRetryPolicyDraft,
    pub expected_terminal_classification: String,
    pub external_call_made: bool,
    pub github_mutation_made: bool,
    pub live_external_action: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubMockScenario {
    pub scenario_id: String,
    pub adapter_mode: GitHubAdapterMode,
    pub operation: GitHubMockOperation,
    pub request_id: String,
    pub source_repo_url_hash: String,
    pub source_ref: Option<String>,
    pub credential_ref_id: Option<String>,
    pub credential_fingerprint_hint: Option<String>,
    pub responses: Vec<GitHubMockResponse>,
    pub retry_policy: GitHubRetryPolicy,
    pub expected_terminal_classification: GitHubMockTerminalClassification,
    pub external_call_made: bool,
    pub github_mutation_made: bool,
    pub live_external_action: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubMockReplayEvidence {
    pub scenario_id: String,
    pub adapter_mode: GitHubAdapterMode,
    pub operation_class: String,
    pub request_id: String,
    pub source_repo_url_hash: String,
    pub source_ref: Option<String>,
    pub source_commit_sha: Option<String>,
    pub attempt_count: u32,
    pub retry_count: u32,
    pub selected_backoff_schedule_ms: Vec<u32>,
    pub terminal_classification: GitHubMockTerminalClassification,
    pub rate_limit_remaining: Option<u32>,
    pub credential_ref_id: Option<String>,
    pub credential_fingerprint_hint: Option<String>,
    pub response_hashes: Vec<String>,
    pub audit_event_ids: Vec<String>,
    pub external_call_made: bool,
    pub external_side_effect_made: bool,
    pub github_mutation_made: bool,
    pub live_external_action: bool,
    pub no_raw_secret_observed: bool,
    pub canonical_json: String,
    pub evidence_sha256: String,
}

pub fn replay_mock_http(
    scenario: &GitHubMockScenario,
) -> Result<GitHubMockReplayEvidence, MockFixtureError> {
    if scenario.responses.len() as u32 > scenario.retry_policy.max_attempts {
        return Err(MockFixtureError::new(
            "GITHUB_NON_CLONE_OPERATION_BLOCKED",
            format!(
                "scenario response count {} exceeds max_attempts {}",
                scenario.responses.len(),
                scenario.retry_policy.max_attempts
            ),
        ));
    }

    let mut selected_delays: Vec<u32> = Vec::new();
    let mut response_hashes: Vec<String> = Vec::new();
    let mut audit_event_ids: Vec<String> = Vec::new();
    let mut last_rate_limit: Option<u32> = None;
    let mut last_commit: Option<String> = None;
    let mut terminal: Option<GitHubMockTerminalClassification> = None;

    let total = scenario.responses.len();
    for (idx, response) in scenario.responses.iter().enumerate() {
        response_hashes.push(response.response_body_hash.clone());
        audit_event_ids.push(format!(
            "audit_github_mock_attempt_{}_step_{}",
            scenario.scenario_id, response.step_index
        ));
        if response.rate_limit_remaining.is_some() {
            last_rate_limit = response.rate_limit_remaining;
        }
        if response.source_commit_sha.is_some() {
            last_commit = response.source_commit_sha.clone();
        }

        let class_token = classification_token_for_response(response);
        let class = GitHubMockTerminalClassification::parse(&class_token)?;
        let is_terminal_class = scenario
            .retry_policy
            .terminal_error_classes
            .iter()
            .any(|c| c == class.token());
        let is_retriable_class = scenario
            .retry_policy
            .retriable_error_classes
            .iter()
            .any(|c| c == class.token());

        let is_last = idx + 1 == total;
        if is_terminal_class {
            terminal = Some(class);
            break;
        }
        if !is_retriable_class {
            return Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                format!(
                    "response classification {} is neither terminal nor retriable per scenario policy",
                    class.token()
                ),
            ));
        }
        if !is_last {
            // attempt index for delay before next attempt: n = idx + 1 (1-based)
            let delay = compute_delay_ms(
                &scenario.retry_policy,
                (idx as u32) + 1,
                response.retry_after_ms,
            );
            selected_delays.push(delay);
        } else {
            // last response is retriable but no further attempts; treat the retriable class as terminal
            terminal = Some(class);
        }
    }

    let terminal_classification = terminal.ok_or_else(|| {
        MockFixtureError::new(
            "GITHUB_NON_CLONE_OPERATION_BLOCKED",
            "scenario produced no terminal classification",
        )
    })?;

    if terminal_classification != scenario.expected_terminal_classification {
        return Err(MockFixtureError::new(
            "GITHUB_NON_CLONE_OPERATION_BLOCKED",
            format!(
                "terminal classification {} does not match expected {}",
                terminal_classification.token(),
                scenario.expected_terminal_classification.token()
            ),
        ));
    }

    let attempt_count = response_hashes.len() as u32;
    let retry_count = attempt_count.saturating_sub(1);

    let canonical_json = canonical_evidence_json(
        scenario,
        &response_hashes,
        &audit_event_ids,
        attempt_count,
        retry_count,
        &selected_delays,
        terminal_classification,
        last_rate_limit,
        last_commit.as_deref(),
    );
    let evidence_sha256 = sha256_hex(canonical_json.as_bytes());

    Ok(GitHubMockReplayEvidence {
        scenario_id: scenario.scenario_id.clone(),
        adapter_mode: scenario.adapter_mode,
        operation_class: "clone-only".to_string(),
        request_id: scenario.request_id.clone(),
        source_repo_url_hash: scenario.source_repo_url_hash.clone(),
        source_ref: scenario.source_ref.clone(),
        source_commit_sha: last_commit,
        attempt_count,
        retry_count,
        selected_backoff_schedule_ms: selected_delays,
        terminal_classification,
        rate_limit_remaining: last_rate_limit,
        credential_ref_id: scenario.credential_ref_id.clone(),
        credential_fingerprint_hint: scenario.credential_fingerprint_hint.clone(),
        response_hashes,
        audit_event_ids,
        external_call_made: false,
        external_side_effect_made: false,
        github_mutation_made: false,
        live_external_action: false,
        no_raw_secret_observed: true,
        canonical_json,
        evidence_sha256,
    })
}

fn classification_token_for_response(response: &GitHubMockResponse) -> String {
    if let Some(code) = &response.github_error_code {
        return code.clone();
    }
    match response.http_status {
        200 | 304 => "GITHUB_MOCK_SUCCESS".to_string(),
        401 => "GITHUB_AUTH_REQUIRED".to_string(),
        403 => "GITHUB_SCOPE_DENIED".to_string(),
        408 | 502 | 503 | 504 => "GITHUB_OUTAGE_OR_TIMEOUT".to_string(),
        _ => "GITHUB_OUTAGE_OR_TIMEOUT".to_string(),
    }
}

fn compute_delay_ms(
    policy: &GitHubRetryPolicy,
    attempt_n: u32,
    retry_after_ms: Option<u32>,
) -> u32 {
    let mut numerator = u64::from(policy.base_delay_ms);
    let mut denominator: u64 = 1;
    let exponent = attempt_n.saturating_sub(0);
    for _ in 0..exponent {
        numerator = numerator.saturating_mul(u64::from(policy.multiplier_numerator));
        denominator = denominator.saturating_mul(u64::from(policy.multiplier_denominator));
    }
    let computed = (numerator / denominator).min(u64::from(policy.max_delay_ms)) as u32;
    if let Some(override_ms) = retry_after_ms {
        if override_ms < policy.max_delay_ms {
            return override_ms;
        }
    }
    computed
}

fn canonical_evidence_json(
    scenario: &GitHubMockScenario,
    response_hashes: &[String],
    audit_event_ids: &[String],
    attempt_count: u32,
    retry_count: u32,
    selected_delays: &[u32],
    terminal: GitHubMockTerminalClassification,
    last_rate_limit: Option<u32>,
    last_commit: Option<&str>,
) -> String {
    // Sorted-key JSON; this set excludes the `evidence_sha256` and `canonical_json` fields by construction.
    let mut out = String::new();
    out.push('{');
    push_kv_str(
        &mut out,
        "adapter_mode",
        scenario.adapter_mode.token(),
        false,
    );
    push_kv_u32(&mut out, "attempt_count", attempt_count);
    push_kv_string_array(&mut out, "audit_event_ids", audit_event_ids);
    push_kv_opt_str(
        &mut out,
        "credential_fingerprint_hint",
        scenario.credential_fingerprint_hint.as_deref(),
    );
    push_kv_opt_str(
        &mut out,
        "credential_ref_id",
        scenario.credential_ref_id.as_deref(),
    );
    push_kv_bool(&mut out, "external_call_made", false);
    push_kv_bool(&mut out, "external_side_effect_made", false);
    push_kv_bool(&mut out, "github_mutation_made", false);
    push_kv_bool(&mut out, "live_external_action", false);
    push_kv_bool(&mut out, "no_raw_secret_observed", true);
    push_kv_str(&mut out, "operation_class", "clone-only", false);
    push_kv_opt_u32(&mut out, "rate_limit_remaining", last_rate_limit);
    push_kv_str(&mut out, "request_id", &scenario.request_id, false);
    push_kv_string_array(&mut out, "response_hashes", response_hashes);
    push_kv_u32(&mut out, "retry_count", retry_count);
    push_kv_str(&mut out, "scenario_id", &scenario.scenario_id, false);
    push_kv_u32_array(&mut out, "selected_backoff_schedule_ms", selected_delays);
    push_kv_opt_str(&mut out, "source_commit_sha", last_commit);
    push_kv_opt_str(&mut out, "source_ref", scenario.source_ref.as_deref());
    push_kv_str(
        &mut out,
        "source_repo_url_hash",
        &scenario.source_repo_url_hash,
        false,
    );
    push_kv_str(&mut out, "terminal_classification", terminal.token(), true);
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

fn push_kv_u32(out: &mut String, key: &str, value: u32) {
    out.push('"');
    out.push_str(key);
    out.push_str("\":");
    out.push_str(&value.to_string());
    out.push(',');
}

fn push_kv_opt_u32(out: &mut String, key: &str, value: Option<u32>) {
    out.push('"');
    out.push_str(key);
    out.push_str("\":");
    match value {
        Some(v) => out.push_str(&v.to_string()),
        None => out.push_str("null"),
    }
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

fn push_kv_u32_array(out: &mut String, key: &str, values: &[u32]) {
    out.push('"');
    out.push_str(key);
    out.push_str("\":[");
    for (idx, v) in values.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(&v.to_string());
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

impl GitHubMockScenario {
    pub fn from_draft(draft: GitHubMockScenarioDraft) -> Result<Self, MockFixtureError> {
        if draft.external_call_made || draft.live_external_action {
            return Err(MockFixtureError::new(
                "GITHUB_LIVE_ACTION_BLOCKED",
                "external_call_made and live_external_action must be false in fixture scenarios",
            ));
        }
        if draft.github_mutation_made {
            return Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                "github_mutation_made must be false in fixture scenarios",
            ));
        }
        if draft.adapter_mode != "mock-http" {
            return Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                "adapter_mode must be `mock-http` for mock fixture scenarios",
            ));
        }
        if draft.scenario_id.is_empty() {
            return Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                "scenario_id must be non-empty",
            ));
        }
        if draft.request_id.is_empty() {
            return Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                "request_id must be non-empty",
            ));
        }
        if draft.source_repo_url_hash.is_empty() {
            return Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                "source_repo_url_hash must be non-empty",
            ));
        }
        if draft.responses.is_empty() {
            return Err(MockFixtureError::new(
                "GITHUB_NON_CLONE_OPERATION_BLOCKED",
                "scenario must include at least one response",
            ));
        }

        let scan_fields: Vec<&str> = std::iter::once(draft.scenario_id.as_str())
            .chain(std::iter::once(draft.request_id.as_str()))
            .chain(std::iter::once(draft.source_repo_url_hash.as_str()))
            .chain(draft.source_ref.as_deref())
            .chain(draft.credential_ref_id.as_deref())
            .chain(draft.credential_fingerprint_hint.as_deref())
            .collect();
        for field in scan_fields {
            scan_for_raw_credentials(field, &[])?;
        }

        let operation = GitHubMockOperation::parse(&draft.operation)?;
        let expected_terminal_classification =
            GitHubMockTerminalClassification::parse(&draft.expected_terminal_classification)?;
        let retry_policy = GitHubRetryPolicy::from_draft(draft.retry_policy)?;

        let mut responses = Vec::with_capacity(draft.responses.len());
        for response_draft in draft.responses {
            responses.push(GitHubMockResponse::from_draft(response_draft)?);
        }

        Ok(Self {
            scenario_id: draft.scenario_id,
            adapter_mode: GitHubAdapterMode::MockHttp,
            operation,
            request_id: draft.request_id,
            source_repo_url_hash: draft.source_repo_url_hash,
            source_ref: draft.source_ref,
            credential_ref_id: draft.credential_ref_id,
            credential_fingerprint_hint: draft.credential_fingerprint_hint,
            responses,
            retry_policy,
            expected_terminal_classification,
            external_call_made: false,
            github_mutation_made: false,
            live_external_action: false,
        })
    }
}
