#![forbid(unsafe_code)]

pub const DOMAIN_SCHEMA_VERSION: &str = "eduops.domain/0.1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseId(pub String);

#[must_use]
pub fn schema_version() -> &'static str {
    DOMAIN_SCHEMA_VERSION
}
