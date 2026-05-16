use eduops_domain::{
    ProfessorCsvSecretLeakage, intake_professor_csv_from_bytes, scan_csv_bytes_for_raw_secrets,
};

const COURSE_ID: &str = "course_eduops_prof_csv_byte_safety_2026";

#[test]
fn clean_csv_bytes_pass_pre_decode_byte_stream_scan() {
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,학생 stu_001,https://github.com/acme-edu/cpp-lab-stu_001.git\n\
         {COURSE_ID},section_a,stu_002,학생 stu_002,git@github.com:acme-edu/cpp-lab-stu_002.git\n"
    );
    assert!(scan_csv_bytes_for_raw_secrets(csv.as_bytes()).is_none());
    let evidence = intake_professor_csv_from_bytes("intake_safety_001", COURSE_ID, csv.as_bytes())
        .expect("clean CSV bytes must pass the pre-decode safety scan");
    assert_eq!(evidence.accepted_count, 2);
    assert_eq!(evidence.rejected_count, 0);
}

#[test]
fn plain_https_github_url_is_not_flagged_as_url_credential_form() {
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,학생 stu_001,https://github.com/acme-edu/cpp-lab-stu_001.git\n"
    );
    assert!(scan_csv_bytes_for_raw_secrets(csv.as_bytes()).is_none());
}

#[test]
fn plain_ssh_github_url_is_not_flagged_as_url_credential_form() {
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,학생 stu_001,git@github.com:acme-edu/cpp-lab-stu_001.git\n"
    );
    assert!(scan_csv_bytes_for_raw_secrets(csv.as_bytes()).is_none());
}

#[test]
fn raw_pat_prefix_in_csv_bytes_is_rejected_before_parse() {
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,학생 ghp_ABCDEFGHIJ,https://github.com/acme-edu/cpp-lab-stu_001.git\n"
    );
    let leak = scan_csv_bytes_for_raw_secrets(csv.as_bytes()).expect("ghp_ must be detected");
    assert!(matches!(leak, ProfessorCsvSecretLeakage::PatPrefix { .. }));

    let err = intake_professor_csv_from_bytes("intake_safety_002", COURSE_ID, csv.as_bytes())
        .expect_err("the byte parser must reject the CSV before UTF-8 decode succeeds");
    assert_eq!(err.code, "PROF_CSV_RAW_SECRET_REJECTED");
    assert!(
        !err.message.contains("ghp_ABCDEFGHIJ"),
        "raw token value must not leak into the error message"
    );
}

#[test]
fn raw_github_pat_prefix_in_csv_bytes_is_rejected_before_parse() {
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,학생 github_pat_NOTAREALTOKEN,https://github.com/acme-edu/cpp-lab-stu_001.git\n"
    );
    let leak = scan_csv_bytes_for_raw_secrets(csv.as_bytes())
        .expect("github_pat_ prefix must be detected");
    assert!(matches!(leak, ProfessorCsvSecretLeakage::PatPrefix { .. }));

    let err = intake_professor_csv_from_bytes("intake_safety_003", COURSE_ID, csv.as_bytes())
        .expect_err("the byte parser must reject the CSV before UTF-8 decode succeeds");
    assert_eq!(err.code, "PROF_CSV_RAW_SECRET_REJECTED");
    assert!(
        !err.message.contains("github_pat_NOTAREALTOKEN"),
        "raw token value must not leak into the error message"
    );
}

#[test]
fn mixed_case_pat_prefix_is_still_detected() {
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,학생 GHP_UPPERCASE,https://github.com/acme-edu/cpp-lab-stu_001.git\n"
    );
    let leak = scan_csv_bytes_for_raw_secrets(csv.as_bytes())
        .expect("uppercase GHP_ must be detected case-insensitively");
    assert!(matches!(leak, ProfessorCsvSecretLeakage::PatPrefix { .. }));
}

