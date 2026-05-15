use eduops_runner::{
    RUNNER_INPUT_SCHEMA_VERSION, RunnerError, RunnerExpectedOutput, RunnerInputPackage,
    RunnerInputPackageDraft, RunnerLanguage, RunnerSourceFile, RunnerStdinFixture,
};

fn primary_source() -> RunnerSourceFile {
    RunnerSourceFile {
        path: "src/main.cpp".to_string(),
        sha256: "a".repeat(64),
        role: "primary".to_string(),
    }
}

fn sample_draft() -> RunnerInputPackageDraft {
    RunnerInputPackageDraft {
        request_id: "run-20260515-000001".to_string(),
        course_id: "course-fixture-001".to_string(),
        assignment_id: "assignment-cpp-basics".to_string(),
        assignment_version: "v1".to_string(),
        submission_id: "submission-fixture-001".to_string(),
        submission_snapshot_sha: Some(format!("sha256:{}", "b".repeat(64))),
        language: "cpp17".to_string(),
        toolchain_profile_id: "gcc-fixture-13-cpp17".to_string(),
        source_files: vec![primary_source()],
        stdin_fixture: Some(RunnerStdinFixture {
            path: "fixtures/stdin/sample-001.txt".to_string(),
            sha256: "c".repeat(64),
        }),
        expected_outputs: vec![RunnerExpectedOutput {
            path: "fixtures/expected/sample-001.stdout".to_string(),
            sha256: "d".repeat(64),
            comparison: "exact-bytes".to_string(),
        }],
        resource_limits_profile: "eduops.runner.limits.fixture-small/0.1".to_string(),
        sandbox_profile: "eduops.runner.sandbox.fixture-local-deny-network/0.1".to_string(),
        evidence_profile: "eduops.runner.evidence.fixture/0.1".to_string(),
        audit_event_id: "audit-run-request-001".to_string(),
    }
}

#[test]
fn valid_draft_produces_canonical_input_package_with_deterministic_hash() {
    let draft = sample_draft();

    let pkg_a = RunnerInputPackage::from_draft(draft.clone()).expect("validate a");
    let pkg_b = RunnerInputPackage::from_draft(draft).expect("validate b");

    assert_eq!(pkg_a.schema_version, RUNNER_INPUT_SCHEMA_VERSION);
    assert_eq!(pkg_a.language, RunnerLanguage::Cpp17);
    assert_eq!(pkg_a.canonical_json, pkg_b.canonical_json);
    assert_eq!(pkg_a.canonical_json_sha256, pkg_b.canonical_json_sha256);
    assert_eq!(pkg_a.canonical_json_sha256.len(), 64);
}

#[test]
fn canonical_json_has_sorted_top_level_keys_and_required_metadata() {
    let pkg = RunnerInputPackage::from_draft(sample_draft()).expect("validate");
    // Top-level keys must be alphabetically sorted; first key is `assignment_id`.
    let first_key_start = pkg
        .canonical_json
        .find("\"assignment_id\":")
        .unwrap_or(usize::MAX);
    let request_id_idx = pkg.canonical_json.find("\"request_id\":").unwrap_or(0);
    let schema_version_idx = pkg.canonical_json.find("\"schema_version\":").unwrap_or(0);
    assert_eq!(
        first_key_start, 1,
        "top-level keys must be sorted alphabetically"
    );
    assert!(
        request_id_idx < schema_version_idx,
        "request_id must precede schema_version under alphabetical sort"
    );
    assert!(
        pkg.canonical_json.contains(RUNNER_INPUT_SCHEMA_VERSION),
        "schema_version literal must appear in canonical JSON"
    );
    assert!(
        pkg.canonical_json.contains("\"language\":\"cpp17\""),
        "language must be rendered as its accepted profile token"
    );
}

#[test]
fn all_allowed_c_and_cpp_language_profiles_validate() {
    for token in ["c11", "c17", "cpp17", "cpp20"] {
        let mut draft = sample_draft();
        draft.language = token.to_string();
        let pkg = RunnerInputPackage::from_draft(draft)
            .unwrap_or_else(|_| panic!("language {token} must validate"));
        assert_eq!(pkg.language_token(), token);
    }
}

