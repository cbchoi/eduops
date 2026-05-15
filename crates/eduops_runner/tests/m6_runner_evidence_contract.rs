use eduops_runner::{
    AdvisoryDiagnostic, CompileResult, FakeRunnerSeed, RUNNER_COMMAND_PLAN_SCHEMA_VERSION,
    RUNNER_EVIDENCE_SCHEMA_VERSION, RunResult, RunnerCommandPlan, RunnerCompileStatus,
    RunnerDiagnosticSeverity, RunnerExpectedOutput, RunnerInputPackage, RunnerInputPackageDraft,
    RunnerRunStatus, RunnerSourceFile, RunnerStage, RunnerStdinFixture, execute_with_fake_runner,
};

fn sample_pkg() -> RunnerInputPackage {
    RunnerInputPackage::from_draft(RunnerInputPackageDraft {
        request_id: "run-20260515-000001".to_string(),
        course_id: "course-fixture-001".to_string(),
        assignment_id: "assignment-cpp-basics".to_string(),
        assignment_version: "v1".to_string(),
        submission_id: "submission-fixture-001".to_string(),
        submission_snapshot_sha: Some(format!("sha256:{}", "b".repeat(64))),
        language: "cpp17".to_string(),
        toolchain_profile_id: "gcc-fixture-13-cpp17".to_string(),
        source_files: vec![RunnerSourceFile {
            path: "src/main.cpp".to_string(),
            sha256: "a".repeat(64),
            role: "primary".to_string(),
        }],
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
    })
    .expect("validate package")
}

fn success_seed() -> FakeRunnerSeed {
    FakeRunnerSeed {
        compile_status: RunnerCompileStatus::Success,
        compile_exit_code: 0,
        compile_stdout_bytes: b"".to_vec(),
        compile_stderr_bytes: b"".to_vec(),
        compile_started_at: "2026-05-15T00:00:00Z".to_string(),
        compile_completed_at: "2026-05-15T00:00:01Z".to_string(),
        compile_diagnostics: Vec::new(),
        run_status: Some(RunnerRunStatus::Success),
        run_exit_code: Some(0),
        run_stdout_bytes: b"hello world\n".to_vec(),
        run_stderr_bytes: b"".to_vec(),
        run_started_at: Some("2026-05-15T00:00:01Z".to_string()),
        run_completed_at: Some("2026-05-15T00:00:02Z".to_string()),
        run_wall_time_ms: Some(14),
        run_peak_memory_bytes: Some(1048576),
        run_output_truncated: false,
        run_diagnostics: Vec::new(),
    }
}

fn compile_failure_seed() -> FakeRunnerSeed {
    FakeRunnerSeed {
        compile_status: RunnerCompileStatus::Failed,
        compile_exit_code: 1,
        compile_stdout_bytes: b"".to_vec(),
        compile_stderr_bytes: b"src/main.cpp:12:3: error: expected ';' before '}' token\n".to_vec(),
        compile_started_at: "2026-05-15T00:00:00Z".to_string(),
        compile_completed_at: "2026-05-15T00:00:01Z".to_string(),
        compile_diagnostics: vec![AdvisoryDiagnostic {
            severity: RunnerDiagnosticSeverity::Error,
            code: "compile_error".to_string(),
            message: "compiler returned non-zero exit status".to_string(),
            source_ref: Some("src/main.cpp:12:3".to_string()),
            advisory_only: true,
        }],
        run_status: None,
        run_exit_code: None,
        run_stdout_bytes: Vec::new(),
        run_stderr_bytes: Vec::new(),
        run_started_at: None,
        run_completed_at: None,
        run_wall_time_ms: None,
        run_peak_memory_bytes: None,
        run_output_truncated: false,
        run_diagnostics: Vec::new(),
    }
}

#[test]
fn command_plan_canonicalizes_with_compile_and_run_stages_and_deterministic_hash() {
    let pkg = sample_pkg();
    let plan_a = RunnerCommandPlan::derive(&pkg).expect("plan a");
    let plan_b = RunnerCommandPlan::derive(&pkg).expect("plan b");

    assert_eq!(plan_a.schema_version, RUNNER_COMMAND_PLAN_SCHEMA_VERSION);
    assert_eq!(plan_a.compile.stage, RunnerStage::Compile);
    assert_eq!(plan_a.run.stage, RunnerStage::Run);
    assert_eq!(plan_a.compile.program, "g++");
    assert!(
        plan_a.compile.argv.iter().any(|arg| arg == "-std=c++17"),
        "compile argv must reflect language profile"
    );
    assert_eq!(
        plan_a.run.stdin.as_deref(),
        Some("fixtures/stdin/sample-001.txt")
    );
    assert_eq!(plan_a.canonical_json, plan_b.canonical_json);
    assert_eq!(plan_a.plan_sha256, plan_b.plan_sha256);
    assert_eq!(plan_a.plan_sha256.len(), 64);
}

