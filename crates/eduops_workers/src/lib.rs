#![forbid(unsafe_code)]

pub const WORKER_BOUNDARY: &str = "eduops.workers/0.1";

#[must_use]
pub fn worker_boundary() -> &'static str {
    WORKER_BOUNDARY
}
