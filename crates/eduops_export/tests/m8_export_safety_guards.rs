#![forbid(unsafe_code)]

//! M8-T3 contract — fail-closed safety guards covering deferred writer
//! profiles, host-process/live-action/demo-claim flags, raw-secret leakage,
//! and unsupported block handling per
//! `docs/02-design-planning/exporter-implementation-specification.md` §3 §5 §6.

use eduops_export::{
    ExportFixtureBlock, ExportFixtureDocument, ExportRequest, ExportRequestDraft,
    ExportSecretLeakage, assemble_manifest_only, scan_for_raw_export_secrets,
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

fn document_with_supported_blocks() -> ExportFixtureDocument {
    ExportFixtureDocument {
        blocks: vec![ExportFixtureBlock {
            block_id: "block-heading-001".to_string(),
            block_kind: "heading".to_string(),
            content_hash: "a".repeat(64),
        }],
    }
}

#[test]
fn deferred_canonical_docx_then_hwpx_converter_fails_closed_with_host_block() {
    let mut draft = baseline_request_draft();
    draft.writer_profile = "canonical_docx_then_hwpx_converter".to_string();
    let request = ExportRequest::from_draft(draft).unwrap();
    let document = document_with_supported_blocks();
    let err = assemble_manifest_only(&request, &document).expect_err("deferred profile must fail");
    assert_eq!(err.code, "EXPORT_HOST_PROCESS_BLOCKED");
}

#[test]
fn deferred_hancom_automation_fails_closed_with_host_block() {
    let mut draft = baseline_request_draft();
    draft.writer_profile = "hancom_automation".to_string();
    let request = ExportRequest::from_draft(draft).unwrap();
    let document = document_with_supported_blocks();
    let err = assemble_manifest_only(&request, &document).expect_err("hancom must fail");
    assert_eq!(err.code, "EXPORT_HOST_PROCESS_BLOCKED");
}

#[test]
fn deferred_libreoffice_uno_fails_closed_with_host_block() {
    let mut draft = baseline_request_draft();
    draft.writer_profile = "libreoffice_uno".to_string();
    let request = ExportRequest::from_draft(draft).unwrap();
    let document = document_with_supported_blocks();
    let err = assemble_manifest_only(&request, &document).expect_err("libreoffice must fail");
    assert_eq!(err.code, "EXPORT_HOST_PROCESS_BLOCKED");
}

#[test]
fn prohibited_server_side_converter_fails_closed_with_live_external_block() {
    let mut draft = baseline_request_draft();
    draft.writer_profile = "server_side_converter".to_string();
    let request = ExportRequest::from_draft(draft).unwrap();
    let document = document_with_supported_blocks();
    let err = assemble_manifest_only(&request, &document).expect_err("server-side must fail");
    assert_eq!(err.code, "EXPORT_LIVE_EXTERNAL_BLOCKED");
}

#[test]
fn scan_rejects_github_pat_prefix() {
    let err = scan_for_raw_export_secrets("user-id-ghp_ABCDEFGHIJKLMNOPQRSTUVWXYZ", &[])
        .expect_err("PAT prefix must reject");
    assert!(matches!(
        err,
        ExportSecretLeakage::CredentialShapedValue { .. }
    ));
}

#[test]
fn scan_rejects_github_pat_long_prefix() {
    let err = scan_for_raw_export_secrets("github_pat_11ABCDEFGHIJKLMNOPQRSTUVWXYZ", &[])
        .expect_err("github_pat_ prefix must reject");
    assert!(matches!(
        err,
        ExportSecretLeakage::CredentialShapedValue { .. }
    ));
}

#[test]
fn scan_rejects_url_credential_form() {
    let err = scan_for_raw_export_secrets("https://user:secret@example.com/path", &[])
        .expect_err("URL credential form must reject");
    assert!(matches!(
        err,
        ExportSecretLeakage::CredentialShapedValue { .. }
    ));
}

#[test]
fn scan_rejects_denylist_substring_case_insensitive() {
    let denylist = vec!["SECRET-INSTITUTIONAL-ID-001".to_string()];
    let err = scan_for_raw_export_secrets("prefix-secret-institutional-id-001-suffix", &denylist)
        .expect_err("denylist substring must reject");
    assert!(matches!(
        err,
        ExportSecretLeakage::DenylistEntryObserved { .. }
    ));
}

#[test]
fn scan_accepts_clean_text() {
    scan_for_raw_export_secrets("plain redacted text", &[]).expect("clean text must accept");
    scan_for_raw_export_secrets("user-id-redacted-pseudonym", &["other-secret".to_string()])
        .expect("non-matching denylist must accept");
}

#[test]
fn adapter_rejects_pat_prefix_in_request_field() {
    let mut draft = baseline_request_draft();
    draft.template_id = "tpl-ghp_ABCDEFGHIJKLMN".to_string();
    let request = ExportRequest::from_draft(draft).unwrap();
    let document = document_with_supported_blocks();
    let err = assemble_manifest_only(&request, &document)
        .expect_err("PAT prefix in template_id must reject");
    assert_eq!(err.code, "EXPORT_RAW_SECRET_REJECTED");
}

#[test]
fn adapter_rejects_url_credential_in_request_field() {
    let mut draft = baseline_request_draft();
    draft.requested_by_role = "https://user:tok@example.com/instructor".to_string();
    let request = ExportRequest::from_draft(draft).unwrap();
    let document = document_with_supported_blocks();
    let err = assemble_manifest_only(&request, &document)
        .expect_err("URL credential form in requested_by_role must reject");
    assert_eq!(err.code, "EXPORT_RAW_SECRET_REJECTED");
}

#[test]
fn adapter_accepts_clean_request_fields() {
    let request = ExportRequest::from_draft(baseline_request_draft()).unwrap();
    let document = document_with_supported_blocks();
    assemble_manifest_only(&request, &document)
        .expect("clean request fields should not be rejected");
}

#[test]
fn unsupported_blocks_each_produce_one_record_and_warning() {
    let request = ExportRequest::from_draft(baseline_request_draft()).unwrap();
    let document = ExportFixtureDocument {
        blocks: vec![
            ExportFixtureBlock {
                block_id: "block-quiz-001".to_string(),
                block_kind: "quiz".to_string(),
                content_hash: "a".repeat(64),
            },
            ExportFixtureBlock {
                block_id: "block-poll-001".to_string(),
                block_kind: "poll".to_string(),
                content_hash: "b".repeat(64),
            },
        ],
    };
    let result = assemble_manifest_only(&request, &document).unwrap();
    assert_eq!(result.manifest.unsupported_blocks.len(), 2);
    let unsupported_codes: Vec<&'static str> = result
        .manifest
        .warnings
        .iter()
        .filter(|w| w.code.code() == "EXPORT_UNSUPPORTED_BLOCK")
        .map(|w| w.code.code())
        .collect();
    assert_eq!(unsupported_codes.len(), 2);
}
