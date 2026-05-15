use eduops_runner::{
    AdvisoryDiagnostic, FakeRunnerSeed, HostSandboxCapabilities, RunnerCommandPlan,
    RunnerCompileStatus, RunnerDiagnosticSeverity, RunnerExpectedOutput, RunnerInputPackage,
    RunnerInputPackageDraft, RunnerRunStatus, RunnerSourceFile, RunnerStdinFixture,
    SandboxProfileClaim, enforce_sandbox_policy, execute_with_fake_runner,
};

fn sample_draft() -> RunnerInputPackageDraft {
    RunnerInputPackageDraft {
        request_id: "run-20260515-000002".to_string(),
        course_id: "course-fixture-001".to_string(),
        assignment_id: "assignment-cpp-basics".to_string(),
        assignment_version: "v1".to_string(),
        submission_id: "submission-fixture-002".to_string(),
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
        audit_event_id: "audit-run-request-002".to_string(),
    }
}

fn fixture_sandbox_claim() -> SandboxProfileClaim {
    SandboxProfileClaim {
        profile_id: "eduops.runner.sandbox.fixture-local-deny-network/0.1".to_string(),
        network: "deny".to_string(),
        path_escape_policy: "fail-before-exec".to_string(),
        required_for_fixture_pass: vec![
            "working-directory-isolation".to_string(),
            "path-escape-deny".to_string(),
            "network-deny-evidence".to_string(),
        ],
    }
}

fn full_host_capabilities() -> HostSandboxCapabilities {
    HostSandboxCapabilities {
        available_controls: vec![
            "working-directory-isolation".to_string(),
            "path-escape-deny".to_string(),
            "network-deny-evidence".to_string(),
        ],
        network_outbound_calls: 0,
    }
}

fn run_seed_with_status(
    status: RunnerRunStatus,
    exit_code: i32,
    truncated: bool,
) -> FakeRunnerSeed {
    FakeRunnerSeed {
        compile_status: RunnerCompileStatus::Success,
        compile_exit_code: 0,
        compile_stdout_bytes: b"".to_vec(),
        compile_stderr_bytes: b"".to_vec(),
        compile_started_at: "2026-05-15T00:00:00Z".to_string(),
        compile_completed_at: "2026-05-15T00:00:01Z".to_string(),
        compile_diagnostics: Vec::new(),
        run_status: Some(status),
        run_exit_code: Some(exit_code),
        run_stdout_bytes: b"partial output\n".to_vec(),
        run_stderr_bytes: b"".to_vec(),
        run_started_at: Some("2026-05-15T00:00:01Z".to_string()),
        run_completed_at: Some("2026-05-15T00:00:04Z".to_string()),
        run_wall_time_ms: Some(3000),
        run_peak_memory_bytes: Some(134_217_728),
        run_output_truncated: truncated,
        run_diagnostics: vec![AdvisoryDiagnostic {
            severity: RunnerDiagnosticSeverity::Error,
            code: "policy_violation".to_string(),
            message: "fixture diagnostic for negative policy run".to_string(),
            source_ref: None,
            advisory_only: true,
        }],
    }
}

#[test]
fn path_escape_rejected_before_command_planning_records_no_command_plan() {
    let mut draft = sample_draft();
    draft.source_files[0].path = "../etc/shadow".to_string();
    let error = RunnerInputPackage::from_draft(draft)
        .expect_err("path escape must be rejected before command planning");
    assert_eq!(error.code, "EDUOPS_RUNNER_INPUT_PATH_ESCAPE");
}

#[test]
fn non_c_or_cpp_profile_rejected_before_command_planning_records_no_host_call() {
    let mut draft = sample_draft();
    draft.language = "python".to_string();
    let error = RunnerInputPackage::from_draft(draft)
        .expect_err("non-C/C++ profile must be rejected before command planning");
    assert_eq!(error.code, "EDUOPS_RUNNER_LANGUAGE_UNSUPPORTED");
}

