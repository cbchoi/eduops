use eduops_api::{Actor, ActorRole, RequestEnvelope, ResultStatus};
use eduops_desktop::{SessionCapabilities, query_session_capabilities};

#[test]
fn m1a_ui_shell_health_query_preserves_no_live_action_boundary() {
    let request = RequestEnvelope::new_command(
        "req-ui-health-001",
        "corr-ui-health-001",
        Actor::new("professor-local", ActorRole::Instructor),
        "session.getCapabilities",
        true,
        (),
    );

    assert!(!request.live_external_action);
    assert!(request.dry_run);

    let response = query_session_capabilities(request);

    assert_eq!(response.status, ResultStatus::Ok);
    assert_eq!(response.request_id, "req-ui-health-001");
    assert_eq!(response.correlation_id, "corr-ui-health-001");
    assert_eq!(
        response.audit_event_ids,
        vec!["audit_session_capabilities_req-ui-health-001"]
    );

    let capabilities: SessionCapabilities = response.data.expect("capabilities data");
    assert!(capabilities.desktop_shell);
    assert_eq!(capabilities.api_version, "eduops.api/0.1");
    assert_eq!(capabilities.ui_shell, "tauri2-webview2-shell");
    assert_eq!(capabilities.adapter_modes, vec!["fake", "local"]);
    assert!(!capabilities.live_actions_enabled);
    assert!(!capabilities.direct_ui_filesystem_access);
    assert!(!capabilities.direct_ui_git_access);
    assert!(!capabilities.network_request_enabled);
}
