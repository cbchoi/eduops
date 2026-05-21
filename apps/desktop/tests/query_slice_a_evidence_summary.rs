use std::path::PathBuf;

use eduops_api::{Actor, ActorRole, RequestEnvelope, ResultStatus};
use eduops_desktop::{
    RUN_SUMMARY_PATH, SLICE_A_AVAILABILITY_NOT_FOUND, SLICE_A_AVAILABILITY_PRESENT,
    SLICE_A_GATE_LITERAL, SLICE_A_RESPONSE_SIZE_LIMIT_BYTES, load_slice_a_evidence_summary_at,
    query_slice_a_evidence_summary,
};

fn workspace_run_summary_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join(RUN_SUMMARY_PATH)
}

fn unique_temp_path(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!(
        "eduops_slice_a_test_{}_{}_{}.json",
        std::process::id(),
        label,
        nanos
    ))
}

fn write_temp_summary(label: &str, contents: &str) -> PathBuf {
    let path = unique_temp_path(label);
    std::fs::write(&path, contents).expect("write slice-a evidence summary fixture");
    path
}

#[test]
fn load_slice_a_evidence_summary_at_returns_present_for_working_copy_artifact() {
    let workspace_path = workspace_run_summary_path();
    assert!(
        workspace_path.exists(),
        "working-copy SLICE-A run-summary.json must exist at {workspace_path:?}"
    );

    let summary = load_slice_a_evidence_summary_at(&workspace_path)
        .expect("present working-copy artifact must parse");

    assert_eq!(summary.availability, SLICE_A_AVAILABILITY_PRESENT);
    assert_eq!(summary.gate.as_deref(), Some(SLICE_A_GATE_LITERAL));
    assert!(!summary.live_external_action);
    assert!(!summary.external_call_made);
    assert!(!summary.github_mutation_made);
    assert!(
        summary.course_id.is_some(),
        "present case must populate course_id from the on-disk record"
    );
    assert!(
        !summary.artifacts.is_empty(),
        "present case must populate artifacts from the on-disk record"
    );
    assert!(
        summary.artifacts.iter().any(|a| a == "run-summary.json"),
        "present case must include the run-summary.json artifact basename"
    );
    for artifact in &summary.artifacts {
        assert!(!artifact.contains(".."), "no traversal segments");
        assert!(!artifact.starts_with('/'), "no absolute path");
        assert!(!artifact.starts_with('\\'), "no backslash prefix");
        assert!(!artifact.contains('\\'), "no alternate separator");
        assert!(!artifact.contains('\0'), "no NUL byte");
    }
}

#[test]
fn load_slice_a_evidence_summary_at_returns_not_found_for_missing_file() {
    let missing = unique_temp_path("missing_path");
    if missing.exists() {
        std::fs::remove_file(&missing).expect("cleanup pre-existing temp");
    }

    let summary =
        load_slice_a_evidence_summary_at(&missing).expect("missing path must be deterministic");

    assert_eq!(summary.availability, SLICE_A_AVAILABILITY_NOT_FOUND);
    assert!(summary.gate.is_none());
    assert!(!summary.live_external_action);
    assert!(!summary.external_call_made);
    assert!(!summary.github_mutation_made);
    assert!(summary.course_id.is_none());
    assert!(summary.artifacts.is_empty());
}

#[test]
fn load_slice_a_evidence_summary_at_rejects_unknown_key() {
    let path = write_temp_summary(
        "unknown_key",
        r#"{
  "gate": "GATE-SLICE-A-LOCAL-SKELETON",
  "live_external_action": false,
  "external_call_made": false,
  "github_mutation_made": false,
  "course_id": "course_eduops-m0_2026-spring",
  "artifacts": [],
  "rogue_key": "should-reject"
}"#,
    );
    let err = load_slice_a_evidence_summary_at(&path).expect_err("unknown key must fail closed");
    let _ = std::fs::remove_file(&path);
    assert_eq!(err.code, "DESKTOP_IPC_INTERNAL_ERROR");
}

#[test]
fn load_slice_a_evidence_summary_at_rejects_missing_required_key() {
    let path = write_temp_summary(
        "missing_required",
        r#"{
  "gate": "GATE-SLICE-A-LOCAL-SKELETON",
  "live_external_action": false,
  "external_call_made": false,
  "github_mutation_made": false,
  "artifacts": []
}"#,
    );
    let err =
        load_slice_a_evidence_summary_at(&path).expect_err("missing required key must fail closed");
    let _ = std::fs::remove_file(&path);
    assert_eq!(err.code, "DESKTOP_IPC_INTERNAL_ERROR");
}

