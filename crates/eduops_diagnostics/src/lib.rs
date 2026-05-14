#![forbid(unsafe_code)]

pub const DIAGNOSTICS_BOUNDARY: &str = "eduops.diagnostics/0.1";

#[must_use]
pub fn diagnostics_boundary() -> &'static str {
    DIAGNOSTICS_BOUNDARY
}
