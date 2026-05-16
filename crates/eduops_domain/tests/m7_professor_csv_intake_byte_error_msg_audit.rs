//! Fixture-local error-message redaction audit for `intake_professor_csv_from_bytes`.
//!
//! For each `PROF_CSV_*` rejection code reachable via the byte parser, this audit
//! verifies that the `BlockDocumentError::message` field (for top-level errors) and
//! `ProfessorCsvIntakeRejection::message` field (for row-level errors) do NOT echo
//! any substring of the offending fixture bytes. The test acts as regression
//! protection against any future change that adds descriptive error text — today
//! the constructor `BlockDocumentError::new(code)` sets `message = code.to_string()`
//! by construction, so the audit should trivially pass.
//!
//! Per-row codes (`PROF_CSV_REQUIRED_FIELD_EMPTY`, `PROF_CSV_DUPLICATE_STUDENT_INTERNAL_ID`,
//! `PROF_CSV_URL_FORM_REJECTED`) surface inside `evidence.rejected_rows[i].message`; the
//! byte parser delegates row validation to the row-input pipeline, so the row-level
//! coverage exercises the same redaction invariant on a separate code path.
//!
//! `PROF_CSV_URL_CREDENTIAL_REJECTED` is intentionally NOT covered here because the
//! pre-decode `scan_csv_bytes_for_raw_secrets` catches URL credential form at the byte
//! level, so any input that would reach the row-level URL credential check is rejected
//! earlier as `PROF_CSV_RAW_SECRET_REJECTED`. Same applies to PAT prefix in any cell.

use eduops_domain::intake_professor_csv_from_bytes;

const COURSE_ID: &str = "course_eduops_prof_csv_byte_err_msg_2026";

fn assert_message_does_not_echo(message: &str, offending_substrings: &[&str], context: &str) {
    for needle in offending_substrings {
        assert!(
            !message.contains(needle),
            "{context}: error message {message:?} unexpectedly echoes offending substring {needle:?}"
        );
    }
}

#[test]
fn raw_pat_prefix_rejection_message_does_not_echo_bytes() {
    let csv =
        b"course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
          c,s,stu_001,\xea\xb9\x80,https://github.com/o/r.git\nghp_AAAAAAAAAAAAAAAAAAAA";
    let err = intake_professor_csv_from_bytes("intake_err_msg_pat", COURSE_ID, csv)
        .expect_err("raw PAT prefix must reject");
    assert_eq!(err.code, "PROF_CSV_RAW_SECRET_REJECTED");
    assert_message_does_not_echo(
        &err.message,
        &["ghp_", "ghp_AAAA", "AAAAAAAAAAAAAAAAAAAA"],
        "raw_pat_prefix",
    );
}

#[test]
fn raw_url_credential_form_rejection_message_does_not_echo_bytes() {
    let csv =
        b"course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
          c,s,stu_001,name,https://user:topsecret@github.com/o/r.git";
    let err = intake_professor_csv_from_bytes("intake_err_msg_urlcred", COURSE_ID, csv)
        .expect_err("URL credential form must reject");
    assert_eq!(err.code, "PROF_CSV_RAW_SECRET_REJECTED");
    assert_message_does_not_echo(
        &err.message,
        &["user", "topsecret", "://user:topsecret@", "user:topsecret"],
        "raw_url_credential_form",
    );
}

#[test]
fn invalid_utf8_rejection_message_does_not_echo_bytes() {
    let bytes: &[u8] = &[0xFF, 0xFE, 0xFF, 0xFE];
    let err = intake_professor_csv_from_bytes("intake_err_msg_utf8", COURSE_ID, bytes)
        .expect_err("invalid UTF-8 must reject");
    assert_eq!(err.code, "PROF_CSV_INVALID_UTF8");
    // The error message must not be a binary echo; assert it's pure ASCII and
    // equals the code itself (per BlockDocumentError::new contract).
    assert_eq!(err.message, "PROF_CSV_INVALID_UTF8");
    assert!(err.message.is_ascii());
}

#[test]
fn header_missing_rejection_message_does_not_echo_bytes() {
    let csv: &[u8] = b"";
    let err = intake_professor_csv_from_bytes("intake_err_msg_hdrmiss", COURSE_ID, csv)
        .expect_err("missing header must reject");
    assert_eq!(err.code, "PROF_CSV_HEADER_MISSING");
    assert_eq!(err.message, "PROF_CSV_HEADER_MISSING");
}

#[test]
fn duplicate_header_column_rejection_message_does_not_echo_bytes() {
    let csv =
        b"course_id,section_id,student_internal_id,student_internal_id,student_display_name,github_repository_url\n";
    let err = intake_professor_csv_from_bytes("intake_err_msg_dupcol", COURSE_ID, csv)
        .expect_err("duplicate header column must reject");
    assert_eq!(err.code, "PROF_CSV_DUPLICATE_HEADER_COLUMN");
    assert_message_does_not_echo(
        &err.message,
        &["student_internal_id"],
        "duplicate_header_column",
    );
}

#[test]
fn unknown_column_rejection_message_does_not_echo_bytes() {
    let csv =
        b"course_id,section_id,student_internal_id,student_display_name,github_repository_url,bogus_secret_column_value\n";
    let err = intake_professor_csv_from_bytes("intake_err_msg_unkcol", COURSE_ID, csv)
        .expect_err("unknown column must reject");
    assert_eq!(err.code, "PROF_CSV_UNKNOWN_COLUMN_REJECTED");
    assert_message_does_not_echo(
        &err.message,
        &["bogus_secret_column_value"],
        "unknown_column",
    );
}

