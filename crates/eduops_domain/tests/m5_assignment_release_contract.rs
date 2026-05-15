use eduops_domain::{
    ASSIGNMENT_SCHEMA_VERSION, AssignmentReleaseError, AssignmentReleaseRegistry,
    AssignmentReleaseState, AssignmentVersion, AssignmentVersionInput, AssignmentVersionRef,
};

fn sample_version_input(version_label: &str, instructions: &str) -> AssignmentVersionInput {
    AssignmentVersionInput {
        course_id: "course_sweng101_2026-spring".to_string(),
        assignment_id: "asg_lab01".to_string(),
        version_label: version_label.to_string(),
        instructions_canonical_json: instructions.to_string(),
        rubric_canonical_json: "{\"criteria\":[]}".to_string(),
        release_at: "2026-05-15T00:00:00Z".to_string(),
        due_at: "2026-05-22T00:00:00Z".to_string(),
        actor: "instructor".to_string(),
    }
}

#[test]
fn publish_creates_immutable_version_with_deterministic_hash() {
    let mut registry = AssignmentReleaseRegistry::new();
    let input = sample_version_input("v1", "{\"instructions\":\"안녕\"}");

    let version_a = registry.publish_version(input.clone()).expect("publish");
    let version_b: AssignmentVersion = AssignmentVersion::derive(&input).expect("derive parallel");

    assert_eq!(version_a.canonical_json, version_b.canonical_json);
    assert_eq!(
        version_a.canonical_json_sha256,
        version_b.canonical_json_sha256
    );
    assert_eq!(version_a.canonical_json_sha256.len(), 64);
    assert_eq!(version_a.schema_version, ASSIGNMENT_SCHEMA_VERSION);
    assert_eq!(version_a.state, AssignmentReleaseState::Scheduled);
    assert!(
        version_a
            .audit_event_id
            .starts_with("audit_assignment_publish_")
    );
}

#[test]
fn release_transition_requires_authoritative_time_at_or_after_release_at() {
    let mut registry = AssignmentReleaseRegistry::new();
    let version = registry
        .publish_version(sample_version_input("v1", "{\"instructions\":\"text\"}"))
        .expect("publish");
    let version_ref = version.version_ref();

    let error = registry
        .release(&version_ref, "2026-05-14T23:59:59Z", "instructor")
        .expect_err("must reject early release");
    assert_eq!(error.code, "EDUOPS_ASSIGNMENT_RELEASE_GUARD_FAILED");

    let released = registry
        .release(&version_ref, "2026-05-15T00:00:00Z", "instructor")
        .expect("release at release_at");
    assert_eq!(released.state, AssignmentReleaseState::Released);
    assert!(
        released
            .audit_event_id
            .starts_with("audit_assignment_release_")
    );
}

#[test]
fn update_creates_distinct_version_and_marks_prior_update_available() {
    let mut registry = AssignmentReleaseRegistry::new();
    let v1 = registry
        .publish_version(sample_version_input("v1", "{\"instructions\":\"first\"}"))
        .expect("publish v1");
    let v1_ref = v1.version_ref();
    registry
        .release(&v1_ref, "2026-05-15T00:00:00Z", "instructor")
        .expect("release v1");

    let v2 = registry
        .publish_update(sample_version_input("v2", "{\"instructions\":\"second\"}"))
        .expect("publish update v2");
    assert_ne!(v1.canonical_json_sha256, v2.canonical_json_sha256);
    assert_eq!(v2.state, AssignmentReleaseState::Scheduled);

    let snapshot = registry.snapshot();
    let v1_after = snapshot
        .iter()
        .find(|v| v.version_label == "v1")
        .expect("v1");
    assert_eq!(v1_after.state, AssignmentReleaseState::UpdateAvailable);
}

#[test]
fn release_rejects_missing_version() {
    let mut registry = AssignmentReleaseRegistry::new();
    let missing = AssignmentVersionRef {
        course_id: "course_x".to_string(),
        assignment_id: "asg_x".to_string(),
        version_label: "v1".to_string(),
    };
    let error = registry
        .release(&missing, "2026-05-15T00:00:00Z", "instructor")
        .expect_err("must reject missing version");
    assert_eq!(error.code, "EDUOPS_ASSIGNMENT_VERSION_NOT_FOUND");
}

#[test]
fn publish_rejects_release_at_after_due_at() {
    let mut registry = AssignmentReleaseRegistry::new();
    let mut input = sample_version_input("v1", "{}");
    input.release_at = "2026-05-22T00:00:00Z".to_string();
    input.due_at = "2026-05-15T00:00:00Z".to_string();
    let error: AssignmentReleaseError = registry
        .publish_version(input)
        .expect_err("must reject release_at after due_at");
    assert_eq!(error.code, "EDUOPS_ASSIGNMENT_TIME_WINDOW_INVALID");
}

#[test]
fn publish_rejects_missing_required_fields() {
    let mut registry = AssignmentReleaseRegistry::new();
    let mut input = sample_version_input("v1", "{}");
    input.course_id = "".to_string();
    let error = registry
        .publish_version(input)
        .expect_err("must reject empty course id");
    assert_eq!(error.code, "EDUOPS_ASSIGNMENT_MISSING_REQUIRED_FIELD");
}

#[test]
fn snapshot_is_sorted_by_course_assignment_version() {
    let mut registry = AssignmentReleaseRegistry::new();
    registry
        .publish_version(sample_version_input("v2", "{\"instructions\":\"b\"}"))
        .expect("v2");
    registry
        .publish_version(sample_version_input("v1", "{\"instructions\":\"a\"}"))
        .expect("v1");
    let snapshot = registry.snapshot();
    assert_eq!(snapshot[0].version_label, "v1");
    assert_eq!(snapshot[1].version_label, "v2");
}
