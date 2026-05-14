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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m0_shell_defaults_to_no_live_external_action() {
        assert!(!LIVE_EXTERNAL_ACTION_DEFAULT);
        assert!(shell_capability_summary().contains("live_external_action=false"));
    }
}
