use eduops_domain::{
    PROFESSOR_CSV_INTAKE_SCHEMA_VERSION, ProfessorCsvIntakeRequest, ProfessorCsvIntakeRow,
    RosterRecordStatus, intake_professor_csv, intake_professor_csv_from_bytes,
};

const COURSE_ID: &str = "course_eduops_prof_csv_byte_rfc4180_2026";

fn row(
    student_internal_id: &str,
    display_name: &str,
    repo_url: &str,
    email: Option<&str>,
) -> ProfessorCsvIntakeRow {
    ProfessorCsvIntakeRow {
        course_id: COURSE_ID.to_string(),
        section_id: "section_a".to_string(),
        student_internal_id: student_internal_id.to_string(),
        student_display_name: display_name.to_string(),
        email: email.map(str::to_string),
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
fn quoted_header_column_with_value_equals_unquoted_form() {
    // The header row uses one quoted column ("github_repository_url"); the body
    // is otherwise identical to the unquoted-only form.
    let csv_quoted = format!(
        "course_id,section_id,student_internal_id,student_display_name,\"github_repository_url\"\n\
         {COURSE_ID},section_a,stu_001,학생 stu_001,https://github.com/acme-edu/cpp-lab-stu_001.git\n"
    );
    let csv_plain = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,학생 stu_001,https://github.com/acme-edu/cpp-lab-stu_001.git\n"
    );

    let by_quoted_header = intake_professor_csv_from_bytes(
        "intake_rfc4180_qhdr_001",
        COURSE_ID,
        csv_quoted.as_bytes(),
    )
    .expect("byte parser must accept a quoted header column name");
    let by_plain_header =
        intake_professor_csv_from_bytes("intake_rfc4180_qhdr_001", COURSE_ID, csv_plain.as_bytes())
            .expect("byte parser must accept the plain header column name");

    // source_csv_sha256 reflects the raw bytes and will differ between the
    // quoted and unquoted forms; we only assert that header quoting produces
    // structurally-equivalent row parses (same accepted/rejected counts,
    // identical redacted-row content).
    assert_eq!(
        by_quoted_header.accepted_count,
        by_plain_header.accepted_count
    );
    assert_eq!(
        by_quoted_header.rejected_count,
        by_plain_header.rejected_count
    );
    assert_eq!(by_quoted_header.accepted_count, 1);
    assert_eq!(by_quoted_header.rejected_count, 0);
    assert_eq!(by_quoted_header.redacted_rows.len(), 1);
    assert_eq!(by_plain_header.redacted_rows.len(), 1);
    assert_eq!(
        by_quoted_header.redacted_rows[0].student_internal_id_sha256,
        by_plain_header.redacted_rows[0].student_internal_id_sha256
    );
    assert_eq!(
        by_quoted_header.redacted_rows[0].source_repo_url_hash,
        by_plain_header.redacted_rows[0].source_repo_url_hash
    );
    assert_eq!(
        by_quoted_header.redacted_rows[0].canonical_json,
        by_plain_header.redacted_rows[0].canonical_json,
        "redacted row JSON must be identical regardless of header column quoting"
    );
}

#[test]
fn quoted_value_with_embedded_comma_in_display_name() {
    // The display name "성, 이름" contains an embedded comma; the entire field
    // is wrapped in double quotes. The parser must treat the embedded comma as
    // part of the field, not as a field separator.
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,\"성, 이름\",https://github.com/acme-edu/cpp-lab-stu_001.git\n"
    );

    let by_bytes =
        intake_professor_csv_from_bytes("intake_rfc4180_embcomma_001", COURSE_ID, csv.as_bytes())
            .expect("byte parser must accept a quoted value with embedded comma");

    let by_rows = intake_professor_csv(&equivalent_request_from_rows(
        "intake_rfc4180_embcomma_001",
        vec![row(
            "stu_001",
            "성, 이름",
            "https://github.com/acme-edu/cpp-lab-stu_001.git",
            None,
        )],
        csv.as_bytes().to_vec(),
    ))
    .expect("equivalent row-input pipeline must succeed");

    assert_eq!(by_bytes.canonical_json, by_rows.canonical_json);
    assert_eq!(by_bytes.evidence_sha256, by_rows.evidence_sha256);
    assert_eq!(by_bytes.accepted_count, 1);
    assert_eq!(by_bytes.rejected_count, 0);
    assert_eq!(by_bytes.schema_version, PROFESSOR_CSV_INTAKE_SCHEMA_VERSION);
}

#[test]
fn quoted_value_with_embedded_crlf_in_display_name() {
    // The display name contains an embedded CRLF inside a quoted field; the
    // parser must treat the CRLF as part of the field and not terminate the
    // record.
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,\"이름\r\n별명\",https://github.com/acme-edu/cpp-lab-stu_001.git\n"
    );

    let by_bytes =
        intake_professor_csv_from_bytes("intake_rfc4180_embcrlf_001", COURSE_ID, csv.as_bytes())
            .expect("byte parser must accept a quoted value with embedded CRLF");

    let by_rows = intake_professor_csv(&equivalent_request_from_rows(
        "intake_rfc4180_embcrlf_001",
        vec![row(
            "stu_001",
            "이름\r\n별명",
            "https://github.com/acme-edu/cpp-lab-stu_001.git",
            None,
        )],
        csv.as_bytes().to_vec(),
    ))
    .expect("equivalent row-input pipeline must succeed");

    assert_eq!(by_bytes.canonical_json, by_rows.canonical_json);
    assert_eq!(by_bytes.accepted_count, 1);
    assert_eq!(by_bytes.rejected_count, 0);
}

