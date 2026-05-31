//! RED/GREEN contract for `TC-M3-EDITOR-BRIDGE-005` validation fail-closed per
//! [Editor Adapter Bridge TC-005 Fixture Source Contract Specification] v0.1.0,
//! scoped to the bridge specification §12 anchor's four named validation
//! categories: duplicate block IDs, unsupported schema, unsupported-node loss,
//! and privacy-class visibility violations.
//!
//! In-memory validation-request test-bucket shape elected per spec §2 — no new
//! fixture JSON artifact is authored.

use eduops_domain::editor_bridge::{
    ValidationDisposition, ValidationSeverity, validate_block_document_from_fixture_json,
};

#[test]
fn tc_005_clean_document_is_accepted() {
    let fixture = r#"{
  "blocks": [
    {
      "block_id": "blk-1",
      "order_key": "0001",
      "parent_block_id": null,
      "payload": { "kind": "paragraph", "text": "안녕 hello" },
      "privacy_class": "course",
      "role": "paragraph",
      "validation_state": "unchecked"
    },
    {
      "block_id": "blk-2",
      "order_key": "0002",
      "parent_block_id": null,
      "payload": { "kind": "heading", "text": "TC-005" },
      "privacy_class": "course",
      "role": "heading-2",
      "validation_state": "unchecked"
    }
  ],
  "document_id": "doc-tc-005-clean",
  "editor_kind": "fixture-toolkit-neutral",
  "owner_scope": "workspace",
  "schema_version": "eduops-block-schema/0.1",
  "validation_profile": "strict"
}"#;

    let outcome = validate_block_document_from_fixture_json(fixture)
        .expect("clean document validates without a fixture-authoring error");
    assert_eq!(outcome.document_id, "doc-tc-005-clean");
    assert!(
        outcome.findings.is_empty(),
        "clean document has no findings"
    );
    assert_eq!(outcome.disposition, ValidationDisposition::Accepted);
}

#[test]
fn tc_005_duplicate_block_id_is_rejected() {
    let fixture = r#"{
  "blocks": [
    {
      "block_id": "blk-dup",
      "order_key": "0001",
      "parent_block_id": null,
      "payload": { "kind": "paragraph", "text": "first" },
      "privacy_class": "course",
      "role": "paragraph",
      "validation_state": "unchecked"
    },
    {
      "block_id": "blk-dup",
      "order_key": "0002",
      "parent_block_id": null,
      "payload": { "kind": "paragraph", "text": "second" },
      "privacy_class": "course",
      "role": "paragraph",
      "validation_state": "unchecked"
    }
  ],
  "document_id": "doc-tc-005-duplicate-id",
  "editor_kind": "fixture-toolkit-neutral",
  "owner_scope": "workspace",
  "schema_version": "eduops-block-schema/0.1",
  "validation_profile": "strict"
}"#;

    let outcome = validate_block_document_from_fixture_json(fixture)
        .expect("structurally valid fixture parses");
    assert_eq!(outcome.disposition, ValidationDisposition::Rejected);
    let finding = outcome
        .findings
        .iter()
        .find(|f| f.rule_id.contains("BLOCK_ID"))
        .expect("a block-id uniqueness finding is present");
    assert_eq!(finding.severity, ValidationSeverity::Error);
    assert_eq!(finding.target_block_id.as_deref(), Some("blk-dup"));
    assert!(!finding.diagnostic.is_empty());
}

#[test]
fn tc_005_unsupported_schema_version_is_rejected() {
    let fixture = r#"{
  "blocks": [
    {
      "block_id": "blk-1",
      "order_key": "0001",
      "parent_block_id": null,
      "payload": { "kind": "paragraph", "text": "hello" },
      "privacy_class": "course",
      "role": "paragraph",
      "validation_state": "unchecked"
    }
  ],
  "document_id": "doc-tc-005-bad-schema",
  "editor_kind": "fixture-toolkit-neutral",
  "owner_scope": "workspace",
  "schema_version": "eduops-block-schema/9.9",
  "validation_profile": "strict"
}"#;

    let outcome = validate_block_document_from_fixture_json(fixture)
        .expect("structurally valid fixture parses");
    assert_eq!(outcome.disposition, ValidationDisposition::Rejected);
    let finding = outcome
        .findings
        .iter()
        .find(|f| f.rule_id.contains("SCHEMA"))
        .expect("a schema-version finding is present");
    assert_eq!(finding.severity, ValidationSeverity::Error);
    assert_eq!(
        finding.target_block_id, None,
        "schema finding is document-level"
    );
}

