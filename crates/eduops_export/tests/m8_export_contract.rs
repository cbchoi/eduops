#![forbid(unsafe_code)]

//! M8-T1 contract — fixture-local export type contract per
//! `docs/02-design-planning/exporter-implementation-specification.md`.

use eduops_export::{
    EXPORT_MANIFEST_SCHEMA_VERSION, ExportArtifact, ExportArtifactDraft, ExportArtifactKind,
    ExportError, ExportFallbackPolicy, ExportManifest, ExportRedactionProfile, ExportRequest,
    ExportRequestDraft, ExportResult, ExportResultDraft, ExportResultStatus, ExportTargetFormat,
    ExportWarning, ExportWarningCode, ExportWriterProfile,
};

fn baseline_request_draft() -> ExportRequestDraft {
    ExportRequestDraft {
        request_id: "req-fixture-001".to_string(),
        source_document_id: "doc-fixture-001".to_string(),
        source_commit_sha: "0000000000000000000000000000000000000000".to_string(),
        block_schema_version: "eduops.block-schema/0.1".to_string(),
        canonical_document_hash: "1111111111111111111111111111111111111111111111111111111111111111"
            .to_string(),
        target_format: "manifest_only".to_string(),
        writer_profile: "canonical_hwpx_generator_stub".to_string(),
        locale_profile: "ko-KR".to_string(),
        font_profile: "fixture-default".to_string(),
        redaction_profile: "reviewer_visible".to_string(),
        fallback_policy: "manifest_only".to_string(),
        template_id: "tpl-default".to_string(),
        template_version: "0.1.0".to_string(),
        requested_by_role: "instructor".to_string(),
        live_external_action: false,
        host_process_allowed: false,
    }
}

#[test]
fn export_request_valid_draft_constructs_with_typed_enums() {
    let request = ExportRequest::from_draft(baseline_request_draft())
        .expect("valid draft should construct ExportRequest");
    assert_eq!(request.request_id, "req-fixture-001");
    assert_eq!(request.target_format, ExportTargetFormat::ManifestOnly);
    assert_eq!(
        request.writer_profile,
        ExportWriterProfile::CanonicalHwpxGeneratorStub
    );
    assert_eq!(
        request.redaction_profile,
        ExportRedactionProfile::ReviewerVisible
    );
    assert_eq!(request.fallback_policy, ExportFallbackPolicy::ManifestOnly);
    assert!(!request.live_external_action);
    assert!(!request.host_process_allowed);
}

#[test]
fn export_request_rejects_live_external_action_true() {
    let mut draft = baseline_request_draft();
    draft.live_external_action = true;
    let err = ExportRequest::from_draft(draft).expect_err("live_external_action=true must reject");
    assert_eq!(err.code, "EXPORT_LIVE_EXTERNAL_BLOCKED");
}

#[test]
fn export_request_rejects_host_process_allowed_true() {
    let mut draft = baseline_request_draft();
    draft.host_process_allowed = true;
    let err = ExportRequest::from_draft(draft).expect_err("host_process_allowed=true must reject");
    assert_eq!(err.code, "EXPORT_HOST_PROCESS_BLOCKED");
}

#[test]
fn export_request_rejects_empty_required_field() {
    let mut draft = baseline_request_draft();
    draft.request_id = "  ".to_string();
    let err = ExportRequest::from_draft(draft).expect_err("blank required field must reject");
    assert_eq!(err.code, "EXPORT_REQUIRED_FIELD_MISSING");
}

#[test]
fn export_request_rejects_unknown_target_format_token() {
    let mut draft = baseline_request_draft();
    draft.target_format = "pdf".to_string();
    let err = ExportRequest::from_draft(draft).expect_err("unknown target_format must reject");
    assert_eq!(err.code, "EXPORT_TARGET_FORMAT_UNSUPPORTED");
}

#[test]
fn export_request_rejects_unknown_writer_profile_token() {
    let mut draft = baseline_request_draft();
    draft.writer_profile = "custom_writer".to_string();
    let err = ExportRequest::from_draft(draft).expect_err("unknown writer_profile must reject");
    assert_eq!(err.code, "EXPORT_WRITER_PROFILE_UNKNOWN");
}