#[test]
fn required_column_missing_rejection_message_does_not_echo_bytes() {
    let csv = b"course_id,section_id,student_internal_id,student_display_name\n";
    let err = intake_professor_csv_from_bytes("intake_err_msg_reqcol", COURSE_ID, csv)
        .expect_err("missing required column must reject");
    assert_eq!(err.code, "PROF_CSV_REQUIRED_COLUMN_MISSING");
    assert_eq!(err.message, "PROF_CSV_REQUIRED_COLUMN_MISSING");
}

#[test]
fn unclosed_quoted_field_rejection_message_does_not_echo_bytes() {
    let csv = "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         c,s,stu_001,\"이름 unterminated_secret_value,https://github.com/o/r.git\n";
    let err = intake_professor_csv_from_bytes("intake_err_msg_unclosed", COURSE_ID, csv.as_bytes())
        .expect_err("unclosed quoted field must reject");
    assert_eq!(err.code, "PROF_CSV_UNCLOSED_QUOTED_FIELD");
    assert_message_does_not_echo(
        &err.message,
        &[
            "이름 unterminated_secret_value",
            "unterminated_secret_value",
            "이름",
        ],
        "unclosed_quoted_field",
    );
}

#[test]
fn quoted_field_trailing_garbage_rejection_message_does_not_echo_bytes() {
    let csv = "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         c,s,stu_001,\"이름\"extra_garbage_after_close,https://github.com/o/r.git\n";
    let err = intake_professor_csv_from_bytes("intake_err_msg_garbage", COURSE_ID, csv.as_bytes())
        .expect_err("trailing garbage after closing quote must reject");
    assert_eq!(err.code, "PROF_CSV_QUOTED_FIELD_TRAILING_GARBAGE");
    assert_message_does_not_echo(
        &err.message,
        &["extra_garbage_after_close", "extra"],
        "quoted_field_trailing_garbage",
    );
}

#[test]
fn per_row_required_field_empty_message_does_not_echo_bytes() {
    // Use the proper COURSE_ID in each row so PROF_CSV_COURSE_ID_MISMATCH does
    // not pre-empt the per-row REQUIRED_FIELD_EMPTY check. The first row has an
    // empty student_display_name field, which triggers the per-row rejection.
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},s,stu_secret_id,,https://github.com/o/r.git\n"
    );
    let evidence =
        intake_professor_csv_from_bytes("intake_err_msg_reqfield", COURSE_ID, csv.as_bytes())
            .expect("byte parser must succeed; row-level rejection should appear in rejected_rows");
    assert!(
        !evidence.rejected_rows.is_empty(),
        "expected at least one row-level rejection"
    );
    let target_rejections: Vec<&_> = evidence
        .rejected_rows
        .iter()
        .filter(|r| r.code == "PROF_CSV_REQUIRED_FIELD_EMPTY")
        .collect();
    assert!(
        !target_rejections.is_empty(),
        "expected at least one PROF_CSV_REQUIRED_FIELD_EMPTY rejection; observed rejections: {:?}",
        evidence
            .rejected_rows
            .iter()
            .map(|r| &r.code)
            .collect::<Vec<_>>()
    );
    for rej in target_rejections {
        assert_message_does_not_echo(
            &rej.message,
            &["stu_secret_id"],
            "per_row_required_field_empty",
        );
    }
}

#[test]
fn per_row_url_form_rejected_message_does_not_echo_bytes() {
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},s,stu_001,name,ftp://invalid-form.example/secret_path_value.git\n"
    );
    let evidence =
        intake_professor_csv_from_bytes("intake_err_msg_urlform", COURSE_ID, csv.as_bytes())
            .expect("byte parser must succeed; row-level URL form rejection in rejected_rows");
    let target_rejections: Vec<&_> = evidence
        .rejected_rows
        .iter()
        .filter(|r| r.code == "PROF_CSV_URL_FORM_REJECTED")
        .collect();
    assert!(
        !target_rejections.is_empty(),
        "expected at least one PROF_CSV_URL_FORM_REJECTED rejection; observed rejections: {:?}",
        evidence
            .rejected_rows
            .iter()
            .map(|r| &r.code)
            .collect::<Vec<_>>()
    );
    for rej in target_rejections {
        assert_message_does_not_echo(
            &rej.message,
            &[
                "ftp://invalid-form.example",
                "secret_path_value",
                "invalid-form.example",
                "secret_path_value.git",
            ],
            "per_row_url_form_rejected",
        );
    }
}

#[test]
fn per_row_duplicate_student_internal_id_message_does_not_echo_bytes() {
    let csv = format!(
        "course_id,section_id,student_internal_id,student_display_name,github_repository_url\n\
         {COURSE_ID},s,duplicate_secret_stu_id,name_a,https://github.com/o/a.git\n\
         {COURSE_ID},s,duplicate_secret_stu_id,name_b,https://github.com/o/b.git\n"
    );
    let evidence =
        intake_professor_csv_from_bytes("intake_err_msg_dupstu", COURSE_ID, csv.as_bytes())
            .expect("byte parser must succeed; duplicate student id surfaces in rejected_rows");
    let dup_rejections: Vec<&_> = evidence
        .rejected_rows
        .iter()
        .filter(|r| r.code == "PROF_CSV_DUPLICATE_STUDENT_INTERNAL_ID")
        .collect();
    assert!(
        !dup_rejections.is_empty(),
        "expected at least one PROF_CSV_DUPLICATE_STUDENT_INTERNAL_ID rejection; observed rejections: {:?}",
        evidence
            .rejected_rows
            .iter()
            .map(|r| &r.code)
            .collect::<Vec<_>>()
    );
    for rej in dup_rejections {
        assert_message_does_not_echo(
            &rej.message,
            &["duplicate_secret_stu_id"],
            "per_row_duplicate_student_internal_id",
        );
    }
}