#[test]
fn load_slice_a_evidence_summary_at_rejects_non_skeleton_gate() {
    let path = write_temp_summary(
        "non_skeleton_gate",
        r#"{
  "gate": "GATE-SOME-OTHER",
  "live_external_action": false,
  "external_call_made": false,
  "github_mutation_made": false,
  "course_id": "course_eduops-m0_2026-spring",
  "artifacts": []
}"#,
    );
    let err =
        load_slice_a_evidence_summary_at(&path).expect_err("non-skeleton gate must fail closed");
    let _ = std::fs::remove_file(&path);
    assert_eq!(err.code, "DESKTOP_IPC_INTERNAL_ERROR");
}

#[test]
fn load_slice_a_evidence_summary_at_rejects_true_no_live_flag() {
    let path = write_temp_summary(
        "true_no_live",
        r#"{
  "gate": "GATE-SLICE-A-LOCAL-SKELETON",
  "live_external_action": true,
  "external_call_made": false,
  "github_mutation_made": false,
  "course_id": "course_eduops-m0_2026-spring",
  "artifacts": []
}"#,
    );
    let err = load_slice_a_evidence_summary_at(&path)
        .expect_err("true live_external_action must fail closed");
    let _ = std::fs::remove_file(&path);
    assert_eq!(err.code, "DESKTOP_IPC_INTERNAL_ERROR");
}

#[test]
fn load_slice_a_evidence_summary_at_rejects_artifact_path_escape() {
    let path = write_temp_summary(
        "artifact_escape",
        r#"{
  "gate": "GATE-SLICE-A-LOCAL-SKELETON",
  "live_external_action": false,
  "external_call_made": false,
  "github_mutation_made": false,
  "course_id": "course_eduops-m0_2026-spring",
  "artifacts": ["../escape.txt"]
}"#,
    );
    let err =
        load_slice_a_evidence_summary_at(&path).expect_err("artifact path escape must fail closed");
    let _ = std::fs::remove_file(&path);
    assert_eq!(err.code, "DESKTOP_IPC_INTERNAL_ERROR");
}

#[test]
fn query_slice_a_evidence_summary_emits_audit_event_id_and_envelope_fields() {
    let request = RequestEnvelope::new_command(
        "req-slice-a-evidence-001",
        "corr-slice-a-evidence-001",
        Actor::new("professor-local", ActorRole::Instructor),
        "app.querySliceAEvidenceSummary",
        true,
        (),
    );
    assert!(!request.live_external_action);
    assert!(request.dry_run);

    let response = query_slice_a_evidence_summary(request);

    assert_eq!(response.request_id, "req-slice-a-evidence-001");
    assert_eq!(response.correlation_id, "corr-slice-a-evidence-001");
    assert_eq!(
        response.audit_event_ids,
        vec!["audit_query_slice_a_evidence_summary_req-slice-a-evidence-001"]
    );
    match response.status {
        ResultStatus::Ok => {
            let summary = response.data.expect("ok response carries data");
            assert!(
                summary.availability == SLICE_A_AVAILABILITY_PRESENT
                    || summary.availability == SLICE_A_AVAILABILITY_NOT_FOUND,
                "availability must be one of the deterministic literals"
            );
            assert!(!summary.live_external_action);
            assert!(!summary.external_call_made);
            assert!(!summary.github_mutation_made);
        }
        ResultStatus::Failed => {
            let err = response.error.expect("failed response carries error");
            assert_eq!(err.code, "DESKTOP_IPC_INTERNAL_ERROR");
        }
        other => panic!("unexpected status: {other:?}"),
    }
}

#[test]
fn query_slice_a_evidence_summary_response_under_64_kib_limit() {
    let request = RequestEnvelope::new_command(
        "req-slice-a-evidence-002",
        "corr-slice-a-evidence-002",
        Actor::new("professor-local", ActorRole::Instructor),
        "app.querySliceAEvidenceSummary",
        true,
        (),
    );
    let response = query_slice_a_evidence_summary(request);
    let response_size = format!("{response:?}").len();
    assert!(
        response_size <= SLICE_A_RESPONSE_SIZE_LIMIT_BYTES,
        "response debug size {response_size} must stay under the 64 KiB IPC expansion limit"
    );
}

#[test]
fn query_slice_a_evidence_summary_is_deterministic_across_calls() {
    let request_a = RequestEnvelope::new_command(
        "req-slice-a-evidence-003",
        "corr-slice-a-evidence-003",
        Actor::new("professor-local", ActorRole::Instructor),
        "app.querySliceAEvidenceSummary",
        true,
        (),
    );
    let request_b = RequestEnvelope::new_command(
        "req-slice-a-evidence-003",
        "corr-slice-a-evidence-003",
        Actor::new("professor-local", ActorRole::Instructor),
        "app.querySliceAEvidenceSummary",
        true,
        (),
    );
    let resp_a = query_slice_a_evidence_summary(request_a);
    let resp_b = query_slice_a_evidence_summary(request_b);
    assert_eq!(resp_a.status, resp_b.status);
    assert_eq!(resp_a.audit_event_ids, resp_b.audit_event_ids);
    assert_eq!(resp_a.data, resp_b.data);
    assert_eq!(resp_a.error, resp_b.error);
}