#[test]
fn sandbox_policy_accepts_fixture_local_controls() {
    let evidence =
        enforce_sandbox_policy(&fixture_sandbox_claim(), &full_host_capabilities()).expect("ok");
    assert_eq!(
        evidence.profile_id,
        "eduops.runner.sandbox.fixture-local-deny-network/0.1"
    );
    assert!(
        evidence
            .controls_satisfied
            .contains(&"network-deny-evidence".to_string())
    );
    assert_eq!(evidence.network_adapter_calls, 0);
    assert!(evidence.fail_before_exec);
    assert!(evidence.audit_event_id.starts_with("audit_runner_policy_"));
}

#[test]
fn sandbox_policy_rejects_missing_required_control() {
    let mut host = full_host_capabilities();
    host.available_controls
        .retain(|c| c != "working-directory-isolation");
    let error = enforce_sandbox_policy(&fixture_sandbox_claim(), &host).expect_err("missing");
    assert_eq!(error.code, "EDUOPS_RUNNER_POLICY_CONTROL_UNAVAILABLE");
    assert!(error.message.contains("working-directory-isolation"));
}

#[test]
fn sandbox_policy_rejects_network_call_attempt() {
    let mut host = full_host_capabilities();
    host.network_outbound_calls = 1;
    let error = enforce_sandbox_policy(&fixture_sandbox_claim(), &host)
        .expect_err("network attempt must be rejected");
    assert_eq!(error.code, "EDUOPS_RUNNER_POLICY_NETWORK_REJECTED");
}

#[test]
fn timeout_seed_records_timeout_status_in_manifest() {
    let pkg = RunnerInputPackage::from_draft(sample_draft()).expect("validate");
    let plan = RunnerCommandPlan::derive(&pkg).expect("plan");
    let manifest = execute_with_fake_runner(
        &pkg,
        &plan,
        run_seed_with_status(RunnerRunStatus::Timeout, 124, false),
    )
    .expect("manifest");
    let run = manifest.run_result.as_ref().expect("run result");
    assert_eq!(run.status, RunnerRunStatus::Timeout);
    assert_eq!(run.exit_code, 124);
    assert!(!manifest.live_external_action);
    assert_eq!(manifest.network_adapter_calls, 0);
    assert!(!manifest.manual_review_required);
}

#[test]
fn memory_exceeded_seed_records_status_in_manifest() {
    let pkg = RunnerInputPackage::from_draft(sample_draft()).expect("validate");
    let plan = RunnerCommandPlan::derive(&pkg).expect("plan");
    let manifest = execute_with_fake_runner(
        &pkg,
        &plan,
        run_seed_with_status(RunnerRunStatus::MemoryExceeded, 137, false),
    )
    .expect("manifest");
    let run = manifest.run_result.as_ref().expect("run result");
    assert_eq!(run.status, RunnerRunStatus::MemoryExceeded);
    assert_eq!(run.peak_memory_bytes, 134_217_728);
}

#[test]
fn output_truncation_routes_to_manual_review() {
    let pkg = RunnerInputPackage::from_draft(sample_draft()).expect("validate");
    let plan = RunnerCommandPlan::derive(&pkg).expect("plan");
    let manifest = execute_with_fake_runner(
        &pkg,
        &plan,
        run_seed_with_status(RunnerRunStatus::Success, 0, true),
    )
    .expect("manifest");
    let run = manifest.run_result.as_ref().expect("run result");
    assert!(run.output_truncated);
    assert!(manifest.manual_review_required);
}

#[test]
fn runtime_non_zero_exit_records_run_failed_status() {
    let pkg = RunnerInputPackage::from_draft(sample_draft()).expect("validate");
    let plan = RunnerCommandPlan::derive(&pkg).expect("plan");
    let manifest = execute_with_fake_runner(
        &pkg,
        &plan,
        run_seed_with_status(RunnerRunStatus::RunFailed, 7, false),
    )
    .expect("manifest");
    let run = manifest.run_result.as_ref().expect("run result");
    assert_eq!(run.status, RunnerRunStatus::RunFailed);
    assert_eq!(run.exit_code, 7);
    assert!(manifest.advisory_only);
    assert!(!manifest.official_grading_evidence);
}
