use eduops_api::{Actor, ActorRole, RequestEnvelope, ResultStatus};
use eduops_desktop::{
    D6EvidenceShapeDescriptor, D6_EVIDENCE_OPTIONAL_KEYS, D6_EVIDENCE_REQUIRED_KEYS,
    D6_EVIDENCE_SCHEMA_VERSION, D6_EVIDENCE_STUDENT_ID_HASH_ALLOWED_FORMS,
    query_d6_evidence_template_shape,
};

#[test]
fn query_d6_evidence_template_shape_returns_deterministic_no_live_descriptor() {
    let request = RequestEnvelope::new_command(
        "req-d6-shape-001",
        "corr-d6-shape-001",
        Actor::new("professor-local", ActorRole::Instructor),
        "app.queryD6EvidenceTemplateShape",
        true,
        (),
    );

    assert!(!request.live_external_action);
    assert!(request.dry_run);

    let response = query_d6_evidence_template_shape(request);

    assert_eq!(response.status, ResultStatus::Ok);
    assert_eq!(response.request_id, "req-d6-shape-001");
    assert_eq!(response.correlation_id, "corr-d6-shape-001");
    assert_eq!(
        response.audit_event_ids,
        vec!["audit_query_d6_evidence_template_shape_req-d6-shape-001"]
    );

    let descriptor: D6EvidenceShapeDescriptor =
        response.data.expect("d6 evidence shape descriptor data");

    // (1) Schema version literal per spec v0.3.0.
    assert_eq!(descriptor.schema_version, "0.3.0");
    assert_eq!(D6_EVIDENCE_SCHEMA_VERSION, "0.3.0");

    // (2) 38 required keys in alphabetical (sorted) order per spec §3.2.
    let expected_required_keys: Vec<&'static str> = vec![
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
    assert_eq!(
        expected_required_keys.len(),
        38,
        "spec §3.2 declares 38 required keys"
    );
    assert_eq!(
        descriptor.required_keys.len(),
        38,
        "descriptor must list exactly 38 required keys per spec §3.2"
    );
    assert_eq!(
        descriptor.required_keys,
        expected_required_keys
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<String>>()
    );
    let mut sorted = descriptor.required_keys.clone();
    sorted.sort();
    assert_eq!(
        descriptor.required_keys, sorted,
        "required keys must be in alphabetical (sorted) order"
    );
    assert_eq!(
        D6_EVIDENCE_REQUIRED_KEYS.len(),
        38,
        "static const D6_EVIDENCE_REQUIRED_KEYS must contain exactly 38 entries"
    );

    // (3) 1 optional key per spec §3.2.1.
    let expected_optional_keys: Vec<&'static str> = vec!["student_id_hash"];
    assert_eq!(descriptor.optional_keys.len(), 1);
    assert_eq!(
        descriptor.optional_keys,
        expected_optional_keys
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<String>>()
    );
    assert_eq!(D6_EVIDENCE_OPTIONAL_KEYS, &["student_id_hash"]);

    // (4) 4 allowed-form set values for student_id_hash per spec §6.2.
    let expected_allowed_forms: Vec<&'static str> = vec![
        "<not-applicable>",
        "<placeholder>",
        "fnv1a64:<16-hex>",
        "sha256:<64-hex>",
    ];
    assert_eq!(descriptor.student_id_hash_allowed_forms.len(), 4);
    assert_eq!(
        descriptor.student_id_hash_allowed_forms,
        expected_allowed_forms
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<String>>()
    );
    assert_eq!(
        D6_EVIDENCE_STUDENT_ID_HASH_ALLOWED_FORMS,
        &[
            "<not-applicable>",
            "<placeholder>",
            "fnv1a64:<16-hex>",
            "sha256:<64-hex>",
        ]
    );

    // (5) Five hardcoded no-live boolean literals per IPC expansion spec §5/§7.
    assert!(!descriptor.live_actions_enabled);
    assert!(!descriptor.filesystem_mutation_enabled);
    assert!(!descriptor.git_execution_enabled);
    assert!(!descriptor.credential_lookup_enabled);
    assert!(!descriptor.network_request_enabled);
}

#[test]
fn query_d6_evidence_template_shape_is_deterministic_across_calls() {
    let request_a = RequestEnvelope::new_command(
        "req-d6-shape-002",
        "corr-d6-shape-002",
        Actor::new("professor-local", ActorRole::Instructor),
        "app.queryD6EvidenceTemplateShape",
        true,
        (),
    );
    let request_b = RequestEnvelope::new_command(
        "req-d6-shape-002",
        "corr-d6-shape-002",
        Actor::new("professor-local", ActorRole::Instructor),
        "app.queryD6EvidenceTemplateShape",
        true,
        (),
    );

    let response_a = query_d6_evidence_template_shape(request_a);
    let response_b = query_d6_evidence_template_shape(request_b);

    assert_eq!(response_a.status, response_b.status);
    assert_eq!(response_a.audit_event_ids, response_b.audit_event_ids);
    assert_eq!(response_a.data, response_b.data);
}
