use eduops_domain::{
    ProfessorCsvIntakeRequest, ProfessorCsvIntakeRow, RosterRecordStatus, intake_professor_csv,
};

fn baseline_row(student_internal_id: &str, repo_url: &str) -> ProfessorCsvIntakeRow {
    ProfessorCsvIntakeRow {
        course_id: "course_eduops_prof_csv_2026".to_string(),
        section_id: "section_a".to_string(),
        student_internal_id: student_internal_id.to_string(),
        student_display_name: format!("학생 {student_internal_id}"),
        email: Some(format!("{student_internal_id}@example.test")),
        github_repository_url: repo_url.to_string(),
        status: RosterRecordStatus::Imported,
        privacy_flags: vec![],
    }
}

fn baseline_request(rows: Vec<ProfessorCsvIntakeRow>) -> ProfessorCsvIntakeRequest {
    ProfessorCsvIntakeRequest {
        intake_id: "intake_prof_csv_001".to_string(),
        course_id: "course_eduops_prof_csv_2026".to_string(),
        source_csv_bytes:
            b"course_id,section_id,student_internal_id,student_display_name,github_repository_url\n"
                .to_vec(),
        rows,
    }
}

#[test]
fn happy_path_accepts_well_formed_rows_and_produces_deterministic_evidence() {
    let request = baseline_request(vec![
        baseline_row("stu_001", "https://github.com/acme-edu/cpp-lab-stu_001.git"),
        baseline_row("stu_002", "https://github.com/acme-edu/cpp-lab-stu_002"),
        baseline_row("stu_003", "git@github.com:acme-edu/cpp-lab-stu_003.git"),
    ]);

    let evidence = intake_professor_csv(&request).expect("happy path must succeed");
    assert_eq!(evidence.accepted_count, 3);
    assert_eq!(evidence.rejected_count, 0);
    assert_eq!(evidence.duplicate_source_repo_url_hash_count, 0);
    assert_eq!(evidence.intake_id, "intake_prof_csv_001");
    assert!(!evidence.canonical_json.is_empty());
    assert_eq!(evidence.evidence_sha256.len(), 64);
    assert!(
        evidence
            .audit_event_ids
            .contains(&"audit_prof_csv_intake_intake_prof_csv_001".to_string())
    );

    let again = intake_professor_csv(&request).expect("repeat call must succeed");
    assert_eq!(again.canonical_json, evidence.canonical_json);
    assert_eq!(again.evidence_sha256, evidence.evidence_sha256);
}

#[test]
fn evidence_does_not_contain_raw_pii_or_raw_repository_url() {
    let request = baseline_request(vec![
        baseline_row("stu_001", "https://github.com/acme-edu/cpp-lab-stu_001.git"),
        baseline_row("stu_002", "git@github.com:acme-edu/cpp-lab-stu_002.git"),
    ]);

    let evidence = intake_professor_csv(&request).expect("happy path");
    let canonical = &evidence.canonical_json;
    assert!(
        !canonical.contains("stu_001@example.test"),
        "raw email must not appear in evidence"
    );
    assert!(
        !canonical.contains("https://github.com/acme-edu/cpp-lab-stu_001"),
        "raw https URL must not appear in evidence"
    );
    assert!(
        !canonical.contains("git@github.com:acme-edu/cpp-lab-stu_002"),
        "raw ssh URL must not appear in evidence"
    );
    assert!(
        !canonical.contains("\"student_internal_id\":\"stu_001\""),
        "raw student_internal_id must not appear in evidence"
    );

    for redacted in &evidence.redacted_rows {
        assert!(redacted.source_repo_url_hash.starts_with("fnv1a64:"));
        assert!(!redacted.canonical_json.contains("https://"));
        assert!(!redacted.canonical_json.contains("git@github.com"));
        assert!(!redacted.canonical_json.contains("@example.test"));
    }
}

#[test]
fn hardcoded_no_live_flags_are_false_and_no_raw_repository_url_persisted_is_true() {
    let request = baseline_request(vec![baseline_row(
        "stu_001",
        "https://github.com/acme-edu/cpp-lab-stu_001.git",
    )]);
    let evidence = intake_professor_csv(&request).expect("happy path");
    assert!(!evidence.external_call_made);
    assert!(!evidence.external_side_effect_made);
    assert!(!evidence.github_mutation_made);
    assert!(!evidence.live_external_action);
    assert!(!evidence.clone_readonly_executed);
    assert!(evidence.no_raw_secret_observed);
    assert!(evidence.no_raw_repository_url_persisted);
}

