#![forbid(unsafe_code)]

pub const CONFIG_SCHEMA_VERSION: &str = "eduops.config/0.1";

#[must_use]
pub fn config_schema_version() -> &'static str {
    CONFIG_SCHEMA_VERSION
}
