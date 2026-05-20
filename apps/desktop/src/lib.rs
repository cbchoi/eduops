#![forbid(unsafe_code)]

use eduops_api::{API_VERSION, RequestEnvelope, ResultEnvelope};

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m0_shell_defaults_to_no_live_external_action() {
        assert!(!LIVE_EXTERNAL_ACTION_DEFAULT);
        assert!(shell_capability_summary().contains("live_external_action=false"));
    }
}