#[test]
fn missing_required_field_is_rejected_with_required_field_empty_code() {
    let mut row = baseline_row("stu_001", "https://github.com/acme-edu/cpp-lab-stu_001.git");
    row.student_display_name = "   ".to_string();
    let request = baseline_request(vec![row]);
    let evidence = intake_professor_csv(&request).expect("intake must produce evidence");
    assert_eq!(evidence.accepted_count, 0);
    assert_eq!(evidence.rejected_count, 1);
    assert_eq!(
        evidence.rejected_rows[0].code,
        "PROF_CSV_REQUIRED_FIELD_EMPTY"
    );
}

#[test]
fn unsupported_url_form_is_rejected_with_url_form_rejected_code() {
    let request = baseline_request(vec![baseline_row(
        "stu_001",
        "http://gitlab.example.com/acme-edu/cpp-lab.git",
    )]);
    let evidence = intake_professor_csv(&request).expect("intake must produce evidence");
    assert_eq!(evidence.accepted_count, 0);
    assert_eq!(evidence.rejected_count, 1);
    assert_eq!(evidence.rejected_rows[0].code, "PROF_CSV_URL_FORM_REJECTED");
}

#[test]
fn url_credential_form_is_rejected_with_url_credential_rejected_code() {
    let request = baseline_request(vec![baseline_row(
        "stu_001",
        "https://user:token@github.com/acme-edu/cpp-lab.git",
    )]);
    let evidence = intake_professor_csv(&request).expect("intake must produce evidence");
    assert_eq!(evidence.accepted_count, 0);
    assert_eq!(evidence.rejected_count, 1);
    assert_eq!(
        evidence.rejected_rows[0].code,
        "PROF_CSV_URL_CREDENTIAL_REJECTED"
    );
}

#[test]
fn duplicate_student_internal_id_is_rejected() {
    let request = baseline_request(vec![
        baseline_row("stu_001", "https://github.com/acme-edu/cpp-lab-stu_001.git"),
        baseline_row(
            "stu_001",
            "https://github.com/acme-edu/cpp-lab-stu_001-clone.git",
        ),
    ]);
    let evidence = intake_professor_csv(&request).expect("intake must produce evidence");
    assert_eq!(evidence.accepted_count, 1);
    assert_eq!(evidence.rejected_count, 1);
    assert_eq!(
        evidence.rejected_rows[0].code,
        "PROF_CSV_DUPLICATE_STUDENT_INTERNAL_ID"
    );
}

#[test]
fn duplicate_source_repo_url_hash_is_counted_but_accepted() {
    let request = baseline_request(vec![
        baseline_row("stu_001", "https://github.com/acme-edu/cpp-lab-shared.git"),
        baseline_row("stu_002", "https://github.com/acme-edu/cpp-lab-shared.git"),
    ]);
    let evidence = intake_professor_csv(&request).expect("intake must produce evidence");
    assert_eq!(evidence.accepted_count, 2);
    assert_eq!(evidence.rejected_count, 0);
    assert_eq!(evidence.duplicate_source_repo_url_hash_count, 1);
}

#[test]
fn course_id_mismatch_is_rejected() {
    let mut row = baseline_row("stu_001", "https://github.com/acme-edu/cpp-lab.git");
    row.course_id = "course_other_2026".to_string();
    let request = baseline_request(vec![row]);
    let evidence = intake_professor_csv(&request).expect("intake must produce evidence");
    assert_eq!(evidence.accepted_count, 0);
    assert_eq!(evidence.rejected_count, 1);
    assert_eq!(
        evidence.rejected_rows[0].code,
        "PROF_CSV_COURSE_ID_MISMATCH"
    );
}

#[test]
fn evidence_sha256_is_64_hex_chars_and_changes_when_input_changes() {
    let a = intake_professor_csv(&baseline_request(vec![baseline_row(
        "stu_001",
        "https://github.com/acme-edu/cpp-lab-stu_001.git",
    )]))
    .expect("happy path");
    let b = intake_professor_csv(&baseline_request(vec![baseline_row(
        "stu_002",
        "https://github.com/acme-edu/cpp-lab-stu_002.git",
    )]))
    .expect("happy path");
    assert_eq!(a.evidence_sha256.len(), 64);
    assert!(a.evidence_sha256.chars().all(|c| c.is_ascii_hexdigit()));
    assert_ne!(a.evidence_sha256, b.evidence_sha256);
}