#[test]
fn export_target_format_token_round_trip() {
    assert_eq!(ExportTargetFormat::ManifestOnly.token(), "manifest_only");
    assert_eq!(ExportTargetFormat::Hwpx.token(), "hwpx");
    assert_eq!(ExportTargetFormat::Docx.token(), "docx");
}

#[test]
fn export_writer_profile_token_round_trip() {
    assert_eq!(
        ExportWriterProfile::CanonicalHwpxGeneratorStub.token(),
        "canonical_hwpx_generator_stub"
    );
    assert_eq!(
        ExportWriterProfile::CanonicalDocxThenHwpxConverter.token(),
        "canonical_docx_then_hwpx_converter"
    );
    assert_eq!(
        ExportWriterProfile::HancomAutomation.token(),
        "hancom_automation"
    );
    assert_eq!(
        ExportWriterProfile::LibreofficeUno.token(),
        "libreoffice_uno"
    );
    assert_eq!(
        ExportWriterProfile::ServerSideConverter.token(),
        "server_side_converter"
    );
}

#[test]
fn export_redaction_profile_token_round_trip() {
    assert_eq!(
        ExportRedactionProfile::StudentVisible.token(),
        "student_visible"
    );
    assert_eq!(
        ExportRedactionProfile::ReviewerVisible.token(),
        "reviewer_visible"
    );
    assert_eq!(
        ExportRedactionProfile::InternalReview.token(),
        "internal_review"
    );
}

#[test]
fn export_fallback_policy_token_round_trip() {
    assert_eq!(ExportFallbackPolicy::ManifestOnly.token(), "manifest_only");
    assert_eq!(
        ExportFallbackPolicy::WarnAndManifest.token(),
        "warn_and_manifest"
    );
    assert_eq!(ExportFallbackPolicy::FailClosed.token(), "fail_closed");
}

#[test]
fn export_result_status_token_round_trip() {
    assert_eq!(
        ExportResultStatus::SucceededWithWarnings.token(),
        "succeeded_with_warnings"
    );
    assert_eq!(ExportResultStatus::FailedClosed.token(), "failed_closed");
    assert_eq!(ExportResultStatus::Unsupported.token(), "unsupported");
}

#[test]
fn export_artifact_kind_token_round_trip() {
    assert_eq!(ExportArtifactKind::ManifestJson.token(), "manifest_json");
    assert_eq!(
        ExportArtifactKind::PlaceholderHwpx.token(),
        "placeholder_hwpx"
    );
    assert_eq!(
        ExportArtifactKind::PlaceholderDocx.token(),
        "placeholder_docx"
    );
    assert_eq!(
        ExportArtifactKind::FallbackMarkdown.token(),
        "fallback_markdown"
    );
}

#[test]
fn export_warning_code_set_includes_constrained_codes() {
    let codes = [
        ExportWarningCode::ProfileDeferred.code(),
        ExportWarningCode::LiveExternalBlocked.code(),
        ExportWarningCode::HostProcessBlocked.code(),
        ExportWarningCode::UnsupportedBlock.code(),
        ExportWarningCode::FontFallbackDeclared.code(),
        ExportWarningCode::TableOverflowWarning.code(),
        ExportWarningCode::ImagePlaceholderDeclared.code(),
        ExportWarningCode::CodeMonospaceFallback.code(),
        ExportWarningCode::CitationRewriteDeferred.code(),
        ExportWarningCode::DemoClaimBlocked.code(),
        ExportWarningCode::ManifestHashMismatch.code(),
        ExportWarningCode::RawSecretRejected.code(),
    ];
    assert!(codes.iter().all(|c| c.starts_with("EXPORT_")));
}

#[test]
fn export_artifact_constructs_with_placeholder_flag_for_hwpx_docx() {
    let placeholder_hwpx = ExportArtifact::from_draft(ExportArtifactDraft {
        artifact_id: "art-hwpx-001".to_string(),
        artifact_kind: ExportArtifactKind::PlaceholderHwpx,
        target_format: ExportTargetFormat::Hwpx,
        path_hint: "fixture/hwpx-placeholder.json".to_string(),
        sha256: "2".repeat(64),
        byte_length: 128,
        derived_from_block_ids: vec!["block-001".to_string()],
        placeholder: true,
    })
    .expect("placeholder hwpx draft should construct");
    assert!(placeholder_hwpx.placeholder);
    assert_eq!(placeholder_hwpx.target_format, ExportTargetFormat::Hwpx);
}

