#![forbid(unsafe_code)]

pub const RUNNER_INPUT_SCHEMA_VERSION: &str = "eduops.runner.input/0.1";
pub const RUNNER_COMMAND_PLAN_SCHEMA_VERSION: &str = "eduops.runner.command-plan/0.1";
pub const RUNNER_COMPILE_RESULT_SCHEMA_VERSION: &str = "eduops.runner.compile-result/0.1";
pub const RUNNER_RUN_RESULT_SCHEMA_VERSION: &str = "eduops.runner.run-result/0.1";
pub const RUNNER_DIAGNOSTIC_SCHEMA_VERSION: &str = "eduops.runner.diagnostic/0.1";
pub const RUNNER_EVIDENCE_SCHEMA_VERSION: &str = "eduops.runner.evidence/0.1";

pub trait RunnerAdapter {
    fn adapter_id(&self) -> &'static str;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerError {
    pub code: String,
    pub message: String,
}

impl RunnerError {
    fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunnerLanguage {
    C11,
    C17,
    Cpp17,
    Cpp20,
}

impl RunnerLanguage {
    pub fn token(self) -> &'static str {
        match self {
            Self::C11 => "c11",
            Self::C17 => "c17",
            Self::Cpp17 => "cpp17",
            Self::Cpp20 => "cpp20",
        }
    }

