#![forbid(unsafe_code)]

use eduops_api::{API_VERSION, EduOpsError, RequestEnvelope, ResultEnvelope, ResultStatus};
use serde::Deserialize;

/// M0/M1A desktop shell scaffold metadata.
///
/// The Linux-local M1A prerequisite implements the backend health/query
/// boundary used by the Tauri/WebView2 shell. It does not claim a real Windows
/// WebView2 capture; that remains governed by `GATE-UI-SHELL-DEMO-SLICE-A`.
pub const DESKTOP_SHELL_NAME: &str = "eduops_desktop";
pub const LIVE_EXTERNAL_ACTION_DEFAULT: bool = false;
pub const UI_SHELL_TARGET: &str = "tauri2-webview2-shell";
pub const WEBVIEW_RUNTIME_IDENTIFIER_HINT: &str = "tauri2-host-webview";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCapabilities {
    pub desktop_shell: bool,
    pub api_version: String,
    pub ui_shell: String,
    pub adapter_modes: Vec<String>,
    pub live_actions_enabled: bool,
    pub direct_ui_filesystem_access: bool,
    pub direct_ui_git_access: bool,
    pub network_request_enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppMetadata {
    pub app_name: String,
    pub app_version: String,
    pub ui_shell: String,
    pub build_feature_flags: Vec<String>,
    pub live_actions_enabled: bool,
    pub filesystem_mutation_enabled: bool,
    pub git_execution_enabled: bool,
    pub credential_lookup_enabled: bool,
    pub network_request_enabled: bool,
}

#[must_use]
pub fn shell_capability_summary() -> &'static str {
    "tauri2-webview2-shell-scaffold;live_external_action=false"
}

#[must_use]
pub fn default_session_capabilities() -> SessionCapabilities {
    SessionCapabilities {
        desktop_shell: true,
        api_version: API_VERSION.to_string(),
        ui_shell: UI_SHELL_TARGET.to_string(),
        adapter_modes: vec!["fake".to_string(), "local".to_string()],
        live_actions_enabled: LIVE_EXTERNAL_ACTION_DEFAULT,
        direct_ui_filesystem_access: false,
        direct_ui_git_access: false,
        network_request_enabled: false,
    }
}

#[must_use]
pub fn query_session_capabilities(
    request: RequestEnvelope<()>,
) -> ResultEnvelope<SessionCapabilities> {
    let audit_event_id = format!("audit_session_capabilities_{}", request.request_id);
    ResultEnvelope::ok(
        &request,
        default_session_capabilities(),
        vec![audit_event_id],
    )
}

#[must_use]
pub fn build_feature_flags() -> Vec<String> {
    let tauri_app_state = if cfg!(feature = "tauri-app") {
        "enabled"
    } else {
        "disabled"
    };
    vec![format!("tauri-app={tauri_app_state}")]
}