#[test]
fn tc_005_unsupported_block_kind_strict_is_rejected() {
    let fixture = r#"{
  "blocks": [
    {
      "block_id": "blk-diagram",
      "order_key": "0001",
      "parent_block_id": null,
      "payload": { "kind": "diagram" },
      "privacy_class": "course",
      "role": "diagram",
      "validation_state": "unchecked"
    }
  ],
  "document_id": "doc-tc-005-unsupported-strict",
  "editor_kind": "fixture-toolkit-neutral",
  "owner_scope": "workspace",
  "schema_version": "eduops-block-schema/0.1",
  "validation_profile": "strict"
}"#;

    let outcome = validate_block_document_from_fixture_json(fixture)
        .expect("structurally valid fixture parses");
    assert_eq!(outcome.disposition, ValidationDisposition::Rejected);
    let finding = outcome
        .findings
        .iter()
        .find(|f| f.rule_id.contains("UNSUPPORTED_BLOCK"))
        .expect("an unsupported-block finding is present");
    assert_eq!(finding.severity, ValidationSeverity::Error);
    assert_eq!(finding.target_block_id.as_deref(), Some("blk-diagram"));
}

#[test]
fn tc_005_unsupported_block_kind_lossy_warn_is_accepted_with_warnings() {
    let fixture = r#"{
  "blocks": [
    {
      "block_id": "blk-diagram",
      "order_key": "0001",
      "parent_block_id": null,
      "payload": { "kind": "diagram" },
      "privacy_class": "course",
      "role": "diagram",
      "validation_state": "unchecked"
    }
  ],
  "document_id": "doc-tc-005-unsupported-lossy",
  "editor_kind": "fixture-toolkit-neutral",
  "owner_scope": "workspace",
  "schema_version": "eduops-block-schema/0.1",
  "validation_profile": "lossy-warn"
}"#;

    let outcome = validate_block_document_from_fixture_json(fixture)
        .expect("structurally valid fixture parses");
    assert_eq!(
        outcome.disposition,
        ValidationDisposition::AcceptedWithWarnings
    );
    let finding = outcome
        .findings
        .iter()
        .find(|f| f.rule_id.contains("UNSUPPORTED_BLOCK"))
        .expect("an unsupported-block finding is present");
    assert_eq!(finding.severity, ValidationSeverity::Warning);
    assert_eq!(finding.target_block_id.as_deref(), Some("blk-diagram"));
}

#[test]
fn tc_005_private_block_in_knowledge_scope_is_rejected() {
    let fixture = r#"{
  "blocks": [
    {
      "block_id": "blk-private",
      "order_key": "0001",
      "parent_block_id": null,
      "payload": { "kind": "paragraph", "text": "secret" },
      "privacy_class": "student_private",
      "role": "paragraph",
      "validation_state": "unchecked"
    }
  ],
  "document_id": "doc-tc-005-privacy",
  "editor_kind": "fixture-toolkit-neutral",
  "owner_scope": "knowledge",
  "schema_version": "eduops-block-schema/0.1",
  "validation_profile": "strict"
}"#;

    let outcome = validate_block_document_from_fixture_json(fixture)
        .expect("structurally valid fixture parses");
    assert_eq!(outcome.disposition, ValidationDisposition::Rejected);
    let finding = outcome
        .findings
        .iter()
        .find(|f| f.rule_id.contains("PRIVACY"))
        .expect("a privacy-class visibility finding is present");
    assert_eq!(finding.severity, ValidationSeverity::Error);
    assert_eq!(finding.target_block_id.as_deref(), Some("blk-private"));
}

#[test]
fn tc_005_unknown_top_level_envelope_key_is_a_fixture_authoring_error() {
    // Structural envelope errors are fixture-authoring errors (Err), distinct
    // from validation findings (Ok with a rejected disposition).
    let fixture = r#"{
  "blocks": [],
  "document_id": "doc-tc-005-unknown-key",
  "editor_kind": "fixture-toolkit-neutral",
  "extra_field": "not_allowed",
  "owner_scope": "workspace",
  "schema_version": "eduops-block-schema/0.1",
  "validation_profile": "strict"
}"#;

    let err = validate_block_document_from_fixture_json(fixture)
        .expect_err("unknown top-level envelope key is rejected as a fixture-authoring error");
    assert!(
        err.code.starts_with("M3_EDITOR_BRIDGE_TC005_"),
        "rejection code shall use the TC-005 prefix, got {}",
        err.code
    );
    assert!(err.code.contains("ENVELOPE_UNKNOWN_KEY"));
}
