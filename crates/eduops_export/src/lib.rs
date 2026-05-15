#![forbid(unsafe_code)]

//! Constrained fixture-local export type contract per
//! `docs/02-design-planning/exporter-implementation-specification.md`.
//!
//! This crate authors only fixture-local types, manifest-only adapter behavior,
//! and fail-closed safety guards. No real DOCX/HWPX writer is invoked; no host
//! process executes; no live external action is performed.

pub const EXPORT_MANIFEST_SCHEMA_VERSION: &str = "eduops.export.manifest.v1";

pub trait ExportAdapter {
    fn adapter_id(&self) -> &'static str;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportError {
    pub code: String,
    pub message: String,
}

impl ExportError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportTargetFormat {
    ManifestOnly,
    Hwpx,
    Docx,
}

impl ExportTargetFormat {
    pub fn token(self) -> &'static str {
        match self {
            Self::ManifestOnly => "manifest_only",
            Self::Hwpx => "hwpx",
            Self::Docx => "docx",
        }
    }

    pub fn parse(value: &str) -> Result<Self, ExportError> {
        match value {
            "manifest_only" => Ok(Self::ManifestOnly),
            "hwpx" => Ok(Self::Hwpx),
            "docx" => Ok(Self::Docx),
            other => Err(ExportError::new(
                "EXPORT_TARGET_FORMAT_UNSUPPORTED",
                format!("target_format `{other}` is not a supported fixture-local format"),
            )),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportWriterProfile {
    CanonicalHwpxGeneratorStub,
    CanonicalDocxThenHwpxConverter,
    HancomAutomation,
    LibreofficeUno,
    ServerSideConverter,
}

impl ExportWriterProfile {
    pub fn token(self) -> &'static str {
        match self {
            Self::CanonicalHwpxGeneratorStub => "canonical_hwpx_generator_stub",
            Self::CanonicalDocxThenHwpxConverter => "canonical_docx_then_hwpx_converter",
            Self::HancomAutomation => "hancom_automation",
            Self::LibreofficeUno => "libreoffice_uno",
            Self::ServerSideConverter => "server_side_converter",
        }
    }

    pub fn parse(value: &str) -> Result<Self, ExportError> {
        match value {
            "canonical_hwpx_generator_stub" => Ok(Self::CanonicalHwpxGeneratorStub),
            "canonical_docx_then_hwpx_converter" => Ok(Self::CanonicalDocxThenHwpxConverter),
            "hancom_automation" => Ok(Self::HancomAutomation),
            "libreoffice_uno" => Ok(Self::LibreofficeUno),
            "server_side_converter" => Ok(Self::ServerSideConverter),
            other => Err(ExportError::new(
                "EXPORT_WRITER_PROFILE_UNKNOWN",
                format!("writer_profile `{other}` is not a known profile"),
            )),
        }
    }

    /// Returns true if the profile is executable under Ralph's constrained scope.
    pub fn is_executable_under_ralph(self) -> bool {
        matches!(self, Self::CanonicalHwpxGeneratorStub)
    }

    /// Returns true if the profile would require a host process invocation.
    pub fn requires_host_process(self) -> bool {
        matches!(
            self,
            Self::CanonicalDocxThenHwpxConverter | Self::HancomAutomation | Self::LibreofficeUno
        )
    }

    /// Returns true if the profile would require live external action.
    pub fn requires_live_external_action(self) -> bool {
        matches!(self, Self::ServerSideConverter)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportRedactionProfile {
    StudentVisible,
    ReviewerVisible,
    InternalReview,
}

impl ExportRedactionProfile {
    pub fn token(self) -> &'static str {
        match self {
            Self::StudentVisible => "student_visible",
            Self::ReviewerVisible => "reviewer_visible",
            Self::InternalReview => "internal_review",
        }
    }

    pub fn parse(value: &str) -> Result<Self, ExportError> {
        match value {
            "student_visible" => Ok(Self::StudentVisible),
            "reviewer_visible" => Ok(Self::ReviewerVisible),
            "internal_review" => Ok(Self::InternalReview),
            other => Err(ExportError::new(
                "EXPORT_REDACTION_PROFILE_UNKNOWN",
                format!("redaction_profile `{other}` is not a known profile"),
            )),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFallbackPolicy {
    ManifestOnly,
    WarnAndManifest,
    FailClosed,
}

impl ExportFallbackPolicy {
    pub fn token(self) -> &'static str {
        match self {
            Self::ManifestOnly => "manifest_only",
            Self::WarnAndManifest => "warn_and_manifest",
            Self::FailClosed => "fail_closed",
        }
    }

    pub fn parse(value: &str) -> Result<Self, ExportError> {
        match value {
            "manifest_only" => Ok(Self::ManifestOnly),
            "warn_and_manifest" => Ok(Self::WarnAndManifest),
            "fail_closed" => Ok(Self::FailClosed),
            other => Err(ExportError::new(
                "EXPORT_FALLBACK_POLICY_UNKNOWN",
                format!("fallback_policy `{other}` is not a known policy"),
            )),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportResultStatus {
    SucceededWithWarnings,
    FailedClosed,
    Unsupported,
}

impl ExportResultStatus {
    pub fn token(self) -> &'static str {
        match self {
            Self::SucceededWithWarnings => "succeeded_with_warnings",
            Self::FailedClosed => "failed_closed",
            Self::Unsupported => "unsupported",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportArtifactKind {
    ManifestJson,
    PlaceholderHwpx,
    PlaceholderDocx,
    FallbackMarkdown,
}

impl ExportArtifactKind {
    pub fn token(self) -> &'static str {
        match self {
            Self::ManifestJson => "manifest_json",
            Self::PlaceholderHwpx => "placeholder_hwpx",
            Self::PlaceholderDocx => "placeholder_docx",
            Self::FallbackMarkdown => "fallback_markdown",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportWarningCode {
    ProfileDeferred,
    LiveExternalBlocked,
    HostProcessBlocked,
    UnsupportedBlock,
    FontFallbackDeclared,
    TableOverflowWarning,
    ImagePlaceholderDeclared,
    CodeMonospaceFallback,
    CitationRewriteDeferred,
    DemoClaimBlocked,
    ManifestHashMismatch,
    RawSecretRejected,
}

impl ExportWarningCode {
    pub fn code(self) -> &'static str {
        match self {
            Self::ProfileDeferred => "EXPORT_PROFILE_DEFERRED",
            Self::LiveExternalBlocked => "EXPORT_LIVE_EXTERNAL_BLOCKED",
            Self::HostProcessBlocked => "EXPORT_HOST_PROCESS_BLOCKED",
            Self::UnsupportedBlock => "EXPORT_UNSUPPORTED_BLOCK",
            Self::FontFallbackDeclared => "EXPORT_FONT_FALLBACK_DECLARED",
            Self::TableOverflowWarning => "EXPORT_TABLE_OVERFLOW_WARNING",
            Self::ImagePlaceholderDeclared => "EXPORT_IMAGE_PLACEHOLDER_DECLARED",
            Self::CodeMonospaceFallback => "EXPORT_CODE_MONOSPACE_FALLBACK",
            Self::CitationRewriteDeferred => "EXPORT_CITATION_REWRITE_DEFERRED",
            Self::DemoClaimBlocked => "EXPORT_DEMO_CLAIM_BLOCKED",
            Self::ManifestHashMismatch => "EXPORT_MANIFEST_HASH_MISMATCH",
            Self::RawSecretRejected => "EXPORT_RAW_SECRET_REJECTED",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportRequestDraft {
    pub request_id: String,
    pub source_document_id: String,
    pub source_commit_sha: String,
    pub block_schema_version: String,
    pub canonical_document_hash: String,
    pub target_format: String,
    pub writer_profile: String,
    pub locale_profile: String,
    pub font_profile: String,
    pub redaction_profile: String,
    pub fallback_policy: String,
    pub template_id: String,
    pub template_version: String,
    pub requested_by_role: String,
    pub live_external_action: bool,
    pub host_process_allowed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportRequest {
    pub request_id: String,
    pub source_document_id: String,
    pub source_commit_sha: String,
    pub block_schema_version: String,
    pub canonical_document_hash: String,
    pub target_format: ExportTargetFormat,
    pub writer_profile: ExportWriterProfile,
    pub locale_profile: String,
    pub font_profile: String,
    pub redaction_profile: ExportRedactionProfile,
    pub fallback_policy: ExportFallbackPolicy,
    pub template_id: String,
    pub template_version: String,
    pub requested_by_role: String,
    pub live_external_action: bool,
    pub host_process_allowed: bool,
}

impl ExportRequest {
    pub fn from_draft(draft: ExportRequestDraft) -> Result<Self, ExportError> {
        require_field("request_id", &draft.request_id)?;
        require_field("source_document_id", &draft.source_document_id)?;
        require_field("source_commit_sha", &draft.source_commit_sha)?;
        require_field("block_schema_version", &draft.block_schema_version)?;
        require_field("canonical_document_hash", &draft.canonical_document_hash)?;
        require_field("target_format", &draft.target_format)?;
        require_field("writer_profile", &draft.writer_profile)?;
        require_field("locale_profile", &draft.locale_profile)?;
        require_field("font_profile", &draft.font_profile)?;
        require_field("redaction_profile", &draft.redaction_profile)?;
        require_field("fallback_policy", &draft.fallback_policy)?;
        require_field("template_id", &draft.template_id)?;
        require_field("template_version", &draft.template_version)?;
        require_field("requested_by_role", &draft.requested_by_role)?;

        if draft.live_external_action {
            return Err(ExportError::new(
                "EXPORT_LIVE_EXTERNAL_BLOCKED",
                "live_external_action must be false under Ralph constrained scope",
            ));
        }
        if draft.host_process_allowed {
            return Err(ExportError::new(
                "EXPORT_HOST_PROCESS_BLOCKED",
                "host_process_allowed must be false under Ralph constrained scope",
            ));
        }

        let target_format = ExportTargetFormat::parse(&draft.target_format)?;
        let writer_profile = ExportWriterProfile::parse(&draft.writer_profile)?;
        let redaction_profile = ExportRedactionProfile::parse(&draft.redaction_profile)?;
        let fallback_policy = ExportFallbackPolicy::parse(&draft.fallback_policy)?;

        Ok(Self {
            request_id: draft.request_id,
            source_document_id: draft.source_document_id,
            source_commit_sha: draft.source_commit_sha,
            block_schema_version: draft.block_schema_version,
            canonical_document_hash: draft.canonical_document_hash,
            target_format,
            writer_profile,
            locale_profile: draft.locale_profile,
            font_profile: draft.font_profile,
            redaction_profile,
            fallback_policy,
            template_id: draft.template_id,
            template_version: draft.template_version,
            requested_by_role: draft.requested_by_role,
            live_external_action: false,
            host_process_allowed: false,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportArtifactDraft {
    pub artifact_id: String,
    pub artifact_kind: ExportArtifactKind,
    pub target_format: ExportTargetFormat,
    pub path_hint: String,
    pub sha256: String,
    pub byte_length: u64,
    pub derived_from_block_ids: Vec<String>,
    pub placeholder: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportArtifact {
    pub artifact_id: String,
    pub artifact_kind: ExportArtifactKind,
    pub target_format: ExportTargetFormat,
    pub path_hint: String,
    pub sha256: String,
    pub byte_length: u64,
    pub derived_from_block_ids: Vec<String>,
    pub placeholder: bool,
}

impl ExportArtifact {
    pub fn from_draft(draft: ExportArtifactDraft) -> Result<Self, ExportError> {
        require_field("artifact_id", &draft.artifact_id)?;
        require_field("path_hint", &draft.path_hint)?;
        require_field("sha256", &draft.sha256)?;
        if !matches!(draft.target_format, ExportTargetFormat::ManifestOnly) && !draft.placeholder {
            return Err(ExportError::new(
                "EXPORT_PLACEHOLDER_REQUIRED",
                "non-manifest hwpx/docx artifact must be placeholder=true",
            ));
        }
        Ok(Self {
            artifact_id: draft.artifact_id,
            artifact_kind: draft.artifact_kind,
            target_format: draft.target_format,
            path_hint: draft.path_hint,
            sha256: draft.sha256,
            byte_length: draft.byte_length,
            derived_from_block_ids: draft.derived_from_block_ids,
            placeholder: draft.placeholder,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportArtifactHashEntry {
    pub artifact_id: String,
    pub sha256: String,
    pub byte_length: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportWarning {
    pub code: ExportWarningCode,
    pub reason: String,
    pub audit_event_id: String,
}

impl ExportWarning {
    pub fn new(
        code: ExportWarningCode,
        reason: impl Into<String>,
        audit_event_id: impl Into<String>,
    ) -> Self {
        Self {
            code,
            reason: reason.into(),
            audit_event_id: audit_event_id.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportUnsupportedBlock {
    pub block_id: String,
    pub block_kind: String,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportFallbackArtifact {
    pub artifact_id: String,
    pub fallback_kind: ExportArtifactKind,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportManifest {
    pub manifest_schema_version: String,
    pub request_id: String,
    pub source_document_id: String,
    pub source_commit_sha: String,
    pub block_schema_version: String,
    pub canonical_document_hash: String,
    pub template_id: String,
    pub template_version: String,
    pub writer_profile: ExportWriterProfile,
    pub target_format: ExportTargetFormat,
    pub locale_profile: String,
    pub font_profile: String,
    pub redaction_profile: ExportRedactionProfile,
    pub artifact_hashes: Vec<ExportArtifactHashEntry>,
    pub warnings: Vec<ExportWarning>,
    pub unsupported_blocks: Vec<ExportUnsupportedBlock>,
    pub fallback_artifacts: Vec<ExportFallbackArtifact>,
    pub audit_event_ids: Vec<String>,
    pub external_call_made: bool,
    pub host_process_invoked: bool,
    pub live_external_action: bool,
    pub demo_claim_made: bool,
    pub canonical_json: String,
    pub manifest_sha256: String,
}

impl ExportManifest {
    /// Placeholder constructor for type-contract tests only. M8-T2 will replace
    /// this with the deterministic manifest-only fixture adapter.
    pub fn placeholder_for_test(request: &ExportRequest) -> Self {
        Self {
            manifest_schema_version: EXPORT_MANIFEST_SCHEMA_VERSION.to_string(),
            request_id: request.request_id.clone(),
            source_document_id: request.source_document_id.clone(),
            source_commit_sha: request.source_commit_sha.clone(),
            block_schema_version: request.block_schema_version.clone(),
            canonical_document_hash: request.canonical_document_hash.clone(),
            template_id: request.template_id.clone(),
            template_version: request.template_version.clone(),
            writer_profile: request.writer_profile,
            target_format: request.target_format,
            locale_profile: request.locale_profile.clone(),
            font_profile: request.font_profile.clone(),
            redaction_profile: request.redaction_profile,
            artifact_hashes: Vec::new(),
            warnings: Vec::new(),
            unsupported_blocks: Vec::new(),
            fallback_artifacts: Vec::new(),
            audit_event_ids: Vec::new(),
            external_call_made: false,
            host_process_invoked: false,
            live_external_action: false,
            demo_claim_made: false,
            canonical_json: String::new(),
            manifest_sha256: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportResultDraft {
    pub request_id: String,
    pub status: ExportResultStatus,
    pub manifest: ExportManifest,
    pub artifacts: Vec<ExportArtifact>,
    pub warnings: Vec<ExportWarning>,
    pub diagnostics: Vec<String>,
    pub external_call_made: bool,
    pub host_process_invoked: bool,
    pub demo_claim_made: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportResult {
    pub request_id: String,
    pub status: ExportResultStatus,
    pub manifest: ExportManifest,
    pub artifacts: Vec<ExportArtifact>,
    pub warnings: Vec<ExportWarning>,
    pub diagnostics: Vec<String>,
    pub external_call_made: bool,
    pub host_process_invoked: bool,
    pub demo_claim_made: bool,
}

impl ExportResult {
    pub fn from_draft(draft: ExportResultDraft) -> Result<Self, ExportError> {
        require_field("request_id", &draft.request_id)?;
        if draft.external_call_made {
            return Err(ExportError::new(
                "EXPORT_LIVE_EXTERNAL_BLOCKED",
                "external_call_made must be false under Ralph constrained scope",
            ));
        }
        if draft.host_process_invoked {
            return Err(ExportError::new(
                "EXPORT_HOST_PROCESS_BLOCKED",
                "host_process_invoked must be false under Ralph constrained scope",
            ));
        }
        if draft.demo_claim_made {
            return Err(ExportError::new(
                "EXPORT_DEMO_CLAIM_BLOCKED",
                "demo_claim_made must be false under Ralph constrained scope",
            ));
        }
        Ok(Self {
            request_id: draft.request_id,
            status: draft.status,
            manifest: draft.manifest,
            artifacts: draft.artifacts,
            warnings: draft.warnings,
            diagnostics: draft.diagnostics,
            external_call_made: false,
            host_process_invoked: false,
            demo_claim_made: false,
        })
    }
}

fn require_field(name: &str, value: &str) -> Result<(), ExportError> {
    if value.trim().is_empty() {
        return Err(ExportError::new(
            "EXPORT_REQUIRED_FIELD_MISSING",
            format!("required field `{name}` is empty"),
        ));
    }
    Ok(())
}