#[test]
fn success_run_produces_distinct_stdout_stderr_hashes_and_manifest_non_claims() {
    let pkg = sample_pkg();
    let plan = RunnerCommandPlan::derive(&pkg).expect("plan");
    let manifest_a = execute_with_fake_runner(&pkg, &plan, success_seed()).expect("manifest a");
    let manifest_b = execute_with_fake_runner(&pkg, &plan, success_seed()).expect("manifest b");

    assert_eq!(manifest_a.schema_version, RUNNER_EVIDENCE_SCHEMA_VERSION);
    assert!(manifest_a.advisory_only);
    assert!(!manifest_a.official_grading_evidence);
    assert!(!manifest_a.live_external_action);
    assert_eq!(manifest_a.network_adapter_calls, 0);
    assert!(!manifest_a.host_wide_sandbox_mutation);
    assert!(!manifest_a.manual_review_required);

    let compile: &CompileResult = manifest_a.compile_result.as_ref().expect("compile result");
    assert_eq!(compile.status, RunnerCompileStatus::Success);
    assert_eq!(compile.stdout_sha256.len(), 64);
    assert_eq!(compile.stderr_sha256.len(), 64);

    let run: &RunResult = manifest_a.run_result.as_ref().expect("run result");
    assert_eq!(run.status, RunnerRunStatus::Success);
    // run stdout and compile stdout hashes are distinct because their byte payloads differ
    assert_ne!(run.stdout_sha256, compile.stdout_sha256);
    assert_eq!(run.stdout_sha256.len(), 64);
    assert_eq!(run.stderr_sha256.len(), 64);

    // identical inputs + identical seeds yield identical manifest hashes
    assert_eq!(manifest_a.canonical_json, manifest_b.canonical_json);
    assert_eq!(manifest_a.manifest_sha256, manifest_b.manifest_sha256);
    assert_eq!(manifest_a.manifest_sha256.len(), 64);
}

#[test]
fn manifest_carries_command_plan_and_input_package_hashes() {
    let pkg = sample_pkg();
    let plan = RunnerCommandPlan::derive(&pkg).expect("plan");
    let manifest = execute_with_fake_runner(&pkg, &plan, success_seed()).expect("manifest");
    assert_eq!(manifest.input_package_sha256, pkg.canonical_json_sha256);
    assert_eq!(manifest.command_plan_sha256, plan.plan_sha256);
    assert_eq!(manifest.audit_event_id, pkg.audit_event_id);
    assert_eq!(manifest.request_id, pkg.request_id);
}

#[test]
fn compile_failure_records_diagnostic_and_skips_run_stage() {
    let pkg = sample_pkg();
    let plan = RunnerCommandPlan::derive(&pkg).expect("plan");
    let manifest = execute_with_fake_runner(&pkg, &plan, compile_failure_seed()).expect("manifest");

    let compile = manifest.compile_result.as_ref().expect("compile result");
    assert_eq!(compile.status, RunnerCompileStatus::Failed);
    assert_eq!(compile.exit_code, 1);
    assert!(
        !compile.diagnostics.is_empty(),
        "compile failure must record at least one diagnostic"
    );
    assert!(compile.diagnostics[0].advisory_only);

    assert!(
        manifest.run_result.is_none(),
        "run stage must not be recorded after a compile failure"
    );
    assert!(manifest.advisory_only);
    assert!(!manifest.official_grading_evidence);
}

#[test]
fn manifest_canonical_json_top_level_keys_are_sorted_alphabetically() {
    let pkg = sample_pkg();
    let plan = RunnerCommandPlan::derive(&pkg).expect("plan");
    let manifest = execute_with_fake_runner(&pkg, &plan, success_seed()).expect("manifest");
    // First top-level key after `{` must be `advisory_only`
    assert!(
        manifest.canonical_json.starts_with("{\"advisory_only\":"),
        "manifest canonical JSON must start with the sorted-first key `advisory_only`"
    );
    assert!(manifest.canonical_json.contains("\"schema_version\":"));
    assert!(
        manifest
            .canonical_json
            .contains("\"input_package_sha256\":")
    );
}
