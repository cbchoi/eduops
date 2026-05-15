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
    /// Placeholder constructor for type-contract tests only. The deterministic
    /// manifest-only fixture adapter `assemble_manifest_only` is the production
    /// path for non-test code.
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
pub enum ExportSecretLeakage {
    CredentialShapedValue { reason: String },
    DenylistEntryObserved { reason: String },
}

/// Pure invariant scanner. Rejects credential-shaped values (GitHub PAT prefix
/// or URL credential form) and any case-insensitive denylist substring.
/// Never echoes the raw matching value in the rejection reason.
pub fn scan_for_raw_export_secrets(
    text: &str,
    denylist: &[String],
) -> Result<(), ExportSecretLeakage> {
    if text.contains("ghp_") {
        return Err(ExportSecretLeakage::CredentialShapedValue {
            reason: "github personal access token prefix observed".to_string(),
        });
    }
    if text.contains("github_pat_") {
        return Err(ExportSecretLeakage::CredentialShapedValue {
            reason: "github fine-grained PAT prefix observed".to_string(),
        });
    }
    if let Some(scheme_idx) = text.find("://") {
        let tail = &text[scheme_idx + 3..];
        if let Some(at_idx) = tail.find('@') {
            let userinfo = &tail[..at_idx];
            if userinfo.contains(':') {
                return Err(ExportSecretLeakage::CredentialShapedValue {
                    reason: "URL credential form `user:token@host` observed".to_string(),
                });
            }
        }
    }
    let lower = text.to_ascii_lowercase();
    for entry in denylist {
        let entry_lower = entry.to_ascii_lowercase();
        if !entry_lower.is_empty() && lower.contains(&entry_lower) {
            return Err(ExportSecretLeakage::DenylistEntryObserved {
                reason: "denylist entry substring observed".to_string(),
            });
        }
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportFixtureBlock {
    pub block_id: String,
    pub block_kind: String,
    pub content_hash: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportFixtureDocument {
    pub blocks: Vec<ExportFixtureBlock>,
}

const SUPPORTED_BLOCK_KINDS: &[&str] =
    &["heading", "paragraph", "code", "table", "image", "citation"];

/// Assemble a fixture-local manifest-only `ExportResult` from a request and a
/// fixture canonical document. This path is purely in-process: no host process
/// is invoked, no external call is made, no real DOCX/HWPX writer is invoked.
///
/// Per the constrained spec, only the `canonical_hwpx_generator_stub` writer
/// profile is executable here. Deferred or prohibited profiles fail closed
/// before any artifact is constructed — those guards are exercised in M8-T3.
pub fn assemble_manifest_only(
    request: &ExportRequest,
    document: &ExportFixtureDocument,
) -> Result<ExportResult, ExportError> {
    if !request.writer_profile.is_executable_under_ralph() {
        let code = if request.writer_profile.requires_live_external_action() {
            "EXPORT_LIVE_EXTERNAL_BLOCKED"
        } else if request.writer_profile.requires_host_process() {
            "EXPORT_HOST_PROCESS_BLOCKED"
        } else {
            "EXPORT_PROFILE_DEFERRED"
        };
        return Err(ExportError::new(
            code,
            format!(
                "writer profile `{}` is not executable under Ralph constrained scope",
                request.writer_profile.token()
            ),
        ));
    }

    for field in [
        &request.request_id,
        &request.source_document_id,
        &request.template_id,
        &request.template_version,
        &request.locale_profile,
        &request.font_profile,
        &request.requested_by_role,
    ] {
        if let Err(leakage) = scan_for_raw_export_secrets(field, &[]) {
            return Err(ExportError::new(
                "EXPORT_RAW_SECRET_REJECTED",
                match leakage {
                    ExportSecretLeakage::CredentialShapedValue { reason } => reason,
                    ExportSecretLeakage::DenylistEntryObserved { reason } => reason,
                },
            ));
        }
    }

    let mut warnings: Vec<ExportWarning> = Vec::new();
    let mut unsupported_blocks: Vec<ExportUnsupportedBlock> = Vec::new();
    let mut supported_block_ids: Vec<String> = Vec::new();

    for block in &document.blocks {
        if SUPPORTED_BLOCK_KINDS.contains(&block.block_kind.as_str()) {
            supported_block_ids.push(block.block_id.clone());
            match block.block_kind.as_str() {
                "code" => warnings.push(ExportWarning::new(
                    ExportWarningCode::CodeMonospaceFallback,
                    format!(
                        "code block `{}` rendered with monospace fallback",
                        block.block_id
                    ),
                    format!(
                        "audit_export_warning_code_{}_{}",
                        request.request_id, block.block_id
                    ),
                )),
                "image" => warnings.push(ExportWarning::new(
                    ExportWarningCode::ImagePlaceholderDeclared,
                    format!(
                        "image block `{}` represented as placeholder",
                        block.block_id
                    ),
                    format!(
                        "audit_export_warning_image_{}_{}",
                        request.request_id, block.block_id
                    ),
                )),
                "table" => warnings.push(ExportWarning::new(
                    ExportWarningCode::TableOverflowWarning,
                    format!("table block `{}` may overflow page bounds", block.block_id),
                    format!(
                        "audit_export_warning_table_{}_{}",
                        request.request_id, block.block_id
                    ),
                )),
                "citation" => warnings.push(ExportWarning::new(
                    ExportWarningCode::CitationRewriteDeferred,
                    format!("citation block `{}` rewrite deferred", block.block_id),
                    format!(
                        "audit_export_warning_citation_{}_{}",
                        request.request_id, block.block_id
                    ),
                )),
                _ => {}
            }
        } else {
            unsupported_blocks.push(ExportUnsupportedBlock {
                block_id: block.block_id.clone(),
                block_kind: block.block_kind.clone(),
                reason: format!(
                    "block kind `{}` is not represented under constrained fixture profile",
                    block.block_kind
                ),
            });
            warnings.push(ExportWarning::new(
                ExportWarningCode::UnsupportedBlock,
                format!(
                    "block `{}` of kind `{}` is unsupported",
                    block.block_id, block.block_kind
                ),
                format!(
                    "audit_export_warning_unsupported_{}_{}",
                    request.request_id, block.block_id
                ),
            ));
        }
    }

    let mut artifacts: Vec<ExportArtifact> = Vec::new();
    let mut fallback_records: Vec<ExportFallbackArtifact> = Vec::new();

    if matches!(request.target_format, ExportTargetFormat::Hwpx) {
        let payload = format!(
            "placeholder-hwpx:{}:{}",
            request.request_id, request.canonical_document_hash
        );
        let sha = sha256_hex(payload.as_bytes());
        artifacts.push(ExportArtifact {
            artifact_id: format!("art_{}_placeholder_hwpx", request.request_id),
            artifact_kind: ExportArtifactKind::PlaceholderHwpx,
            target_format: ExportTargetFormat::Hwpx,
            path_hint: "fixture/placeholder.hwpx.json".to_string(),
            sha256: sha,
            byte_length: payload.len() as u64,
            derived_from_block_ids: supported_block_ids.clone(),
            placeholder: true,
        });
    }

    if matches!(request.target_format, ExportTargetFormat::Docx) {
        let payload = format!(
            "placeholder-docx:{}:{}",
            request.request_id, request.canonical_document_hash
        );
        let sha = sha256_hex(payload.as_bytes());
        artifacts.push(ExportArtifact {
            artifact_id: format!("art_{}_placeholder_docx", request.request_id),
            artifact_kind: ExportArtifactKind::PlaceholderDocx,
            target_format: ExportTargetFormat::Docx,
            path_hint: "fixture/placeholder.docx.json".to_string(),
            sha256: sha,
            byte_length: payload.len() as u64,
            derived_from_block_ids: supported_block_ids.clone(),
            placeholder: true,
        });
    }

    if matches!(
        request.fallback_policy,
        ExportFallbackPolicy::WarnAndManifest
    ) {
        let payload = format!(
            "fallback-markdown:{}:{}",
            request.request_id, request.canonical_document_hash
        );
        let sha = sha256_hex(payload.as_bytes());
        let artifact_id = format!("art_{}_fallback_markdown", request.request_id);
        artifacts.push(ExportArtifact {
            artifact_id: artifact_id.clone(),
            artifact_kind: ExportArtifactKind::FallbackMarkdown,
            target_format: ExportTargetFormat::ManifestOnly,
            path_hint: "fixture/fallback.md".to_string(),
            sha256: sha,
            byte_length: payload.len() as u64,
            derived_from_block_ids: supported_block_ids.clone(),
            placeholder: false,
        });
        fallback_records.push(ExportFallbackArtifact {
            artifact_id,
            fallback_kind: ExportArtifactKind::FallbackMarkdown,
            reason: "warn_and_manifest fallback emitted alongside placeholder artifact".to_string(),
        });
    }

    let manifest_artifact_id = format!("art_{}_manifest_json", request.request_id);
    let manifest_artifact_payload = format!(
        "manifest_json:{}:{}",
        request.request_id, request.canonical_document_hash
    );
    let manifest_artifact_sha = sha256_hex(manifest_artifact_payload.as_bytes());
    artifacts.push(ExportArtifact {
        artifact_id: manifest_artifact_id.clone(),
        artifact_kind: ExportArtifactKind::ManifestJson,
        target_format: ExportTargetFormat::ManifestOnly,
        path_hint: "fixture/manifest.json".to_string(),
        sha256: manifest_artifact_sha,
        byte_length: manifest_artifact_payload.len() as u64,
        derived_from_block_ids: supported_block_ids.clone(),
        placeholder: false,
    });

    let mut artifact_hashes: Vec<ExportArtifactHashEntry> = artifacts
        .iter()
        .map(|a| ExportArtifactHashEntry {
            artifact_id: a.artifact_id.clone(),
            sha256: a.sha256.clone(),
            byte_length: a.byte_length,
        })
        .collect();
    artifact_hashes.sort_by(|a, b| a.artifact_id.cmp(&b.artifact_id));

    let mut audit_event_ids: Vec<String> = Vec::new();
    audit_event_ids.push(format!("audit_export_manifest_{}", request.request_id));
    audit_event_ids.push(format!(
        "audit_export_target_{}_{}",
        request.target_format.token(),
        request.request_id
    ));

    let canonical_json = canonical_manifest_json(CanonicalManifestView {
        request,
        artifact_hashes: &artifact_hashes,
        warnings: &warnings,
        unsupported_blocks: &unsupported_blocks,
        fallback_artifacts: &fallback_records,
        audit_event_ids: &audit_event_ids,
    });
    let manifest_sha256 = sha256_hex(canonical_json.as_bytes());

    let manifest = ExportManifest {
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
        artifact_hashes,
        warnings,
        unsupported_blocks,
        fallback_artifacts: fallback_records,
        audit_event_ids,
        external_call_made: false,
        host_process_invoked: false,
        live_external_action: false,
        demo_claim_made: false,
        canonical_json,
        manifest_sha256,
    };

    Ok(ExportResult {
        request_id: request.request_id.clone(),
        status: ExportResultStatus::SucceededWithWarnings,
        manifest,
        artifacts,
        warnings: Vec::new(),
        diagnostics: Vec::new(),
        external_call_made: false,
        host_process_invoked: false,
        demo_claim_made: false,
    })
}

struct CanonicalManifestView<'a> {
    request: &'a ExportRequest,
    artifact_hashes: &'a [ExportArtifactHashEntry],
    warnings: &'a [ExportWarning],
    unsupported_blocks: &'a [ExportUnsupportedBlock],
    fallback_artifacts: &'a [ExportFallbackArtifact],
    audit_event_ids: &'a [String],
}

fn canonical_manifest_json(view: CanonicalManifestView<'_>) -> String {
    let mut out = String::new();
    out.push('{');
    out.push_str("\"artifact_hashes\":");
    out.push_str(&canonical_artifact_hashes(view.artifact_hashes));
    out.push_str(",\"audit_event_ids\":");
    out.push_str(&canonical_string_array(view.audit_event_ids));
    out.push_str(",\"block_schema_version\":");
    out.push_str(&quote(&view.request.block_schema_version));
    out.push_str(",\"canonical_document_hash\":");
    out.push_str(&quote(&view.request.canonical_document_hash));
    out.push_str(",\"demo_claim_made\":false");
    out.push_str(",\"external_call_made\":false");
    out.push_str(",\"fallback_artifacts\":");
    out.push_str(&canonical_fallback_artifacts(view.fallback_artifacts));
    out.push_str(",\"font_profile\":");
    out.push_str(&quote(&view.request.font_profile));
    out.push_str(",\"host_process_invoked\":false");
    out.push_str(",\"live_external_action\":false");
    out.push_str(",\"locale_profile\":");
    out.push_str(&quote(&view.request.locale_profile));
    out.push_str(",\"manifest_schema_version\":");
    out.push_str(&quote(EXPORT_MANIFEST_SCHEMA_VERSION));
    out.push_str(",\"redaction_profile\":");
    out.push_str(&quote(view.request.redaction_profile.token()));
    out.push_str(",\"request_id\":");
    out.push_str(&quote(&view.request.request_id));
    out.push_str(",\"source_commit_sha\":");
    out.push_str(&quote(&view.request.source_commit_sha));
    out.push_str(",\"source_document_id\":");
    out.push_str(&quote(&view.request.source_document_id));
    out.push_str(",\"target_format\":");
    out.push_str(&quote(view.request.target_format.token()));
    out.push_str(",\"template_id\":");
    out.push_str(&quote(&view.request.template_id));
    out.push_str(",\"template_version\":");
    out.push_str(&quote(&view.request.template_version));
    out.push_str(",\"unsupported_blocks\":");
    out.push_str(&canonical_unsupported_blocks(view.unsupported_blocks));
    out.push_str(",\"warnings\":");
    out.push_str(&canonical_warnings(view.warnings));
    out.push_str(",\"writer_profile\":");
    out.push_str(&quote(view.request.writer_profile.token()));
    out.push('}');
    out
}

fn canonical_artifact_hashes(entries: &[ExportArtifactHashEntry]) -> String {
    let mut out = String::new();
    out.push('[');
    for (idx, entry) in entries.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('{');
        out.push_str("\"artifact_id\":");
        out.push_str(&quote(&entry.artifact_id));
        out.push_str(",\"byte_length\":");
        out.push_str(&entry.byte_length.to_string());
        out.push_str(",\"sha256\":");
        out.push_str(&quote(&entry.sha256));
        out.push('}');
    }
    out.push(']');
    out
}

fn canonical_warnings(warnings: &[ExportWarning]) -> String {
    let mut out = String::new();
    out.push('[');
    for (idx, w) in warnings.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('{');
        out.push_str("\"audit_event_id\":");
        out.push_str(&quote(&w.audit_event_id));
        out.push_str(",\"code\":");
        out.push_str(&quote(w.code.code()));
        out.push_str(",\"reason\":");
        out.push_str(&quote(&w.reason));
        out.push('}');
    }
    out.push(']');
    out
}