#[test]
fn export_artifact_rejects_non_manifest_hwpx_or_docx_without_placeholder() {
    let err = ExportArtifact::from_draft(ExportArtifactDraft {
        artifact_id: "art-hwpx-002".to_string(),
        artifact_kind: ExportArtifactKind::PlaceholderHwpx,
        target_format: ExportTargetFormat::Hwpx,
        path_hint: "fixture/hwpx-placeholder.json".to_string(),
        sha256: "3".repeat(64),
        byte_length: 64,
        derived_from_block_ids: vec!["block-001".to_string()],
        placeholder: false,
    })
    .expect_err("non-manifest hwpx/docx artifact must be placeholder=true");
    assert_eq!(err.code, "EXPORT_PLACEHOLDER_REQUIRED");
}

#[test]
fn export_manifest_schema_version_is_stable() {
    assert_eq!(EXPORT_MANIFEST_SCHEMA_VERSION, "eduops.export.manifest.v1");
}

#[test]
fn export_result_constructs_with_required_safety_flags() {
    let request = ExportRequest::from_draft(baseline_request_draft())
        .expect("valid draft should construct ExportRequest");
    let manifest = ExportManifest::placeholder_for_test(&request);
    let result = ExportResult::from_draft(ExportResultDraft {
        request_id: request.request_id.clone(),
        status: ExportResultStatus::SucceededWithWarnings,
        manifest: manifest.clone(),
        artifacts: vec![],
        warnings: vec![],
        diagnostics: vec![],
        external_call_made: false,
        host_process_invoked: false,
        demo_claim_made: false,
    })
    .expect("valid result draft should construct ExportResult");
    assert!(!result.external_call_made);
    assert!(!result.host_process_invoked);
    assert!(!result.demo_claim_made);
    assert_eq!(
        result.manifest.manifest_schema_version,
        manifest.manifest_schema_version
    );
}

#[test]
fn export_result_rejects_live_or_host_or_demo_true() {
    let request = ExportRequest::from_draft(baseline_request_draft()).unwrap();
    let manifest = ExportManifest::placeholder_for_test(&request);
    let base = ExportResultDraft {
        request_id: request.request_id.clone(),
        status: ExportResultStatus::SucceededWithWarnings,
        manifest: manifest.clone(),
        artifacts: vec![],
        warnings: vec![],
        diagnostics: vec![],
        external_call_made: false,
        host_process_invoked: false,
        demo_claim_made: false,
    };

    let mut bad = base.clone();
    bad.external_call_made = true;
    let err = ExportResult::from_draft(bad).expect_err("external_call_made=true must reject");
    assert_eq!(err.code, "EXPORT_LIVE_EXTERNAL_BLOCKED");

    let mut bad = base.clone();
    bad.host_process_invoked = true;
    let err = ExportResult::from_draft(bad).expect_err("host_process_invoked=true must reject");
    assert_eq!(err.code, "EXPORT_HOST_PROCESS_BLOCKED");

    let mut bad = base;
    bad.demo_claim_made = true;
    let err = ExportResult::from_draft(bad).expect_err("demo_claim_made=true must reject");
    assert_eq!(err.code, "EXPORT_DEMO_CLAIM_BLOCKED");
}

#[test]
fn export_warning_constructs_with_typed_code_and_audit_event_id() {
    let warning = ExportWarning::new(
        ExportWarningCode::FontFallbackDeclared,
        "ko-KR fallback substituted",
        "audit_export_warning_font_fallback_declared",
    );
    assert_eq!(warning.code.code(), "EXPORT_FONT_FALLBACK_DECLARED");
    assert!(!warning.audit_event_id.is_empty());
}

#[test]
fn export_error_renders_export_namespace_codes() {
    let err = ExportError::new("EXPORT_PROFILE_DEFERRED", "deferred profile rejected");
    assert!(err.code.starts_with("EXPORT_"));
    assert_eq!(err.code, "EXPORT_PROFILE_DEFERRED");
}
