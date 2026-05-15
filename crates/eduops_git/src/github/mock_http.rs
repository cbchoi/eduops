#![forbid(unsafe_code)]

use super::clone_evidence::{GitHubCredentialLeakage, scan_for_raw_credentials};
use super::mode_gate::GitHubAdapterMode;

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
