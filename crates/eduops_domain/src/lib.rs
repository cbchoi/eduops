#![forbid(unsafe_code)]

pub const DOMAIN_SCHEMA_VERSION: &str = "eduops.domain/0.1";
pub const COURSE_SCHEMA_VERSION: &str = "eduops.course/0.1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseId(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Course {
    pub course_id: String,
    pub schema_version: String,
    pub code: String,
    pub title: String,
    pub term: String,
    pub locale: String,
    pub timezone: String,
    pub repository_root: String,
    pub sections: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl Course {
    #[must_use]
    pub fn new_empty(
        course_id: impl Into<String>,
        code: impl Into<String>,
        title: impl Into<String>,
        term: impl Into<String>,
        locale: impl Into<String>,
        timezone: impl Into<String>,
        repository_root: impl Into<String>,
    ) -> Self {
        let created_at = "1970-01-01T00:00:00Z".to_string();
        Self {
            course_id: course_id.into(),
            schema_version: COURSE_SCHEMA_VERSION.to_string(),
            code: code.into(),
            title: title.into(),
            term: term.into(),
            locale: locale.into(),
            timezone: timezone.into(),
            repository_root: repository_root.into(),
            sections: Vec::new(),
            created_at: created_at.clone(),
            updated_at: created_at,
        }
    }
}

#[must_use]
pub fn schema_version() -> &'static str {
    DOMAIN_SCHEMA_VERSION
}
