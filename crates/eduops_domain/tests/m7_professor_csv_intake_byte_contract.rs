use eduops_domain::{
    PROFESSOR_CSV_INTAKE_SCHEMA_VERSION, ProfessorCsvIntakeRequest, ProfessorCsvIntakeRow,
    RosterRecordStatus, intake_professor_csv, intake_professor_csv_from_bytes,
};

const COURSE_ID: &str = "course_eduops_prof_csv_byte_2026";

fn equivalent_row(
    student_internal_id: &str,
    display_name: &str,
    repo_url: &str,
) -> ProfessorCsvIntakeRow {
    ProfessorCsvIntakeRow {
        course_id: COURSE_ID.to_string(),
        section_id: "section_a".to_string(),
        student_internal_id: student_internal_id.to_string(),
        student_display_name: display_name.to_string(),
        email: None,
        github_repository_url: repo_url.to_string(),
        status: RosterRecordStatus::Imported,
        privacy_flags: vec![],
    }
}

fn equivalent_request_from_rows(
    intake_id: &str,
    rows: Vec<ProfessorCsvIntakeRow>,
    source_csv_bytes: Vec<u8>,
) -> ProfessorCsvIntakeRequest {
    ProfessorCsvIntakeRequest {
        intake_id: intake_id.to_string(),
        course_id: COURSE_ID.to_string(),
        source_csv_bytes,
        rows,
    }
}

#[test]
fn happy_path_decodes_utf8_csv_and_matches_row_input_pipeline() {
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,학생 stu_001,https://github.com/acme-edu/cpp-lab-stu_001.git\n\
         {COURSE_ID},section_a,stu_002,학생 stu_002,git@github.com:acme-edu/cpp-lab-stu_002.git\n"
    );

    let by_bytes = intake_professor_csv_from_bytes("intake_byte_001", COURSE_ID, csv.as_bytes())
        .expect("byte parser must succeed for well-formed UTF-8 CSV");

    let by_rows = intake_professor_csv(&equivalent_request_from_rows(
        "intake_byte_001",
        vec![
            equivalent_row(
                "stu_001",
                "학생 stu_001",
                "https://github.com/acme-edu/cpp-lab-stu_001.git",
            ),
            equivalent_row(
                "stu_002",
                "학생 stu_002",
                "git@github.com:acme-edu/cpp-lab-stu_002.git",
            ),
        ],
        csv.as_bytes().to_vec(),
    ))
    .expect("equivalent row-input pipeline must succeed");

    assert_eq!(
        by_bytes.canonical_json, by_rows.canonical_json,
        "byte parser canonical JSON must equal equivalent row-input pipeline output"
    );
    assert_eq!(by_bytes.evidence_sha256, by_rows.evidence_sha256);
    assert_eq!(by_bytes.accepted_count, 2);
    assert_eq!(by_bytes.rejected_count, 0);
    assert_eq!(by_bytes.intake_id, "intake_byte_001");
    assert_eq!(by_bytes.schema_version, PROFESSOR_CSV_INTAKE_SCHEMA_VERSION);
}

#[test]
fn invalid_utf8_input_is_rejected_with_invalid_utf8_code() {
    // 0xFF/0xFE are invalid UTF-8 lead bytes.
    let bad = b"course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\xff\xfe garbage\n";
    let err = intake_professor_csv_from_bytes("intake_byte_002", COURSE_ID, bad)
        .expect_err("invalid UTF-8 bytes must be rejected");
    assert_eq!(err.code, "PROF_CSV_INVALID_UTF8");
    assert!(
        !err.message.as_bytes().contains(&0xffu8),
        "invalid bytes must not be echoed in the error message"
    );
}

#[test]
fn missing_header_row_is_rejected_with_header_missing_code() {
    let err = intake_professor_csv_from_bytes("intake_byte_003", COURSE_ID, b"")
        .expect_err("empty input must be rejected");
    assert_eq!(err.code, "PROF_CSV_HEADER_MISSING");
}

