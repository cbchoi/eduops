#![forbid(unsafe_code)]

use eduops_api::{RequestEnvelope, ResultEnvelope};
use eduops_domain::Course;

pub const CORE_BOUNDARY: &str = "eduops.core/0.1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateLocalCourseInput {
    pub code: String,
    pub title: String,
    pub term: String,
    pub locale: String,
    pub timezone: String,
}

#[must_use]
pub fn core_boundary() -> &'static str {
    CORE_BOUNDARY
}

#[must_use]
pub fn create_local_course(
    request: RequestEnvelope<CreateLocalCourseInput>,
) -> ResultEnvelope<Course> {
    let course_id = deterministic_course_id(&request.payload.code, &request.payload.term);
    let repository_root = format!("build/workspaces/{course_id}");
    let audit_event_id = format!("audit_{}_course_create", request.request_id);
    let course = Course::new_empty(
        course_id,
        request.payload.code.clone(),
        request.payload.title.clone(),
        request.payload.term.clone(),
        request.payload.locale.clone(),
        request.payload.timezone.clone(),
        repository_root,
    );

    ResultEnvelope::ok(&request, course, vec![audit_event_id])
}

fn deterministic_course_id(code: &str, term: &str) -> String {
    format!("course_{}_{}", slug(code), slug(term))
}

fn slug(value: &str) -> String {
    let mut out = String::new();
    let mut last_was_separator = false;
    for c in value.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
            last_was_separator = false;
        } else if !last_was_separator {
            out.push('-');
            last_was_separator = true;
        }
    }
    out.trim_matches('-').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m1_slug_preserves_deterministic_fixture_ids() {
        assert_eq!(
            deterministic_course_id("SWENG101", "2026-Spring"),
            "course_sweng101_2026-spring"
        );
    }
}
