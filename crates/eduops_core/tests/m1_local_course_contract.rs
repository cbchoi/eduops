use eduops_api::{Actor, ActorRole, RequestEnvelope, ResultStatus};
use eduops_core::{CreateLocalCourseInput, create_local_course};

#[test]
fn m1_t1_create_local_course_preserves_request_and_no_live_action_contract() {
    let request = RequestEnvelope::new_command(
        "req-m1-t1-001",
        "corr-m1-t1-001",
        Actor::new("actor_instructor_fixture", ActorRole::Instructor),
        "course.createLocalCourse",
        false,
        CreateLocalCourseInput {
            code: "SWENG101".to_string(),
            title: "Software Engineering".to_string(),
            term: "2026-Spring".to_string(),
            locale: "ko-KR".to_string(),
            timezone: "Asia/Seoul".to_string(),
        },
    );

    assert!(!request.live_external_action);

    let result = create_local_course(request);

    assert_eq!(result.request_id, "req-m1-t1-001");
    assert_eq!(result.correlation_id, "corr-m1-t1-001");
    assert_eq!(result.status, ResultStatus::Ok);
    assert!(result.error.is_none());
    assert_eq!(result.audit_event_ids.len(), 1);

    let course = result.data.expect("course result data");
    assert_eq!(course.schema_version, "eduops.course/0.1");
    assert_eq!(course.course_id, "course_sweng101_2026-spring");
    assert_eq!(course.code, "SWENG101");
    assert_eq!(course.title, "Software Engineering");
    assert_eq!(course.term, "2026-Spring");
    assert_eq!(course.locale, "ko-KR");
    assert_eq!(course.timezone, "Asia/Seoul");
    assert!(
        course
            .repository_root
            .ends_with("course_sweng101_2026-spring")
    );
    assert!(course.sections.is_empty());
}