#[test]
fn unknown_header_column_is_rejected_with_unknown_column_code() {
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url,leaked_token\n\
         {COURSE_ID},section_a,stu_001,학생 stu_001,https://github.com/acme-edu/cpp-lab-stu_001.git,whatever\n"
    );
    let err = intake_professor_csv_from_bytes("intake_byte_004", COURSE_ID, csv.as_bytes())
        .expect_err("unknown columns must be rejected");
    assert_eq!(err.code, "PROF_CSV_UNKNOWN_COLUMN_REJECTED");
    assert!(
        !err.message.contains("whatever"),
        "row data must not leak into the error message"
    );
}

#[test]
fn missing_required_header_column_is_rejected_with_required_column_missing_code() {
    // Missing github_repository_url column.
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name\n\
         {COURSE_ID},section_a,stu_001,학생 stu_001\n"
    );
    let err = intake_professor_csv_from_bytes("intake_byte_005", COURSE_ID, csv.as_bytes())
        .expect_err("missing required column must be rejected");
    assert_eq!(err.code, "PROF_CSV_REQUIRED_COLUMN_MISSING");
}

#[test]
fn duplicate_header_column_is_rejected_with_duplicate_column_code() {
    let csv = "course_id,section_id,student_internal_id,student_display_name,student_display_name,github_repository_url\n";
    let err = intake_professor_csv_from_bytes("intake_byte_006", COURSE_ID, csv.as_bytes())
        .expect_err("duplicate header column must be rejected");
    assert_eq!(err.code, "PROF_CSV_DUPLICATE_HEADER_COLUMN");
}

#[test]
fn nfc_normalization_is_applied_so_nfd_and_nfc_inputs_produce_identical_row_canonical_json() {
    let composed_name = "학생 stu_001"; // NFC precomposed Korean glyphs

    // 학 = U+1112 U+1161 U+11A8 (HANGUL CHOSEONG HIEUH + JUNGSEONG A + JONGSEONG KIYEOK)
    // 생 = U+1109 U+1162 U+11BC (HANGUL CHOSEONG SIOS + JUNGSEONG AE + JONGSEONG IEUNG)
    let decomposed_name = "\u{1112}\u{1161}\u{11A8}\u{1109}\u{1162}\u{11BC} stu_001"; // NFD
    assert_ne!(
        composed_name.as_bytes(),
        decomposed_name.as_bytes(),
        "fixture must really differ at the byte level"
    );

    let csv_nfc = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,{composed_name},https://github.com/acme-edu/cpp-lab-stu_001.git\n"
    );
    let csv_nfd = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,{decomposed_name},https://github.com/acme-edu/cpp-lab-stu_001.git\n"
    );

    let by_nfc = intake_professor_csv_from_bytes("intake_byte_007", COURSE_ID, csv_nfc.as_bytes())
        .expect("NFC input must succeed");
    let by_nfd = intake_professor_csv_from_bytes("intake_byte_007", COURSE_ID, csv_nfd.as_bytes())
        .expect("NFD input must succeed");

    assert_eq!(by_nfc.accepted_count, 1);
    assert_eq!(by_nfd.accepted_count, 1);
    assert_eq!(
        by_nfc.redacted_rows[0].canonical_json, by_nfd.redacted_rows[0].canonical_json,
        "NFC normalization MUST make the row-level canonical JSON identical for NFC and NFD display-name inputs"
    );
    assert!(
        !by_nfd.redacted_rows[0]
            .canonical_json
            .contains(decomposed_name),
        "the raw NFD display name must not leak into the row canonical JSON"
    );
}

#[test]
fn per_row_validation_is_still_delegated_to_existing_pipeline() {
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,학생 stu_001,https://github.com/acme-edu/cpp-lab-stu_001.git\n\
         {COURSE_ID},section_a,stu_002,학생 stu_002,https://gitlab.com/acme-edu/cpp-lab-stu_002.git\n"
    );
    let evidence =
        intake_professor_csv_from_bytes("intake_byte_008", COURSE_ID, csv.as_bytes()).expect("ok");
    assert_eq!(evidence.accepted_count, 1);
    assert_eq!(evidence.rejected_count, 1);
    let rejection = &evidence.rejected_rows[0];
    assert_eq!(rejection.code, "PROF_CSV_URL_FORM_REJECTED");
}