#[test]
fn escaped_double_quote_inside_quoted_value() {
    // The display name "한 \"별명\"" contains an embedded literal double-quote
    // expressed as the RFC 4180 "" escape inside a quoted field.
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,\"한 \"\"별명\"\"\",https://github.com/acme-edu/cpp-lab-stu_001.git\n"
    );

    let by_bytes =
        intake_professor_csv_from_bytes("intake_rfc4180_escquote_001", COURSE_ID, csv.as_bytes())
            .expect("byte parser must accept escaped double quote inside quoted field");

    let by_rows = intake_professor_csv(&equivalent_request_from_rows(
        "intake_rfc4180_escquote_001",
        vec![row(
            "stu_001",
            "한 \"별명\"",
            "https://github.com/acme-edu/cpp-lab-stu_001.git",
            None,
        )],
        csv.as_bytes().to_vec(),
    ))
    .expect("equivalent row-input pipeline must succeed");

    assert_eq!(by_bytes.canonical_json, by_rows.canonical_json);
    assert_eq!(by_bytes.accepted_count, 1);
    assert_eq!(by_bytes.rejected_count, 0);
}

#[test]
fn unclosed_quoted_field_is_rejected() {
    // The display name field opens a quoted field that never closes before EOF.
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,\"이름 unterminated,https://github.com/acme-edu/cpp-lab-stu_001.git\n"
    );

    let err =
        intake_professor_csv_from_bytes("intake_rfc4180_unclosed_001", COURSE_ID, csv.as_bytes())
            .expect_err("unclosed quoted field must reject the input");
    assert_eq!(err.code, "PROF_CSV_UNCLOSED_QUOTED_FIELD");
}

#[test]
fn quoted_field_trailing_garbage_is_rejected() {
    // The display name field closes a quoted value but is followed by additional
    // characters before the next separator or terminator (e.g. `"이름"extra,`).
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,\"이름\"extra,https://github.com/acme-edu/cpp-lab-stu_001.git\n"
    );

    let err =
        intake_professor_csv_from_bytes("intake_rfc4180_trailgarb_001", COURSE_ID, csv.as_bytes())
            .expect_err("trailing garbage after closing quote must reject the input");
    assert_eq!(err.code, "PROF_CSV_QUOTED_FIELD_TRAILING_GARBAGE");
}

#[test]
fn unquoted_rows_still_parse_after_rfc4180_extension() {
    // Regression: the prior minimal grammar (no quote characters anywhere) must
    // continue to parse and produce the same output as the row-input pipeline.
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,학생 stu_001,https://github.com/acme-edu/cpp-lab-stu_001.git\n\
         {COURSE_ID},section_a,stu_002,학생 stu_002,git@github.com:acme-edu/cpp-lab-stu_002.git\n"
    );

    let by_bytes =
        intake_professor_csv_from_bytes("intake_rfc4180_regression_001", COURSE_ID, csv.as_bytes())
            .expect("unquoted regression input must continue to parse");

    let by_rows = intake_professor_csv(&equivalent_request_from_rows(
        "intake_rfc4180_regression_001",
        vec![
            row(
                "stu_001",
                "학생 stu_001",
                "https://github.com/acme-edu/cpp-lab-stu_001.git",
                None,
            ),
            row(
                "stu_002",
                "학생 stu_002",
                "git@github.com:acme-edu/cpp-lab-stu_002.git",
                None,
            ),
        ],
        csv.as_bytes().to_vec(),
    ))
    .expect("equivalent row-input pipeline must succeed");

    assert_eq!(by_bytes.canonical_json, by_rows.canonical_json);
    assert_eq!(by_bytes.evidence_sha256, by_rows.evidence_sha256);
    assert_eq!(by_bytes.accepted_count, 2);
    assert_eq!(by_bytes.rejected_count, 0);
}

#[test]
fn raw_pat_inside_quoted_value_still_fires_pre_decode_byte_scan() {
    // The pre-decode byte-stream raw-secret scan must fire BEFORE grammar
    // evaluation, so a raw PAT prefix inside a quoted field still rejects with
    // PROF_CSV_RAW_SECRET_REJECTED, not with a grammar-level code.
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,\"이름 ghp_AAAAAAAAAAAAAAAAAAAA\",https://github.com/acme-edu/cpp-lab-stu_001.git\n"
    );

    let err = intake_professor_csv_from_bytes(
        "intake_rfc4180_patinquoted_001",
        COURSE_ID,
        csv.as_bytes(),
    )
    .expect_err("raw PAT prefix inside quoted field must reject pre-decode");
    assert_eq!(err.code, "PROF_CSV_RAW_SECRET_REJECTED");
}
