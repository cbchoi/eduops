use eduops_domain::{
    SUBMISSION_SCHEMA_VERSION, SubmissionError, SubmissionRecord, SubmissionRegistry,
    SubmissionState,
};

fn checkpoint_args() -> (String, String, String, String, String, String) {
    (
        "course_sweng101_2026-spring".to_string(),
        "asg_lab01".to_string(),
        "v1".to_string(),
        "stu_0001".to_string(),
        "fake-local-checkpoint-sha-0001".to_string(),
        "2026-05-15T01:00:00Z".to_string(),
    )
}

fn fresh_checkpoint(registry: &mut SubmissionRegistry) -> SubmissionRecord {
    let (course, assignment, version, student, sha, ts) = checkpoint_args();
    registry
        .checkpoint(&course, &assignment, &version, &student, &sha, &ts)
        .expect("checkpoint")
}

#[test]
fn checkpoint_creates_record_in_checkpointed_state() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_checkpoint(&mut registry);
    assert_eq!(record.state, SubmissionState::Checkpointed);
    assert_eq!(record.schema_version, SUBMISSION_SCHEMA_VERSION);
    assert!(
        record
            .audit_event_id
            .starts_with("audit_submission_checkpoint_")
    );
    assert_eq!(record.checkpoint_sha, "fake-local-checkpoint-sha-0001");
}

#[test]
fn queued_pushed_confirmed_are_distinct_states() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_checkpoint(&mut registry);

    let queued = registry
        .queue(&record.submission_id, "2026-05-15T02:00:00Z")
        .expect("queue");
    assert_eq!(queued.state, SubmissionState::Queued);
    assert!(queued.submitted_at.as_deref() == Some("2026-05-15T02:00:00Z"));

    let pushed = registry
        .mark_pushed(
            &record.submission_id,
            "refs/submissions/stu_0001/asg_lab01-v1",
            "fake-push-commit-sha-0001",
        )
        .expect("push");
    assert_eq!(pushed.state, SubmissionState::Pushed);
    assert_eq!(
        pushed.pushed_ref.as_deref(),
        Some("refs/submissions/stu_0001/asg_lab01-v1")
    );

    let confirmed = registry
        .confirm(&record.submission_id, "2026-05-15T02:00:05Z")
        .expect("confirm");
    assert_eq!(confirmed.state, SubmissionState::Confirmed);
    assert_eq!(
        confirmed.authoritative_received_at.as_deref(),
        Some("2026-05-15T02:00:05Z")
    );
    assert_ne!(confirmed.audit_event_id, queued.audit_event_id);
    assert_ne!(confirmed.audit_event_id, pushed.audit_event_id);
}

#[test]
fn confirm_without_push_is_rejected() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_checkpoint(&mut registry);
    registry
        .queue(&record.submission_id, "2026-05-15T02:00:00Z")
        .expect("queue");

    let error = registry
        .confirm(&record.submission_id, "2026-05-15T02:00:05Z")
        .expect_err("must reject confirm before push");
    assert_eq!(error.code, "EDUOPS_SUBMISSION_INVALID_TRANSITION");
}

#[test]
fn push_failure_marks_rejected() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_checkpoint(&mut registry);
    registry
        .queue(&record.submission_id, "2026-05-15T02:00:00Z")
        .expect("queue");

    let rejected = registry
        .mark_rejected(
            &record.submission_id,
            "EDUOPS_SUBMISSION_PUSH_TERMINAL",
            "fake backend rejected ref",
        )
        .expect("reject");
    assert_eq!(rejected.state, SubmissionState::Rejected);
    assert_eq!(
        rejected.error_code.as_deref(),
        Some("EDUOPS_SUBMISSION_PUSH_TERMINAL")
    );
}

#[test]
fn conflict_pushes_to_manual_review() {
    let mut registry = SubmissionRegistry::new();
    let record = fresh_checkpoint(&mut registry);
    registry
        .queue(&record.submission_id, "2026-05-15T02:00:00Z")
        .expect("queue");
    registry
        .mark_pushed(
            &record.submission_id,
            "refs/submissions/stu_0001/asg_lab01-v1",
            "fake-push-commit-sha-0001",
        )
        .expect("push");

    let manual = registry
        .mark_manual_review(
            &record.submission_id,
            "remote ref already points to different commit",
        )
        .expect("manual review");
    assert_eq!(manual.state, SubmissionState::ManualReview);
    assert!(manual.error_code.is_some());
}

#[test]
fn snapshot_is_sorted_by_submission_id() {
    let mut registry = SubmissionRegistry::new();
    let (course, assignment, version, _student, sha, ts) = checkpoint_args();
    registry
        .checkpoint(&course, &assignment, &version, "stu_0002", &sha, &ts)
        .expect("c1");
    registry
        .checkpoint(&course, &assignment, &version, "stu_0001", &sha, &ts)
        .expect("c2");
    let snapshot = registry.snapshot();
    assert!(snapshot[0].submission_id < snapshot[1].submission_id);
}

#[test]
fn missing_record_returns_not_found() {
    let mut registry = SubmissionRegistry::new();
    let error: SubmissionError = registry
        .queue("missing_id", "2026-05-15T02:00:00Z")
        .expect_err("must reject missing");
    assert_eq!(error.code, "EDUOPS_SUBMISSION_NOT_FOUND");
}
