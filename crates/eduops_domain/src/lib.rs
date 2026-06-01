#![forbid(unsafe_code)]

pub mod editor_bridge;
pub mod fake_receipt;
pub mod mock_transport;

pub use fake_receipt::{
    FakeBackendReceipt, FakeBackendReceiptStatus, FakeReceiptCandidateEvidence,
    FakeReceiptDecision, FakeReceiptHoldReason, FakeReceiptSecretLeakage,
    FakeSubmissionReceiptManifest, SUBMISSION_FAKE_RECEIPT_SCHEMA_VERSION,
    evaluate_fake_submission_receipt, scan_fake_submission_receipt_text_fields,
};
pub use mock_transport::{
    MOCK_SUBMISSION_TRANSPORT_MODE, MOCK_SUBMISSION_TRANSPORT_SCHEMA_VERSION,
    MockSubmissionTransportDecision, MockSubmissionTransportEndpoint,
    MockSubmissionTransportEvidence, MockSubmissionTransportResponse,
    MockSubmissionTransportResponseKind, MockSubmissionTransportRetryPolicy,
    MockSubmissionTransportScenario, replay_mock_submission_transport,
};

use std::collections::BTreeSet;

pub const DOMAIN_SCHEMA_VERSION: &str = "eduops.domain/0.1";
pub const COURSE_SCHEMA_VERSION: &str = "eduops.course/0.1";
pub const BLOCK_SCHEMA_VERSION: &str = "eduops-block-schema/0.1";
pub const ROSTER_SCHEMA_VERSION: &str = "eduops.roster/0.1";
pub const ASSIGNMENT_SCHEMA_VERSION: &str = "eduops.assignment/0.1";
pub const SUBMISSION_SCHEMA_VERSION: &str = "eduops.submission/0.1";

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnerScope {
    Assignment,
    Workspace,
    Knowledge,
    ReportTemplate,
}

