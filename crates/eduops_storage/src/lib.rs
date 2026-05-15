#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use eduops_domain::{
    BlockDocument, BlockDocumentError, Course, IdentityBinding, IdentityBindingStatus, OwnerScope,
    project_document,
};

pub const DOCUMENT_PROJECTION_PROFILE: &str = "eduops-projection/0.1";

pub trait StorageAdapter {
    fn adapter_id(&self) -> &'static str;

    fn open_workspace(
        &self,
        request: OpenWorkspaceRequest,
    ) -> Result<WorkspaceEvidence, StorageError>;

    fn save_course(&self, request: SaveCourseRequest) -> Result<PersistenceEvidence, StorageError>;

    fn load_course(&self, request: LoadCourseRequest) -> Result<CourseSnapshot, StorageError>;
}

pub struct NoopStorageAdapter;

impl StorageAdapter for NoopStorageAdapter {
    fn adapter_id(&self) -> &'static str {
        "noop-storage"
    }

    fn open_workspace(
        &self,
        _request: OpenWorkspaceRequest,
    ) -> Result<WorkspaceEvidence, StorageError> {
        Err(StorageError::new("EDUOPS_IO_STORAGE_NOOP"))
    }

    fn save_course(
        &self,
        _request: SaveCourseRequest,
    ) -> Result<PersistenceEvidence, StorageError> {
        Err(StorageError::new("EDUOPS_IO_STORAGE_NOOP"))
    }

    fn load_course(&self, _request: LoadCourseRequest) -> Result<CourseSnapshot, StorageError> {
        Err(StorageError::new("EDUOPS_IO_STORAGE_NOOP"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenWorkspaceRequest {
    pub workspace_root: PathBuf,
    pub schema_version: String,
    pub adapter_mode: String,
    pub live_external_action: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceEvidence {
    pub workspace_root: PathBuf,
    pub created: bool,
    pub schema_version: String,
    pub manifest_path: PathBuf,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveCourseRequest {
    pub course_id: String,
    pub course: Course,
    pub expected_schema_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistenceEvidence {
    pub path: PathBuf,
    pub sha256: String,
    pub bytes_written: u64,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadCourseRequest {
    pub course_id: String,
    pub expected_schema_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseSnapshot {
    pub course_id: String,
    pub schema_version: String,
    pub sha256: String,
    pub loaded_at_utc: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageError {
    pub code: String,
    pub message: String,
}

impl StorageError {
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        let code = code.into();
        Self {
            message: code.clone(),
            code,
        }
    }
}

impl From<io::Error> for StorageError {
    fn from(value: io::Error) -> Self {
        Self {
            code: "EDUOPS_IO_STORAGE_FILESYSTEM".to_string(),
            message: value.to_string(),
        }
    }
}

impl From<BlockDocumentError> for StorageError {
    fn from(value: BlockDocumentError) -> Self {
        Self {
            code: value.code,
            message: value.message,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterializeDocumentRequest {
    pub workspace_root: PathBuf,
    pub document: BlockDocument,
    pub relative_path: String,
    pub adapter_mode: String,
    pub live_external_action: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvisionWorkspaceRequest {
    pub workspace_root: PathBuf,
    pub binding: IdentityBinding,
    pub adapter_mode: String,
    pub live_external_action: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvisionWorkspaceEvidence {
    pub workspace_root: PathBuf,
    pub student_workspace_path: PathBuf,
    pub course_id: String,
    pub student_internal_id: String,
    pub binding_status: IdentityBindingStatus,
    pub manifest_path: PathBuf,
    pub created: bool,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterializedDocumentEvidence {
    pub workspace_root: PathBuf,
    pub source_json_path: PathBuf,
    pub markdown_path: PathBuf,
    pub manifest_path: PathBuf,
    pub source_json_sha256: String,
    pub markdown_projection_sha256: String,
    pub projection_profile: String,
    pub warnings: Vec<String>,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssignmentUpdateEntry {
    pub relative_path: String,
    pub content: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyAssignmentUpdateRequest {
    pub workspace_root: PathBuf,
    pub course_id: String,
    pub student_internal_id: String,
    pub assignment_version_label: String,
    pub entries: Vec<AssignmentUpdateEntry>,
    pub actor: String,
    pub adapter_mode: String,
    pub live_external_action: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryConflictEvidence {
    pub affected_path: String,
    pub scope: String,
    pub base_sha256: Option<String>,
    pub local_sha256: Option<String>,
    pub incoming_sha256: String,
    pub actor: String,
    pub reason: String,
    pub decision: String,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyAssignmentUpdateEvidence {
    pub workspace_root: PathBuf,
    pub course_id: String,
    pub student_internal_id: String,
    pub assignment_version_label: String,
    pub actor: String,
    pub applied_paths: Vec<PathBuf>,
    pub conflicts: Vec<RepositoryConflictEvidence>,
    pub blocked: bool,
    pub audit_event_id: String,
}

#[derive(Debug, Default)]
pub struct LocalStorageAdapter {
    workspace_root: RefCell<Option<PathBuf>>,
}

impl StorageAdapter for LocalStorageAdapter {
    fn adapter_id(&self) -> &'static str {
        "local-storage"
    }

    fn open_workspace(
        &self,
        request: OpenWorkspaceRequest,
    ) -> Result<WorkspaceEvidence, StorageError> {
        if request.live_external_action || request.adapter_mode != "local" {
            return Err(StorageError::new("EDUOPS_GATE_LOCAL_STORAGE_ONLY"));
        }

        let created = !request.workspace_root.exists();
        fs::create_dir_all(request.workspace_root.join("courses"))?;
        let manifest_path = request.workspace_root.join("storage-manifest.txt");
        fs::write(
            &manifest_path,
            format!(
                "schema_version={}\nadapter_mode=local\nlive_external_action=false\n",
                request.schema_version
            ),
        )?;
        *self.workspace_root.borrow_mut() = Some(request.workspace_root.clone());

        Ok(WorkspaceEvidence {
            workspace_root: request.workspace_root,
            created,
            schema_version: request.schema_version,
            manifest_path,
            audit_event_id: "audit_storage_open_workspace".to_string(),
        })
    }

    fn save_course(&self, request: SaveCourseRequest) -> Result<PersistenceEvidence, StorageError> {
        if request.course.schema_version != request.expected_schema_version {
            return Err(StorageError::new("EDUOPS_VALIDATION_COURSE_SCHEMA"));
        }
        let root = self.workspace_root()?;
        let path = root
            .join("courses")
            .join(format!("{}.course", request.course_id));
        let content = serialize_course(&request.course);
        fs::write(&path, content.as_bytes())?;
        Ok(PersistenceEvidence {
            path,
            sha256: sha256_hex(content.as_bytes()),
            bytes_written: content.len() as u64,
            audit_event_id: format!("audit_storage_save_course_{}", request.course_id),
        })
    }

    fn load_course(&self, request: LoadCourseRequest) -> Result<CourseSnapshot, StorageError> {
        let root = self.workspace_root()?;
        let path = root
            .join("courses")
            .join(format!("{}.course", request.course_id));
        let content = fs::read_to_string(path)?;
        let schema_version = read_field(&content, "schema_version")
            .ok_or_else(|| StorageError::new("EDUOPS_VALIDATION_COURSE_SCHEMA"))?;
        if schema_version != request.expected_schema_version {
            return Err(StorageError::new("EDUOPS_VALIDATION_COURSE_SCHEMA"));
        }
        Ok(CourseSnapshot {
            course_id: request.course_id,
            schema_version,
            sha256: sha256_hex(content.as_bytes()),
            loaded_at_utc: "1970-01-01T00:00:00Z".to_string(),
        })
    }
}

impl LocalStorageAdapter {
    fn workspace_root(&self) -> Result<PathBuf, StorageError> {
        self.workspace_root
            .borrow()
            .clone()
            .ok_or_else(|| StorageError::new("EDUOPS_STATE_WORKSPACE_NOT_OPEN"))
    }

    pub fn provision_workspace(
        &self,
        request: ProvisionWorkspaceRequest,
    ) -> Result<ProvisionWorkspaceEvidence, StorageError> {
        if request.live_external_action || request.adapter_mode != "local" {
            return Err(StorageError::new("EDUOPS_GATE_LOCAL_STORAGE_ONLY"));
        }
        if request.binding.status != IdentityBindingStatus::Bound {
            return Err(StorageError::new("EDUOPS_ACCESS_BINDING_NOT_ACCEPTED"));
        }
        validate_path_segment(&request.binding.course_id)?;
        validate_path_segment(&request.binding.student_internal_id)?;

        let student_workspace_path = request
            .workspace_root
            .join("students")
            .join(&request.binding.course_id)
            .join(&request.binding.student_internal_id);
        let created = !student_workspace_path.exists();

        for sub in ["assignment", "workspace", "knowledge"] {
            fs::create_dir_all(student_workspace_path.join(sub))?;
        }
        let manifest_path = student_workspace_path.join(".provision-manifest.json");
        let manifest = render_provision_manifest_json(&request.binding);
        fs::write(&manifest_path, manifest.as_bytes())?;

        Ok(ProvisionWorkspaceEvidence {
            workspace_root: request.workspace_root,
            student_workspace_path,
            course_id: request.binding.course_id.clone(),
            student_internal_id: request.binding.student_internal_id.clone(),
            binding_status: request.binding.status,
            manifest_path,
            created,
            audit_event_id: format!(
                "audit_workspace_provision_{}_{}",
                request.binding.course_id, request.binding.student_internal_id
            ),
        })
    }

    pub fn apply_assignment_update(
        &self,
        request: ApplyAssignmentUpdateRequest,
    ) -> Result<ApplyAssignmentUpdateEvidence, StorageError> {
        if request.live_external_action || request.adapter_mode != "local" {
            return Err(StorageError::new("EDUOPS_GATE_LOCAL_STORAGE_ONLY"));
        }
        if request.entries.is_empty() {
            return Err(StorageError::new(
                "EDUOPS_VALIDATION_ASSIGNMENT_UPDATE_EMPTY",
            ));
        }
        validate_path_segment(&request.course_id)?;
        validate_path_segment(&request.student_internal_id)?;

        let student_root = request
            .workspace_root
            .join("students")
            .join(&request.course_id)
            .join(&request.student_internal_id);

        let mut conflicts: Vec<RepositoryConflictEvidence> = Vec::new();
        let mut planned: Vec<(PathBuf, Vec<u8>)> = Vec::with_capacity(request.entries.len());

        for entry in &request.entries {
            let incoming_sha256 = sha256_hex(&entry.content);
            match classify_assignment_update_entry(&entry.relative_path) {
                EntryClassification::Assignment { segments } => {
                    let mut target = student_root.clone();
                    for segment in &segments {
                        target.push(segment);
                    }
                    planned.push((target, entry.content.clone()));
                }
                EntryClassification::Workspace => {
                    let target = student_root.join(&entry.relative_path);
                    let local_sha256 = read_existing_sha256(&target);
                    conflicts.push(RepositoryConflictEvidence {
                        affected_path: entry.relative_path.clone(),
                        scope: "workspace".to_string(),
                        base_sha256: None,
                        local_sha256,
                        incoming_sha256,
                        actor: request.actor.clone(),
                        reason: "EDUOPS_REPO_CONFLICT_SCOPE_VIOLATION".to_string(),
                        decision: "block".to_string(),
                        audit_event_id: format!(
                            "audit_repo_conflict_{}_{}_{}",
                            request.course_id, request.student_internal_id, "workspace"
                        ),
                    });
                }
                EntryClassification::Knowledge => {
                    let target = student_root.join(&entry.relative_path);
                    let local_sha256 = read_existing_sha256(&target);
                    conflicts.push(RepositoryConflictEvidence {
                        affected_path: entry.relative_path.clone(),
                        scope: "knowledge".to_string(),
                        base_sha256: None,
                        local_sha256,
                        incoming_sha256,
                        actor: request.actor.clone(),
                        reason: "EDUOPS_REPO_CONFLICT_SCOPE_VIOLATION".to_string(),
                        decision: "block".to_string(),
                        audit_event_id: format!(
                            "audit_repo_conflict_{}_{}_{}",
                            request.course_id, request.student_internal_id, "knowledge"
                        ),
                    });
                }
                EntryClassification::Invalid => {
                    conflicts.push(RepositoryConflictEvidence {
                        affected_path: entry.relative_path.clone(),
                        scope: "unknown".to_string(),
                        base_sha256: None,
                        local_sha256: None,
                        incoming_sha256,
                        actor: request.actor.clone(),
                        reason: "EDUOPS_VALIDATION_PATH_SCOPE".to_string(),
                        decision: "block".to_string(),
                        audit_event_id: format!(
                            "audit_repo_conflict_{}_{}_{}",
                            request.course_id, request.student_internal_id, "path_scope"
                        ),
                    });
                }
            }
        }

        if !conflicts.is_empty() {
            return Ok(ApplyAssignmentUpdateEvidence {
                workspace_root: request.workspace_root,
                course_id: request.course_id.clone(),
                student_internal_id: request.student_internal_id.clone(),
                assignment_version_label: request.assignment_version_label.clone(),
                actor: request.actor,
                applied_paths: Vec::new(),
                conflicts,
                blocked: true,
                audit_event_id: format!(
                    "audit_repo_assignment_update_block_{}_{}_{}",
                    request.course_id,
                    request.student_internal_id,
                    request.assignment_version_label
                ),
            });
        }

        let mut applied_paths: Vec<PathBuf> = Vec::with_capacity(planned.len());
        for (target, content) in planned {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&target, &content)?;
            applied_paths.push(target);
        }

        Ok(ApplyAssignmentUpdateEvidence {
            workspace_root: request.workspace_root,
            course_id: request.course_id.clone(),
            student_internal_id: request.student_internal_id.clone(),
            assignment_version_label: request.assignment_version_label.clone(),
            actor: request.actor,
            applied_paths,
            conflicts: Vec::new(),
            blocked: false,
            audit_event_id: format!(
                "audit_repo_assignment_update_apply_{}_{}_{}",
                request.course_id, request.student_internal_id, request.assignment_version_label
            ),
        })
    }

    pub fn materialize_document(
        &self,
        request: MaterializeDocumentRequest,
    ) -> Result<MaterializedDocumentEvidence, StorageError> {
        if request.live_external_action || request.adapter_mode != "local" {
            return Err(StorageError::new("EDUOPS_GATE_LOCAL_STORAGE_ONLY"));
        }
        let relative = validate_relative_document_path(&request.relative_path)?;
        let scope_dir = owner_scope_dir(request.document.owner_scope);
        let projection = project_document(&request.document)?;

        let scope_root = request.workspace_root.join(scope_dir);
        let mut parent_dir = scope_root.clone();
        for segment in &relative.parent_segments {
            parent_dir.push(segment);
        }
        fs::create_dir_all(&parent_dir)?;
        let source_json_path = parent_dir.join(format!("{}.eduops.json", relative.stem));
        let markdown_path = parent_dir.join(format!("{}.md", relative.stem));
        let manifest_path = parent_dir.join(format!("{}.manifest.json", relative.stem));

        fs::write(&source_json_path, projection.canonical_json.as_bytes())?;
        fs::write(&markdown_path, projection.markdown_projection.as_bytes())?;

        let warnings: Vec<String> = Vec::new();
        let manifest = render_manifest_json(
            &request.document,
            &projection.canonical_json_sha256,
            &projection.markdown_projection_sha256,
            &warnings,
        );
        fs::write(&manifest_path, manifest.as_bytes())?;

        Ok(MaterializedDocumentEvidence {
            workspace_root: request.workspace_root,
            source_json_path,
            markdown_path,
            manifest_path,
            source_json_sha256: projection.canonical_json_sha256,
            markdown_projection_sha256: projection.markdown_projection_sha256,
            projection_profile: DOCUMENT_PROJECTION_PROFILE.to_string(),
            warnings,
            audit_event_id: format!(
                "audit_storage_materialize_document_{}",
                request.document.document_id
            ),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessSubjectRole {
    Student,
    Instructor,
    Ta,
    Admin,
}

impl AccessSubjectRole {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Student => "student",
            Self::Instructor => "instructor",
            Self::Ta => "ta",
            Self::Admin => "admin",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessSubject {
    pub actor_id: String,
    pub role: AccessSubjectRole,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccessResource {
    StudentWorkspace {
        course_id: String,
        student_internal_id: String,
    },
    StudentBinding {
        course_id: String,
        student_internal_id: String,
    },
}

impl AccessResource {
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::StudentWorkspace { .. } => "student_workspace",
            Self::StudentBinding { .. } => "student_binding",
        }
    }

    #[must_use]
    pub fn course_id(&self) -> &str {
        match self {
            Self::StudentWorkspace { course_id, .. } | Self::StudentBinding { course_id, .. } => {
                course_id
            }
        }
    }

    #[must_use]
    pub fn student_internal_id(&self) -> &str {
        match self {
            Self::StudentWorkspace {
                student_internal_id,
                ..
            }
            | Self::StudentBinding {
                student_internal_id,
                ..
            } => student_internal_id,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessAction {
    Read,
    Write,
}

impl AccessAction {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessDecision {
    Allow,
    Deny,
}

impl AccessDecision {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Deny => "deny",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessDecisionEvidence {
    pub subject_actor_id: String,
    pub subject_role: AccessSubjectRole,
    pub resource_kind: String,
    pub resource_course_id: String,
    pub resource_student_internal_id: String,
    pub action: AccessAction,
    pub decision: AccessDecision,
    pub denial_reason: Option<String>,
    pub audit_event_id: String,
}

#[must_use]
pub fn decide_access(
    subject: &AccessSubject,
    resource: &AccessResource,
    action: AccessAction,
) -> AccessDecisionEvidence {
    let mut evidence = AccessDecisionEvidence {
        subject_actor_id: subject.actor_id.clone(),
        subject_role: subject.role,
        resource_kind: resource.kind().to_string(),
        resource_course_id: resource.course_id().to_string(),
        resource_student_internal_id: resource.student_internal_id().to_string(),
        action,
        decision: AccessDecision::Deny,
        denial_reason: Some("EDUOPS_ACCESS_DEFAULT_DENY".to_string()),
        audit_event_id: "audit_access_deny_default".to_string(),
    };
    if subject.actor_id.trim().is_empty()
        || resource.course_id().trim().is_empty()
        || resource.student_internal_id().trim().is_empty()
    {
        return evidence;
    }
    match subject.role {
        AccessSubjectRole::Student => {
            if subject.actor_id == resource.student_internal_id() {
                evidence.decision = AccessDecision::Allow;
                evidence.denial_reason = None;
                evidence.audit_event_id = format!(
                    "audit_access_allow_{}_{}_{}",
                    subject.actor_id,
                    resource.kind(),
                    action.as_str()
                );
            } else {
                evidence.denial_reason = Some("EDUOPS_ACCESS_CROSS_STUDENT_ISOLATION".to_string());
                evidence.audit_event_id = format!(
                    "audit_access_deny_{}_{}_{}",
                    subject.actor_id,
                    resource.kind(),
                    action.as_str()
                );
            }
        }
        AccessSubjectRole::Instructor | AccessSubjectRole::Admin => {
            evidence.decision = AccessDecision::Allow;
            evidence.denial_reason = None;
            evidence.audit_event_id = format!(
                "audit_access_allow_{}_{}_{}",
                subject.actor_id,
                resource.kind(),
                action.as_str()
            );
        }
        AccessSubjectRole::Ta => match action {
            AccessAction::Read => {
                evidence.decision = AccessDecision::Allow;
                evidence.denial_reason = None;
                evidence.audit_event_id = format!(
                    "audit_access_allow_{}_{}_{}",
                    subject.actor_id,
                    resource.kind(),
                    action.as_str()
                );
            }
            AccessAction::Write => {
                evidence.denial_reason = Some("EDUOPS_ACCESS_TA_WRITE_UNAUTHORIZED".to_string());
                evidence.audit_event_id = format!(
                    "audit_access_deny_{}_{}_{}",
                    subject.actor_id,
                    resource.kind(),
                    action.as_str()
                );
            }
        },
    }
    evidence
}

struct RelativeDocumentPath {
    parent_segments: Vec<String>,
    stem: String,
}

enum EntryClassification {
    Assignment { segments: Vec<String> },
    Workspace,
    Knowledge,
    Invalid,
}

fn classify_assignment_update_entry(value: &str) -> EntryClassification {
    let path = Path::new(value);
    if path.is_absolute() {
        return EntryClassification::Invalid;
    }
    let mut segments: Vec<String> = Vec::new();
    for component in path.components() {
        match component {
            std::path::Component::Normal(part) => match part.to_str() {
                Some(segment) if !segment.is_empty() && segment != "." => {
                    segments.push(segment.to_string());
                }
                _ => return EntryClassification::Invalid,
            },
            _ => return EntryClassification::Invalid,
        }
    }
    if segments.len() < 2 {
        return EntryClassification::Invalid;
    }
    match segments[0].as_str() {
        "assignment" => EntryClassification::Assignment { segments },
        "workspace" => EntryClassification::Workspace,
        "knowledge" => EntryClassification::Knowledge,
        _ => EntryClassification::Invalid,
    }
}

fn read_existing_sha256(path: &Path) -> Option<String> {
    fs::read(path).ok().map(|bytes| sha256_hex(&bytes))
}

fn validate_relative_document_path(value: &str) -> Result<RelativeDocumentPath, StorageError> {
    let path = Path::new(value);
    if path.is_absolute() {
        return Err(StorageError::new("EDUOPS_VALIDATION_PATH_SCOPE"));
    }
    let mut segments: Vec<String> = Vec::new();
    for component in path.components() {
        match component {
            std::path::Component::Normal(part) => {
                let segment = part
                    .to_str()
                    .ok_or_else(|| StorageError::new("EDUOPS_VALIDATION_PATH_SCOPE"))?;
                if segment.is_empty() {
                    return Err(StorageError::new("EDUOPS_VALIDATION_PATH_SCOPE"));
                }
                segments.push(segment.to_string());
            }
            _ => return Err(StorageError::new("EDUOPS_VALIDATION_PATH_SCOPE")),
        }
    }
    let stem = segments
        .pop()
        .ok_or_else(|| StorageError::new("EDUOPS_VALIDATION_PATH_SCOPE"))?;
    Ok(RelativeDocumentPath {
        parent_segments: segments,
        stem,
    })
}

fn owner_scope_dir(scope: OwnerScope) -> &'static str {
    match scope {
        OwnerScope::Assignment => "assignment",
        OwnerScope::Workspace => "workspace",
        OwnerScope::Knowledge => "knowledge",
        OwnerScope::ReportTemplate => "report_templates",
    }
}

fn render_manifest_json(
    document: &BlockDocument,
    source_sha256: &str,
    markdown_sha256: &str,
    warnings: &[String],
) -> String {
    let warnings_json = if warnings.is_empty() {
        "[]".to_string()
    } else {
        let entries: Vec<String> = warnings.iter().map(|w| quote_json_string(w)).collect();
        format!("[{}]", entries.join(","))
    };
    format!(
        concat!(
            "{{",
            "\"document_id\":{document_id},",
            "\"markdown_projection_sha256\":\"{markdown_sha256}\",",
            "\"owner_scope\":\"{owner_scope}\",",
            "\"projection_profile\":\"{profile}\",",
            "\"schema_version\":\"{schema}\",",
            "\"source_json_sha256\":\"{source_sha256}\",",
            "\"warnings\":{warnings}",
            "}}"
        ),
        document_id = quote_json_string(&document.document_id),
        markdown_sha256 = markdown_sha256,
        owner_scope = document.owner_scope.as_str(),
        profile = DOCUMENT_PROJECTION_PROFILE,
        schema = document.schema_version,
        source_sha256 = source_sha256,
        warnings = warnings_json,
    )
}

fn validate_path_segment(value: &str) -> Result<(), StorageError> {
    if value.is_empty()
        || value.contains('/')
        || value.contains('\\')
        || value.contains("..")
        || value.starts_with('.')
    {
        return Err(StorageError::new("EDUOPS_VALIDATION_PATH_SCOPE"));
    }
    Ok(())
}

fn render_provision_manifest_json(binding: &IdentityBinding) -> String {
    let github_sha = binding
        .github_username_sha256
        .as_deref()
        .map(quote_json_string)
        .unwrap_or_else(|| "null".to_string());
    format!(
        concat!(
            "{{",
            "\"actor\":{actor},",
            "\"audit_event_id\":{audit_event_id},",
            "\"course_id\":{course_id},",
            "\"github_username_sha256\":{github_sha},",
            "\"schema_version\":{schema_version},",
            "\"status\":{status},",
            "\"student_internal_id\":{student_internal_id}",
            "}}"
        ),
        actor = quote_json_string(&binding.actor),
        audit_event_id = quote_json_string(&binding.audit_event_id),
        course_id = quote_json_string(&binding.course_id),
        github_sha = github_sha,
        schema_version = quote_json_string(&binding.schema_version),
        status = quote_json_string(binding.status.as_str()),
        student_internal_id = quote_json_string(&binding.student_internal_id),
    )
}

fn quote_json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn serialize_course(course: &Course) -> String {
    [
        ("course_id", course.course_id.as_str()),
        ("schema_version", course.schema_version.as_str()),
        ("code", course.code.as_str()),
        ("title", course.title.as_str()),
        ("term", course.term.as_str()),
        ("locale", course.locale.as_str()),
        ("timezone", course.timezone.as_str()),
        ("repository_root", course.repository_root.as_str()),
    ]
    .into_iter()
    .map(|(key, value)| format!("{key}={value}\n"))
    .collect()
}

fn read_field(content: &str, field: &str) -> Option<String> {
    content
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{field}=")).map(str::to_string))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = sha256(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    const H0: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let bit_len = (bytes.len() as u64) * 8;
    let mut padded = bytes.to_vec();
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    let mut h = H0;
    for chunk in padded.chunks(64) {
        let mut w = [0_u32; 64];
        for (i, word) in w.iter_mut().take(16).enumerate() {
            let j = i * 4;
            *word = u32::from_be_bytes([chunk[j], chunk[j + 1], chunk[j + 2], chunk[j + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        for (slot, value) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(value);
        }
    }

    let mut out = [0_u8; 32];
    for (chunk, value) in out.chunks_mut(4).zip(h) {
        chunk.copy_from_slice(&value.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::sha256_hex;

    #[test]
    fn sha256_matches_empty_string_vector() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}
