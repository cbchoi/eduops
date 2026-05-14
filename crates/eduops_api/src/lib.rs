#![forbid(unsafe_code)]

pub const API_VERSION: &str = "eduops.api/0.1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestEnvelope {
    pub request_id: String,
    pub live_external_action: bool,
}

impl RequestEnvelope {
    #[must_use]
    pub fn local(request_id: impl Into<String>) -> Self {
        Self {
            request_id: request_id.into(),
            live_external_action: false,
        }
    }
}

#[must_use]
pub fn api_version() -> &'static str {
    API_VERSION
}