impl OwnerScope {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Assignment => "assignment",
            Self::Workspace => "workspace",
            Self::Knowledge => "knowledge",
            Self::ReportTemplate => "report_template",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrivacyClass {
    Course,
    StudentPrivate,
    Submission,
    PublicExampleCandidate,
}

impl PrivacyClass {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Course => "course",
            Self::StudentPrivate => "student_private",
            Self::Submission => "submission",
            Self::PublicExampleCandidate => "public_example_candidate",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationState {
    Unchecked,
    Pass,
    Warning,
    Fail,
}

impl ValidationState {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unchecked => "unchecked",
            Self::Pass => "pass",
            Self::Warning => "warning",
            Self::Fail => "fail",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockPayload {
    Heading {
        text: String,
    },
    Paragraph {
        text: String,
    },
    Checklist {
        items: Vec<ChecklistItem>,
    },
    Code {
        language: Option<String>,
        source: String,
    },
    Table {
        headers: Vec<String>,
        alignments: Vec<TableAlignment>,
        rows: Vec<Vec<String>>,
    },
}

impl BlockPayload {
    #[must_use]
    pub fn type_label(&self) -> &'static str {
        match self {
            Self::Heading { .. } => "heading",
            Self::Paragraph { .. } => "paragraph",
            Self::Checklist { .. } => "checklist",
            Self::Code { .. } => "code",
            Self::Table { .. } => "table",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecklistItem {
    pub text: String,
    pub checked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableAlignment {
    Left,
    Center,
    Right,
}

impl TableAlignment {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }

    #[must_use]
    pub fn gfm_marker(self) -> &'static str {
        match self {
            Self::Left => ":---",
            Self::Center => ":---:",
            Self::Right => "---:",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorBlock {
    pub block_id: String,
    pub parent_block_id: Option<String>,
    pub order_key: String,
    pub role: String,
    pub payload: BlockPayload,
    pub privacy_class: PrivacyClass,
    pub validation_state: ValidationState,
}

impl EditorBlock {
    #[must_use]
    pub fn heading(
        block_id: impl Into<String>,
        parent_block_id: Option<String>,
        order_key: impl Into<String>,
        role: impl Into<String>,
        text: impl Into<String>,
        privacy_class: PrivacyClass,
        validation_state: ValidationState,
    ) -> Self {
        Self {
            block_id: block_id.into(),
            parent_block_id,
            order_key: order_key.into(),
            role: role.into(),
            payload: BlockPayload::Heading { text: text.into() },
            privacy_class,
            validation_state,
        }
    }

    #[must_use]
    pub fn paragraph(
        block_id: impl Into<String>,
        parent_block_id: Option<String>,
        order_key: impl Into<String>,
        role: impl Into<String>,
        text: impl Into<String>,
        privacy_class: PrivacyClass,
        validation_state: ValidationState,
    ) -> Self {
        Self {
            block_id: block_id.into(),
            parent_block_id,
            order_key: order_key.into(),
            role: role.into(),
            payload: BlockPayload::Paragraph { text: text.into() },
            privacy_class,
            validation_state,
        }
    }

    #[must_use]
    pub fn checklist(
        block_id: impl Into<String>,
        parent_block_id: Option<String>,
        order_key: impl Into<String>,
        role: impl Into<String>,
        items: Vec<(impl Into<String>, bool)>,
        privacy_class: PrivacyClass,
        validation_state: ValidationState,
    ) -> Self {
        let items = items
            .into_iter()
            .map(|(text, checked)| ChecklistItem {
                text: text.into(),
                checked,
            })
            .collect();
        Self {
            block_id: block_id.into(),
            parent_block_id,
            order_key: order_key.into(),
            role: role.into(),
            payload: BlockPayload::Checklist { items },
            privacy_class,
            validation_state,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockDocumentMetadata {
    pub created_by: String,
    pub updated_at: String,
    pub source_commit_sha: Option<String>,
    pub validation_profile: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockDocument {
    pub schema_version: String,
    pub document_id: String,
    pub assignment_instance_id: Option<String>,
    pub owner_scope: OwnerScope,
    pub blocks: Vec<EditorBlock>,
    pub metadata: BlockDocumentMetadata,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockDocumentProjection {
    pub schema_version: String,
    pub canonical_json: String,
    pub canonical_json_sha256: String,
    pub markdown_projection: String,
    pub markdown_projection_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockDocumentError {
    pub code: String,
    pub message: String,
}

impl BlockDocumentError {
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        let code = code.into();
        Self {
            message: code.clone(),
            code,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditOperationKind {
    InsertBlock {
        block: EditorBlock,
    },
    UpdateBlock {
        block_id: String,
        payload: BlockPayload,
    },
    DeleteBlock {
        block_id: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditOperation {
    pub op_id: String,
    pub document_id: String,
    pub base_revision_id: String,
    pub actor_id: String,
    pub timestamp: String,
    pub path_scope: OwnerScope,
    pub kind: EditOperationKind,
    pub resulting_revision_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentJournalState {
    pub document: BlockDocument,
    pub tombstoned_block_ids: Vec<String>,
    pub current_revision_id: String,
}

pub fn replay_journal(
    initial: BlockDocument,
    operations: &[EditOperation],
) -> Result<DocumentJournalState, BlockDocumentError> {
    if initial.schema_version != BLOCK_SCHEMA_VERSION {
        return Err(BlockDocumentError::new(
            "EDUOPS_DOMAIN_BLOCK_SCHEMA_VERSION",
        ));
    }

    let mut document = initial;
    let mut tombstoned: Vec<String> = Vec::new();
    let mut current_revision = "rev_000".to_string();

    for op in operations {
        if op.document_id != document.document_id {
            return Err(BlockDocumentError::new(
                "EDUOPS_DOMAIN_JOURNAL_DOCUMENT_MISMATCH",
            ));
        }
        if op.base_revision_id != current_revision {
            return Err(BlockDocumentError::new(
                "EDUOPS_DOMAIN_JOURNAL_REVISION_CHAIN",
            ));
        }
        match &op.kind {
            EditOperationKind::InsertBlock { block } => {
                if document.blocks.iter().any(|b| b.block_id == block.block_id) {
                    return Err(BlockDocumentError::new(
                        "EDUOPS_DOMAIN_JOURNAL_DUPLICATE_INSERT",
                    ));
                }
                if tombstoned.iter().any(|id| id == &block.block_id) {
                    return Err(BlockDocumentError::new(
                        "EDUOPS_DOMAIN_JOURNAL_DUPLICATE_INSERT",
                    ));
                }
                document.blocks.push(block.clone());
            }
            EditOperationKind::UpdateBlock { block_id, payload } => {
                if tombstoned.iter().any(|id| id == block_id) {
                    return Err(BlockDocumentError::new(
                        "EDUOPS_DOMAIN_JOURNAL_TOMBSTONED_BLOCK",
                    ));
                }
                let target = document
                    .blocks
                    .iter_mut()
                    .find(|b| &b.block_id == block_id)
                    .ok_or_else(|| {
                        BlockDocumentError::new("EDUOPS_DOMAIN_JOURNAL_UNKNOWN_BLOCK")
                    })?;
                target.payload = payload.clone();
            }
            EditOperationKind::DeleteBlock { block_id } => {
                let position = document
                    .blocks
                    .iter()
                    .position(|b| &b.block_id == block_id)
                    .ok_or_else(|| {
                        BlockDocumentError::new("EDUOPS_DOMAIN_JOURNAL_UNKNOWN_BLOCK")
                    })?;
                document.blocks.remove(position);
                if !tombstoned.iter().any(|id| id == block_id) {
                    tombstoned.push(block_id.clone());
                }
            }
        }
        current_revision = op.resulting_revision_id.clone();
    }

    Ok(DocumentJournalState {
        document,
        tombstoned_block_ids: tombstoned,
        current_revision_id: current_revision,
    })
}

pub fn project_document(
    document: &BlockDocument,
) -> Result<BlockDocumentProjection, BlockDocumentError> {
    if document.schema_version != BLOCK_SCHEMA_VERSION {
        return Err(BlockDocumentError::new(
            "EDUOPS_DOMAIN_BLOCK_SCHEMA_VERSION",
        ));
    }

    let mut seen = BTreeSet::new();
    for block in &document.blocks {
        if !seen.insert(block.block_id.as_str()) {
            return Err(BlockDocumentError::new("EDUOPS_DOMAIN_BLOCK_ID_DUPLICATE"));
        }
        if let BlockPayload::Table {
            headers,
            alignments,
            rows,
        } = &block.payload
        {
            if alignments.len() != headers.len() {
                return Err(BlockDocumentError::new(
                    "EDUOPS_DOMAIN_TABLE_COLUMN_MISMATCH",
                ));
            }
            for row in rows {
                if row.len() != headers.len() {
                    return Err(BlockDocumentError::new(
                        "EDUOPS_DOMAIN_TABLE_COLUMN_MISMATCH",
                    ));
                }
            }
        }
    }

    let mut ordered_blocks = document.blocks.clone();
    ordered_blocks.sort_by(|left, right| {
        left.order_key
            .cmp(&right.order_key)
            .then_with(|| left.block_id.cmp(&right.block_id))
    });

    let canonical_json = canonical_document_json(document, &ordered_blocks);
    let canonical_json_sha256 = sha256_hex(canonical_json.as_bytes());
    let markdown_projection = render_markdown_projection(&ordered_blocks);
    let markdown_projection_sha256 = sha256_hex(markdown_projection.as_bytes());

    Ok(BlockDocumentProjection {
        schema_version: BLOCK_SCHEMA_VERSION.to_string(),
        canonical_json,
        canonical_json_sha256,
        markdown_projection,
        markdown_projection_sha256,
    })
}

fn canonical_document_json(document: &BlockDocument, blocks: &[EditorBlock]) -> String {
    let mut out = String::new();
    out.push('{');
    out.push_str("\"assignment_instance_id\":");
    out.push_str(&optional_string_field(
        document.assignment_instance_id.as_deref(),
    ));
    out.push_str(",\"blocks\":[");
    for (idx, block) in blocks.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(&canonical_block_json(block));
    }
    out.push_str("],\"document_id\":");
    out.push_str(&quote(&document.document_id));
    out.push_str(",\"metadata\":");
    out.push_str(&canonical_metadata_json(&document.metadata));
    out.push_str(",\"owner_scope\":");
    out.push_str(&quote(document.owner_scope.as_str()));
    out.push_str(",\"schema_version\":");
    out.push_str(&quote(&document.schema_version));
    out.push('}');
    out
}

fn canonical_block_json(block: &EditorBlock) -> String {
    let mut out = String::new();
    out.push('{');
    out.push_str("\"block_id\":");
    out.push_str(&quote(&block.block_id));
    out.push_str(",\"order_key\":");
    out.push_str(&quote(&block.order_key));
    out.push_str(",\"parent_block_id\":");
    out.push_str(&optional_string_field(block.parent_block_id.as_deref()));
    out.push_str(",\"payload\":");
    out.push_str(&canonical_payload_json(&block.payload));
    out.push_str(",\"privacy_class\":");
    out.push_str(&quote(block.privacy_class.as_str()));
    out.push_str(",\"role\":");
    out.push_str(&quote(&block.role));
    out.push_str(",\"type\":");
    out.push_str(&quote(block.payload.type_label()));
    out.push_str(",\"validation_state\":");
    out.push_str(&quote(block.validation_state.as_str()));
    out.push('}');
    out
}

fn canonical_payload_json(payload: &BlockPayload) -> String {
    match payload {
        BlockPayload::Heading { text } | BlockPayload::Paragraph { text } => {
            format!("{{\"text\":{}}}", quote(text))
        }
        BlockPayload::Checklist { items } => {
            let mut out = String::from("{\"items\":[");
            for (idx, item) in items.iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                out.push_str(&format!(
                    "{{\"checked\":{},\"text\":{}}}",
                    if item.checked { "true" } else { "false" },
                    quote(&item.text)
                ));
            }
            out.push_str("]}");
            out
        }
        BlockPayload::Code { language, source } => {
            format!(
                "{{\"language\":{},\"source\":{}}}",
                optional_string_field(language.as_deref()),
                quote(source)
            )
        }
        BlockPayload::Table {
            headers,
            alignments,
            rows,
        } => {
            let headers_json = headers
                .iter()
                .map(|h| quote(h))
                .collect::<Vec<_>>()
                .join(",");
            let alignments_json = alignments
                .iter()
                .map(|a| quote(a.as_str()))
                .collect::<Vec<_>>()
                .join(",");
            let rows_json = rows
                .iter()
                .map(|row| {
                    format!(
                        "[{}]",
                        row.iter().map(|c| quote(c)).collect::<Vec<_>>().join(",")
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "{{\"alignments\":[{}],\"headers\":[{}],\"rows\":[{}]}}",
                alignments_json, headers_json, rows_json
            )
        }
    }
}

fn canonical_metadata_json(metadata: &BlockDocumentMetadata) -> String {
    let mut out = String::new();
    out.push('{');
    out.push_str("\"created_by\":");
    out.push_str(&quote(&metadata.created_by));
    out.push_str(",\"source_commit_sha\":");
    out.push_str(&optional_string_field(
        metadata.source_commit_sha.as_deref(),
    ));
    out.push_str(",\"updated_at\":");
    out.push_str(&quote(&metadata.updated_at));
    out.push_str(",\"validation_profile\":");
    out.push_str(&quote(&metadata.validation_profile));
    out.push('}');
    out
}

fn optional_string_field(value: Option<&str>) -> String {
    match value {
        Some(s) => quote(s),
        None => "null".to_string(),
    }
}

fn quote(value: &str) -> String {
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

fn render_markdown_projection(blocks: &[EditorBlock]) -> String {
    let mut sections: Vec<String> = Vec::new();
    for block in blocks {
        match &block.payload {
            BlockPayload::Heading { text } => sections.push(format!("# {text}\n")),
            BlockPayload::Paragraph { text } => sections.push(format!("{text}\n")),
            BlockPayload::Checklist { items } => {
                let mut chunk = String::new();
                for item in items {
                    let marker = if item.checked { "x" } else { " " };
                    chunk.push_str(&format!("- [{marker}] {}\n", item.text));
                }
                sections.push(chunk);
            }
            BlockPayload::Code { language, source } => {
                let lang = language.as_deref().unwrap_or("");
                sections.push(format!("```{lang}\n{source}\n```\n"));
            }
            BlockPayload::Table {
                headers,
                alignments,
                rows,
            } => {
                let mut chunk = String::new();
                chunk.push_str(&format!("| {} |\n", headers.join(" | ")));
                let marker_row = alignments
                    .iter()
                    .map(|a| a.gfm_marker().to_string())
                    .collect::<Vec<_>>()
                    .join(" | ");
                chunk.push_str(&format!("| {marker_row} |\n"));
                for row in rows {
                    chunk.push_str(&format!("| {} |\n", row.join(" | ")));
                }
                sections.push(chunk);
            }
        }
    }
    sections.join("\n")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RosterRecordStatus {
    Imported,
    Invited,
    Bound,
    Rejected,
}

impl RosterRecordStatus {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Imported => "imported",
            Self::Invited => "invited",
            Self::Bound => "bound",
            Self::Rejected => "rejected",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RosterRecordInput {
    pub course_id: String,
    pub section_id: String,
    pub student_internal_id: String,
    pub student_display_name: String,
    pub email: Option<String>,
    pub github_username_claimed: Option<String>,
    pub status: RosterRecordStatus,
    pub privacy_flags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RosterRecord {
    pub schema_version: String,
    pub course_id: String,
    pub section_id: String,
    pub student_internal_id: String,
    pub student_display_name: String,
    pub email: Option<String>,
    pub github_username_claimed: Option<String>,
    pub status: RosterRecordStatus,
    pub privacy_flags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RosterRecordRejection {
    pub student_internal_id: String,
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RosterImportRequest {
    pub course_id: String,
    pub source_path: String,
    pub file_content: Vec<u8>,
    pub records: Vec<RosterRecordInput>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RosterImportEvidence {
    pub schema_version: String,
    pub course_id: String,
    pub source_path: String,
    pub file_content_sha256: String,
    pub accepted: Vec<RosterRecord>,
    pub rejected: Vec<RosterRecordRejection>,
    pub accepted_count: u32,
    pub rejected_count: u32,
    pub canonical_evidence_json: String,
    pub canonical_evidence_sha256: String,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedactedRosterRecord {
    pub canonical_json: String,
}

pub fn import_roster_records(
    request: &RosterImportRequest,
) -> Result<RosterImportEvidence, BlockDocumentError> {
    let mut accepted: Vec<RosterRecord> = Vec::new();
    let mut rejected: Vec<RosterRecordRejection> = Vec::new();
    let mut seen_internal: BTreeSet<String> = BTreeSet::new();
    let mut seen_github: BTreeSet<String> = BTreeSet::new();

    for input in &request.records {
        if input.course_id.trim().is_empty()
            || input.section_id.trim().is_empty()
            || input.student_internal_id.trim().is_empty()
            || input.student_display_name.trim().is_empty()
        {
            rejected.push(RosterRecordRejection {
                student_internal_id: input.student_internal_id.clone(),
                code: "EDUOPS_ROSTER_MISSING_REQUIRED_FIELD".to_string(),
                message: "course_id, section_id, student_internal_id, and student_display_name are required".to_string(),
            });
            continue;
        }
        if input.course_id != request.course_id {
            rejected.push(RosterRecordRejection {
                student_internal_id: input.student_internal_id.clone(),
                code: "EDUOPS_ROSTER_COURSE_ID_MISMATCH".to_string(),
                message: "record course_id does not match request course_id".to_string(),
            });
            continue;
        }
        if pii_denylist_hit(&input.student_display_name) {
            rejected.push(RosterRecordRejection {
                student_internal_id: input.student_internal_id.clone(),
                code: "EDUOPS_ROSTER_PII_DENYLIST_HIT".to_string(),
                message: "student_display_name contains denylisted PII pattern".to_string(),
            });
            continue;
        }
        if !seen_internal.insert(input.student_internal_id.clone()) {
            rejected.push(RosterRecordRejection {
                student_internal_id: input.student_internal_id.clone(),
                code: "EDUOPS_ROSTER_DUPLICATE_INTERNAL_ID".to_string(),
                message: "student_internal_id appears more than once".to_string(),
            });
            continue;
        }
        if let Some(username) = input.github_username_claimed.as_ref() {
            if !seen_github.insert(username.clone()) {
                rejected.push(RosterRecordRejection {
                    student_internal_id: input.student_internal_id.clone(),
                    code: "EDUOPS_ROSTER_DUPLICATE_GITHUB_USERNAME".to_string(),
                    message: "github_username_claimed appears more than once".to_string(),
                });
                continue;
            }
        }
        accepted.push(RosterRecord {
            schema_version: ROSTER_SCHEMA_VERSION.to_string(),
            course_id: input.course_id.clone(),
            section_id: input.section_id.clone(),
            student_internal_id: input.student_internal_id.clone(),
            student_display_name: normalize_nfc(&input.student_display_name),
            email: input.email.clone(),
            github_username_claimed: input.github_username_claimed.clone(),
            status: input.status,
            privacy_flags: {
                let mut flags = input.privacy_flags.clone();
                flags.sort();
                flags
            },
        });
    }

    accepted.sort_by(|a, b| a.student_internal_id.cmp(&b.student_internal_id));
    rejected.sort_by(|a, b| {
        a.student_internal_id
            .cmp(&b.student_internal_id)
            .then_with(|| a.code.cmp(&b.code))
    });

    let file_content_sha256 = sha256_hex(&request.file_content);
    let canonical_evidence_json = canonical_roster_evidence_json(
        &request.course_id,
        &request.source_path,
        &file_content_sha256,
        &accepted,
        &rejected,
    );
    let canonical_evidence_sha256 = sha256_hex(canonical_evidence_json.as_bytes());

    Ok(RosterImportEvidence {
        schema_version: ROSTER_SCHEMA_VERSION.to_string(),
        course_id: request.course_id.clone(),
        source_path: request.source_path.clone(),
        file_content_sha256,
        accepted_count: accepted.len() as u32,
        rejected_count: rejected.len() as u32,
        accepted,
        rejected,
        canonical_evidence_json,
        canonical_evidence_sha256,
        audit_event_id: format!("audit_roster_import_{}", request.course_id),
    })
}

pub fn redact_roster_record(record: &RosterRecord) -> RedactedRosterRecord {
    let email_sha = record
        .email
        .as_deref()
        .map(|value| sha256_hex(value.as_bytes()));
    let github_sha = record
        .github_username_claimed
        .as_deref()
        .map(|value| sha256_hex(value.as_bytes()));
    let mut out = String::new();
    out.push('{');
    out.push_str("\"course_id\":");
    out.push_str(&quote(&record.course_id));
    out.push_str(",\"email_sha256\":");
    out.push_str(&optional_string_field(email_sha.as_deref()));
    out.push_str(",\"github_username_sha256\":");
    out.push_str(&optional_string_field(github_sha.as_deref()));
    out.push_str(",\"privacy_flags\":[");
    for (idx, flag) in record.privacy_flags.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(&quote(flag));
    }
    out.push_str("],\"schema_version\":");
    out.push_str(&quote(&record.schema_version));
    out.push_str(",\"section_id\":");
    out.push_str(&quote(&record.section_id));
    out.push_str(",\"status\":");
    out.push_str(&quote(record.status.as_str()));
    out.push_str(",\"student_display_name\":");
    out.push_str(&quote(&record.student_display_name));
    out.push_str(",\"student_internal_id\":");
    out.push_str(&quote(&record.student_internal_id));
    out.push('}');
    RedactedRosterRecord {
        canonical_json: out,
    }
}

fn canonical_roster_evidence_json(
    course_id: &str,
    source_path: &str,
    file_content_sha256: &str,
    accepted: &[RosterRecord],
    rejected: &[RosterRecordRejection],
) -> String {
    let mut out = String::new();
    out.push('{');
    out.push_str("\"accepted\":[");
    for (idx, record) in accepted.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(&redact_roster_record(record).canonical_json);
    }
    out.push_str("],\"accepted_count\":");
    out.push_str(&accepted.len().to_string());
    out.push_str(",\"course_id\":");
    out.push_str(&quote(course_id));
    out.push_str(",\"file_content_sha256\":");
    out.push_str(&quote(file_content_sha256));
    out.push_str(",\"rejected\":[");
    for (idx, rejection) in rejected.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('{');
        out.push_str("\"code\":");
        out.push_str(&quote(&rejection.code));
        out.push_str(",\"message\":");
        out.push_str(&quote(&rejection.message));
        out.push_str(",\"student_internal_id\":");
        out.push_str(&quote(&rejection.student_internal_id));
        out.push('}');
    }
    out.push_str("],\"rejected_count\":");
    out.push_str(&rejected.len().to_string());
    out.push_str(",\"schema_version\":");
    out.push_str(&quote(ROSTER_SCHEMA_VERSION));
    out.push_str(",\"source_path\":");
    out.push_str(&quote(source_path));
    out.push('}');
    out
}

pub const PROFESSOR_CSV_INTAKE_SCHEMA_VERSION: &str = "eduops.professor-csv-intake/0.1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfessorCsvIntakeRow {
    pub course_id: String,
    pub section_id: String,
    pub student_internal_id: String,
    pub student_display_name: String,
    pub email: Option<String>,
    pub github_repository_url: String,
    pub status: RosterRecordStatus,
    pub privacy_flags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfessorCsvIntakeRequest {
    pub intake_id: String,
    pub course_id: String,
    pub source_csv_bytes: Vec<u8>,
    pub rows: Vec<ProfessorCsvIntakeRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfessorCsvIntakeRedactedRow {
    pub student_internal_id_sha256: String,
    pub source_repo_url_hash: String,
    pub canonical_json: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfessorCsvIntakeRejection {
    pub student_internal_id_sha256: String,
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfessorCsvIntakeEvidence {
    pub schema_version: String,
    pub intake_id: String,
    pub course_id: String,
    pub source_csv_sha256: String,
    pub accepted_count: u32,
    pub rejected_count: u32,
    pub duplicate_source_repo_url_hash_count: u32,
    pub redacted_rows: Vec<ProfessorCsvIntakeRedactedRow>,
    pub rejected_rows: Vec<ProfessorCsvIntakeRejection>,
    pub canonical_json: String,
    pub evidence_sha256: String,
    pub audit_event_ids: Vec<String>,
    pub external_call_made: bool,
    pub external_side_effect_made: bool,
    pub github_mutation_made: bool,
    pub live_external_action: bool,
    pub clone_readonly_executed: bool,
    pub no_raw_secret_observed: bool,
    pub no_raw_repository_url_persisted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfessorCsvSecretLeakage {
    PatPrefix { field: String },
    UrlCredentialForm { field: String },
    DenylistEntry { field: String },
}

pub(crate) fn cell_contains_pat_prefix(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.contains("ghp_") || lower.contains("github_pat_")
}

pub(crate) fn cell_contains_url_credential_form(value: &str) -> bool {
    let bytes = value.as_bytes();
    let mut i = 0;
    while i + 3 < bytes.len() {
        if &bytes[i..i + 3] == b"://" {
            let mut j = i + 3;
            let mut saw_colon = false;
            while j < bytes.len() {
                let c = bytes[j];
                if c == b'/' || c == b' ' || c == b'\t' || c == b'\n' || c == b'\r' {
                    break;
                }
                if c == b':' {
                    saw_colon = true;
                }
                if c == b'@' && saw_colon {
                    return true;
                }
                j += 1;
            }
        }
        i += 1;
    }
    false
}

fn cell_contains_denylist(value: &str, denylist: &[&str]) -> bool {
    let lower = value.to_ascii_lowercase();
    denylist
        .iter()
        .any(|entry| !entry.is_empty() && lower.contains(&entry.to_ascii_lowercase()))
}

fn row_text_fields_for_scan(row: &ProfessorCsvIntakeRow) -> Vec<(&'static str, String)> {
    let mut out: Vec<(&'static str, String)> = Vec::new();
    out.push(("course_id", row.course_id.clone()));
    out.push(("section_id", row.section_id.clone()));
    out.push(("student_internal_id", row.student_internal_id.clone()));
    out.push(("student_display_name", row.student_display_name.clone()));
    if let Some(email) = row.email.as_deref() {
        out.push(("email", email.to_string()));
    }
    out.push(("github_repository_url", row.github_repository_url.clone()));
    for flag in &row.privacy_flags {
        out.push(("privacy_flags", flag.clone()));
    }
    out
}

fn scan_row_for_raw_secrets(row: &ProfessorCsvIntakeRow) -> Option<&'static str> {
    for (field, value) in row_text_fields_for_scan(row) {
        if field == "github_repository_url" {
            continue;
        }
        if cell_contains_pat_prefix(&value) || cell_contains_url_credential_form(&value) {
            return Some(field);
        }
    }
    None
}

pub fn scan_professor_csv_evidence_for_raw_secrets(
    evidence: &ProfessorCsvIntakeEvidence,
    denylist: &[&str],
) -> Result<(), ProfessorCsvSecretLeakage> {
    let mut texts: Vec<(&'static str, String)> = vec![
        ("intake_id", evidence.intake_id.clone()),
        ("course_id", evidence.course_id.clone()),
        ("source_csv_sha256", evidence.source_csv_sha256.clone()),
        ("canonical_json", evidence.canonical_json.clone()),
        ("evidence_sha256", evidence.evidence_sha256.clone()),
        ("schema_version", evidence.schema_version.clone()),
    ];
    for audit in &evidence.audit_event_ids {
        texts.push(("audit_event_ids", audit.clone()));
    }
    for row in &evidence.redacted_rows {
        texts.push(("redacted_row_canonical_json", row.canonical_json.clone()));
        texts.push((
            "redacted_row_source_repo_url_hash",
            row.source_repo_url_hash.clone(),
        ));
        texts.push((
            "redacted_row_student_internal_id_sha256",
            row.student_internal_id_sha256.clone(),
        ));
    }
    for rejection in &evidence.rejected_rows {
        texts.push(("rejected_row_code", rejection.code.clone()));
        texts.push(("rejected_row_message", rejection.message.clone()));
        texts.push((
            "rejected_row_student_internal_id_sha256",
            rejection.student_internal_id_sha256.clone(),
        ));
    }
    for (field, value) in texts {
        if cell_contains_pat_prefix(&value) {
            return Err(ProfessorCsvSecretLeakage::PatPrefix {
                field: field.to_string(),
            });
        }
        if cell_contains_url_credential_form(&value) {
            return Err(ProfessorCsvSecretLeakage::UrlCredentialForm {
                field: field.to_string(),
            });
        }
        if cell_contains_denylist(&value, denylist) {
            return Err(ProfessorCsvSecretLeakage::DenylistEntry {
                field: field.to_string(),
            });
        }
    }
    Ok(())
}

fn fnv1a64_source_repo_url_hash(url: &str) -> String {
    let normalized = url.to_ascii_lowercase();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in normalized.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100_0000_01b3);
    }
    format!("fnv1a64:{hash:016x}")
}

fn validate_github_repository_url(url: &str) -> Result<(), &'static str> {
    if let Some((scheme, rest)) = url.split_once("://") {
        if scheme != "https" {
            return Err("PROF_CSV_URL_FORM_REJECTED");
        }
        let authority = rest.split('/').next().unwrap_or("");
        if authority.contains('@') {
            return Err("PROF_CSV_URL_CREDENTIAL_REJECTED");
        }
        let path = rest
            .strip_prefix("github.com/")
            .ok_or("PROF_CSV_URL_FORM_REJECTED")?;
        let trimmed = path.strip_suffix(".git").unwrap_or(path);
        let parts: Vec<&str> = trimmed.split('/').collect();
        if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
            return Err("PROF_CSV_URL_FORM_REJECTED");
        }
        return Ok(());
    }
    if let Some(rest) = url.strip_prefix("git@github.com:") {
        let trimmed = rest.strip_suffix(".git").unwrap_or(rest);
        let parts: Vec<&str> = trimmed.split('/').collect();
        if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
            return Err("PROF_CSV_URL_FORM_REJECTED");
        }
        return Ok(());
    }
    Err("PROF_CSV_URL_FORM_REJECTED")
}

pub fn intake_professor_csv(
    request: &ProfessorCsvIntakeRequest,
) -> Result<ProfessorCsvIntakeEvidence, BlockDocumentError> {
    let mut accepted_rows: Vec<ProfessorCsvIntakeRedactedRow> = Vec::new();
    let mut rejected_rows: Vec<ProfessorCsvIntakeRejection> = Vec::new();
    let mut seen_internal: BTreeSet<String> = BTreeSet::new();
    let mut seen_url_hash: BTreeSet<String> = BTreeSet::new();
    let mut duplicate_url_count: u32 = 0;

    for row in &request.rows {
        let student_internal_id_sha256 = sha256_hex(row.student_internal_id.as_bytes());

        if let Some(field) = scan_row_for_raw_secrets(row) {
            rejected_rows.push(ProfessorCsvIntakeRejection {
                student_internal_id_sha256: student_internal_id_sha256.clone(),
                code: "PROF_CSV_RAW_SECRET_REJECTED".to_string(),
                message: format!(
                    "raw credential or URL credential form detected in field (redacted): {field}"
                ),
            });
            continue;
        }

        if row.course_id.trim().is_empty()
            || row.section_id.trim().is_empty()
            || row.student_internal_id.trim().is_empty()
            || row.student_display_name.trim().is_empty()
            || row.github_repository_url.trim().is_empty()
        {
            rejected_rows.push(ProfessorCsvIntakeRejection {
                student_internal_id_sha256: student_internal_id_sha256.clone(),
                code: "PROF_CSV_REQUIRED_FIELD_EMPTY".to_string(),
                message: "course_id, section_id, student_internal_id, student_display_name, and github_repository_url are required".to_string(),
            });
            continue;
        }
        if row.course_id != request.course_id {
            rejected_rows.push(ProfessorCsvIntakeRejection {
                student_internal_id_sha256: student_internal_id_sha256.clone(),
                code: "PROF_CSV_COURSE_ID_MISMATCH".to_string(),
                message: "row course_id does not match request course_id".to_string(),
            });
            continue;
        }
        if let Err(code) = validate_github_repository_url(&row.github_repository_url) {
            rejected_rows.push(ProfessorCsvIntakeRejection {
                student_internal_id_sha256: student_internal_id_sha256.clone(),
                code: code.to_string(),
                message: "github_repository_url failed validation (redacted)".to_string(),
            });
            continue;
        }
        if !seen_internal.insert(row.student_internal_id.clone()) {
            rejected_rows.push(ProfessorCsvIntakeRejection {
                student_internal_id_sha256: student_internal_id_sha256.clone(),
                code: "PROF_CSV_DUPLICATE_STUDENT_INTERNAL_ID".to_string(),
                message: "student_internal_id appears more than once".to_string(),
            });
            continue;
        }

        let source_repo_url_hash = fnv1a64_source_repo_url_hash(&row.github_repository_url);
        if !seen_url_hash.insert(source_repo_url_hash.clone()) {
            duplicate_url_count = duplicate_url_count.saturating_add(1);
        }

        let email_sha = row.email.as_deref().map(|v| sha256_hex(v.as_bytes()));
        let mut sorted_flags = row.privacy_flags.clone();
        sorted_flags.sort();

        let mut row_json = String::new();
        row_json.push('{');
        row_json.push_str("\"course_id\":");
        row_json.push_str(&quote(&row.course_id));
        row_json.push_str(",\"email_sha256\":");
        row_json.push_str(&optional_string_field(email_sha.as_deref()));
        row_json.push_str(",\"privacy_flags\":[");
        for (idx, flag) in sorted_flags.iter().enumerate() {
            if idx > 0 {
                row_json.push(',');
            }
            row_json.push_str(&quote(flag));
        }
        row_json.push_str("],\"section_id\":");
        row_json.push_str(&quote(&row.section_id));
        row_json.push_str(",\"source_repo_url_hash\":");
        row_json.push_str(&quote(&source_repo_url_hash));
        row_json.push_str(",\"status\":");
        row_json.push_str(&quote(row.status.as_str()));
        row_json.push_str(",\"student_display_name_sha256\":");
        row_json.push_str(&quote(&sha256_hex(
            normalize_nfc(&row.student_display_name).as_bytes(),
        )));
        row_json.push_str(",\"student_internal_id_sha256\":");
        row_json.push_str(&quote(&student_internal_id_sha256));
        row_json.push('}');

        accepted_rows.push(ProfessorCsvIntakeRedactedRow {
            student_internal_id_sha256,
            source_repo_url_hash,
            canonical_json: row_json,
        });
    }

    accepted_rows.sort_by(|a, b| {
        a.student_internal_id_sha256
            .cmp(&b.student_internal_id_sha256)
    });
    rejected_rows.sort_by(|a, b| {
        a.student_internal_id_sha256
            .cmp(&b.student_internal_id_sha256)
            .then_with(|| a.code.cmp(&b.code))
    });

    let accepted_count = accepted_rows.len() as u32;
    let rejected_count = rejected_rows.len() as u32;
    let source_csv_sha256 = sha256_hex(&request.source_csv_bytes);

    let mut audit_event_ids: Vec<String> =
        vec![format!("audit_prof_csv_intake_{}", request.intake_id)];
    for (idx, row) in accepted_rows.iter().enumerate() {
        audit_event_ids.push(format!(
            "audit_prof_csv_row_{}_{}_{}",
            request.intake_id, idx, row.student_internal_id_sha256
        ));
    }
    audit_event_ids.sort();

    let mut canonical_json = String::new();
    canonical_json.push('{');
    canonical_json.push_str("\"accepted_count\":");
    canonical_json.push_str(&accepted_count.to_string());
    canonical_json.push_str(",\"audit_event_ids\":[");
    for (idx, audit) in audit_event_ids.iter().enumerate() {
        if idx > 0 {
            canonical_json.push(',');
        }
        canonical_json.push_str(&quote(audit));
    }
    canonical_json.push_str("],\"course_id\":");
    canonical_json.push_str(&quote(&request.course_id));
    canonical_json.push_str(",\"duplicate_source_repo_url_hash_count\":");
    canonical_json.push_str(&duplicate_url_count.to_string());
    canonical_json.push_str(",\"external_call_made\":false");
    canonical_json.push_str(",\"external_side_effect_made\":false");
    canonical_json.push_str(",\"github_mutation_made\":false");
    canonical_json.push_str(",\"intake_id\":");
    canonical_json.push_str(&quote(&request.intake_id));
    canonical_json.push_str(",\"live_external_action\":false");
    canonical_json.push_str(",\"clone_readonly_executed\":false");
    canonical_json.push_str(",\"no_raw_repository_url_persisted\":true");
    canonical_json.push_str(",\"no_raw_secret_observed\":true");
    canonical_json.push_str(",\"redacted_rows\":[");
    for (idx, row) in accepted_rows.iter().enumerate() {
        if idx > 0 {
            canonical_json.push(',');
        }
        canonical_json.push_str(&row.canonical_json);
    }
    canonical_json.push_str("],\"rejected_count\":");
    canonical_json.push_str(&rejected_count.to_string());
    canonical_json.push_str(",\"rejected_rows\":[");
    for (idx, rejection) in rejected_rows.iter().enumerate() {
        if idx > 0 {
            canonical_json.push(',');
        }
        canonical_json.push('{');
        canonical_json.push_str("\"code\":");
        canonical_json.push_str(&quote(&rejection.code));
        canonical_json.push_str(",\"message\":");
        canonical_json.push_str(&quote(&rejection.message));
        canonical_json.push_str(",\"student_internal_id_sha256\":");
        canonical_json.push_str(&quote(&rejection.student_internal_id_sha256));
        canonical_json.push('}');
    }
    canonical_json.push_str("],\"schema_version\":");
    canonical_json.push_str(&quote(PROFESSOR_CSV_INTAKE_SCHEMA_VERSION));
    canonical_json.push_str(",\"source_csv_sha256\":");
    canonical_json.push_str(&quote(&source_csv_sha256));
    canonical_json.push('}');

    let evidence_sha256 = sha256_hex(canonical_json.as_bytes());

    Ok(ProfessorCsvIntakeEvidence {
        schema_version: PROFESSOR_CSV_INTAKE_SCHEMA_VERSION.to_string(),
        intake_id: request.intake_id.clone(),
        course_id: request.course_id.clone(),
        source_csv_sha256,
        accepted_count,
        rejected_count,
        duplicate_source_repo_url_hash_count: duplicate_url_count,
        redacted_rows: accepted_rows,
        rejected_rows,
        canonical_json,
        evidence_sha256,
        audit_event_ids,
        external_call_made: false,
        external_side_effect_made: false,
        github_mutation_made: false,
        live_external_action: false,
        clone_readonly_executed: false,
        no_raw_secret_observed: true,
        no_raw_repository_url_persisted: true,
    })
}

fn byte_stream_contains_pat_prefix(bytes: &[u8]) -> bool {
    fn lower(b: u8) -> u8 {
        if b.is_ascii_uppercase() { b + 32 } else { b }
    }
    if bytes
        .windows(4)
        .any(|w| [lower(w[0]), lower(w[1]), lower(w[2]), lower(w[3])] == *b"ghp_")
    {
        return true;
    }
    if bytes.windows(11).any(|w| {
        let mut buf = [0u8; 11];
        for (idx, byte) in w.iter().enumerate() {
            buf[idx] = lower(*byte);
        }
        buf == *b"github_pat_"
    }) {
        return true;
    }
    false
}

fn byte_stream_contains_url_credential_form(bytes: &[u8]) -> bool {
    let mut i = 0;
    while i + 3 <= bytes.len() {
        if &bytes[i..i + 3] == b"://" {
            let mut j = i + 3;
            let mut saw_colon = false;
            while j < bytes.len() {
                let c = bytes[j];
                if c == b'/' || c == b' ' || c == b'\t' || c == b'\n' || c == b'\r' {
                    break;
                }
                if c == b':' {
                    saw_colon = true;
                }
                if c == b'@' && saw_colon {
                    return true;
                }
                j += 1;
            }
        }
        i += 1;
    }
    false
}

pub fn scan_csv_bytes_for_raw_secrets(bytes: &[u8]) -> Option<ProfessorCsvSecretLeakage> {
    if byte_stream_contains_pat_prefix(bytes) {
        return Some(ProfessorCsvSecretLeakage::PatPrefix {
            field: "source_csv_bytes".to_string(),
        });
    }
    if byte_stream_contains_url_credential_form(bytes) {
        return Some(ProfessorCsvSecretLeakage::UrlCredentialForm {
            field: "source_csv_bytes".to_string(),
        });
    }
    None
}

pub fn intake_professor_csv_from_bytes(
    intake_id: &str,
    course_id: &str,
    source_csv_bytes: &[u8],
) -> Result<ProfessorCsvIntakeEvidence, BlockDocumentError> {
    const REQUIRED_COLUMNS: &[&str] = &[
        "course_id",
        "section_id",
        "student_internal_id",
        "student_display_name",
        "github_repository_url",
    ];
    const OPTIONAL_COLUMNS: &[&str] = &["email"];

    if scan_csv_bytes_for_raw_secrets(source_csv_bytes).is_some() {
        return Err(BlockDocumentError::new("PROF_CSV_RAW_SECRET_REJECTED"));
    }

    let text = std::str::from_utf8(source_csv_bytes)
        .map_err(|_| BlockDocumentError::new("PROF_CSV_INVALID_UTF8"))?;

    let records = parse_rfc4180_records(text)?;
    let mut iter = records.into_iter();

    let header_columns: Vec<String> = loop {
        match iter.next() {
            None => return Err(BlockDocumentError::new("PROF_CSV_HEADER_MISSING")),
            Some(r) if r.len() == 1 && r[0].is_empty() => continue,
            Some(r) => break r,
        }
    };

    {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for col in &header_columns {
            if !seen.insert(col.as_str()) {
                return Err(BlockDocumentError::new("PROF_CSV_DUPLICATE_HEADER_COLUMN"));
            }
        }
    }
    for col in &header_columns {
        let c = col.as_str();
        if !REQUIRED_COLUMNS.contains(&c) && !OPTIONAL_COLUMNS.contains(&c) {
            return Err(BlockDocumentError::new("PROF_CSV_UNKNOWN_COLUMN_REJECTED"));
        }
    }
    for required in REQUIRED_COLUMNS {
        if !header_columns.iter().any(|c| c == required) {
            return Err(BlockDocumentError::new("PROF_CSV_REQUIRED_COLUMN_MISSING"));
        }
    }

    let mut rows: Vec<ProfessorCsvIntakeRow> = Vec::new();
    for record in iter {
        if record.len() == 1 && record[0].is_empty() {
            continue;
        }

        let mut course_id_val: &str = "";
        let mut section_id_val: &str = "";
        let mut student_internal_id_val: &str = "";
        let mut student_display_name_val: &str = "";
        let mut email_val: Option<&str> = None;
        let mut github_url_val: &str = "";

        if record.len() == header_columns.len() {
            for (i, col) in header_columns.iter().enumerate() {
                let v = record[i].as_str();
                match col.as_str() {
                    "course_id" => course_id_val = v,
                    "section_id" => section_id_val = v,
                    "student_internal_id" => student_internal_id_val = v,
                    "student_display_name" => student_display_name_val = v,
                    "github_repository_url" => github_url_val = v,
                    "email" => {
                        if !v.is_empty() {
                            email_val = Some(v);
                        }
                    }
                    _ => {}
                }
            }
        }

        rows.push(ProfessorCsvIntakeRow {
            course_id: normalize_nfc(course_id_val),
            section_id: normalize_nfc(section_id_val),
            student_internal_id: normalize_nfc(student_internal_id_val),
            student_display_name: normalize_nfc(student_display_name_val),
            email: email_val.map(normalize_nfc),
            github_repository_url: normalize_nfc(github_url_val),
            status: RosterRecordStatus::Imported,
            privacy_flags: vec![],
        });
    }

    let request = ProfessorCsvIntakeRequest {
        intake_id: intake_id.to_string(),
        course_id: course_id.to_string(),
        source_csv_bytes: source_csv_bytes.to_vec(),
        rows,
    };
    intake_professor_csv(&request)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rfc4180State {
    BetweenFields,
    Unquoted,
    Quoted,
    QuotedAfterQuote,
}

fn parse_rfc4180_records(text: &str) -> Result<Vec<Vec<String>>, BlockDocumentError> {
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut current_record: Vec<String> = Vec::new();
    let mut current_field = String::new();
    let mut state = Rfc4180State::BetweenFields;
    let mut record_has_content = false;
    let mut chars = text.chars().peekable();

    while let Some(c) = chars.next() {
        match state {
            Rfc4180State::BetweenFields => match c {
                '"' => {
                    state = Rfc4180State::Quoted;
                    record_has_content = true;
                }
                ',' => {
                    current_record.push(std::mem::take(&mut current_field));
                    record_has_content = true;
                }
                '\r' => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    if record_has_content {
                        current_record.push(std::mem::take(&mut current_field));
                        records.push(std::mem::take(&mut current_record));
                    }
                    record_has_content = false;
                }
                '\n' => {
                    if record_has_content {
                        current_record.push(std::mem::take(&mut current_field));
                        records.push(std::mem::take(&mut current_record));
                    }
                    record_has_content = false;
                }
                _ => {
                    current_field.push(c);
                    state = Rfc4180State::Unquoted;
                    record_has_content = true;
                }
            },
            Rfc4180State::Unquoted => match c {
                ',' => {
                    current_record.push(std::mem::take(&mut current_field));
                    state = Rfc4180State::BetweenFields;
                }
                '\r' => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    current_record.push(std::mem::take(&mut current_field));
                    records.push(std::mem::take(&mut current_record));
                    state = Rfc4180State::BetweenFields;
                    record_has_content = false;
                }
                '\n' => {
                    current_record.push(std::mem::take(&mut current_field));
                    records.push(std::mem::take(&mut current_record));
                    state = Rfc4180State::BetweenFields;
                    record_has_content = false;
                }
                _ => current_field.push(c),
            },
            Rfc4180State::Quoted => match c {
                '"' => state = Rfc4180State::QuotedAfterQuote,
                _ => current_field.push(c),
            },
            Rfc4180State::QuotedAfterQuote => match c {
                '"' => {
                    current_field.push('"');
                    state = Rfc4180State::Quoted;
                }
                ',' => {
                    current_record.push(std::mem::take(&mut current_field));
                    state = Rfc4180State::BetweenFields;
                }
                '\r' => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    current_record.push(std::mem::take(&mut current_field));
                    records.push(std::mem::take(&mut current_record));
                    state = Rfc4180State::BetweenFields;
                    record_has_content = false;
                }
                '\n' => {
                    current_record.push(std::mem::take(&mut current_field));
                    records.push(std::mem::take(&mut current_record));
                    state = Rfc4180State::BetweenFields;
                    record_has_content = false;
                }
                _ => {
                    return Err(BlockDocumentError::new(
                        "PROF_CSV_QUOTED_FIELD_TRAILING_GARBAGE",
                    ));
                }
            },
        }
    }

    match state {
        Rfc4180State::Quoted => {
            return Err(BlockDocumentError::new("PROF_CSV_UNCLOSED_QUOTED_FIELD"));
        }
        Rfc4180State::Unquoted | Rfc4180State::QuotedAfterQuote => {
            current_record.push(current_field);
            records.push(current_record);
        }
        Rfc4180State::BetweenFields => {
            if record_has_content {
                current_record.push(current_field);
                records.push(current_record);
            }
        }
    }

    Ok(records)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentityBindingStatus {
    Invited,
    Bound,
}

impl IdentityBindingStatus {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Invited => "invited",
            Self::Bound => "bound",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentityBindingOverride {
    pub actor: String,
    pub reason: String,
    pub approval_ref: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentityBinding {
    pub schema_version: String,
    pub course_id: String,
    pub student_internal_id: String,
    pub status: IdentityBindingStatus,
    pub approved_github_username: Option<String>,
    pub github_username_sha256: Option<String>,
    pub actor: String,
    pub override_evidence: Option<IdentityBindingOverride>,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentityBindingError {
    pub code: String,
    pub message: String,
}

impl IdentityBindingError {
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        let code = code.into();
        Self {
            message: code.clone(),
            code,
        }
    }
}

#[derive(Debug, Default)]
pub struct IdentityBindingRegistry {
    bindings: Vec<IdentityBinding>,
}

impl IdentityBindingRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn invite(
        &mut self,
        record: &RosterRecord,
        actor: &str,
    ) -> Result<IdentityBinding, IdentityBindingError> {
        if record.course_id.trim().is_empty() || record.student_internal_id.trim().is_empty() {
            return Err(IdentityBindingError::new(
                "EDUOPS_IDENTITY_MISSING_REQUIRED_FIELD",
            ));
        }
        if let Some(existing) = self
            .bindings
            .iter()
            .find(|b| b.student_internal_id == record.student_internal_id)
        {
            let existing_username = existing.approved_github_username.as_deref();
            let new_claim = record.github_username_claimed.as_deref();
            if existing_username.is_some() && new_claim != existing_username {
                return Err(IdentityBindingError::new(
                    "EDUOPS_IDENTITY_DUPLICATE_INTERNAL_ID",
                ));
            }
            return Err(IdentityBindingError::new(
                "EDUOPS_IDENTITY_INVALID_TRANSITION",
            ));
        }
        let binding = IdentityBinding {
            schema_version: ROSTER_SCHEMA_VERSION.to_string(),
            course_id: record.course_id.clone(),
            student_internal_id: record.student_internal_id.clone(),
            status: IdentityBindingStatus::Invited,
            approved_github_username: None,
            github_username_sha256: None,
            actor: actor.to_string(),
            override_evidence: None,
            audit_event_id: format!("audit_identity_invite_{}", record.student_internal_id),
        };
        self.bindings.push(binding.clone());
        Ok(binding)
    }

    pub fn bind(
        &mut self,
        record: &RosterRecord,
        approved_github_username: &str,
        actor: &str,
    ) -> Result<IdentityBinding, IdentityBindingError> {
        self.bind_internal(record, approved_github_username, actor, None)
    }

    pub fn bind_with_override(
        &mut self,
        record: &RosterRecord,
        approved_github_username: &str,
        actor: &str,
        override_evidence: IdentityBindingOverride,
    ) -> Result<IdentityBinding, IdentityBindingError> {
        if override_evidence.actor.trim().is_empty()
            || override_evidence.reason.trim().is_empty()
            || override_evidence.approval_ref.trim().is_empty()
        {
            return Err(IdentityBindingError::new(
                "EDUOPS_IDENTITY_OVERRIDE_EVIDENCE_INCOMPLETE",
            ));
        }
        self.bind_internal(
            record,
            approved_github_username,
            actor,
            Some(override_evidence),
        )
    }

    fn bind_internal(
        &mut self,
        record: &RosterRecord,
        approved_github_username: &str,
        actor: &str,
        override_evidence: Option<IdentityBindingOverride>,
    ) -> Result<IdentityBinding, IdentityBindingError> {
        if approved_github_username.trim().is_empty() {
            return Err(IdentityBindingError::new(
                "EDUOPS_IDENTITY_MISSING_REQUIRED_FIELD",
            ));
        }
        let position = self
            .bindings
            .iter()
            .position(|b| b.student_internal_id == record.student_internal_id)
            .ok_or_else(|| IdentityBindingError::new("EDUOPS_IDENTITY_INVALID_TRANSITION"))?;
        if self.bindings[position].status != IdentityBindingStatus::Invited {
            return Err(IdentityBindingError::new(
                "EDUOPS_IDENTITY_INVALID_TRANSITION",
            ));
        }
        let conflict = self.bindings.iter().any(|b| {
            b.approved_github_username.as_deref() == Some(approved_github_username)
                && b.student_internal_id != record.student_internal_id
        });
        if conflict && override_evidence.is_none() {
            return Err(IdentityBindingError::new(
                "EDUOPS_IDENTITY_DUPLICATE_GITHUB_USERNAME",
            ));
        }
        let audit_prefix = if override_evidence.is_some() {
            "audit_identity_bind_override_"
        } else {
            "audit_identity_bind_"
        };
        let binding = IdentityBinding {
            schema_version: ROSTER_SCHEMA_VERSION.to_string(),
            course_id: record.course_id.clone(),
            student_internal_id: record.student_internal_id.clone(),
            status: IdentityBindingStatus::Bound,
            approved_github_username: Some(approved_github_username.to_string()),
            github_username_sha256: Some(sha256_hex(approved_github_username.as_bytes())),
            actor: actor.to_string(),
            override_evidence,
            audit_event_id: format!("{audit_prefix}{}", record.student_internal_id),
        };
        self.bindings[position] = binding.clone();
        Ok(binding)
    }

    #[must_use]
    pub fn snapshot(&self) -> Vec<IdentityBinding> {
        let mut sorted = self.bindings.clone();
        sorted.sort_by(|a, b| a.student_internal_id.cmp(&b.student_internal_id));
        sorted
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignmentReleaseState {
    Scheduled,
    Released,
    UpdateAvailable,
    Closed,
    Archived,
}

impl AssignmentReleaseState {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Scheduled => "scheduled",
            Self::Released => "released",
            Self::UpdateAvailable => "update_available",
            Self::Closed => "closed",
            Self::Archived => "archived",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssignmentVersionInput {
    pub course_id: String,
    pub assignment_id: String,
    pub version_label: String,
    pub instructions_canonical_json: String,
    pub rubric_canonical_json: String,
    pub release_at: String,
    pub due_at: String,
    pub actor: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssignmentVersionRef {
    pub course_id: String,
    pub assignment_id: String,
    pub version_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssignmentVersion {
    pub schema_version: String,
    pub course_id: String,
    pub assignment_id: String,
    pub version_label: String,
    pub instructions_canonical_json: String,
    pub rubric_canonical_json: String,
    pub release_at: String,
    pub due_at: String,
    pub state: AssignmentReleaseState,
    pub canonical_json: String,
    pub canonical_json_sha256: String,
    pub actor: String,
    pub audit_event_id: String,
}

impl AssignmentVersion {
    pub fn derive(input: &AssignmentVersionInput) -> Result<Self, AssignmentReleaseError> {
        if input.course_id.trim().is_empty()
            || input.assignment_id.trim().is_empty()
            || input.version_label.trim().is_empty()
            || input.actor.trim().is_empty()
        {
            return Err(AssignmentReleaseError::new(
                "EDUOPS_ASSIGNMENT_MISSING_REQUIRED_FIELD",
            ));
        }
        if input.release_at >= input.due_at {
            return Err(AssignmentReleaseError::new(
                "EDUOPS_ASSIGNMENT_TIME_WINDOW_INVALID",
            ));
        }
        let canonical_json = canonical_assignment_version_json(input);
        let canonical_json_sha256 = sha256_hex(canonical_json.as_bytes());
        Ok(Self {
            schema_version: ASSIGNMENT_SCHEMA_VERSION.to_string(),
            course_id: input.course_id.clone(),
            assignment_id: input.assignment_id.clone(),
            version_label: input.version_label.clone(),
            instructions_canonical_json: input.instructions_canonical_json.clone(),
            rubric_canonical_json: input.rubric_canonical_json.clone(),
            release_at: input.release_at.clone(),
            due_at: input.due_at.clone(),
            state: AssignmentReleaseState::Scheduled,
            canonical_json,
            canonical_json_sha256,
            actor: input.actor.clone(),
            audit_event_id: format!(
                "audit_assignment_publish_{}_{}_{}",
                input.course_id, input.assignment_id, input.version_label
            ),
        })
    }

    #[must_use]
    pub fn version_ref(&self) -> AssignmentVersionRef {
        AssignmentVersionRef {
            course_id: self.course_id.clone(),
            assignment_id: self.assignment_id.clone(),
            version_label: self.version_label.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssignmentReleaseError {
    pub code: String,
    pub message: String,
}

impl AssignmentReleaseError {
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        let code = code.into();
        Self {
            message: code.clone(),
            code,
        }
    }
}

#[derive(Debug, Default)]
pub struct AssignmentReleaseRegistry {
    versions: Vec<AssignmentVersion>,
}

impl AssignmentReleaseRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn publish_version(
        &mut self,
        input: AssignmentVersionInput,
    ) -> Result<AssignmentVersion, AssignmentReleaseError> {
        if self.versions.iter().any(|v| {
            v.course_id == input.course_id
                && v.assignment_id == input.assignment_id
                && v.version_label == input.version_label
        }) {
            return Err(AssignmentReleaseError::new(
                "EDUOPS_ASSIGNMENT_DUPLICATE_VERSION_LABEL",
            ));
        }
        let version = AssignmentVersion::derive(&input)?;
        self.versions.push(version.clone());
        Ok(version)
    }

    pub fn publish_update(
        &mut self,
        input: AssignmentVersionInput,
    ) -> Result<AssignmentVersion, AssignmentReleaseError> {
        let new_version = self.publish_version(input.clone())?;
        for existing in self.versions.iter_mut() {
            if existing.course_id == input.course_id
                && existing.assignment_id == input.assignment_id
                && existing.version_label != input.version_label
                && existing.state == AssignmentReleaseState::Released
            {
                existing.state = AssignmentReleaseState::UpdateAvailable;
            }
        }
        Ok(new_version)
    }

    pub fn release(
        &mut self,
        version_ref: &AssignmentVersionRef,
        authoritative_now: &str,
        actor: &str,
    ) -> Result<AssignmentVersion, AssignmentReleaseError> {
        let version = self
            .versions
            .iter_mut()
            .find(|v| {
                v.course_id == version_ref.course_id
                    && v.assignment_id == version_ref.assignment_id
                    && v.version_label == version_ref.version_label
            })
            .ok_or_else(|| AssignmentReleaseError::new("EDUOPS_ASSIGNMENT_VERSION_NOT_FOUND"))?;
        if version.state != AssignmentReleaseState::Scheduled {
            return Err(AssignmentReleaseError::new(
                "EDUOPS_ASSIGNMENT_INVALID_TRANSITION",
            ));
        }
        if authoritative_now < version.release_at.as_str() {
            return Err(AssignmentReleaseError::new(
                "EDUOPS_ASSIGNMENT_RELEASE_GUARD_FAILED",
            ));
        }
        version.state = AssignmentReleaseState::Released;
        version.audit_event_id = format!(
            "audit_assignment_release_{}_{}_{}_{}",
            version.course_id, version.assignment_id, version.version_label, actor
        );
        Ok(version.clone())
    }

    #[must_use]
    pub fn snapshot(&self) -> Vec<AssignmentVersion> {
        let mut sorted = self.versions.clone();
        sorted.sort_by(|a, b| {
            a.course_id
                .cmp(&b.course_id)
                .then_with(|| a.assignment_id.cmp(&b.assignment_id))
                .then_with(|| a.version_label.cmp(&b.version_label))
        });
        sorted
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubmissionState {
    Checkpointed,
    Queued,
    Pushed,
    Confirmed,
    Rejected,
    ManualReview,
}

impl SubmissionState {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Checkpointed => "checkpointed",
            Self::Queued => "queued",
            Self::Pushed => "pushed",
            Self::Confirmed => "confirmed",
            Self::Rejected => "rejected",
            Self::ManualReview => "manual_review",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubmissionRecord {
    pub schema_version: String,
    pub submission_id: String,
    pub course_id: String,
    pub assignment_id: String,
    pub assignment_version_label: String,
    pub student_internal_id: String,
    pub checkpoint_sha: String,
    pub checkpoint_at: String,
    pub state: SubmissionState,
    pub submitted_at: Option<String>,
    pub pushed_ref: Option<String>,
    pub pushed_commit_sha: Option<String>,
    pub authoritative_received_at: Option<String>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubmissionError {
    pub code: String,
    pub message: String,
}

impl SubmissionError {
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        let code = code.into();
        Self {
            message: code.clone(),
            code,
        }
    }
}

#[derive(Debug, Default)]
pub struct SubmissionRegistry {
    records: Vec<SubmissionRecord>,
}

impl SubmissionRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn checkpoint(
        &mut self,
        course_id: &str,
        assignment_id: &str,
        assignment_version_label: &str,
        student_internal_id: &str,
        checkpoint_sha: &str,
        checkpoint_at: &str,
    ) -> Result<SubmissionRecord, SubmissionError> {
        if course_id.trim().is_empty()
            || assignment_id.trim().is_empty()
            || assignment_version_label.trim().is_empty()
            || student_internal_id.trim().is_empty()
            || checkpoint_sha.trim().is_empty()
            || checkpoint_at.trim().is_empty()
        {
            return Err(SubmissionError::new(
                "EDUOPS_SUBMISSION_MISSING_REQUIRED_FIELD",
            ));
        }
        let submission_id = format!(
            "sub_{}_{}_{}_{}",
            student_internal_id, course_id, assignment_id, assignment_version_label
        );
        if self
            .records
            .iter()
            .any(|r| r.submission_id == submission_id)
        {
            return Err(SubmissionError::new("EDUOPS_SUBMISSION_DUPLICATE_ID"));
        }
        let record = SubmissionRecord {
            schema_version: SUBMISSION_SCHEMA_VERSION.to_string(),
            submission_id: submission_id.clone(),
            course_id: course_id.to_string(),
            assignment_id: assignment_id.to_string(),
            assignment_version_label: assignment_version_label.to_string(),
            student_internal_id: student_internal_id.to_string(),
            checkpoint_sha: checkpoint_sha.to_string(),
            checkpoint_at: checkpoint_at.to_string(),
            state: SubmissionState::Checkpointed,
            submitted_at: None,
            pushed_ref: None,
            pushed_commit_sha: None,
            authoritative_received_at: None,
            error_code: None,
            error_message: None,
            audit_event_id: format!("audit_submission_checkpoint_{submission_id}"),
        };
        self.records.push(record.clone());
        Ok(record)
    }

    pub fn queue(
        &mut self,
        submission_id: &str,
        submitted_at: &str,
    ) -> Result<SubmissionRecord, SubmissionError> {
        let record = self.expect_record(submission_id)?;
        if record.state != SubmissionState::Checkpointed {
            return Err(SubmissionError::new("EDUOPS_SUBMISSION_INVALID_TRANSITION"));
        }
        record.state = SubmissionState::Queued;
        record.submitted_at = Some(submitted_at.to_string());
        record.audit_event_id = format!("audit_submission_queue_{}", record.submission_id);
        Ok(record.clone())
    }

    pub fn mark_pushed(
        &mut self,
        submission_id: &str,
        pushed_ref: &str,
        pushed_commit_sha: &str,
    ) -> Result<SubmissionRecord, SubmissionError> {
        let record = self.expect_record(submission_id)?;
        if record.state != SubmissionState::Queued {
            return Err(SubmissionError::new("EDUOPS_SUBMISSION_INVALID_TRANSITION"));
        }
        record.state = SubmissionState::Pushed;
        record.pushed_ref = Some(pushed_ref.to_string());
        record.pushed_commit_sha = Some(pushed_commit_sha.to_string());
        record.audit_event_id = format!("audit_submission_pushed_{}", record.submission_id);
        Ok(record.clone())
    }

    pub fn confirm(
        &mut self,
        submission_id: &str,
        authoritative_received_at: &str,
    ) -> Result<SubmissionRecord, SubmissionError> {
        let record = self.expect_record(submission_id)?;
        if record.state != SubmissionState::Pushed {
            return Err(SubmissionError::new("EDUOPS_SUBMISSION_INVALID_TRANSITION"));
        }
        record.state = SubmissionState::Confirmed;
        record.authoritative_received_at = Some(authoritative_received_at.to_string());
        record.audit_event_id = format!("audit_submission_confirmed_{}", record.submission_id);
        Ok(record.clone())
    }

    pub fn mark_rejected(
        &mut self,
        submission_id: &str,
        code: &str,
        message: &str,
    ) -> Result<SubmissionRecord, SubmissionError> {
        let record = self.expect_record(submission_id)?;
        if !matches!(
            record.state,
            SubmissionState::Queued | SubmissionState::Pushed
        ) {
            return Err(SubmissionError::new("EDUOPS_SUBMISSION_INVALID_TRANSITION"));
        }
        record.state = SubmissionState::Rejected;
        record.error_code = Some(code.to_string());
        record.error_message = Some(message.to_string());
        record.audit_event_id = format!("audit_submission_rejected_{}", record.submission_id);
        Ok(record.clone())
    }

    pub fn mark_manual_review(
        &mut self,
        submission_id: &str,
        reason: &str,
    ) -> Result<SubmissionRecord, SubmissionError> {
        let record = self.expect_record(submission_id)?;
        record.state = SubmissionState::ManualReview;
        record.error_code = Some("EDUOPS_SUBMISSION_REQUIRES_MANUAL_REVIEW".to_string());
        record.error_message = Some(reason.to_string());
        record.audit_event_id = format!("audit_submission_manual_review_{}", record.submission_id);
        Ok(record.clone())
    }

    #[must_use]
    pub fn snapshot(&self) -> Vec<SubmissionRecord> {
        let mut sorted = self.records.clone();
        sorted.sort_by(|a, b| a.submission_id.cmp(&b.submission_id));
        sorted
    }

    fn expect_record(
        &mut self,
        submission_id: &str,
    ) -> Result<&mut SubmissionRecord, SubmissionError> {
        self.records
            .iter_mut()
            .find(|r| r.submission_id == submission_id)
            .ok_or_else(|| SubmissionError::new("EDUOPS_SUBMISSION_NOT_FOUND"))
    }
}

fn canonical_assignment_version_json(input: &AssignmentVersionInput) -> String {
    let mut out = String::new();
    out.push('{');
    out.push_str("\"assignment_id\":");
    out.push_str(&quote(&input.assignment_id));
    out.push_str(",\"course_id\":");
    out.push_str(&quote(&input.course_id));
    out.push_str(",\"due_at\":");
    out.push_str(&quote(&input.due_at));
    out.push_str(",\"instructions_canonical_json\":");
    out.push_str(&quote(&input.instructions_canonical_json));
    out.push_str(",\"release_at\":");
    out.push_str(&quote(&input.release_at));
    out.push_str(",\"rubric_canonical_json\":");
    out.push_str(&quote(&input.rubric_canonical_json));
    out.push_str(",\"schema_version\":");
    out.push_str(&quote(ASSIGNMENT_SCHEMA_VERSION));
    out.push_str(",\"version_label\":");
    out.push_str(&quote(&input.version_label));
    out.push('}');
    out
}

pub const STUDENT_LOCAL_CHECKOUT_READ_SCHEMA_VERSION: &str =
    "eduops.student-local-checkout-read/0.1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudentLocalCheckoutReadRequest {
    pub read_id: String,
    pub approved_dry_run_plan_id: String,
    pub approval_predecessor_mode: String,
    pub workspace_path_label: String,
    pub workspace_root_path: String,
    pub relative_repo_path: String,
    pub expected_files: Vec<String>,
    pub safe_read_byte_cap: u64,
    pub requested_by_role: String,
    pub requested_at_utc: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudentLocalCheckoutRedactedFileRecord {
    pub path_hash: String,
    pub content_sha256: String,
    pub file_size_bytes: u64,
    pub content_kind: String,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudentLocalCheckoutRejectedFileRecord {
    pub reason_code: String,
    pub redacted_path_hash: String,
    pub redacted_reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudentLocalCheckoutReadEvidence {
    pub schema_version: String,
    pub read_id: String,
    pub approved_dry_run_plan_id: String,
    pub workspace_path_label_hash: String,
    pub relative_repo_path_hash: String,
    pub accepted_file_count: u32,
    pub rejected_file_count: u32,
    pub redacted_file_records: Vec<StudentLocalCheckoutRedactedFileRecord>,
    pub rejected_file_records: Vec<StudentLocalCheckoutRejectedFileRecord>,
    pub requested_by_role: String,
    pub requested_at_utc: String,
    pub canonical_json: String,
    pub evidence_sha256: String,
    pub audit_event_ids: Vec<String>,
    pub external_call_made: bool,
    pub external_side_effect_made: bool,
    pub github_mutation_made: bool,
    pub live_external_action: bool,
    pub clone_readonly_executed: bool,
    pub network_call_made: bool,
    pub credential_resolved: bool,
    pub local_checkout_read_executed: bool,
    pub no_raw_secret_observed: bool,
    pub no_raw_repository_url_persisted: bool,
}

fn fnv1a64_envelope(value: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in value.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100_0000_01b3);
    }
    format!("fnv1a64:{hash:016x}")
}

fn classify_local_checkout_content(bytes: &[u8]) -> &'static str {
    let head = if bytes.len() > 4096 {
        &bytes[..4096]
    } else {
        bytes
    };
    if head.iter().any(|b| *b == 0) {
        return "binary-opaque";
    }
    if std::str::from_utf8(head).is_err() {
        return "binary-opaque";
    }
    "text-utf8"
}

const STUDENT_LOCAL_CHECKOUT_PLAN_PREFIX: &str = "audit_clone_readonly_plan_";
const STUDENT_LOCAL_CHECKOUT_AUTHORIZED_ROLES: &[&str] = &[
    "student",
    "instructor",
    "ta",
    "course_admin",
    "platform_admin",
    "evaluator",
];

pub(crate) fn local_checkout_cell_contains_raw_email(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() < 5 {
        return false;
    }
    for i in 1..bytes.len().saturating_sub(3) {
        if bytes[i] != b'@' {
            continue;
        }
        let local_ok = (1..=i).any(|j| bytes[i - j].is_ascii_alphanumeric());
        if !local_ok {
            continue;
        }
        let after = &bytes[i + 1..];
        let mut dot_idx = None;
        for (j, b) in after.iter().enumerate() {
            if *b == b'.' {
                dot_idx = Some(j);
                break;
            }
        }
        if let Some(j) = dot_idx {
            if j > 0 && j + 1 < after.len() {
                let tld_ok = after[j + 1..]
                    .iter()
                    .take_while(|b| b.is_ascii_alphabetic())
                    .count()
                    >= 2;
                if tld_ok {
                    return true;
                }
            }
        }
    }
    false
}

pub(crate) fn local_checkout_cell_contains_raw_url_form(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.contains("https://")
        || lower.contains("http://")
        || lower.contains("ssh://")
        || lower.contains("git@")
}

pub(crate) fn local_checkout_cell_contains_ssh_pem_blob(value: &str) -> bool {
    value.contains("-----BEGIN OPENSSH PRIVATE KEY-----")
        || value.contains("-----BEGIN RSA PRIVATE KEY-----")
        || value.contains("-----BEGIN EC PRIVATE KEY-----")
        || value.contains("-----BEGIN PRIVATE KEY-----")
}

fn local_checkout_bytes_contain_pat_prefix(bytes: &[u8]) -> bool {
    fn lower(b: u8) -> u8 {
        if b.is_ascii_uppercase() { b + 32 } else { b }
    }
    if bytes
        .windows(4)
        .any(|w| [lower(w[0]), lower(w[1]), lower(w[2]), lower(w[3])] == *b"ghp_")
    {
        return true;
    }
    bytes.windows(11).any(|w| {
        let mut buf = [0u8; 11];
        for (idx, b) in w.iter().enumerate() {
            buf[idx] = lower(*b);
        }
        buf == *b"github_pat_"
    })
}

fn local_checkout_bytes_contain_url_credential_form(bytes: &[u8]) -> bool {
    let mut i = 0;
    while i + 3 < bytes.len() {
        if &bytes[i..i + 3] == b"://" {
            let mut j = i + 3;
            let mut saw_colon = false;
            while j < bytes.len() {
                let c = bytes[j];
                if c == b'/' || c == b' ' || c == b'\t' || c == b'\n' || c == b'\r' {
                    break;
                }
                if c == b':' {
                    saw_colon = true;
                }
                if c == b'@' && saw_colon {
                    return true;
                }
                j += 1;
            }
        }
        i += 1;
    }
    false
}

fn local_checkout_bytes_contain_ssh_pem_blob(bytes: &[u8]) -> bool {
    let needles: &[&[u8]] = &[
        b"-----BEGIN OPENSSH PRIVATE KEY-----",
        b"-----BEGIN RSA PRIVATE KEY-----",
        b"-----BEGIN EC PRIVATE KEY-----",
        b"-----BEGIN PRIVATE KEY-----",
    ];
    needles
        .iter()
        .any(|n| bytes.windows(n.len()).any(|w| w == *n))
}

fn local_checkout_text_field_unsafe(value: &str) -> bool {
    cell_contains_pat_prefix(value)
        || cell_contains_url_credential_form(value)
        || local_checkout_cell_contains_raw_url_form(value)
        || local_checkout_cell_contains_raw_email(value)
        || local_checkout_cell_contains_ssh_pem_blob(value)
}

fn scan_local_checkout_request_for_raw_secrets(
    request: &StudentLocalCheckoutReadRequest,
) -> Result<(), BlockDocumentError> {
    let mut fields: Vec<&str> = vec![
        request.read_id.as_str(),
        request.approved_dry_run_plan_id.as_str(),
        request.approval_predecessor_mode.as_str(),
        request.workspace_path_label.as_str(),
        request.relative_repo_path.as_str(),
        request.requested_by_role.as_str(),
        request.requested_at_utc.as_str(),
    ];
    for rel in &request.expected_files {
        fields.push(rel.as_str());
    }
    for value in fields {
        if local_checkout_text_field_unsafe(value) {
            return Err(BlockDocumentError::new(
                "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED",
            ));
        }
    }
    Ok(())
}

fn local_checkout_expected_path_safety(rel: &str) -> Result<(), &'static str> {
    if rel.is_empty() {
        return Err("STUDENT_LOCAL_CHECKOUT_PATH_ESCAPE");
    }
    let p = std::path::Path::new(rel);
    if p.is_absolute() {
        return Err("STUDENT_LOCAL_CHECKOUT_PATH_ESCAPE");
    }
    for component in p.components() {
        use std::path::Component;
        match component {
            Component::ParentDir => return Err("STUDENT_LOCAL_CHECKOUT_PATH_ESCAPE"),
            Component::RootDir | Component::Prefix(_) => {
                return Err("STUDENT_LOCAL_CHECKOUT_PATH_ESCAPE");
            }
            _ => {}
        }
    }
    if rel.contains("\0") {
        return Err("STUDENT_LOCAL_CHECKOUT_PATH_ESCAPE");
    }
    Ok(())
}

fn scan_local_checkout_content_for_raw_secrets(bytes: &[u8]) -> Result<(), BlockDocumentError> {
    if local_checkout_bytes_contain_pat_prefix(bytes)
        || local_checkout_bytes_contain_url_credential_form(bytes)
        || local_checkout_bytes_contain_ssh_pem_blob(bytes)
    {
        return Err(BlockDocumentError::new(
            "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED",
        ));
    }
    Ok(())
}

pub fn scan_local_checkout_evidence_for_raw_secrets(
    evidence: &StudentLocalCheckoutReadEvidence,
) -> Result<(), BlockDocumentError> {
    let mut fields: Vec<&str> = vec![
        evidence.schema_version.as_str(),
        evidence.read_id.as_str(),
        evidence.approved_dry_run_plan_id.as_str(),
        evidence.workspace_path_label_hash.as_str(),
        evidence.relative_repo_path_hash.as_str(),
        evidence.requested_by_role.as_str(),
        evidence.requested_at_utc.as_str(),
        evidence.canonical_json.as_str(),
        evidence.evidence_sha256.as_str(),
    ];
    for audit in &evidence.audit_event_ids {
        fields.push(audit.as_str());
    }
    for rec in &evidence.redacted_file_records {
        fields.push(rec.path_hash.as_str());
        fields.push(rec.content_sha256.as_str());
        fields.push(rec.content_kind.as_str());
        fields.push(rec.audit_event_id.as_str());
    }
    for rec in &evidence.rejected_file_records {
        fields.push(rec.reason_code.as_str());
        fields.push(rec.redacted_path_hash.as_str());
        fields.push(rec.redacted_reason.as_str());
    }
    for value in fields {
        let bytes = value.as_bytes();
        if local_checkout_bytes_contain_pat_prefix(bytes)
            || local_checkout_bytes_contain_url_credential_form(bytes)
            || local_checkout_bytes_contain_ssh_pem_blob(bytes)
        {
            return Err(BlockDocumentError::new(
                "STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED",
            ));
        }
    }
    Ok(())
}

pub fn read_student_local_checkout(
    request: &StudentLocalCheckoutReadRequest,
) -> Result<StudentLocalCheckoutReadEvidence, BlockDocumentError> {
    // Rule 1: approval predecessor.
    if request.approved_dry_run_plan_id.is_empty()
        || !request
            .approved_dry_run_plan_id
            .starts_with(STUDENT_LOCAL_CHECKOUT_PLAN_PREFIX)
    {
        return Err(BlockDocumentError::new(
            "STUDENT_LOCAL_CHECKOUT_APPROVAL_PLAN_MISSING",
        ));
    }
    // Rule 2: approval mode.
    if request.approval_predecessor_mode != "student_local_checkout" {
        return Err(BlockDocumentError::new(
            "STUDENT_LOCAL_CHECKOUT_INPUT_MODE_MISMATCH",
        ));
    }
    // Rule 10: authorization (enum + non-student handled by upstream approval per spec §7).
    if !STUDENT_LOCAL_CHECKOUT_AUTHORIZED_ROLES.contains(&request.requested_by_role.as_str()) {
        return Err(BlockDocumentError::new(
            "STUDENT_LOCAL_CHECKOUT_NOT_AUTHORIZED",
        ));
    }
    // Rule 3 + §6 pre-construction request scan.
    scan_local_checkout_request_for_raw_secrets(request)?;

    let workspace_path_label_hash = fnv1a64_envelope(&request.workspace_path_label);
    let relative_repo_path_hash = fnv1a64_envelope(&request.relative_repo_path);

    let repo_root =
        std::path::PathBuf::from(&request.workspace_root_path).join(&request.relative_repo_path);

    let mut accepted: Vec<StudentLocalCheckoutRedactedFileRecord> = Vec::new();
    let mut rejected: Vec<StudentLocalCheckoutRejectedFileRecord> = Vec::new();
    // Rule 5 canonical workspace boundary, lazily computed on the first successful read so
    // that an entirely-missing repo_root still collapses to EXPECTED_FILE_MISSING records.
    let mut canonical_repo_root: Option<std::path::PathBuf> = None;

    for (idx, rel) in request.expected_files.iter().enumerate() {
        let path_hash = fnv1a64_envelope(rel);
        // Rule 4: path safety pre-read.
        if let Err(code) = local_checkout_expected_path_safety(rel) {
            rejected.push(StudentLocalCheckoutRejectedFileRecord {
                reason_code: code.to_string(),
                redacted_path_hash: path_hash,
                redacted_reason: code.to_string(),
            });
            continue;
        }
        let abs_path = repo_root.join(rel);
        // Rule 7: metadata-based size cap (does not open the file content).
        match std::fs::metadata(&abs_path) {
            Ok(meta) => {
                if meta.len() > request.safe_read_byte_cap {
                    rejected.push(StudentLocalCheckoutRejectedFileRecord {
                        reason_code: "STUDENT_LOCAL_CHECKOUT_FILE_SIZE_EXCEEDED".to_string(),
                        redacted_path_hash: path_hash,
                        redacted_reason: "STUDENT_LOCAL_CHECKOUT_FILE_SIZE_EXCEEDED".to_string(),
                    });
                    continue;
                }
            }
            Err(_) => {
                rejected.push(StudentLocalCheckoutRejectedFileRecord {
                    reason_code: "STUDENT_LOCAL_CHECKOUT_EXPECTED_FILE_MISSING".to_string(),
                    redacted_path_hash: path_hash,
                    redacted_reason: "STUDENT_LOCAL_CHECKOUT_EXPECTED_FILE_MISSING".to_string(),
                });
                continue;
            }
        }
        let bytes = match std::fs::read(&abs_path) {
            Ok(b) => b,
            Err(_) => {
                rejected.push(StudentLocalCheckoutRejectedFileRecord {
                    reason_code: "STUDENT_LOCAL_CHECKOUT_EXPECTED_FILE_MISSING".to_string(),
                    redacted_path_hash: path_hash,
                    redacted_reason: "STUDENT_LOCAL_CHECKOUT_EXPECTED_FILE_MISSING".to_string(),
                });
                continue;
            }
        };
        // Rule 5: defensive canonical-path comparison after fs::read succeeds. A symlink
        // whose target resolves outside the canonical repo_root must reject with
        // READ_OUTSIDE_WORKSPACE even though the lex-only PATH_ESCAPE pre-check passed.
        let canon_abs = match std::fs::canonicalize(&abs_path) {
            Ok(p) => p,
            Err(_) => {
                return Err(BlockDocumentError::new(
                    "STUDENT_LOCAL_CHECKOUT_READ_OUTSIDE_WORKSPACE",
                ));
            }
        };
        if canonical_repo_root.is_none() {
            match std::fs::canonicalize(&repo_root) {
                Ok(p) => canonical_repo_root = Some(p),
                Err(_) => {
                    return Err(BlockDocumentError::new(
                        "STUDENT_LOCAL_CHECKOUT_READ_OUTSIDE_WORKSPACE",
                    ));
                }
            }
        }
        if !canon_abs.starts_with(canonical_repo_root.as_ref().unwrap()) {
            return Err(BlockDocumentError::new(
                "STUDENT_LOCAL_CHECKOUT_READ_OUTSIDE_WORKSPACE",
            ));
        }
        // Rule 9: per-file content scan (abort emission).
        scan_local_checkout_content_for_raw_secrets(&bytes)?;
        let file_size_bytes = bytes.len() as u64;
        let content_kind = classify_local_checkout_content(&bytes);
        // Rule 8: text-classified files must be fully UTF-8 decodable.
        if content_kind == "text-utf8" && std::str::from_utf8(&bytes).is_err() {
            rejected.push(StudentLocalCheckoutRejectedFileRecord {
                reason_code: "STUDENT_LOCAL_CHECKOUT_INVALID_UTF8".to_string(),
                redacted_path_hash: path_hash,
                redacted_reason: "STUDENT_LOCAL_CHECKOUT_INVALID_UTF8".to_string(),
            });
            continue;
        }
        let content_sha256 = sha256_hex(&bytes);
        let hex_part = &path_hash["fnv1a64:".len()..];
        let path_hash_short = &hex_part[..hex_part.len().min(12)];
        let audit_event_id = format!(
            "audit_student_local_checkout_file_{}_{idx}_{path_hash_short}",
            request.read_id
        );
        accepted.push(StudentLocalCheckoutRedactedFileRecord {
            path_hash,
            content_sha256,
            file_size_bytes,
            content_kind: content_kind.to_string(),
            audit_event_id,
        });
    }

    let accepted_file_count = accepted.len() as u32;
    let rejected_file_count = rejected.len() as u32;

    let mut audit_event_ids: Vec<String> = vec![format!(
        "audit_student_local_checkout_read_{}",
        request.read_id
    )];
    for r in &accepted {
        audit_event_ids.push(r.audit_event_id.clone());
    }
    audit_event_ids.sort();

    let mut canonical_json = String::new();
    canonical_json.push('{');
    canonical_json.push_str("\"accepted_file_count\":");
    canonical_json.push_str(&accepted_file_count.to_string());
    canonical_json.push_str(",\"approved_dry_run_plan_id\":");
    canonical_json.push_str(&quote(&request.approved_dry_run_plan_id));
    canonical_json.push_str(",\"audit_event_ids\":[");
    for (idx, audit) in audit_event_ids.iter().enumerate() {
        if idx > 0 {
            canonical_json.push(',');
        }
        canonical_json.push_str(&quote(audit));
    }
    canonical_json.push_str("],\"clone_readonly_executed\":false");
    canonical_json.push_str(",\"credential_resolved\":false");
    canonical_json.push_str(",\"external_call_made\":false");
    canonical_json.push_str(",\"external_side_effect_made\":false");
    canonical_json.push_str(",\"github_mutation_made\":false");
    canonical_json.push_str(",\"live_external_action\":false");
    canonical_json.push_str(",\"local_checkout_read_executed\":true");
    canonical_json.push_str(",\"network_call_made\":false");
    canonical_json.push_str(",\"no_raw_repository_url_persisted\":true");
    canonical_json.push_str(",\"no_raw_secret_observed\":true");
    canonical_json.push_str(",\"read_id\":");
    canonical_json.push_str(&quote(&request.read_id));
    canonical_json.push_str(",\"redacted_file_records\":[");
    for (idx, rec) in accepted.iter().enumerate() {
        if idx > 0 {
            canonical_json.push(',');
        }
        canonical_json.push('{');
        canonical_json.push_str("\"audit_event_id\":");
        canonical_json.push_str(&quote(&rec.audit_event_id));
        canonical_json.push_str(",\"content_kind\":");
        canonical_json.push_str(&quote(&rec.content_kind));
        canonical_json.push_str(",\"content_sha256\":");
        canonical_json.push_str(&quote(&rec.content_sha256));
        canonical_json.push_str(",\"file_size_bytes\":");
        canonical_json.push_str(&rec.file_size_bytes.to_string());
        canonical_json.push_str(",\"path_hash\":");
        canonical_json.push_str(&quote(&rec.path_hash));
        canonical_json.push('}');
    }
    canonical_json.push_str("],\"rejected_file_count\":");
    canonical_json.push_str(&rejected_file_count.to_string());
    canonical_json.push_str(",\"rejected_file_records\":[");
    for (idx, rec) in rejected.iter().enumerate() {
        if idx > 0 {
            canonical_json.push(',');
        }
        canonical_json.push('{');
        canonical_json.push_str("\"reason_code\":");
        canonical_json.push_str(&quote(&rec.reason_code));
        canonical_json.push_str(",\"redacted_path_hash\":");
        canonical_json.push_str(&quote(&rec.redacted_path_hash));
        canonical_json.push_str(",\"redacted_reason\":");
        canonical_json.push_str(&quote(&rec.redacted_reason));
        canonical_json.push('}');
    }
    canonical_json.push_str("],\"relative_repo_path_hash\":");
    canonical_json.push_str(&quote(&relative_repo_path_hash));
    canonical_json.push_str(",\"requested_at_utc\":");
    canonical_json.push_str(&quote(&request.requested_at_utc));
    canonical_json.push_str(",\"requested_by_role\":");
    canonical_json.push_str(&quote(&request.requested_by_role));
    canonical_json.push_str(",\"schema_version\":");
    canonical_json.push_str(&quote(STUDENT_LOCAL_CHECKOUT_READ_SCHEMA_VERSION));
    canonical_json.push_str(",\"workspace_path_label_hash\":");
    canonical_json.push_str(&quote(&workspace_path_label_hash));
    canonical_json.push('}');

    let evidence_sha256 = sha256_hex(canonical_json.as_bytes());

    let evidence = StudentLocalCheckoutReadEvidence {
        schema_version: STUDENT_LOCAL_CHECKOUT_READ_SCHEMA_VERSION.to_string(),
        read_id: request.read_id.clone(),
        approved_dry_run_plan_id: request.approved_dry_run_plan_id.clone(),
        workspace_path_label_hash,
        relative_repo_path_hash,
        accepted_file_count,
        rejected_file_count,
        redacted_file_records: accepted,
        rejected_file_records: rejected,
        requested_by_role: request.requested_by_role.clone(),
        requested_at_utc: request.requested_at_utc.clone(),
        canonical_json,
        evidence_sha256,
        audit_event_ids,
        external_call_made: false,
        external_side_effect_made: false,
        github_mutation_made: false,
        live_external_action: false,
        clone_readonly_executed: false,
        network_call_made: false,
        credential_resolved: false,
        local_checkout_read_executed: true,
        no_raw_secret_observed: true,
        no_raw_repository_url_persisted: true,
    };
    // §6 post-construction belt-and-suspenders evidence-text scan.
    scan_local_checkout_evidence_for_raw_secrets(&evidence)?;
    Ok(evidence)
}

fn pii_denylist_hit(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.contains("ssn=") || lower.contains("password=") || lower.contains("ghp_")
}

fn normalize_nfc(value: &str) -> String {
    // Compose decomposed Hangul jamo sequences (L+V or L+V+T) into their precomposed
    // syllables per the Unicode Hangul Syllable Composition algorithm. This covers the most
    // common decomposition case in Korean rosters without adding an external dependency.
    // Other Unicode normalization (e.g. canonical equivalence for Latin combining marks) is
    // out of scope for this iteration; the function is otherwise the identity.
    const L_BASE: u32 = 0x1100;
    const V_BASE: u32 = 0x1161;
    const T_BASE: u32 = 0x11A7;
    const L_COUNT: u32 = 19;
    const V_COUNT: u32 = 21;
    const T_COUNT: u32 = 28;
    const N_COUNT: u32 = V_COUNT * T_COUNT;
    const S_BASE: u32 = 0xAC00;

    let chars: Vec<char> = value.chars().collect();
    let mut out = String::with_capacity(value.len());
    let mut i = 0;
    while i < chars.len() {
        let l_char = chars[i] as u32;
        if l_char >= L_BASE && l_char < L_BASE + L_COUNT && i + 1 < chars.len() {
            let v_char = chars[i + 1] as u32;
            if v_char >= V_BASE && v_char < V_BASE + V_COUNT {
                let l_index = l_char - L_BASE;
                let v_index = v_char - V_BASE;
                let mut t_index: u32 = 0;
                let mut step = 2;
                if i + 2 < chars.len() {
                    let t_char = chars[i + 2] as u32;
                    if t_char > T_BASE && t_char < T_BASE + T_COUNT {
                        t_index = t_char - T_BASE;
                        step = 3;
                    }
                }
                let syllable = S_BASE + (l_index * N_COUNT) + (v_index * T_COUNT) + t_index;
                if let Some(c) = char::from_u32(syllable) {
                    out.push(c);
                    i += step;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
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

    let mut message = bytes.to_vec();
    let bit_len = (message.len() as u64) * 8;
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());

    let mut h = H0;
    for chunk in message.chunks(64) {
        let mut w = [0_u32; 64];
        for (idx, word) in chunk.chunks(4).take(16).enumerate() {
            w[idx] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for idx in 16..64 {
            let s0 =
                w[idx - 15].rotate_right(7) ^ w[idx - 15].rotate_right(18) ^ (w[idx - 15] >> 3);
            let s1 = w[idx - 2].rotate_right(17) ^ w[idx - 2].rotate_right(19) ^ (w[idx - 2] >> 10);
            w[idx] = w[idx - 16]
                .wrapping_add(s0)
                .wrapping_add(w[idx - 7])
                .wrapping_add(s1);
        }

        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];

        for idx in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[idx])
                .wrapping_add(w[idx]);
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

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0_u8; 32];
    for (idx, value) in h.iter().enumerate() {
        out[idx * 4..idx * 4 + 4].copy_from_slice(&value.to_be_bytes());
    }
    out
}
