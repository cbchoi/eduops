use eduops_domain::{
    IdentityBinding, IdentityBindingError, IdentityBindingOverride, IdentityBindingRegistry,
    IdentityBindingStatus, RosterImportRequest, RosterRecord, RosterRecordInput,
    RosterRecordStatus, import_roster_records,
};

fn sample_accepted_records() -> Vec<RosterRecord> {
    let request = RosterImportRequest {
        course_id: "course_sweng101_2026-spring".to_string(),
        source_path: "fixtures/roster/section_a.csv".to_string(),
        file_content: b"header\n".to_vec(),
        records: vec![
            RosterRecordInput {
                course_id: "course_sweng101_2026-spring".to_string(),
                section_id: "section_a".to_string(),
                student_internal_id: "stu_0001".to_string(),
                student_display_name: "김민준".to_string(),
                email: Some("minjun@example.ac.kr".to_string()),
                github_username_claimed: Some("minjun-kim".to_string()),
                status: RosterRecordStatus::Imported,
                privacy_flags: Vec::new(),
            },
            RosterRecordInput {
                course_id: "course_sweng101_2026-spring".to_string(),
                section_id: "section_a".to_string(),
                student_internal_id: "stu_0002".to_string(),
                student_display_name: "이서연".to_string(),
                email: None,
                github_username_claimed: Some("seoyeon-lee".to_string()),
                status: RosterRecordStatus::Imported,
                privacy_flags: Vec::new(),
            },
        ],
    };
    import_roster_records(&request)
        .expect("seed import")
        .accepted
}

#[test]
fn invite_then_bind_flow_records_audit_evidence() {
    let mut registry = IdentityBindingRegistry::new();
    let records = sample_accepted_records();

    let invited = registry.invite(&records[0], "instructor").expect("invite");
    assert_eq!(invited.status, IdentityBindingStatus::Invited);
    assert!(invited.audit_event_id.starts_with("audit_identity_invite_"));

    let bound = registry
        .bind(&records[0], "minjun-kim", "instructor")
        .expect("bind");
    assert_eq!(bound.status, IdentityBindingStatus::Bound);
    assert_eq!(
        bound.approved_github_username.as_deref(),
        Some("minjun-kim")
    );
    assert!(bound.audit_event_id.starts_with("audit_identity_bind_"));
    assert_eq!(registry.snapshot().len(), 1);
}

#[test]
fn bind_without_invite_is_rejected() {
    let mut registry = IdentityBindingRegistry::new();
    let records = sample_accepted_records();

    let error = registry
        .bind(&records[0], "minjun-kim", "instructor")
        .expect_err("must reject bind without invite");
    assert_eq!(error.code, "EDUOPS_IDENTITY_INVALID_TRANSITION");
}

#[test]
fn duplicate_institutional_id_binding_is_rejected_without_override() {
    let mut registry = IdentityBindingRegistry::new();
    let records = sample_accepted_records();

    registry.invite(&records[0], "instructor").expect("invite");
    registry
        .bind(&records[0], "minjun-kim", "instructor")
        .expect("first bind");

    let mut conflicting = records[0].clone();
    conflicting.github_username_claimed = Some("another-username".to_string());
    let error = registry
        .invite(&conflicting, "instructor")
        .expect_err("must reject duplicate institutional id");
    assert_eq!(error.code, "EDUOPS_IDENTITY_DUPLICATE_INTERNAL_ID");
}

#[test]
fn duplicate_github_username_binding_is_rejected_without_override() {
    let mut registry = IdentityBindingRegistry::new();
    let records = sample_accepted_records();

    registry
        .invite(&records[0], "instructor")
        .expect("invite a");
    registry
        .bind(&records[0], "minjun-kim", "instructor")
        .expect("bind a");
    registry
        .invite(&records[1], "instructor")
        .expect("invite b");

    let error = registry
        .bind(&records[1], "minjun-kim", "instructor")
        .expect_err("must reject duplicate github username");
    assert_eq!(error.code, "EDUOPS_IDENTITY_DUPLICATE_GITHUB_USERNAME");
}

#[test]
fn override_allows_duplicate_github_username_when_evidence_present() {
    let mut registry = IdentityBindingRegistry::new();
    let records = sample_accepted_records();

    registry
        .invite(&records[0], "instructor")
        .expect("invite a");
    registry
        .bind(&records[0], "minjun-kim", "instructor")
        .expect("bind a");
    registry
        .invite(&records[1], "instructor")
        .expect("invite b");

    let override_evidence = IdentityBindingOverride {
        actor: "instructor".to_string(),
        reason: "shared lab account approved by registrar".to_string(),
        approval_ref: "registrar-decision-2026-05-15".to_string(),
    };
    let bound = registry
        .bind_with_override(&records[1], "minjun-kim", "instructor", override_evidence)
        .expect("override bind");
    assert_eq!(bound.status, IdentityBindingStatus::Bound);
    assert!(bound.override_evidence.is_some());
    assert!(
        bound
            .audit_event_id
            .starts_with("audit_identity_bind_override_")
    );
}

#[test]
fn snapshot_is_sorted_by_internal_id() {
    let mut registry = IdentityBindingRegistry::new();
    let records = sample_accepted_records();
    registry
        .invite(&records[1], "instructor")
        .expect("invite b");
    registry
        .invite(&records[0], "instructor")
        .expect("invite a");

    let snapshot = registry.snapshot();
    assert_eq!(snapshot[0].student_internal_id, "stu_0001");
    assert_eq!(snapshot[1].student_internal_id, "stu_0002");
}

#[test]
fn invalid_transition_after_bind_is_rejected() {
    let mut registry = IdentityBindingRegistry::new();
    let records = sample_accepted_records();

    registry.invite(&records[0], "instructor").expect("invite");
    registry
        .bind(&records[0], "minjun-kim", "instructor")
        .expect("bind");

    let error: IdentityBindingError = registry
        .invite(&records[0], "instructor")
        .expect_err("must reject invite after bind");
    assert_eq!(error.code, "EDUOPS_IDENTITY_INVALID_TRANSITION");
}

#[test]
fn binding_uses_redacted_record_fingerprints() {
    let mut registry = IdentityBindingRegistry::new();
    let records = sample_accepted_records();

    registry.invite(&records[0], "instructor").expect("invite");
    let bound = registry
        .bind(&records[0], "minjun-kim", "instructor")
        .expect("bind");
    let IdentityBinding {
        github_username_sha256,
        ..
    } = bound;
    assert!(github_username_sha256.is_some());
    assert_eq!(github_username_sha256.as_deref().unwrap().len(), 64);
}
