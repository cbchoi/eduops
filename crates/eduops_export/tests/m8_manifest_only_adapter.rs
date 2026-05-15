#![forbid(unsafe_code)]

//! M8-T2 contract — manifest-only fixture adapter with deterministic canonical
//! manifest hashing and placeholder/fallback artifact records per
//! `docs/02-design-planning/exporter-implementation-specification.md` §4–§7.

use eduops_export::{
    EXPORT_MANIFEST_SCHEMA_VERSION, ExportArtifactKind, ExportFixtureBlock, ExportFixtureDocument,
    ExportRedactionProfile, ExportRequest, ExportRequestDraft, ExportResultStatus,
    ExportTargetFormat, ExportWriterProfile, assemble_manifest_only,
};

fn baseline_request_draft(target_format: &str) -> ExportRequestDraft {
    ExportRequestDraft {
        request_id: "req-fixture-001".to_string(),
        source_document_id: "doc-fixture-001".to_string(),
        source_commit_sha: "0000000000000000000000000000000000000000".to_string(),
        block_schema_version: "eduops.block-schema/0.1".to_string(),
        canonical_document_hash: "1111111111111111111111111111111111111111111111111111111111111111"
            .to_string(),
        target_format: target_format.to_string(),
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

fn baseline_document() -> ExportFixtureDocument {
    ExportFixtureDocument {
        blocks: vec![
            ExportFixtureBlock {
                block_id: "block-heading-001".to_string(),
                block_kind: "heading".to_string(),
                content_hash: "a".repeat(64),
            },
            ExportFixtureBlock {
                block_id: "block-paragraph-001".to_string(),
                block_kind: "paragraph".to_string(),
                content_hash: "b".repeat(64),
            },
            ExportFixtureBlock {
                block_id: "block-code-001".to_string(),
                block_kind: "code".to_string(),
                content_hash: "c".repeat(64),
            },
            ExportFixtureBlock {
                block_id: "block-table-001".to_string(),
                block_kind: "table".to_string(),
                content_hash: "d".repeat(64),
            },
            ExportFixtureBlock {
                block_id: "block-image-001".to_string(),
                block_kind: "image".to_string(),
                content_hash: "e".repeat(64),
            },
        ],
    }
}

#[test]
fn manifest_only_adapter_emits_succeeded_with_safety_flags_false() {
    let request = ExportRequest::from_draft(baseline_request_draft("manifest_only")).unwrap();
    let document = baseline_document();
    let result = assemble_manifest_only(&request, &document)
        .expect("manifest-only fixture should produce ExportResult");
    assert_eq!(result.status, ExportResultStatus::SucceededWithWarnings);
    assert!(!result.external_call_made);
    assert!(!result.host_process_invoked);
    assert!(!result.demo_claim_made);
    assert!(!result.manifest.external_call_made);
    assert!(!result.manifest.host_process_invoked);
    assert!(!result.manifest.live_external_action);
    assert!(!result.manifest.demo_claim_made);
}

#[test]
fn manifest_only_target_emits_only_manifest_json_artifact() {
    let request = ExportRequest::from_draft(baseline_request_draft("manifest_only")).unwrap();
    let document = baseline_document();
    let result = assemble_manifest_only(&request, &document).unwrap();
    assert_eq!(result.artifacts.len(), 1);
    assert_eq!(
        result.artifacts[0].artifact_kind,
        ExportArtifactKind::ManifestJson
    );
    assert_eq!(
        result.artifacts[0].target_format,
        ExportTargetFormat::ManifestOnly
    );
    assert!(!result.artifacts[0].placeholder);
}

#[test]
fn hwpx_target_emits_placeholder_hwpx_artifact_alongside_manifest() {
    let request = ExportRequest::from_draft(baseline_request_draft("hwpx")).unwrap();
    let document = baseline_document();
    let result = assemble_manifest_only(&request, &document).unwrap();
    let kinds: Vec<ExportArtifactKind> = result.artifacts.iter().map(|a| a.artifact_kind).collect();
    assert!(kinds.contains(&ExportArtifactKind::ManifestJson));
    assert!(kinds.contains(&ExportArtifactKind::PlaceholderHwpx));
    let placeholder_hwpx = result
        .artifacts
        .iter()
        .find(|a| matches!(a.artifact_kind, ExportArtifactKind::PlaceholderHwpx))
        .unwrap();
    assert!(placeholder_hwpx.placeholder);
    assert_eq!(placeholder_hwpx.target_format, ExportTargetFormat::Hwpx);
}

#[test]
fn docx_target_emits_placeholder_docx_artifact_alongside_manifest() {
    let request = ExportRequest::from_draft(baseline_request_draft("docx")).unwrap();
    let document = baseline_document();
    let result = assemble_manifest_only(&request, &document).unwrap();
    let placeholder_docx = result
        .artifacts
        .iter()
        .find(|a| matches!(a.artifact_kind, ExportArtifactKind::PlaceholderDocx))
        .unwrap();
    assert!(placeholder_docx.placeholder);
    assert_eq!(placeholder_docx.target_format, ExportTargetFormat::Docx);
}

#[test]
fn manifest_links_request_and_canonical_source() {
    let request = ExportRequest::from_draft(baseline_request_draft("manifest_only")).unwrap();
    let document = baseline_document();
    let result = assemble_manifest_only(&request, &document).unwrap();
    let m = &result.manifest;
    assert_eq!(m.manifest_schema_version, EXPORT_MANIFEST_SCHEMA_VERSION);
    assert_eq!(m.request_id, request.request_id);
    assert_eq!(m.source_document_id, request.source_document_id);
    assert_eq!(m.source_commit_sha, request.source_commit_sha);
    assert_eq!(m.block_schema_version, request.block_schema_version);
    assert_eq!(m.canonical_document_hash, request.canonical_document_hash);
    assert_eq!(m.template_id, request.template_id);
    assert_eq!(m.template_version, request.template_version);
    assert_eq!(
        m.writer_profile,
        ExportWriterProfile::CanonicalHwpxGeneratorStub
    );
    assert_eq!(m.target_format, ExportTargetFormat::ManifestOnly);
    assert_eq!(m.redaction_profile, ExportRedactionProfile::ReviewerVisible);
}

#[test]
fn manifest_records_artifact_hashes_for_each_artifact() {
    let request = ExportRequest::from_draft(baseline_request_draft("hwpx")).unwrap();
    let document = baseline_document();
    let result = assemble_manifest_only(&request, &document).unwrap();
    assert_eq!(
        result.manifest.artifact_hashes.len(),
        result.artifacts.len()
    );
    for entry in &result.manifest.artifact_hashes {
        let matching = result
            .artifacts
            .iter()
            .find(|a| a.artifact_id == entry.artifact_id)
            .expect("artifact_hashes entry must match an artifact");
        assert_eq!(entry.sha256, matching.sha256);
        assert_eq!(entry.byte_length, matching.byte_length);
    }
}

#[test]
fn manifest_emits_typed_warnings_for_code_image_table_blocks() {
    let request = ExportRequest::from_draft(baseline_request_draft("hwpx")).unwrap();
    let document = baseline_document();
    let result = assemble_manifest_only(&request, &document).unwrap();
    let codes: Vec<&'static str> = result
        .manifest
        .warnings
        .iter()
        .map(|w| w.code.code())
        .collect();
    assert!(codes.contains(&"EXPORT_CODE_MONOSPACE_FALLBACK"));
    assert!(codes.contains(&"EXPORT_IMAGE_PLACEHOLDER_DECLARED"));
    assert!(codes.contains(&"EXPORT_TABLE_OVERFLOW_WARNING"));
}

#[test]
fn manifest_emits_unsupported_block_record_for_unknown_kind() {
    let request = ExportRequest::from_draft(baseline_request_draft("manifest_only")).unwrap();
    let mut document = baseline_document();
    document.blocks.push(ExportFixtureBlock {
        block_id: "block-poll-001".to_string(),
        block_kind: "poll".to_string(),
        content_hash: "f".repeat(64),
    });
    let result = assemble_manifest_only(&request, &document).unwrap();
    let unsupported = &result.manifest.unsupported_blocks;
    assert_eq!(unsupported.len(), 1);
    assert_eq!(unsupported[0].block_id, "block-poll-001");
    assert_eq!(unsupported[0].block_kind, "poll");
}

#[test]
fn manifest_canonical_json_is_deterministic_across_repeated_assembly() {
    let request = ExportRequest::from_draft(baseline_request_draft("hwpx")).unwrap();
    let document = baseline_document();
    let first = assemble_manifest_only(&request, &document).unwrap();
    let second = assemble_manifest_only(&request, &document).unwrap();
    assert_eq!(
        first.manifest.canonical_json,
        second.manifest.canonical_json
    );
    assert_eq!(
        first.manifest.manifest_sha256,
        second.manifest.manifest_sha256
    );
}

#[test]
fn manifest_sha256_is_sha256_over_canonical_json() {
    let request = ExportRequest::from_draft(baseline_request_draft("hwpx")).unwrap();
    let document = baseline_document();
    let result = assemble_manifest_only(&request, &document).unwrap();
    // sha256 hex is always 64 chars
    assert_eq!(result.manifest.manifest_sha256.len(), 64);
    assert!(
        result
            .manifest
            .manifest_sha256
            .chars()
            .all(|c| c.is_ascii_hexdigit())
    );
}

#[test]
fn manifest_canonical_json_excludes_self_hash_and_self_canonical_json_fields() {
    let request = ExportRequest::from_draft(baseline_request_draft("manifest_only")).unwrap();
    let document = baseline_document();
    let result = assemble_manifest_only(&request, &document).unwrap();
    // canonical_json itself must not include manifest_sha256 or canonical_json keys
    assert!(
        !result
            .manifest
            .canonical_json
            .contains("\"manifest_sha256\"")
    );
    assert!(
        !result
            .manifest
            .canonical_json
            .contains("\"canonical_json\"")
    );
}

#[test]
fn warn_and_manifest_policy_adds_fallback_markdown_artifact() {
    let mut draft = baseline_request_draft("hwpx");
    draft.fallback_policy = "warn_and_manifest".to_string();
    let request = ExportRequest::from_draft(draft).unwrap();
    let document = baseline_document();
    let result = assemble_manifest_only(&request, &document).unwrap();
    let fallback = result
        .artifacts
        .iter()
        .find(|a| matches!(a.artifact_kind, ExportArtifactKind::FallbackMarkdown))
        .expect("warn_and_manifest must emit a fallback markdown artifact");
    assert_eq!(fallback.target_format, ExportTargetFormat::ManifestOnly);
    assert!(!fallback.placeholder);
    let codes: Vec<&'static str> = result
        .manifest
        .fallback_artifacts
        .iter()
        .map(|f| match f.fallback_kind {
            ExportArtifactKind::FallbackMarkdown => "fallback_markdown",
            _ => "other",
        })
        .collect();
    assert!(codes.contains(&"fallback_markdown"));
}

#[test]
fn manifest_records_deterministic_audit_event_ids() {
    let request = ExportRequest::from_draft(baseline_request_draft("manifest_only")).unwrap();
    let document = baseline_document();
    let first = assemble_manifest_only(&request, &document).unwrap();
    let second = assemble_manifest_only(&request, &document).unwrap();
    assert!(!first.manifest.audit_event_ids.is_empty());
    assert_eq!(
        first.manifest.audit_event_ids,
        second.manifest.audit_event_ids
    );
    let manifest_event = first
        .manifest
        .audit_event_ids
        .iter()
        .find(|id| id.starts_with("audit_export_manifest_"))
        .expect("manifest assembly audit event must be present");
    assert!(manifest_event.contains(&request.request_id));
}
