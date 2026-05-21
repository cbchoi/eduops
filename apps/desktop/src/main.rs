#![forbid(unsafe_code)]
#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use eduops_api::{Actor, ActorRole, RequestEnvelope, ResultStatus};
use eduops_desktop::{
    AppMetadata, D6EvidenceShapeDescriptor, FixtureCorpusEntry, FixtureCorpusIndex,
    RuntimeEnvironment, SessionCapabilities, SliceAEvidenceSummary, query_app_metadata,
    query_d6_evidence_template_shape, query_fixture_corpus_index, query_runtime_environment,
    query_session_capabilities, query_slice_a_evidence_summary,
};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
struct SessionCapabilitiesView {
    desktop_shell: bool,
    api_version: String,
    ui_shell: String,
    adapter_modes: Vec<String>,
    live_actions_enabled: bool,
    direct_ui_filesystem_access: bool,
    direct_ui_git_access: bool,
    network_request_enabled: bool,
}

impl From<SessionCapabilities> for SessionCapabilitiesView {
    fn from(value: SessionCapabilities) -> Self {
        Self {
            desktop_shell: value.desktop_shell,
            api_version: value.api_version,
            ui_shell: value.ui_shell,
            adapter_modes: value.adapter_modes,
            live_actions_enabled: value.live_actions_enabled,
            direct_ui_filesystem_access: value.direct_ui_filesystem_access,
            direct_ui_git_access: value.direct_ui_git_access,
            network_request_enabled: value.network_request_enabled,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
struct SessionCapabilityResponse {
    request_id: String,
    correlation_id: String,
    status: String,
    capabilities: SessionCapabilitiesView,
    audit_event_ids: Vec<String>,
    live_external_action: bool,
}

#[tauri::command]
fn query_session_capabilities_command(
    request_id: String,
    correlation_id: String,
) -> SessionCapabilityResponse {
    let request = RequestEnvelope::new_command(
        request_id,
        correlation_id,
        Actor::new("desktop-shell", ActorRole::System),
        "session.getCapabilities",
        true,
        (),
    );
    let result = query_session_capabilities(request);
    let capabilities = result
        .data
        .expect("default_session_capabilities always produces capability data");
    SessionCapabilityResponse {
        request_id: result.request_id,
        correlation_id: result.correlation_id,
        status: match result.status {
            ResultStatus::Ok => "ok".to_string(),
            ResultStatus::Accepted => "accepted".to_string(),
            ResultStatus::Denied => "denied".to_string(),
            ResultStatus::Conflict => "conflict".to_string(),
            ResultStatus::ValidationError => "validation_error".to_string(),
            ResultStatus::Failed => "failed".to_string(),
        },
        capabilities: SessionCapabilitiesView::from(capabilities),
        audit_event_ids: result.audit_event_ids,
        live_external_action: false,
    }
}

#[derive(Debug, Clone, Serialize)]
struct AppMetadataView {
    app_name: String,
    app_version: String,
    ui_shell: String,
    build_feature_flags: Vec<String>,
    live_actions_enabled: bool,
    filesystem_mutation_enabled: bool,
    git_execution_enabled: bool,
    credential_lookup_enabled: bool,
    network_request_enabled: bool,
}

impl From<AppMetadata> for AppMetadataView {
    fn from(value: AppMetadata) -> Self {
        Self {
            app_name: value.app_name,
            app_version: value.app_version,
            ui_shell: value.ui_shell,
            build_feature_flags: value.build_feature_flags,
            live_actions_enabled: value.live_actions_enabled,
            filesystem_mutation_enabled: value.filesystem_mutation_enabled,
            git_execution_enabled: value.git_execution_enabled,
            credential_lookup_enabled: value.credential_lookup_enabled,
            network_request_enabled: value.network_request_enabled,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
struct AppMetadataResponse {
    request_id: String,
    correlation_id: String,
    status: String,
    metadata: AppMetadataView,
    audit_event_ids: Vec<String>,
    live_external_action: bool,
}

#[tauri::command]
fn query_app_metadata_command(request_id: String, correlation_id: String) -> AppMetadataResponse {
    let request = RequestEnvelope::new_command(
        request_id,
        correlation_id,
        Actor::new("desktop-shell", ActorRole::System),
        "app.queryMetadata",
        true,
        (),
    );
    let result = query_app_metadata(request);
    let metadata = result
        .data
        .expect("default_app_metadata always produces metadata");
    AppMetadataResponse {
        request_id: result.request_id,
        correlation_id: result.correlation_id,
        status: match result.status {
            ResultStatus::Ok => "ok".to_string(),
            ResultStatus::Accepted => "accepted".to_string(),
            ResultStatus::Denied => "denied".to_string(),
            ResultStatus::Conflict => "conflict".to_string(),
            ResultStatus::ValidationError => "validation_error".to_string(),
            ResultStatus::Failed => "failed".to_string(),
        },
        metadata: AppMetadataView::from(metadata),
        audit_event_ids: result.audit_event_ids,
        live_external_action: false,
    }
}

#[derive(Debug, Clone, Serialize)]
struct RuntimeEnvironmentView {
    os: String,
    arch: String,
    webview_runtime_identifier_hint: String,
    live_actions_enabled: bool,
    filesystem_mutation_enabled: bool,
    git_execution_enabled: bool,
    credential_lookup_enabled: bool,
    network_request_enabled: bool,
}

impl From<RuntimeEnvironment> for RuntimeEnvironmentView {
    fn from(value: RuntimeEnvironment) -> Self {
        Self {
            os: value.os,
            arch: value.arch,
            webview_runtime_identifier_hint: value.webview_runtime_identifier_hint,
            live_actions_enabled: value.live_actions_enabled,
            filesystem_mutation_enabled: value.filesystem_mutation_enabled,
            git_execution_enabled: value.git_execution_enabled,
            credential_lookup_enabled: value.credential_lookup_enabled,
            network_request_enabled: value.network_request_enabled,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
struct RuntimeEnvironmentResponse {
    request_id: String,
    correlation_id: String,
    status: String,
    environment: RuntimeEnvironmentView,
    audit_event_ids: Vec<String>,
    live_external_action: bool,
}

#[tauri::command]
fn query_runtime_environment_command(
    request_id: String,
    correlation_id: String,
) -> RuntimeEnvironmentResponse {
    let request = RequestEnvelope::new_command(
        request_id,
        correlation_id,
        Actor::new("desktop-shell", ActorRole::System),
        "app.queryRuntimeEnvironment",
        true,
        (),
    );
    let result = query_runtime_environment(request);
    let environment = result
        .data
        .expect("default_runtime_environment always produces environment data");
    RuntimeEnvironmentResponse {
        request_id: result.request_id,
        correlation_id: result.correlation_id,
        status: match result.status {
            ResultStatus::Ok => "ok".to_string(),
            ResultStatus::Accepted => "accepted".to_string(),
            ResultStatus::Denied => "denied".to_string(),
            ResultStatus::Conflict => "conflict".to_string(),
            ResultStatus::ValidationError => "validation_error".to_string(),
            ResultStatus::Failed => "failed".to_string(),
        },
        environment: RuntimeEnvironmentView::from(environment),
        audit_event_ids: result.audit_event_ids,
        live_external_action: false,
    }
}

#[derive(Debug, Clone, Serialize)]
struct D6EvidenceShapeDescriptorView {
    schema_version: String,
    required_keys: Vec<String>,
    optional_keys: Vec<String>,
    student_id_hash_allowed_forms: Vec<String>,
    live_actions_enabled: bool,
    filesystem_mutation_enabled: bool,
    git_execution_enabled: bool,
    credential_lookup_enabled: bool,
    network_request_enabled: bool,
}

impl From<D6EvidenceShapeDescriptor> for D6EvidenceShapeDescriptorView {
    fn from(value: D6EvidenceShapeDescriptor) -> Self {
        Self {
            schema_version: value.schema_version,
            required_keys: value.required_keys,
            optional_keys: value.optional_keys,
            student_id_hash_allowed_forms: value.student_id_hash_allowed_forms,
            live_actions_enabled: value.live_actions_enabled,
            filesystem_mutation_enabled: value.filesystem_mutation_enabled,
            git_execution_enabled: value.git_execution_enabled,
            credential_lookup_enabled: value.credential_lookup_enabled,
            network_request_enabled: value.network_request_enabled,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
struct D6EvidenceShapeDescriptorResponse {
    request_id: String,
    correlation_id: String,
    status: String,
    descriptor: D6EvidenceShapeDescriptorView,
    audit_event_ids: Vec<String>,
    live_external_action: bool,
}

#[derive(Debug, Clone, Serialize)]
struct FixtureCorpusEntryView {
    byte_length: u64,
    relative_path: String,
    sha256: String,
}

impl From<FixtureCorpusEntry> for FixtureCorpusEntryView {
    fn from(value: FixtureCorpusEntry) -> Self {
        Self {
            byte_length: value.byte_length,
            relative_path: value.relative_path,
            sha256: value.sha256,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
struct FixtureCorpusIndexView {
    manifest_schema_version: String,
    fixture_root: String,
    generated_by: String,
    source_class: String,
    entries: Vec<FixtureCorpusEntryView>,
    live_filesystem_scan_permitted: bool,
    live_actions_enabled: bool,
    filesystem_mutation_enabled: bool,
    git_execution_enabled: bool,
    credential_lookup_enabled: bool,
    network_request_enabled: bool,
}

impl From<FixtureCorpusIndex> for FixtureCorpusIndexView {
    fn from(value: FixtureCorpusIndex) -> Self {
        Self {
            manifest_schema_version: value.manifest_schema_version,
            fixture_root: value.fixture_root,
            generated_by: value.generated_by,
            source_class: value.source_class,
            entries: value
                .entries
                .into_iter()
                .map(FixtureCorpusEntryView::from)
                .collect(),
            live_filesystem_scan_permitted: value.live_filesystem_scan_permitted,
            live_actions_enabled: value.live_actions_enabled,
            filesystem_mutation_enabled: value.filesystem_mutation_enabled,
            git_execution_enabled: value.git_execution_enabled,
            credential_lookup_enabled: value.credential_lookup_enabled,
            network_request_enabled: value.network_request_enabled,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
struct FixtureCorpusIndexResponse {
    request_id: String,
    correlation_id: String,
    status: String,
    index: FixtureCorpusIndexView,
    audit_event_ids: Vec<String>,
    live_external_action: bool,
}

#[tauri::command]
fn query_d6_evidence_template_shape_command(
    request_id: String,
    correlation_id: String,
) -> D6EvidenceShapeDescriptorResponse {
    let request = RequestEnvelope::new_command(
        request_id,
        correlation_id,
        Actor::new("desktop-shell", ActorRole::System),
        "app.queryD6EvidenceTemplateShape",
        true,
        (),
    );
    let result = query_d6_evidence_template_shape(request);
    let descriptor = result
        .data
        .expect("default_d6_evidence_shape_descriptor always produces descriptor data");
    D6EvidenceShapeDescriptorResponse {
        request_id: result.request_id,
        correlation_id: result.correlation_id,
        status: match result.status {
            ResultStatus::Ok => "ok".to_string(),
            ResultStatus::Accepted => "accepted".to_string(),
            ResultStatus::Denied => "denied".to_string(),
            ResultStatus::Conflict => "conflict".to_string(),
            ResultStatus::ValidationError => "validation_error".to_string(),
            ResultStatus::Failed => "failed".to_string(),
        },
        descriptor: D6EvidenceShapeDescriptorView::from(descriptor),
        audit_event_ids: result.audit_event_ids,
        live_external_action: false,
    }
}

#[tauri::command]
fn query_fixture_corpus_index_command(
    request_id: String,
    correlation_id: String,
) -> FixtureCorpusIndexResponse {
    let request = RequestEnvelope::new_command(
        request_id,
        correlation_id,
        Actor::new("desktop-shell", ActorRole::System),
        "app.queryFixtureCorpusIndex",
        true,
        (),
    );
    let result = query_fixture_corpus_index(request);
    let index = result
        .data
        .expect("default_fixture_corpus_index always produces fixture corpus index data");
    FixtureCorpusIndexResponse {
        request_id: result.request_id,
        correlation_id: result.correlation_id,
        status: match result.status {
            ResultStatus::Ok => "ok".to_string(),
            ResultStatus::Accepted => "accepted".to_string(),
            ResultStatus::Denied => "denied".to_string(),
            ResultStatus::Conflict => "conflict".to_string(),
            ResultStatus::ValidationError => "validation_error".to_string(),
            ResultStatus::Failed => "failed".to_string(),
        },
        index: FixtureCorpusIndexView::from(index),
        audit_event_ids: result.audit_event_ids,
        live_external_action: false,
    }
}

#[derive(Debug, Clone, Serialize)]
struct SliceAEvidenceSummaryView {
    availability: String,
    gate: Option<String>,
    live_external_action: bool,
    external_call_made: bool,
    github_mutation_made: bool,
    course_id: Option<String>,
    artifacts: Vec<String>,
}

impl From<SliceAEvidenceSummary> for SliceAEvidenceSummaryView {
    fn from(value: SliceAEvidenceSummary) -> Self {
        Self {
            availability: value.availability,
            gate: value.gate,
            live_external_action: value.live_external_action,
            external_call_made: value.external_call_made,
            github_mutation_made: value.github_mutation_made,
            course_id: value.course_id,
            artifacts: value.artifacts,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
struct SliceAEvidenceSummaryResponse {
    request_id: String,
    correlation_id: String,
    status: String,
    summary: Option<SliceAEvidenceSummaryView>,
    error_code: Option<String>,
    error_message: Option<String>,
    audit_event_ids: Vec<String>,
    live_external_action: bool,
}

#[tauri::command]
fn query_slice_a_evidence_summary_command(
    request_id: String,
    correlation_id: String,
) -> SliceAEvidenceSummaryResponse {
    let request = RequestEnvelope::new_command(
        request_id,
        correlation_id,
        Actor::new("desktop-shell", ActorRole::System),
        "app.querySliceAEvidenceSummary",
        true,
        (),
    );
    let result = query_slice_a_evidence_summary(request);
    let status_str = match result.status {
        ResultStatus::Ok => "ok".to_string(),
        ResultStatus::Accepted => "accepted".to_string(),
        ResultStatus::Denied => "denied".to_string(),
        ResultStatus::Conflict => "conflict".to_string(),
        ResultStatus::ValidationError => "validation_error".to_string(),
        ResultStatus::Failed => "failed".to_string(),
    };
    SliceAEvidenceSummaryResponse {
        request_id: result.request_id,
        correlation_id: result.correlation_id,
        status: status_str,
        summary: result.data.map(SliceAEvidenceSummaryView::from),
        error_code: result.error.as_ref().map(|e| e.code.clone()),
        error_message: result.error.map(|e| e.message),
        audit_event_ids: result.audit_event_ids,
        live_external_action: false,
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            query_session_capabilities_command,
            query_app_metadata_command,
            query_runtime_environment_command,
            query_d6_evidence_template_shape_command,
            query_fixture_corpus_index_command,
            query_slice_a_evidence_summary_command
        ])
        .run(tauri::generate_context!())
        .expect("error while running EduOps desktop application");
}
