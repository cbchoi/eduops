use eduops_domain::{
    ProfessorCsvIntakeRequest, ProfessorCsvIntakeRow, RosterRecordStatus, intake_professor_csv,
    scan_professor_csv_evidence_for_raw_secrets,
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
        intake_id: "intake_prof_csv_safety_001".to_string(),
        course_id: "course_eduops_prof_csv_2026".to_string(),
        source_csv_bytes:
            b"course_id,section_id,student_internal_id,student_display_name,github_repository_url\n"
                .to_vec(),
        rows,
    }
}

#[test]
fn raw_pat_in_student_internal_id_is_rejected_with_raw_secret_code() {
    let request = baseline_request(vec![baseline_row(
        "ghp_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
        "https://github.com/acme-edu/cpp-lab.git",
    )]);
    let evidence = intake_professor_csv(&request).expect("intake must produce evidence");
    assert_eq!(evidence.accepted_count, 0);
    assert_eq!(evidence.rejected_count, 1);
    assert_eq!(
        evidence.rejected_rows[0].code,
        "PROF_CSV_RAW_SECRET_REJECTED"
    );
}

#[test]
fn raw_pat_in_student_display_name_is_rejected_with_raw_secret_code() {
    let mut row = baseline_row("stu_001", "https://github.com/acme-edu/cpp-lab.git");
    row.student_display_name = "ghp_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA".to_string();
    let request = baseline_request(vec![row]);
    let evidence = intake_professor_csv(&request).expect("intake must produce evidence");
    assert_eq!(
        evidence.rejected_rows[0].code,
        "PROF_CSV_RAW_SECRET_REJECTED"
    );
}

#[test]
fn raw_pat_prefix_github_pat_is_also_rejected() {
    let mut row = baseline_row("stu_001", "https://github.com/acme-edu/cpp-lab.git");
    row.email = Some("github_pat_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA".to_string());
    let request = baseline_request(vec![row]);
    let evidence = intake_professor_csv(&request).expect("intake must produce evidence");
    assert_eq!(
        evidence.rejected_rows[0].code,
        "PROF_CSV_RAW_SECRET_REJECTED"
    );
}

#[test]
fn url_credential_form_anywhere_else_is_rejected_with_raw_secret_code() {
    let mut row = baseline_row("stu_001", "https://github.com/acme-edu/cpp-lab.git");
    row.privacy_flags = vec!["https://user:token@example.com/leak".to_string()];
    let request = baseline_request(vec![row]);
    let evidence = intake_professor_csv(&request).expect("intake must produce evidence");
    assert_eq!(
        evidence.rejected_rows[0].code,
        "PROF_CSV_RAW_SECRET_REJECTED"
    );
}

#[test]
fn raw_pat_in_a_single_row_does_not_taint_other_rows() {
    let unsafe_row = baseline_row(
        "ghp_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
        "https://github.com/acme-edu/cpp-lab.git",
    );
    let safe_row = baseline_row("stu_002", "https://github.com/acme-edu/cpp-lab-stu_002.git");
    let request = baseline_request(vec![unsafe_row, safe_row]);
    let evidence = intake_professor_csv(&request).expect("intake must produce evidence");
    assert_eq!(evidence.accepted_count, 1);
    assert_eq!(evidence.rejected_count, 1);
    assert_eq!(
        evidence.rejected_rows[0].code,
        "PROF_CSV_RAW_SECRET_REJECTED"
    );
}

#[test]
fn clean_evidence_passes_post_construction_raw_secret_scan() {
    let request = baseline_request(vec![baseline_row(
        "stu_001",
        "https://github.com/acme-edu/cpp-lab-stu_001.git",
    )]);
    let evidence = intake_professor_csv(&request).expect("intake must produce evidence");
    let denylist: &[&str] = &[];
    assert!(scan_professor_csv_evidence_for_raw_secrets(&evidence, denylist).is_ok());
}

#[test]
fn post_construction_scan_rejects_pat_prefix_injected_into_canonical_json() {
    let request = baseline_request(vec![baseline_row(
        "stu_001",
        "https://github.com/acme-edu/cpp-lab-stu_001.git",
    )]);
    let mut evidence = intake_professor_csv(&request).expect("intake must produce evidence");
    evidence
        .canonical_json
        .push_str(",\"injected\":\"ghp_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\"");
    let denylist: &[&str] = &[];
    let result = scan_professor_csv_evidence_for_raw_secrets(&evidence, denylist);
    assert!(
        result.is_err(),
        "post-construction scan must reject PAT-prefix injection"
    );
}

#[test]
fn post_construction_scan_rejects_url_credential_injected_into_audit_ids() {
    let request = baseline_request(vec![baseline_row(
        "stu_001",
        "https://github.com/acme-edu/cpp-lab-stu_001.git",
    )]);
    let mut evidence = intake_professor_csv(&request).expect("intake must produce evidence");
    evidence
        .audit_event_ids
        .push("audit_prof_csv_injected_https://user:token@example.com/".to_string());
    let denylist: &[&str] = &[];
    let result = scan_professor_csv_evidence_for_raw_secrets(&evidence, denylist);
    assert!(
        result.is_err(),
        "post-construction scan must reject URL credential form in audit ids"
    );
}

#[test]
fn post_construction_scan_rejects_denylist_match() {
    let request = baseline_request(vec![baseline_row(
        "stu_001",
        "https://github.com/acme-edu/cpp-lab-stu_001.git",
    )]);
    let mut evidence = intake_professor_csv(&request).expect("intake must produce evidence");
    evidence
        .canonical_json
        .push_str(",\"injected\":\"course_secret_alpha\"");
    let denylist: &[&str] = &["course_secret_alpha"];
    let result = scan_professor_csv_evidence_for_raw_secrets(&evidence, denylist);
    assert!(
        result.is_err(),
        "post-construction scan must reject denylist substring"
    );
}