#[test]
fn url_credential_form_in_csv_bytes_is_rejected_before_parse() {
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,학생 stu_001,https://attacker:secret@github.com/acme-edu/cpp-lab-stu_001.git\n"
    );
    let leak = scan_csv_bytes_for_raw_secrets(csv.as_bytes())
        .expect("URL credential form must be detected");
    assert!(matches!(
        leak,
        ProfessorCsvSecretLeakage::UrlCredentialForm { .. }
    ));

    let err = intake_professor_csv_from_bytes("intake_safety_004", COURSE_ID, csv.as_bytes())
        .expect_err("the byte parser must reject CSV containing URL credential form");
    assert_eq!(err.code, "PROF_CSV_RAW_SECRET_REJECTED");
    assert!(
        !err.message.contains("attacker:secret"),
        "raw credential substring must not leak into the error message"
    );
}

#[test]
fn email_field_is_not_flagged_as_url_credential_form() {
    // student@example.test is an SSH-like form WITHOUT the leading `://`. The byte-stream scan
    // must not flag it: the URL credential form pattern requires `://` somewhere before the `@`.
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,email,github_repository_url\n\
         {COURSE_ID},section_a,stu_001,학생 stu_001,student@example.test,https://github.com/acme-edu/cpp-lab-stu_001.git\n"
    );
    assert!(scan_csv_bytes_for_raw_secrets(csv.as_bytes()).is_none());
    let evidence = intake_professor_csv_from_bytes("intake_safety_005", COURSE_ID, csv.as_bytes())
        .expect("email field must not be flagged as URL credential form");
    assert_eq!(evidence.accepted_count, 1);
}

#[test]
fn byte_stream_scan_runs_before_utf8_decode_for_invalid_utf8_input() {
    // Place a raw PAT prefix surrounded by invalid UTF-8 bytes. The byte-stream scan must catch
    // the PAT even though UTF-8 decode would fail; the pre-decode scan takes precedence over
    // the PROF_CSV_INVALID_UTF8 code.
    let mut bytes: Vec<u8> =
        b"course_id,section_id,student_internal_id,student_display_name,github_repository_url\n"
            .to_vec();
    bytes.extend_from_slice(b"\xff\xfe ghp_TOKEN ");
    bytes.extend_from_slice(b"\n");
    let leak = scan_csv_bytes_for_raw_secrets(&bytes).expect("PAT prefix must be detected");
    assert!(matches!(leak, ProfessorCsvSecretLeakage::PatPrefix { .. }));
    let err = intake_professor_csv_from_bytes("intake_safety_006", COURSE_ID, &bytes)
        .expect_err("the byte parser must reject before reporting PROF_CSV_INVALID_UTF8");
    assert_eq!(err.code, "PROF_CSV_RAW_SECRET_REJECTED");
}

#[test]
fn scan_csv_bytes_for_raw_secrets_directly_detects_pat_prefix_anywhere() {
    let bytes = b"prefix bytes ghp_LATER more bytes";
    let leak = scan_csv_bytes_for_raw_secrets(bytes).expect("PAT prefix anywhere must be detected");
    assert!(matches!(leak, ProfessorCsvSecretLeakage::PatPrefix { .. }));
}

#[test]
fn scan_csv_bytes_for_raw_secrets_directly_detects_url_credential_form_anywhere() {
    let bytes = b"prefix bytes https://u:p@host.example.test/path more";
    let leak = scan_csv_bytes_for_raw_secrets(bytes)
        .expect("URL credential form anywhere must be detected");
    assert!(matches!(
        leak,
        ProfessorCsvSecretLeakage::UrlCredentialForm { .. }
    ));
}

#[test]
fn scan_csv_bytes_for_raw_secrets_does_not_flag_plain_uris_without_credentials() {
    assert!(scan_csv_bytes_for_raw_secrets(b"https://github.com/owner/repo.git").is_none());
    assert!(scan_csv_bytes_for_raw_secrets(b"ssh://github.com/owner/repo.git").is_none());
    assert!(scan_csv_bytes_for_raw_secrets(b"git://example.com/owner/repo.git").is_none());
    assert!(scan_csv_bytes_for_raw_secrets(b"git@github.com:owner/repo.git").is_none());
    assert!(scan_csv_bytes_for_raw_secrets(b"plain text with no secrets").is_none());
    assert!(scan_csv_bytes_for_raw_secrets(b"").is_none());
}
