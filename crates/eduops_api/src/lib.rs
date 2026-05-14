#![forbid(unsafe_code)]

pub const API_VERSION: &str = "eduops.api/0.1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActorRole {
    Student,
    Instructor,
    Ta,
    Admin,
    Evaluator,
    SyncWorker,
    System,
}

impl ActorRole {
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Student => "student",
            Self::Instructor => "instructor",
            Self::Ta => "ta",
            Self::Admin => "admin",
            Self::Evaluator => "evaluator",
            Self::SyncWorker => "sync_worker",
            Self::System => "system",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Actor {
    pub actor_id: String,
    pub role: ActorRole,
    pub course_id: Option<String>,
    pub workspace_id: Option<String>,
}

impl Actor {
    #[must_use]
    pub fn new(actor_id: impl Into<String>, role: ActorRole) -> Self {
        Self {
            actor_id: actor_id.into(),
            role,
            course_id: None,
            workspace_id: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestEnvelope<T = ()> {
    pub request_id: String,
    pub correlation_id: String,
    pub actor: Actor,
    pub command_or_query: String,
    pub idempotency_key: Option<String>,
    pub dry_run: bool,
    pub live_external_action: bool,
    pub payload: T,
}

impl RequestEnvelope<()> {
    #[must_use]
    pub fn local(request_id: impl Into<String>) -> Self {
        Self::new_command(
            request_id,
            "m0-correlation",
            Actor::new("system", ActorRole::System),
            "m0.local",
            false,
            (),
        )
    }
}

impl<T> RequestEnvelope<T> {
    #[must_use]
    pub fn new_command(
        request_id: impl Into<String>,
        correlation_id: impl Into<String>,
        actor: Actor,
        command_or_query: impl Into<String>,
        dry_run: bool,
        payload: T,
    ) -> Self {
        Self {
            request_id: request_id.into(),
            correlation_id: correlation_id.into(),
            actor,
            command_or_query: command_or_query.into(),
            idempotency_key: None,
            dry_run,
            live_external_action: false,
            payload,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultStatus {
    Ok,
    Accepted,
    Denied,
    Conflict,
    ValidationError,
    Failed,
}

impl ResultStatus {
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Accepted => "accepted",
            Self::Denied => "denied",
            Self::Conflict => "conflict",
            Self::ValidationError => "validation_error",
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EduOpsError {
    pub code: String,
    pub message: String,
    pub retriable: bool,
    pub user_visible: bool,
    pub diagnostic_ref: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultEnvelope<T> {
    pub request_id: String,
    pub correlation_id: String,
    pub status: ResultStatus,
    pub data: Option<T>,
    pub error: Option<EduOpsError>,
    pub audit_event_ids: Vec<String>,
    pub job_id: Option<String>,
}

impl<T> ResultEnvelope<T> {
    #[must_use]
    pub fn ok(
        request: &RequestEnvelope<impl Sized>,
        data: T,
        audit_event_ids: Vec<String>,
    ) -> Self {
        Self {
            request_id: request.request_id.clone(),
            correlation_id: request.correlation_id.clone(),
            status: ResultStatus::Ok,
            data: Some(data),
            error: None,
            audit_event_ids,
            job_id: None,
        }
    }
}

#[must_use]
pub fn api_version() -> &'static str {
    API_VERSION
}
