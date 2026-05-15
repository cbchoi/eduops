use eduops_storage::{
    AccessAction, AccessDecision, AccessResource, AccessSubject, AccessSubjectRole, decide_access,
};

fn workspace(course: &str, student: &str) -> AccessResource {
    AccessResource::StudentWorkspace {
        course_id: course.to_string(),
        student_internal_id: student.to_string(),
    }
}

fn binding(course: &str, student: &str) -> AccessResource {
    AccessResource::StudentBinding {
        course_id: course.to_string(),
        student_internal_id: student.to_string(),
    }
}

fn student(actor: &str) -> AccessSubject {
    AccessSubject {
        actor_id: actor.to_string(),
        role: AccessSubjectRole::Student,
    }
}

fn instructor(actor: &str) -> AccessSubject {
    AccessSubject {
        actor_id: actor.to_string(),
        role: AccessSubjectRole::Instructor,
    }
}

#[test]
fn student_can_read_own_workspace_and_binding() {
    let decision = decide_access(
        &student("stu_0001"),
        &workspace("course_a", "stu_0001"),
        AccessAction::Read,
    );
    assert_eq!(decision.decision, AccessDecision::Allow);
    assert!(decision.denial_reason.is_none());
    assert!(decision.audit_event_id.starts_with("audit_access_"));

    let binding_decision = decide_access(
        &student("stu_0001"),
        &binding("course_a", "stu_0001"),
        AccessAction::Read,
    );
    assert_eq!(binding_decision.decision, AccessDecision::Allow);
}

#[test]
fn student_cannot_read_other_student_workspace() {
    let decision = decide_access(
        &student("stu_0001"),
        &workspace("course_a", "stu_0002"),
        AccessAction::Read,
    );
    assert_eq!(decision.decision, AccessDecision::Deny);
    assert_eq!(
        decision.denial_reason.as_deref(),
        Some("EDUOPS_ACCESS_CROSS_STUDENT_ISOLATION")
    );
    assert!(decision.audit_event_id.starts_with("audit_access_deny_"));
}

#[test]
fn student_cannot_read_other_student_binding() {
    let decision = decide_access(
        &student("stu_0001"),
        &binding("course_a", "stu_0002"),
        AccessAction::Read,
    );
    assert_eq!(decision.decision, AccessDecision::Deny);
    assert_eq!(
        decision.denial_reason.as_deref(),
        Some("EDUOPS_ACCESS_CROSS_STUDENT_ISOLATION")
    );
}

#[test]
fn student_cannot_write_other_student_workspace() {
    let decision = decide_access(
        &student("stu_0001"),
        &workspace("course_a", "stu_0002"),
        AccessAction::Write,
    );
    assert_eq!(decision.decision, AccessDecision::Deny);
    assert_eq!(
        decision.denial_reason.as_deref(),
        Some("EDUOPS_ACCESS_CROSS_STUDENT_ISOLATION")
    );
}

#[test]
fn instructor_can_read_any_student_workspace_in_course() {
    let decision = decide_access(
        &instructor("instructor"),
        &workspace("course_a", "stu_0002"),
        AccessAction::Read,
    );
    assert_eq!(decision.decision, AccessDecision::Allow);
    assert!(decision.denial_reason.is_none());
}

#[test]
fn missing_subject_actor_is_denied_by_default() {
    let decision = decide_access(
        &AccessSubject {
            actor_id: "".to_string(),
            role: AccessSubjectRole::Student,
        },
        &workspace("course_a", "stu_0001"),
        AccessAction::Read,
    );
    assert_eq!(decision.decision, AccessDecision::Deny);
    assert_eq!(
        decision.denial_reason.as_deref(),
        Some("EDUOPS_ACCESS_DEFAULT_DENY")
    );
}

#[test]
fn missing_resource_identifiers_are_denied_by_default() {
    let decision = decide_access(&student("stu_0001"), &workspace("", ""), AccessAction::Read);
    assert_eq!(decision.decision, AccessDecision::Deny);
    assert_eq!(
        decision.denial_reason.as_deref(),
        Some("EDUOPS_ACCESS_DEFAULT_DENY")
    );
}