#[must_use]
pub fn default_app_metadata() -> AppMetadata {
    AppMetadata {
        app_name: DESKTOP_SHELL_NAME.to_string(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        ui_shell: UI_SHELL_TARGET.to_string(),
        build_feature_flags: build_feature_flags(),
        live_actions_enabled: LIVE_EXTERNAL_ACTION_DEFAULT,
        filesystem_mutation_enabled: false,
        git_execution_enabled: false,
        credential_lookup_enabled: false,
        network_request_enabled: false,
    }
}

#[must_use]
pub fn query_app_metadata(request: RequestEnvelope<()>) -> ResultEnvelope<AppMetadata> {
    let audit_event_id = format!("audit_query_app_metadata_{}", request.request_id);
    ResultEnvelope::ok(&request, default_app_metadata(), vec![audit_event_id])
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeEnvironment {
    pub os: String,
    pub arch: String,
    pub webview_runtime_identifier_hint: String,
    pub live_actions_enabled: bool,
    pub filesystem_mutation_enabled: bool,
    pub git_execution_enabled: bool,
    pub credential_lookup_enabled: bool,
    pub network_request_enabled: bool,
}

#[must_use]
pub fn default_runtime_environment() -> RuntimeEnvironment {
    RuntimeEnvironment {
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        webview_runtime_identifier_hint: WEBVIEW_RUNTIME_IDENTIFIER_HINT.to_string(),
        live_actions_enabled: LIVE_EXTERNAL_ACTION_DEFAULT,
        filesystem_mutation_enabled: false,
        git_execution_enabled: false,
        credential_lookup_enabled: false,
        network_request_enabled: false,
    }
}

#[must_use]
pub fn query_runtime_environment(
    request: RequestEnvelope<()>,
) -> ResultEnvelope<RuntimeEnvironment> {
    let audit_event_id = format!("audit_query_runtime_environment_{}", request.request_id);
    ResultEnvelope::ok(
        &request,
        default_runtime_environment(),
        vec![audit_event_id],
    )
}

pub const D6_EVIDENCE_SCHEMA_VERSION: &str = "0.3.0";

pub const D6_EVIDENCE_REQUIRED_KEYS: &[&str] = &[
    "adapter_modes",
    "app_command_used",
    "app_version",
    "arch",
    "audit_event_id",
    "capture_artifact_kind",
    "capture_artifact_path",
    "capture_artifact_sha256",
    "desktop_capture_environment",
    "external_call_made",
    "git_branch",
    "git_head",
    "github_mutation_made",
    "host_runtime_pkgconfig_status",
    "human_attestation_visible_ui_fields",
    "ipc_health",
    "live_external_action",
    "network_request_enabled",
    "node_version",
    "npm_version",
    "os",
    "os_platform",
    "platform",
    "platform_match",
    "platform_webview_runtime",
    "platform_webview_runtime_accepted",
    "remote_origin_url",
    "required_human_evidence_remaining",
    "reviewer_owner",
    "rust_toolchain",
    "schema_version",
    "status",
    "tauri_cli_version",
    "tauri_version",
    "tc_ui_shell_001",
    "tc_ui_shell_002",
    "tc_ui_shell_003",
    "xdg_session_type",
];

pub const D6_EVIDENCE_OPTIONAL_KEYS: &[&str] = &["student_id_hash"];

pub const D6_EVIDENCE_STUDENT_ID_HASH_ALLOWED_FORMS: &[&str] = &[
    "<not-applicable>",
    "<placeholder>",
    "fnv1a64:<16-hex>",
    "sha256:<64-hex>",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct D6EvidenceShapeDescriptor {
    pub schema_version: String,
    pub required_keys: Vec<String>,
    pub optional_keys: Vec<String>,
    pub student_id_hash_allowed_forms: Vec<String>,
    pub live_actions_enabled: bool,
    pub filesystem_mutation_enabled: bool,
    pub git_execution_enabled: bool,
    pub credential_lookup_enabled: bool,
    pub network_request_enabled: bool,
}

#[must_use]
pub fn default_d6_evidence_shape_descriptor() -> D6EvidenceShapeDescriptor {
    D6EvidenceShapeDescriptor {
        schema_version: D6_EVIDENCE_SCHEMA_VERSION.to_string(),
        required_keys: D6_EVIDENCE_REQUIRED_KEYS
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
        optional_keys: D6_EVIDENCE_OPTIONAL_KEYS
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
        student_id_hash_allowed_forms: D6_EVIDENCE_STUDENT_ID_HASH_ALLOWED_FORMS
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
        live_actions_enabled: LIVE_EXTERNAL_ACTION_DEFAULT,
        filesystem_mutation_enabled: false,
        git_execution_enabled: false,
        credential_lookup_enabled: false,
        network_request_enabled: false,
    }
}

#[must_use]
pub fn query_d6_evidence_template_shape(
    request: RequestEnvelope<()>,
) -> ResultEnvelope<D6EvidenceShapeDescriptor> {
    let audit_event_id = format!(
        "audit_query_d6_evidence_template_shape_{}",
        request.request_id
    );
    ResultEnvelope::ok(
        &request,
        default_d6_evidence_shape_descriptor(),
        vec![audit_event_id],
    )
}

const FIXTURE_CORPUS_MANIFEST_JSON: &str = include_str!("../../../fixtures/slice-a/manifest.json");
const FIXTURE_CORPUS_MANIFEST_SCHEMA_VERSION: &str = "0.1.0";
const FIXTURE_CORPUS_ROOT: &str = "fixtures/slice-a";
const FIXTURE_CORPUS_GENERATED_BY: &str = "ralph-precomputed-manifest";
const FIXTURE_CORPUS_SOURCE_CLASS: &str = "controlled-precomputed-manifest-committed-to-repo";
const FIXTURE_EMPTY_COURSE_PATH: &str = "fixtures/slice-a/empty-course.json";
const FIXTURE_EMPTY_COURSE_BYTE_LENGTH: u64 = 288;
const FIXTURE_EMPTY_COURSE_SHA256: &str =
    "7b02f473f2a792060f6d27c8bafa58fc0c0b476d8564dfebbaa2ca242cdc2f12";

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FixtureCorpusEntry {
    pub byte_length: u64,
    pub relative_path: String,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureCorpusIndex {
    pub manifest_schema_version: String,
    pub fixture_root: String,
    pub generated_by: String,
    pub source_class: String,
    pub entries: Vec<FixtureCorpusEntry>,
    pub live_filesystem_scan_permitted: bool,
    pub live_actions_enabled: bool,
    pub filesystem_mutation_enabled: bool,
    pub git_execution_enabled: bool,
    pub credential_lookup_enabled: bool,
    pub network_request_enabled: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FixtureCorpusManifest {
    entries: Vec<FixtureCorpusEntry>,
    fixture_root: String,
    generated_by: String,
    live_filesystem_scan_permitted: bool,
    manifest_schema_version: String,
    source_class: String,
}

#[must_use]
pub fn default_fixture_corpus_index() -> FixtureCorpusIndex {
    let manifest: FixtureCorpusManifest = serde_json::from_str(FIXTURE_CORPUS_MANIFEST_JSON)
        .expect("committed fixture corpus manifest must be valid JSON");

    assert_eq!(
        manifest.manifest_schema_version, FIXTURE_CORPUS_MANIFEST_SCHEMA_VERSION,
        "committed fixture corpus manifest schema version must match the accepted spec"
    );
    assert_eq!(
        manifest.fixture_root, FIXTURE_CORPUS_ROOT,
        "committed fixture corpus manifest root must match the accepted spec"
    );
    assert_eq!(
        manifest.generated_by, FIXTURE_CORPUS_GENERATED_BY,
        "committed fixture corpus manifest generator must match the accepted spec"
    );
    assert_eq!(
        manifest.source_class, FIXTURE_CORPUS_SOURCE_CLASS,
        "committed fixture corpus manifest source class must match the accepted spec"
    );
    assert!(
        !manifest.live_filesystem_scan_permitted,
        "committed fixture corpus manifest must keep live filesystem scans disabled"
    );
    assert_eq!(
        manifest.entries.len(),
        1,
        "committed fixture corpus manifest v0.1.0 must contain the single controlled SLICE-A entry"
    );
    let entry = &manifest.entries[0];
    assert_eq!(entry.relative_path, FIXTURE_EMPTY_COURSE_PATH);
    assert_eq!(entry.byte_length, FIXTURE_EMPTY_COURSE_BYTE_LENGTH);
    assert_eq!(entry.sha256, FIXTURE_EMPTY_COURSE_SHA256);

    FixtureCorpusIndex {
        manifest_schema_version: manifest.manifest_schema_version,
        fixture_root: manifest.fixture_root,
        generated_by: manifest.generated_by,
        source_class: manifest.source_class,
        entries: manifest.entries,
        live_filesystem_scan_permitted: manifest.live_filesystem_scan_permitted,
        live_actions_enabled: LIVE_EXTERNAL_ACTION_DEFAULT,
        filesystem_mutation_enabled: false,
        git_execution_enabled: false,
        credential_lookup_enabled: false,
        network_request_enabled: false,
    }
}

#[must_use]
pub fn query_fixture_corpus_index(
    request: RequestEnvelope<()>,
) -> ResultEnvelope<FixtureCorpusIndex> {
    let audit_event_id = format!("audit_query_fixture_corpus_index_{}", request.request_id);
    ResultEnvelope::ok(
        &request,
        default_fixture_corpus_index(),
        vec![audit_event_id],
    )
}

pub const RUN_SUMMARY_PATH: &str = "build/evidence/slice-a/local-skeleton/run-summary.json";
pub const SLICE_A_GATE_LITERAL: &str = "GATE-SLICE-A-LOCAL-SKELETON";
pub const SLICE_A_AVAILABILITY_PRESENT: &str = "<present>";
pub const SLICE_A_AVAILABILITY_NOT_FOUND: &str = "<not-found>";
pub const SLICE_A_RESPONSE_SIZE_LIMIT_BYTES: usize = 64 * 1024;
pub const SLICE_A_DENIAL_CODE_INTERNAL_ERROR: &str = "DESKTOP_IPC_INTERNAL_ERROR";
pub const SLICE_A_DENIAL_CODE_RESPONSE_TOO_LARGE: &str = "DESKTOP_IPC_RESPONSE_TOO_LARGE";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SliceAEvidenceSummary {
    pub availability: String,
    pub gate: Option<String>,
    pub live_external_action: bool,
    pub external_call_made: bool,
    pub github_mutation_made: bool,
    pub course_id: Option<String>,
    pub artifacts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SliceAEvidenceSummaryError {
    pub code: &'static str,
    pub message: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OnDiskRunSummary {
    gate: String,
    live_external_action: bool,
    external_call_made: bool,
    github_mutation_made: bool,
    course_id: String,
    artifacts: Vec<String>,
}

#[must_use]
fn not_found_slice_a_evidence_summary() -> SliceAEvidenceSummary {
    SliceAEvidenceSummary {
        availability: SLICE_A_AVAILABILITY_NOT_FOUND.to_string(),
        gate: None,
        live_external_action: false,
        external_call_made: false,
        github_mutation_made: false,
        course_id: None,
        artifacts: Vec::new(),
    }
}

fn validate_artifact_entry(artifact: &str) -> bool {
    !artifact.is_empty()
        && !artifact.contains("..")
        && !artifact.starts_with('/')
        && !artifact.contains('\\')
        && !artifact.contains('\0')
}

fn parse_slice_a_evidence_summary(
    text: &str,
) -> Result<SliceAEvidenceSummary, SliceAEvidenceSummaryError> {
    let parsed: OnDiskRunSummary =
        serde_json::from_str(text).map_err(|e| SliceAEvidenceSummaryError {
            code: SLICE_A_DENIAL_CODE_INTERNAL_ERROR,
            message: format!("slice-a evidence parse failed: {e}"),
        })?;
    if parsed.live_external_action || parsed.external_call_made || parsed.github_mutation_made {
        return Err(SliceAEvidenceSummaryError {
            code: SLICE_A_DENIAL_CODE_INTERNAL_ERROR,
            message: "slice-a evidence asserts a live posture boolean as true".to_string(),
        });
    }
    if parsed.gate != SLICE_A_GATE_LITERAL {
        return Err(SliceAEvidenceSummaryError {
            code: SLICE_A_DENIAL_CODE_INTERNAL_ERROR,
            message: "slice-a evidence gate does not match the local-skeleton literal".to_string(),
        });
    }
    for artifact in &parsed.artifacts {
        if !validate_artifact_entry(artifact) {
            return Err(SliceAEvidenceSummaryError {
                code: SLICE_A_DENIAL_CODE_INTERNAL_ERROR,
                message: "slice-a evidence artifact entry violates path-safety rules".to_string(),
            });
        }
    }
    Ok(SliceAEvidenceSummary {
        availability: SLICE_A_AVAILABILITY_PRESENT.to_string(),
        gate: Some(parsed.gate),
        live_external_action: false,
        external_call_made: false,
        github_mutation_made: false,
        course_id: Some(parsed.course_id),
        artifacts: parsed.artifacts,
    })
}

pub fn load_slice_a_evidence_summary_at(
    path: &std::path::Path,
) -> Result<SliceAEvidenceSummary, SliceAEvidenceSummaryError> {
    match std::fs::read_to_string(path) {
        Ok(text) => parse_slice_a_evidence_summary(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Ok(not_found_slice_a_evidence_summary())
        }
        Err(e) => Err(SliceAEvidenceSummaryError {
            code: SLICE_A_DENIAL_CODE_INTERNAL_ERROR,
            message: format!("slice-a evidence read failed: {kind:?}", kind = e.kind()),
        }),
    }
}

pub fn default_slice_a_evidence_summary()
-> Result<SliceAEvidenceSummary, SliceAEvidenceSummaryError> {
    load_slice_a_evidence_summary_at(std::path::Path::new(RUN_SUMMARY_PATH))
}

#[must_use]
pub fn query_slice_a_evidence_summary(
    request: RequestEnvelope<()>,
) -> ResultEnvelope<SliceAEvidenceSummary> {
    let audit_event_id = format!(
        "audit_query_slice_a_evidence_summary_{}",
        request.request_id
    );
    match default_slice_a_evidence_summary() {
        Ok(data) => ResultEnvelope::ok(&request, data, vec![audit_event_id]),
        Err(e) => ResultEnvelope {
            request_id: request.request_id.clone(),
            correlation_id: request.correlation_id.clone(),
            status: ResultStatus::Failed,
            data: None,
            error: Some(EduOpsError {
                code: e.code.to_string(),
                message: e.message,
                retriable: false,
                user_visible: true,
                diagnostic_ref: None,
            }),
            audit_event_ids: vec![audit_event_id],
            job_id: None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m0_shell_defaults_to_no_live_external_action() {
        assert!(!LIVE_EXTERNAL_ACTION_DEFAULT);
        assert!(shell_capability_summary().contains("live_external_action=false"));
    }
}
