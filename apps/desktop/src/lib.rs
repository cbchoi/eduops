#![forbid(unsafe_code)]

/// M0 desktop shell scaffold metadata.
///
/// This crate intentionally does not include Tauri runtime behavior yet. M1A
/// will add the Tauri/WebView2 launch path after M0 scaffold evidence is green.
pub const DESKTOP_SHELL_NAME: &str = "eduops_desktop";
pub const LIVE_EXTERNAL_ACTION_DEFAULT: bool = false;

#[must_use]
pub fn shell_capability_summary() -> &'static str {
    "tauri2-webview2-shell-scaffold;live_external_action=false"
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
