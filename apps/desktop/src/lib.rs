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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m0_shell_defaults_to_no_live_external_action() {
        assert!(!LIVE_EXTERNAL_ACTION_DEFAULT);
        assert!(shell_capability_summary().contains("live_external_action=false"));
    }
}
