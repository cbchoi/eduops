#![forbid(unsafe_code)]

pub const CORE_BOUNDARY: &str = "eduops.core/0.1";

#[must_use]
pub fn core_boundary() -> &'static str {
    CORE_BOUNDARY
}
