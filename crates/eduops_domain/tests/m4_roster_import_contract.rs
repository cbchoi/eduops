use eduops_domain::{
    ROSTER_SCHEMA_VERSION, RosterImportRequest, RosterRecordInput, RosterRecordStatus,
    import_roster_records, redact_roster_record,
};

fn sample_input() -> Vec<RosterRecordInput> {
    vec![
        RosterRecordInput {
            course_id: "course_sweng101_2026-spring".to_string(),
            section_id: "section_a".to_string(),
            student_internal_id: "stu_0001".to_string(),
            student_display_name: "김민준".to_string(),
            email: Some("minjun@example.ac.kr".to_string()),
            github_username_claimed: Some("minjun-kim".to_string()),
            status: RosterRecordStatus::Imported,
            privacy_flags: vec!["pii_email".to_string()],
        },
        RosterRecordInput {
            course_id: "course_sweng101_2026-spring".to_string(),
            section_id: "section_a".to_string(),
            student_internal_id: "stu_0002".to_string(),
            student_display_name: "이서연".to_string(),
            email: None,
            github_username_claimed: None,
            status: RosterRecordStatus::Imported,
            privacy_flags: Vec::new(),
        },
    ]
}

fn make_request(records: Vec<RosterRecordInput>) -> RosterImportRequest {
    RosterImportRequest {
        course_id: "course_sweng101_2026-spring".to_string(),
        source_path: "fixtures/roster/section_a.csv".to_string(),
        file_content: b"course_id,section_id,student_internal_id,student_display_name\n".to_vec(),
        records,
    }
}

#[test]
fn deterministic_import_produces_stable_evidence_hash() {
    let request_a = make_request(sample_input());
    let request_b = make_request(sample_input().into_iter().rev().collect());

    let evidence_a = import_roster_records(&request_a).expect("import a");
    let evidence_b = import_roster_records(&request_b).expect("import b");

    assert_eq!(
        evidence_a.canonical_evidence_json,
        evidence_b.canonical_evidence_json
    );
    assert_eq!(
        evidence_a.canonical_evidence_sha256,
        evidence_b.canonical_evidence_sha256
    );
    assert_eq!(evidence_a.canonical_evidence_sha256.len(), 64);
    assert_eq!(evidence_a.file_content_sha256.len(), 64);
    assert_eq!(evidence_a.accepted_count, 2);
    assert_eq!(evidence_a.rejected_count, 0);
    assert_eq!(evidence_a.schema_version, ROSTER_SCHEMA_VERSION);
    assert!(
        evidence_a
            .audit_event_id
            .starts_with("audit_roster_import_")
    );
    assert!(
        evidence_a
            .canonical_evidence_json
            .contains("\"schema_version\":\"eduops.roster/0.1\"")
    );
}

#[test]
fn duplicate_internal_id_is_rejected() {
    let mut input = sample_input();
    input.push(RosterRecordInput {
        course_id: "course_sweng101_2026-spring".to_string(),
        section_id: "section_a".to_string(),
        student_internal_id: "stu_0001".to_string(),
        student_display_name: "박지원".to_string(),
        email: None,
        github_username_claimed: None,
        status: RosterRecordStatus::Imported,
        privacy_flags: Vec::new(),
    });
    let evidence =
        import_roster_records(&make_request(input)).expect("import succeeds with reject");

    assert_eq!(evidence.accepted_count, 2);
    assert_eq!(evidence.rejected_count, 1);
    let codes: Vec<&str> = evidence.rejected.iter().map(|r| r.code.as_str()).collect();
    assert!(codes.contains(&"EDUOPS_ROSTER_DUPLICATE_INTERNAL_ID"));
}

#[test]
fn duplicate_github_username_is_rejected() {
    let mut input = sample_input();
    input.push(RosterRecordInput {
        course_id: "course_sweng101_2026-spring".to_string(),
        section_id: "section_a".to_string(),
        student_internal_id: "stu_0003".to_string(),
        student_display_name: "최예진".to_string(),
        email: None,
        github_username_claimed: Some("minjun-kim".to_string()),
        status: RosterRecordStatus::Imported,
        privacy_flags: Vec::new(),
    });
    let evidence = import_roster_records(&make_request(input)).expect("import");

    let codes: Vec<&str> = evidence.rejected.iter().map(|r| r.code.as_str()).collect();
    assert!(codes.contains(&"EDUOPS_ROSTER_DUPLICATE_GITHUB_USERNAME"));
}

#[test]
fn required_field_missing_is_rejected() {
    let mut input = sample_input();
    input.push(RosterRecordInput {
        course_id: "course_sweng101_2026-spring".to_string(),
        section_id: "section_a".to_string(),
        student_internal_id: "".to_string(),
        student_display_name: "잘못된 레코드".to_string(),
        email: None,
        github_username_claimed: None,
        status: RosterRecordStatus::Imported,
        privacy_flags: Vec::new(),
    });
    let evidence = import_roster_records(&make_request(input)).expect("import");

    let codes: Vec<&str> = evidence.rejected.iter().map(|r| r.code.as_str()).collect();
    assert!(codes.contains(&"EDUOPS_ROSTER_MISSING_REQUIRED_FIELD"));
}

#[test]
fn pii_denylist_pattern_in_display_name_is_rejected() {
    let mut input = sample_input();
    input.push(RosterRecordInput {
        course_id: "course_sweng101_2026-spring".to_string(),
        section_id: "section_a".to_string(),
        student_internal_id: "stu_0099".to_string(),
        student_display_name: "ssn=900101-1234567".to_string(),
        email: None,
        github_username_claimed: None,
        status: RosterRecordStatus::Imported,
        privacy_flags: Vec::new(),
    });
    let evidence = import_roster_records(&make_request(input)).expect("import");
    let codes: Vec<&str> = evidence.rejected.iter().map(|r| r.code.as_str()).collect();
    assert!(codes.contains(&"EDUOPS_ROSTER_PII_DENYLIST_HIT"));
}

#[test]
fn redacted_record_omits_raw_email_and_raw_github_username() {
    let evidence = import_roster_records(&make_request(sample_input())).expect("import");
    let accepted = &evidence.accepted[0];
    let redacted = redact_roster_record(accepted);

    assert!(!redacted.canonical_json.contains("minjun@example.ac.kr"));
    assert!(!redacted.canonical_json.contains("minjun-kim"));
    assert!(redacted.canonical_json.contains("\"email_sha256\":"));
    assert!(
        redacted
            .canonical_json
            .contains("\"github_username_sha256\":")
    );
    assert!(redacted.canonical_json.contains("\"student_internal_id\":"));
    assert!(
        redacted
            .canonical_json
            .contains("\"student_display_name\":")
    );
}