fn canonical_unsupported_blocks(blocks: &[ExportUnsupportedBlock]) -> String {
    let mut out = String::new();
    out.push('[');
    for (idx, b) in blocks.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('{');
        out.push_str("\"block_id\":");
        out.push_str(&quote(&b.block_id));
        out.push_str(",\"block_kind\":");
        out.push_str(&quote(&b.block_kind));
        out.push_str(",\"reason\":");
        out.push_str(&quote(&b.reason));
        out.push('}');
    }
    out.push(']');
    out
}

fn canonical_fallback_artifacts(records: &[ExportFallbackArtifact]) -> String {
    let mut out = String::new();
    out.push('[');
    for (idx, r) in records.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('{');
        out.push_str("\"artifact_id\":");
        out.push_str(&quote(&r.artifact_id));
        out.push_str(",\"fallback_kind\":");
        out.push_str(&quote(r.fallback_kind.token()));
        out.push_str(",\"reason\":");
        out.push_str(&quote(&r.reason));
        out.push('}');
    }
    out.push(']');
    out
}

fn canonical_string_array(items: &[String]) -> String {
    let mut out = String::new();
    out.push('[');
    for (idx, item) in items.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(&quote(item));
    }
    out.push(']');
    out
}

fn quote(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn sha256_hex(bytes: &[u8]) -> String {
    sha256(bytes).iter().map(|b| format!("{b:02x}")).collect()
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
