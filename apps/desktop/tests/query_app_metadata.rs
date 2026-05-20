use eduops_api::{Actor, ActorRole, RequestEnvelope, ResultStatus};
use eduops_desktop::{query_app_metadata, AppMetadata};

#[test]
fn query_app_metadata_returns_deterministic_no_live_metadata() {
    let request = RequestEnvelope::new_command(
        "req-app-metadata-001",
        "corr-app-metadata-001",
        Actor::new("professor-local", ActorRole::Instructor),
        "app.queryMetadata",
        true,
        (),
    );

    assert!(!request.live_external_action);
    assert!(request.dry_run);

    let response = query_app_metadata(request);

    assert_eq!(response.status, ResultStatus::Ok);
    assert_eq!(response.request_id, "req-app-metadata-001");
    assert_eq!(response.correlation_id, "corr-app-metadata-001");
    assert_eq!(
        response.audit_event_ids,
        vec!["audit_query_app_metadata_req-app-metadata-001"]
    );

    let metadata: AppMetadata = response.data.expect("app metadata data");
    assert_eq!(metadata.app_name, "eduops_desktop");
    assert_eq!(metadata.app_version, env!("CARGO_PKG_VERSION"));
    assert_eq!(metadata.ui_shell, "tauri2-webview2-shell");
    assert_eq!(metadata.build_feature_flags, vec!["tauri-app=disabled"]);
    assert!(!metadata.live_actions_enabled);
    assert!(!metadata.filesystem_mutation_enabled);
    assert!(!metadata.git_execution_enabled);
    assert!(!metadata.credential_lookup_enabled);
    assert!(!metadata.network_request_enabled);
}