#[test]
fn data_row_with_fewer_fields_than_header_is_rejected_as_required_field_empty() {
    // Row 2 has only 3 fields; the byte parser pads missing fields with empty strings, and the
    // existing row-input pipeline rejects with PROF_CSV_REQUIRED_FIELD_EMPTY per spec §4 rule 3.
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,학생 stu_001,https://github.com/acme-edu/cpp-lab-stu_001.git\n\
         {COURSE_ID},section_a,stu_002\n"
    );
    let evidence =
        intake_professor_csv_from_bytes("intake_byte_009", COURSE_ID, csv.as_bytes()).expect("ok");
    assert_eq!(evidence.accepted_count, 1);
    assert_eq!(evidence.rejected_count, 1);
    let rejection = &evidence.rejected_rows[0];
    assert_eq!(rejection.code, "PROF_CSV_REQUIRED_FIELD_EMPTY");
    assert!(
        !rejection.message.contains("stu_002"),
        "row data must not leak into rejection message"
    );
}

#[test]
fn data_row_with_more_fields_than_header_is_rejected_as_required_field_empty() {
    // Row 2 has 7 fields where the header has 5; the byte parser treats the structural mismatch
    // as PROF_CSV_REQUIRED_FIELD_EMPTY (all parsed fields are dropped to empty so the existing
    // pipeline rejects). The raw extra field MUST NOT appear in the canonical evidence.
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,학생 stu_001,https://github.com/acme-edu/cpp-lab-stu_001.git\n\
         {COURSE_ID},section_a,stu_002,학생 stu_002,https://github.com/acme-edu/cpp-lab-stu_002.git,extra_field_value,another_extra\n"
    );
    let evidence =
        intake_professor_csv_from_bytes("intake_byte_009b", COURSE_ID, csv.as_bytes()).expect("ok");
    assert_eq!(evidence.accepted_count, 1);
    assert_eq!(evidence.rejected_count, 1);
    let rejection = &evidence.rejected_rows[0];
    assert_eq!(rejection.code, "PROF_CSV_REQUIRED_FIELD_EMPTY");
    assert!(
        !evidence.canonical_json.contains("extra_field_value"),
        "extra raw field values must not appear in the canonical evidence"
    );
    assert!(
        !evidence.canonical_json.contains("another_extra"),
        "extra raw field values must not appear in the canonical evidence"
    );
}

#[test]
fn evidence_does_not_contain_raw_pii_or_raw_repository_url_when_parsed_from_bytes() {
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_secret,학생 비밀,https://github.com/acme-edu/cpp-lab-stu_secret.git\n"
    );
    let evidence =
        intake_professor_csv_from_bytes("intake_byte_010", COURSE_ID, csv.as_bytes()).expect("ok");
    let canonical = &evidence.canonical_json;
    assert!(!canonical.contains("stu_secret"));
    assert!(!canonical.contains("학생 비밀"));
    assert!(!canonical.contains("https://github.com/acme-edu/cpp-lab-stu_secret"));
}

#[test]
fn byte_parser_call_is_deterministic_across_repeated_runs() {
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,학생 stu_001,https://github.com/acme-edu/cpp-lab-stu_001.git\n"
    );
    let first =
        intake_professor_csv_from_bytes("intake_byte_011", COURSE_ID, csv.as_bytes()).expect("ok");
    let second =
        intake_professor_csv_from_bytes("intake_byte_011", COURSE_ID, csv.as_bytes()).expect("ok");
    assert_eq!(first.canonical_json, second.canonical_json);
    assert_eq!(first.evidence_sha256, second.evidence_sha256);
}

#[test]
fn hardcoded_no_live_flags_are_false_and_no_raw_repository_url_persisted_is_true_for_byte_parse() {
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,학생 stu_001,https://github.com/acme-edu/cpp-lab-stu_001.git\n"
    );
    let evidence =
        intake_professor_csv_from_bytes("intake_byte_012", COURSE_ID, csv.as_bytes()).expect("ok");
    assert!(!evidence.external_call_made);
    assert!(!evidence.external_side_effect_made);
    assert!(!evidence.github_mutation_made);
    assert!(!evidence.live_external_action);
    assert!(!evidence.clone_readonly_executed);
    assert!(evidence.no_raw_secret_observed);
    assert!(evidence.no_raw_repository_url_persisted);
}