    fn parse(value: &str) -> Result<Self, RunnerError> {
        match value {
            "c11" => Ok(Self::C11),
            "c17" => Ok(Self::C17),
            "cpp17" => Ok(Self::Cpp17),
            "cpp20" => Ok(Self::Cpp20),
            other => Err(RunnerError::new(
                "EDUOPS_RUNNER_LANGUAGE_UNSUPPORTED",
                format!("language `{other}` is not an accepted C/C++ profile"),
            )),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerSourceFile {
    pub path: String,
    pub sha256: String,
    pub role: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerStdinFixture {
    pub path: String,
    pub sha256: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerExpectedOutput {
    pub path: String,
    pub sha256: String,
    pub comparison: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerInputPackageDraft {
    pub request_id: String,
    pub course_id: String,
    pub assignment_id: String,
    pub assignment_version: String,
    pub submission_id: String,
    pub submission_snapshot_sha: Option<String>,
    pub language: String,
    pub toolchain_profile_id: String,
    pub source_files: Vec<RunnerSourceFile>,
    pub stdin_fixture: Option<RunnerStdinFixture>,
    pub expected_outputs: Vec<RunnerExpectedOutput>,
    pub resource_limits_profile: String,
    pub sandbox_profile: String,
    pub evidence_profile: String,
    pub audit_event_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerInputPackage {
    pub schema_version: String,
    pub request_id: String,
    pub course_id: String,
    pub assignment_id: String,
    pub assignment_version: String,
    pub submission_id: String,
    pub submission_snapshot_sha: Option<String>,
    pub language: RunnerLanguage,
    pub toolchain_profile_id: String,
    pub source_files: Vec<RunnerSourceFile>,
    pub stdin_fixture: Option<RunnerStdinFixture>,
    pub expected_outputs: Vec<RunnerExpectedOutput>,
    pub resource_limits_profile: String,
    pub sandbox_profile: String,
    pub evidence_profile: String,
    pub audit_event_id: String,
    pub canonical_json: String,
    pub canonical_json_sha256: String,
}

impl RunnerInputPackage {
    pub fn from_draft(draft: RunnerInputPackageDraft) -> Result<Self, RunnerError> {
        require_field("request_id", &draft.request_id)?;
        require_field("course_id", &draft.course_id)?;
        require_field("assignment_id", &draft.assignment_id)?;
        require_field("assignment_version", &draft.assignment_version)?;
        require_field("submission_id", &draft.submission_id)?;
        require_field("language", &draft.language)?;
        require_field("toolchain_profile_id", &draft.toolchain_profile_id)?;
        require_field("resource_limits_profile", &draft.resource_limits_profile)?;
        require_field("sandbox_profile", &draft.sandbox_profile)?;
        require_field("evidence_profile", &draft.evidence_profile)?;
        require_field("audit_event_id", &draft.audit_event_id)?;

        let language = RunnerLanguage::parse(&draft.language)?;

        if draft.source_files.is_empty() {
            return Err(RunnerError::new(
                "EDUOPS_RUNNER_INPUT_SOURCE_FILES_EMPTY",
                "source_files must contain at least one entry",
            ));
        }
        for src in &draft.source_files {
            require_field("source_files[].path", &src.path)?;
            require_field("source_files[].sha256", &src.sha256)?;
            require_field("source_files[].role", &src.role)?;
            require_relative_path(&src.path)?;
        }
        if let Some(stdin) = &draft.stdin_fixture {
            require_field("stdin_fixture.path", &stdin.path)?;
            require_field("stdin_fixture.sha256", &stdin.sha256)?;
            require_relative_path(&stdin.path)?;
        }
        for out in &draft.expected_outputs {
            require_field("expected_outputs[].path", &out.path)?;
            require_field("expected_outputs[].sha256", &out.sha256)?;
            require_field("expected_outputs[].comparison", &out.comparison)?;
            require_relative_path(&out.path)?;
        }

        let canonical_json = canonical_input_package_json(&draft, language);
        let canonical_json_sha256 = sha256_hex(canonical_json.as_bytes());

        Ok(Self {
            schema_version: RUNNER_INPUT_SCHEMA_VERSION.to_string(),
            request_id: draft.request_id,
            course_id: draft.course_id,
            assignment_id: draft.assignment_id,
            assignment_version: draft.assignment_version,
            submission_id: draft.submission_id,
            submission_snapshot_sha: draft.submission_snapshot_sha,
            language,
            toolchain_profile_id: draft.toolchain_profile_id,
            source_files: draft.source_files,
            stdin_fixture: draft.stdin_fixture,
            expected_outputs: draft.expected_outputs,
            resource_limits_profile: draft.resource_limits_profile,
            sandbox_profile: draft.sandbox_profile,
            evidence_profile: draft.evidence_profile,
            audit_event_id: draft.audit_event_id,
            canonical_json,
            canonical_json_sha256,
        })
    }

    pub fn language_token(&self) -> &'static str {
        self.language.token()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunnerStage {
    Compile,
    Run,
}

impl RunnerStage {
    pub fn token(self) -> &'static str {
        match self {
            Self::Compile => "compile",
            Self::Run => "run",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerStagePlan {
    pub stage: RunnerStage,
    pub program: String,
    pub argv: Vec<String>,
    pub cwd: String,
    pub env_allowlist: Vec<String>,
    pub stdin: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerCommandPlan {
    pub schema_version: String,
    pub compile: RunnerStagePlan,
    pub run: RunnerStagePlan,
    pub canonical_json: String,
    pub plan_sha256: String,
}

impl RunnerCommandPlan {
    pub fn derive(pkg: &RunnerInputPackage) -> Result<Self, RunnerError> {
        let (program, std_flag) = match pkg.language {
            RunnerLanguage::C11 => ("gcc", "-std=c11"),
            RunnerLanguage::C17 => ("gcc", "-std=c17"),
            RunnerLanguage::Cpp17 => ("g++", "-std=c++17"),
            RunnerLanguage::Cpp20 => ("g++", "-std=c++20"),
        };
        let primary = pkg
            .source_files
            .iter()
            .find(|src| src.role == "primary")
            .ok_or_else(|| {
                RunnerError::new(
                    "EDUOPS_RUNNER_INPUT_PRIMARY_SOURCE_MISSING",
                    "source_files must include exactly one entry with role=primary",
                )
            })?;
        let mut argv = vec![
            std_flag.to_string(),
            "-O0".to_string(),
            "-Wall".to_string(),
            "-Wextra".to_string(),
            "-o".to_string(),
            "work/main".to_string(),
            primary.path.clone(),
        ];
        for src in &pkg.source_files {
            if src.role != "primary" {
                argv.push(src.path.clone());
            }
        }
        let compile = RunnerStagePlan {
            stage: RunnerStage::Compile,
            program: program.to_string(),
            argv,
            cwd: "work".to_string(),
            env_allowlist: vec!["PATH".to_string(), "TMPDIR".to_string()],
            stdin: None,
        };
        let run = RunnerStagePlan {
            stage: RunnerStage::Run,
            program: "work/main".to_string(),
            argv: Vec::new(),
            cwd: "work".to_string(),
            env_allowlist: vec!["TMPDIR".to_string()],
            stdin: pkg.stdin_fixture.as_ref().map(|s| s.path.clone()),
        };
        let canonical_json = canonical_command_plan_json(&compile, &run);
        let plan_sha256 = sha256_hex(canonical_json.as_bytes());
        Ok(Self {
            schema_version: RUNNER_COMMAND_PLAN_SCHEMA_VERSION.to_string(),
            compile,
            run,
            canonical_json,
            plan_sha256,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunnerCompileStatus {
    Success,
    Failed,
}

impl RunnerCompileStatus {
    pub fn token(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Failed => "compile_failed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunnerRunStatus {
    Success,
    RunFailed,
    Timeout,
    MemoryExceeded,
    ManualReview,
    PathEscapeRejected,
    NetworkRejected,
    PolicyRejected,
}

impl RunnerRunStatus {
    pub fn token(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::RunFailed => "run_failed",
            Self::Timeout => "timeout",
            Self::MemoryExceeded => "memory_exceeded",
            Self::ManualReview => "manual_review",
            Self::PathEscapeRejected => "path_escape_rejected",
            Self::NetworkRejected => "network_rejected",
            Self::PolicyRejected => "policy_rejected",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunnerDiagnosticSeverity {
    Error,
    Warning,
    Note,
}

impl RunnerDiagnosticSeverity {
    pub fn token(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Note => "note",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdvisoryDiagnostic {
    pub severity: RunnerDiagnosticSeverity,
    pub code: String,
    pub message: String,
    pub source_ref: Option<String>,
    pub advisory_only: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompileResult {
    pub schema_version: String,
    pub stage: RunnerStage,
    pub status: RunnerCompileStatus,
    pub exit_code: i32,
    pub stdout_sha256: String,
    pub stderr_sha256: String,
    pub diagnostics: Vec<AdvisoryDiagnostic>,
    pub started_at: String,
    pub completed_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunResult {
    pub schema_version: String,
    pub stage: RunnerStage,
    pub status: RunnerRunStatus,
    pub exit_code: i32,
    pub stdout_sha256: String,
    pub stderr_sha256: String,
    pub output_truncated: bool,
    pub wall_time_ms: u64,
    pub peak_memory_bytes: u64,
    pub started_at: String,
    pub completed_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerEvidenceManifest {
    pub schema_version: String,
    pub run_id: String,
    pub request_id: String,
    pub profile_id: String,
    pub advisory_only: bool,
    pub official_grading_evidence: bool,
    pub live_external_action: bool,
    pub network_adapter_calls: u32,
    pub host_wide_sandbox_mutation: bool,
    pub input_package_sha256: String,
    pub command_plan_sha256: String,
    pub compile_result: Option<CompileResult>,
    pub run_result: Option<RunResult>,
    pub diagnostics: Vec<AdvisoryDiagnostic>,
    pub audit_event_id: String,
    pub manual_review_required: bool,
    pub canonical_json: String,
    pub manifest_sha256: String,
}

#[derive(Clone, Debug)]
pub struct FakeRunnerSeed {
    pub compile_status: RunnerCompileStatus,
    pub compile_exit_code: i32,
    pub compile_stdout_bytes: Vec<u8>,
    pub compile_stderr_bytes: Vec<u8>,
    pub compile_started_at: String,
    pub compile_completed_at: String,
    pub compile_diagnostics: Vec<AdvisoryDiagnostic>,
    pub run_status: Option<RunnerRunStatus>,
    pub run_exit_code: Option<i32>,
    pub run_stdout_bytes: Vec<u8>,
    pub run_stderr_bytes: Vec<u8>,
    pub run_started_at: Option<String>,
    pub run_completed_at: Option<String>,
    pub run_wall_time_ms: Option<u64>,
    pub run_peak_memory_bytes: Option<u64>,
    pub run_output_truncated: bool,
    pub run_diagnostics: Vec<AdvisoryDiagnostic>,
}

pub fn execute_with_fake_runner(
    pkg: &RunnerInputPackage,
    plan: &RunnerCommandPlan,
    seed: FakeRunnerSeed,
) -> Result<RunnerEvidenceManifest, RunnerError> {
    let compile = CompileResult {
        schema_version: RUNNER_COMPILE_RESULT_SCHEMA_VERSION.to_string(),
        stage: RunnerStage::Compile,
        status: seed.compile_status,
        exit_code: seed.compile_exit_code,
        stdout_sha256: sha256_hex(&seed.compile_stdout_bytes),
        stderr_sha256: sha256_hex(&seed.compile_stderr_bytes),
        diagnostics: seed.compile_diagnostics,
        started_at: seed.compile_started_at,
        completed_at: seed.compile_completed_at,
    };

    let run = if matches!(seed.compile_status, RunnerCompileStatus::Success) {
        match (
            seed.run_status,
            seed.run_exit_code,
            seed.run_started_at,
            seed.run_completed_at,
            seed.run_wall_time_ms,
            seed.run_peak_memory_bytes,
        ) {
            (
                Some(status),
                Some(exit_code),
                Some(started_at),
                Some(completed_at),
                Some(wall),
                Some(mem),
            ) => Some(RunResult {
                schema_version: RUNNER_RUN_RESULT_SCHEMA_VERSION.to_string(),
                stage: RunnerStage::Run,
                status,
                exit_code,
                stdout_sha256: sha256_hex(&seed.run_stdout_bytes),
                stderr_sha256: sha256_hex(&seed.run_stderr_bytes),
                output_truncated: seed.run_output_truncated,
                wall_time_ms: wall,
                peak_memory_bytes: mem,
                started_at,
                completed_at,
            }),
            _ => None,
        }
    } else {
        None
    };

    let manual_review_required = run
        .as_ref()
        .is_some_and(|r| matches!(r.status, RunnerRunStatus::ManualReview) || r.output_truncated);

    let mut diagnostics = Vec::new();
    diagnostics.extend(compile.diagnostics.clone());
    diagnostics.extend(seed.run_diagnostics);

    let run_id = format!("runner-evidence-{}", pkg.request_id);
    let profile_id = "eduops.runner.advisory-cpp.fixture/0.1".to_string();

    let canonical_json = canonical_evidence_manifest_json(
        &run_id,
        &pkg.request_id,
        &profile_id,
        &pkg.canonical_json_sha256,
        &plan.plan_sha256,
        compile_result_canonical_json(&compile),
        run.as_ref().map(run_result_canonical_json),
        &diagnostics,
        &pkg.audit_event_id,
        manual_review_required,
    );
    let manifest_sha256 = sha256_hex(canonical_json.as_bytes());

    Ok(RunnerEvidenceManifest {
        schema_version: RUNNER_EVIDENCE_SCHEMA_VERSION.to_string(),
        run_id,
        request_id: pkg.request_id.clone(),
        profile_id,
        advisory_only: true,
        official_grading_evidence: false,
        live_external_action: false,
        network_adapter_calls: 0,
        host_wide_sandbox_mutation: false,
        input_package_sha256: pkg.canonical_json_sha256.clone(),
        command_plan_sha256: plan.plan_sha256.clone(),
        compile_result: Some(compile),
        run_result: run,
        diagnostics,
        audit_event_id: pkg.audit_event_id.clone(),
        manual_review_required,
        canonical_json,
        manifest_sha256,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SandboxProfileClaim {
    pub profile_id: String,
    pub network: String,
    pub path_escape_policy: String,
    pub required_for_fixture_pass: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostSandboxCapabilities {
    pub available_controls: Vec<String>,
    pub network_outbound_calls: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SandboxPolicyEvidence {
    pub profile_id: String,
    pub controls_satisfied: Vec<String>,
    pub network_adapter_calls: u32,
    pub fail_before_exec: bool,
    pub audit_event_id: String,
}

pub fn enforce_sandbox_policy(
    claim: &SandboxProfileClaim,
    host: &HostSandboxCapabilities,
) -> Result<SandboxPolicyEvidence, RunnerError> {
    if claim.network == "deny" && host.network_outbound_calls > 0 {
        return Err(RunnerError::new(
            "EDUOPS_RUNNER_POLICY_NETWORK_REJECTED",
            format!(
                "sandbox profile `{}` denies network, but host reported {} outbound calls",
                claim.profile_id, host.network_outbound_calls
            ),
        ));
    }
    let mut controls_satisfied = Vec::new();
    for required in &claim.required_for_fixture_pass {
        if host.available_controls.iter().any(|c| c == required) {
            controls_satisfied.push(required.clone());
        } else {
            return Err(RunnerError::new(
                "EDUOPS_RUNNER_POLICY_CONTROL_UNAVAILABLE",
                format!(
                    "sandbox profile `{}` requires control `{}` which the host does not provide",
                    claim.profile_id, required
                ),
            ));
        }
    }
    let audit_event_id = format!("audit_runner_policy_{}", claim.profile_id);
    Ok(SandboxPolicyEvidence {
        profile_id: claim.profile_id.clone(),
        controls_satisfied,
        network_adapter_calls: host.network_outbound_calls,
        fail_before_exec: claim.path_escape_policy == "fail-before-exec",
        audit_event_id,
    })
}

fn require_field(name: &str, value: &str) -> Result<(), RunnerError> {
    if value.trim().is_empty() {
        return Err(RunnerError::new(
            "EDUOPS_RUNNER_INPUT_REQUIRED_FIELD_MISSING",
            format!("required field `{name}` is empty"),
        ));
    }
    Ok(())
}

fn require_relative_path(path: &str) -> Result<(), RunnerError> {
    if path.is_empty()
        || path.starts_with('/')
        || path.starts_with('~')
        || path.contains('\\')
        || path.contains(":")
    {
        return Err(RunnerError::new(
            "EDUOPS_RUNNER_INPUT_PATH_ESCAPE",
            format!("path `{path}` is not a permitted relative fixture path"),
        ));
    }
    for segment in path.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Err(RunnerError::new(
                "EDUOPS_RUNNER_INPUT_PATH_ESCAPE",
                format!("path `{path}` contains a forbidden segment"),
            ));
        }
    }
    Ok(())
}

fn canonical_input_package_json(
    draft: &RunnerInputPackageDraft,
    language: RunnerLanguage,
) -> String {
    let mut out = String::new();
    out.push('{');
    out.push_str("\"assignment_id\":");
    out.push_str(&quote(&draft.assignment_id));
    out.push_str(",\"assignment_version\":");
    out.push_str(&quote(&draft.assignment_version));
    out.push_str(",\"audit_event_id\":");
    out.push_str(&quote(&draft.audit_event_id));
    out.push_str(",\"course_id\":");
    out.push_str(&quote(&draft.course_id));
    out.push_str(",\"evidence_profile\":");
    out.push_str(&quote(&draft.evidence_profile));
    out.push_str(",\"expected_outputs\":");
    out.push_str(&canonical_expected_outputs(&draft.expected_outputs));
    out.push_str(",\"language\":");
    out.push_str(&quote(language.token()));
    out.push_str(",\"request_id\":");
    out.push_str(&quote(&draft.request_id));
    out.push_str(",\"resource_limits_profile\":");
    out.push_str(&quote(&draft.resource_limits_profile));
    out.push_str(",\"sandbox_profile\":");
    out.push_str(&quote(&draft.sandbox_profile));
    out.push_str(",\"schema_version\":");
    out.push_str(&quote(RUNNER_INPUT_SCHEMA_VERSION));
    out.push_str(",\"source_files\":");
    out.push_str(&canonical_source_files(&draft.source_files));
    out.push_str(",\"stdin_fixture\":");
    out.push_str(&canonical_stdin_fixture(draft.stdin_fixture.as_ref()));
    out.push_str(",\"submission_id\":");
    out.push_str(&quote(&draft.submission_id));
    out.push_str(",\"submission_snapshot_sha\":");
    out.push_str(&canonical_optional_string(
        draft.submission_snapshot_sha.as_deref(),
    ));
    out.push_str(",\"toolchain_profile_id\":");
    out.push_str(&quote(&draft.toolchain_profile_id));
    out.push('}');
    out
}

fn canonical_source_files(items: &[RunnerSourceFile]) -> String {
    let mut out = String::new();
    out.push('[');
    for (idx, item) in items.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('{');
        out.push_str("\"path\":");
        out.push_str(&quote(&item.path));
        out.push_str(",\"role\":");
        out.push_str(&quote(&item.role));
        out.push_str(",\"sha256\":");
        out.push_str(&quote(&item.sha256));
        out.push('}');
    }
    out.push(']');
    out
}

fn canonical_expected_outputs(items: &[RunnerExpectedOutput]) -> String {
    let mut out = String::new();
    out.push('[');
    for (idx, item) in items.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('{');
        out.push_str("\"comparison\":");
        out.push_str(&quote(&item.comparison));
        out.push_str(",\"path\":");
        out.push_str(&quote(&item.path));
        out.push_str(",\"sha256\":");
        out.push_str(&quote(&item.sha256));
        out.push('}');
    }
    out.push(']');
    out
}

fn canonical_stdin_fixture(value: Option<&RunnerStdinFixture>) -> String {
    match value {
        None => "null".to_string(),
        Some(stdin) => {
            let mut out = String::new();
            out.push('{');
            out.push_str("\"path\":");
            out.push_str(&quote(&stdin.path));
            out.push_str(",\"sha256\":");
            out.push_str(&quote(&stdin.sha256));
            out.push('}');
            out
        }
    }
}

fn canonical_optional_string(value: Option<&str>) -> String {
    match value {
        None => "null".to_string(),
        Some(v) => quote(v),
    }
}

fn canonical_command_plan_json(compile: &RunnerStagePlan, run: &RunnerStagePlan) -> String {
    let mut out = String::new();
    out.push('{');
    out.push_str("\"compile\":");
    out.push_str(&canonical_stage_plan_json(compile));
    out.push_str(",\"run\":");
    out.push_str(&canonical_stage_plan_json(run));
    out.push_str(",\"schema_version\":");
    out.push_str(&quote(RUNNER_COMMAND_PLAN_SCHEMA_VERSION));
    out.push('}');
    out
}

fn canonical_stage_plan_json(plan: &RunnerStagePlan) -> String {
    let mut out = String::new();
    out.push('{');
    out.push_str("\"argv\":");
    out.push_str(&canonical_string_array(&plan.argv));
    out.push_str(",\"cwd\":");
    out.push_str(&quote(&plan.cwd));
    out.push_str(",\"env_allowlist\":");
    out.push_str(&canonical_string_array(&plan.env_allowlist));
    out.push_str(",\"program\":");
    out.push_str(&quote(&plan.program));
    out.push_str(",\"stage\":");
    out.push_str(&quote(plan.stage.token()));
    out.push_str(",\"stdin\":");
    out.push_str(&canonical_optional_string(plan.stdin.as_deref()));
    out.push('}');
    out
}

fn canonical_string_array(items: &[String]) -> String {
    let mut out = String::new();
    out.push('[');
    for (idx, item) in items.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(&quote(item));
    }
    out.push(']');
    out
}

fn canonical_diagnostic_json(diag: &AdvisoryDiagnostic) -> String {
    let mut out = String::new();
    out.push('{');
    out.push_str("\"advisory_only\":");
    out.push_str(if diag.advisory_only { "true" } else { "false" });
    out.push_str(",\"code\":");
    out.push_str(&quote(&diag.code));
    out.push_str(",\"message\":");
    out.push_str(&quote(&diag.message));
    out.push_str(",\"schema_version\":");
    out.push_str(&quote(RUNNER_DIAGNOSTIC_SCHEMA_VERSION));
    out.push_str(",\"severity\":");
    out.push_str(&quote(diag.severity.token()));
    out.push_str(",\"source_ref\":");
    out.push_str(&canonical_optional_string(diag.source_ref.as_deref()));
    out.push('}');
    out
}

fn canonical_diagnostic_array(diags: &[AdvisoryDiagnostic]) -> String {
    let mut out = String::new();
    out.push('[');
    for (idx, diag) in diags.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(&canonical_diagnostic_json(diag));
    }
    out.push(']');
    out
}

fn compile_result_canonical_json(result: &CompileResult) -> String {
    let mut out = String::new();
    out.push('{');
    out.push_str("\"completed_at\":");
    out.push_str(&quote(&result.completed_at));
    out.push_str(",\"diagnostics\":");
    out.push_str(&canonical_diagnostic_array(&result.diagnostics));
    out.push_str(",\"exit_code\":");
    out.push_str(&result.exit_code.to_string());
    out.push_str(",\"schema_version\":");
    out.push_str(&quote(RUNNER_COMPILE_RESULT_SCHEMA_VERSION));
    out.push_str(",\"stage\":");
    out.push_str(&quote(result.stage.token()));
    out.push_str(",\"started_at\":");
    out.push_str(&quote(&result.started_at));
    out.push_str(",\"status\":");
    out.push_str(&quote(result.status.token()));
    out.push_str(",\"stderr_sha256\":");
    out.push_str(&quote(&result.stderr_sha256));
    out.push_str(",\"stdout_sha256\":");
    out.push_str(&quote(&result.stdout_sha256));
    out.push('}');
    out
}

fn run_result_canonical_json(result: &RunResult) -> String {
    let mut out = String::new();
    out.push('{');
    out.push_str("\"completed_at\":");
    out.push_str(&quote(&result.completed_at));
    out.push_str(",\"exit_code\":");
    out.push_str(&result.exit_code.to_string());
    out.push_str(",\"output_truncated\":");
    out.push_str(if result.output_truncated {
        "true"
    } else {
        "false"
    });
    out.push_str(",\"peak_memory_bytes\":");
    out.push_str(&result.peak_memory_bytes.to_string());
    out.push_str(",\"schema_version\":");
    out.push_str(&quote(RUNNER_RUN_RESULT_SCHEMA_VERSION));
    out.push_str(",\"stage\":");
    out.push_str(&quote(result.stage.token()));
    out.push_str(",\"started_at\":");
    out.push_str(&quote(&result.started_at));
    out.push_str(",\"status\":");
    out.push_str(&quote(result.status.token()));
    out.push_str(",\"stderr_sha256\":");
    out.push_str(&quote(&result.stderr_sha256));
    out.push_str(",\"stdout_sha256\":");
    out.push_str(&quote(&result.stdout_sha256));
    out.push_str(",\"wall_time_ms\":");
    out.push_str(&result.wall_time_ms.to_string());
    out.push('}');
    out
}

#[allow(clippy::too_many_arguments)]
fn canonical_evidence_manifest_json(
    run_id: &str,
    request_id: &str,
    profile_id: &str,
    input_package_sha256: &str,
    command_plan_sha256: &str,
    compile_json: String,
    run_json: Option<String>,
    diagnostics: &[AdvisoryDiagnostic],
    audit_event_id: &str,
    manual_review_required: bool,
) -> String {
    let mut out = String::new();
    out.push('{');
    out.push_str("\"advisory_only\":true");
    out.push_str(",\"audit_event_id\":");
    out.push_str(&quote(audit_event_id));
    out.push_str(",\"command_plan_sha256\":");
    out.push_str(&quote(command_plan_sha256));
    out.push_str(",\"compile_result\":");
    out.push_str(&compile_json);
    out.push_str(",\"diagnostics\":");
    out.push_str(&canonical_diagnostic_array(diagnostics));
    out.push_str(",\"host_wide_sandbox_mutation\":false");
    out.push_str(",\"input_package_sha256\":");
    out.push_str(&quote(input_package_sha256));
    out.push_str(",\"live_external_action\":false");
    out.push_str(",\"manual_review_required\":");
    out.push_str(if manual_review_required {
        "true"
    } else {
        "false"
    });
    out.push_str(",\"network_adapter_calls\":0");
    out.push_str(",\"official_grading_evidence\":false");
    out.push_str(",\"profile_id\":");
    out.push_str(&quote(profile_id));
    out.push_str(",\"request_id\":");
    out.push_str(&quote(request_id));
    out.push_str(",\"run_id\":");
    out.push_str(&quote(run_id));
    out.push_str(",\"run_result\":");
    match run_json {
        Some(json) => out.push_str(&json),
        None => out.push_str("null"),
    }
    out.push_str(",\"schema_version\":");
    out.push_str(&quote(RUNNER_EVIDENCE_SCHEMA_VERSION));
    out.push('}');
    out
}

fn quote(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = sha256(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    const H0: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut message = bytes.to_vec();
    let bit_len = (message.len() as u64) * 8;
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());

    let mut h = H0;
    for chunk in message.chunks(64) {
        let mut w = [0_u32; 64];
        for (idx, word) in chunk.chunks(4).take(16).enumerate() {
            w[idx] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for idx in 16..64 {
            let s0 =
                w[idx - 15].rotate_right(7) ^ w[idx - 15].rotate_right(18) ^ (w[idx - 15] >> 3);
            let s1 = w[idx - 2].rotate_right(17) ^ w[idx - 2].rotate_right(19) ^ (w[idx - 2] >> 10);
            w[idx] = w[idx - 16]
                .wrapping_add(s0)
                .wrapping_add(w[idx - 7])
                .wrapping_add(s1);
        }

        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];

        for idx in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[idx])
                .wrapping_add(w[idx]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0_u8; 32];
    for (idx, value) in h.iter().enumerate() {
        out[idx * 4..idx * 4 + 4].copy_from_slice(&value.to_be_bytes());
    }
    out
}