#[test]
fn non_c_or_cpp_language_profile_is_rejected() {
    for token in ["python", "rust", "go", "java", "cpp14"] {
        let mut draft = sample_draft();
        draft.language = token.to_string();
        let error = RunnerInputPackage::from_draft(draft)
            .expect_err(&format!("language {token} must be rejected"));
        assert_eq!(error.code, "EDUOPS_RUNNER_LANGUAGE_UNSUPPORTED");
    }
}

#[test]
fn missing_required_field_is_rejected() {
    let mut draft = sample_draft();
    draft.request_id = String::new();
    let error =
        RunnerInputPackage::from_draft(draft).expect_err("empty request_id must be rejected");
    assert_eq!(error.code, "EDUOPS_RUNNER_INPUT_REQUIRED_FIELD_MISSING");

    let mut draft = sample_draft();
    draft.audit_event_id = String::new();
    let error =
        RunnerInputPackage::from_draft(draft).expect_err("empty audit_event_id must be rejected");
    assert_eq!(error.code, "EDUOPS_RUNNER_INPUT_REQUIRED_FIELD_MISSING");
}

#[test]
fn empty_source_files_is_rejected() {
    let mut draft = sample_draft();
    draft.source_files = vec![];
    let error =
        RunnerInputPackage::from_draft(draft).expect_err("empty source_files must be rejected");
    assert_eq!(error.code, "EDUOPS_RUNNER_INPUT_SOURCE_FILES_EMPTY");
}

#[test]
fn path_escape_in_source_file_is_rejected_before_command_planning() {
    for escape in [
        "../etc/shadow",
        "/etc/passwd",
        "src/../../../etc/hosts",
        "~/.ssh/id_rsa",
        "src\\main.cpp",
    ] {
        let mut draft = sample_draft();
        draft.source_files = vec![RunnerSourceFile {
            path: escape.to_string(),
            sha256: "e".repeat(64),
            role: "primary".to_string(),
        }];
        let error = RunnerInputPackage::from_draft(draft).expect_err(&format!(
            "path {escape} must be rejected before command planning"
        ));
        assert_eq!(error.code, "EDUOPS_RUNNER_INPUT_PATH_ESCAPE");
    }
}

#[test]
fn path_escape_in_fixture_paths_is_rejected() {
    let mut draft = sample_draft();
    draft.stdin_fixture = Some(RunnerStdinFixture {
        path: "../../etc/passwd".to_string(),
        sha256: "f".repeat(64),
    });
    let error =
        RunnerInputPackage::from_draft(draft).expect_err("stdin fixture path escape must reject");
    assert_eq!(error.code, "EDUOPS_RUNNER_INPUT_PATH_ESCAPE");

    let mut draft = sample_draft();
    draft.expected_outputs = vec![RunnerExpectedOutput {
        path: "/abs/path/expected".to_string(),
        sha256: "g".repeat(64),
        comparison: "exact-bytes".to_string(),
    }];
    let error = RunnerInputPackage::from_draft(draft)
        .expect_err("expected output absolute path must reject");
    assert_eq!(error.code, "EDUOPS_RUNNER_INPUT_PATH_ESCAPE");
}

#[test]
fn distinct_inputs_produce_distinct_canonical_hashes() {
    let pkg_a = RunnerInputPackage::from_draft(sample_draft()).expect("pkg a");

    let mut other = sample_draft();
    other.source_files[0].sha256 = "z".repeat(64);
    let pkg_b = RunnerInputPackage::from_draft(other).expect("pkg b");

    assert_ne!(pkg_a.canonical_json_sha256, pkg_b.canonical_json_sha256);
}

#[test]
fn error_type_carries_human_readable_message() {
    let mut draft = sample_draft();
    draft.language = "python".to_string();
    let error: RunnerError = RunnerInputPackage::from_draft(draft).expect_err("reject");
    assert!(!error.message.is_empty());
}
