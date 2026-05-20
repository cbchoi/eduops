use eduops_api::{Actor, ActorRole, RequestEnvelope, ResultStatus};
use eduops_desktop::{
    RuntimeEnvironment, WEBVIEW_RUNTIME_IDENTIFIER_HINT, query_runtime_environment,
};

#[test]
fn query_runtime_environment_returns_deterministic_no_live_descriptor() {
    let request = RequestEnvelope::new_command(
        "req-runtime-env-001",
        "corr-runtime-env-001",
        Actor::new("professor-local", ActorRole::Instructor),
        "app.queryRuntimeEnvironment",
        true,
        (),
    );

    assert!(!request.live_external_action);
    assert!(request.dry_run);

    let response = query_runtime_environment(request);

    assert_eq!(response.status, ResultStatus::Ok);
    assert_eq!(response.request_id, "req-runtime-env-001");
    assert_eq!(response.correlation_id, "corr-runtime-env-001");
    assert_eq!(
        response.audit_event_ids,
        vec!["audit_query_runtime_environment_req-runtime-env-001"]
    );

    let env: RuntimeEnvironment = response.data.expect("runtime environment data");
    assert_eq!(env.os, std::env::consts::OS);
    assert_eq!(env.arch, std::env::consts::ARCH);
    assert_eq!(
        env.webview_runtime_identifier_hint,
        WEBVIEW_RUNTIME_IDENTIFIER_HINT
    );
    assert!(!env.live_actions_enabled);
    assert!(!env.filesystem_mutation_enabled);
    assert!(!env.git_execution_enabled);
    assert!(!env.credential_lookup_enabled);
    assert!(!env.network_request_enabled);
}
