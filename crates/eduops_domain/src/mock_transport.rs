// Fixture-local mock-http submission transport adapter (SB-4 increment,
// parallel RLOO lane `rloo/sb-mock-transport`).
//
// This module is intentionally NON-AUTHORITATIVE: it never opens a network
// socket, never resolves credentials, never mutates GitHub or any remote,
// and never promotes `SubmissionRegistry` state. The
// `EDUOPS-DEC-M5-AUTH-SPEC-DEFERRED` blocker stays in force until an
// accountable owner closes it; the `user-executed-live-http` transport mode
// stays out of Ralph automation per `EDUOPS-DEC-064` / `EDUOPS-DEC-065`.
//
// The adapter replays an ordered sequence of pre-built fixture responses
// against a deterministic retry/backoff policy (no wall-clock sleeps). When
// a fixture surfaces an `AcceptedReceipt`, the SB-3 fake receipt validator
// is invoked to translate the receipt into the same decision shape used by
// the rest of the fake-local seam; transport classifications and fake
// validator classifications stay separate but composable.

use crate::{
    FakeBackendReceipt, FakeReceiptDecision, FakeReceiptHoldReason, FakeSubmissionReceiptManifest,
    SubmissionRecord, evaluate_fake_submission_receipt,
};

pub const MOCK_SUBMISSION_TRANSPORT_SCHEMA_VERSION: &str = "0.1.0";
pub const MOCK_SUBMISSION_TRANSPORT_MODE: &str = "mock-http";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MockSubmissionTransportRetryPolicy {
    pub policy_id: String,
    pub max_attempts: u8,
    pub base_delay_ms: u32,
    pub multiplier_numerator: u32,
    pub multiplier_denominator: u32,
    pub max_delay_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MockSubmissionTransportResponseKind {
    AcceptedReceipt(FakeBackendReceipt),
    ManualReviewResponse {
        reason_code: String,
    },
    RejectedResponse {
        reason_code: String,
    },
    ServerErrorRetriable {
        http_status: u16,
    },
    TimeoutFixture,
    ClientErrorTerminal {
        http_status: u16,
        reason_code: String,
    },
    MalformedResponseBody,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MockSubmissionTransportResponse {
    pub step_index: u32,
    pub kind: MockSubmissionTransportResponseKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MockSubmissionTransportEndpoint {
    pub endpoint_ref_id: String,
    pub credential_ref_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MockSubmissionTransportScenario {
    pub schema_version: String,
    pub scenario_id: String,
    pub transport_mode: String,
    pub endpoint: MockSubmissionTransportEndpoint,
    pub network_request_enabled: bool,
    pub live_external_action: bool,
    pub github_mutation_made: bool,
    pub retry_policy: MockSubmissionTransportRetryPolicy,
    pub responses: Vec<MockSubmissionTransportResponse>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MockSubmissionTransportEvidence {
    pub scenario_id: String,
    pub transport_mode: String,
    pub attempt_count: u32,
    pub retry_count: u32,
    pub selected_backoff_schedule_ms: Vec<u32>,
    pub terminal_classification: String,
    pub terminal_reason_code: Option<String>,
    pub authoritative: bool,
    pub network_request_enabled: bool,
    pub live_external_action: bool,
    pub github_mutation_made: bool,
    pub audit_event_id: String,
}

impl MockSubmissionTransportEvidence {
    /// Return byte-stable sorted-key JSON for fixture-local evidence records.
    ///
    /// This writer is intentionally dependency-free and covers only this closed
    /// evidence shape. It is not a general JSON serializer.
    #[must_use]
    pub fn to_canonical_json(&self) -> String {
        let schedule = self
            .selected_backoff_schedule_ms
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let terminal_reason_code = self
            .terminal_reason_code
            .as_deref()
            .map(|reason| format!("\"{}\"", escape_json_string(reason)))
            .unwrap_or_else(|| "null".to_string());
        format!(
            concat!(
                "{{",
                "\"attempt_count\":{},",
                "\"audit_event_id\":\"{}\",",
                "\"authoritative\":{},",
                "\"github_mutation_made\":{},",
                "\"live_external_action\":{},",
                "\"network_request_enabled\":{},",
                "\"retry_count\":{},",
                "\"scenario_id\":\"{}\",",
                "\"selected_backoff_schedule_ms\":[{}],",
                "\"terminal_classification\":\"{}\",",
                "\"terminal_reason_code\":{},",
                "\"transport_mode\":\"{}\"",
                "}}"
            ),
            self.attempt_count,
            escape_json_string(&self.audit_event_id),
            self.authoritative,
            self.github_mutation_made,
            self.live_external_action,
            self.network_request_enabled,
            self.retry_count,
            escape_json_string(&self.scenario_id),
            schedule,
            escape_json_string(&self.terminal_classification),
            terminal_reason_code,
            escape_json_string(&self.transport_mode),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MockSubmissionTransportDecision {
    NetworkBlockedByDefault,
    LiveExternalActionBlocked,
    MutationBlocked,
    UnsupportedTransportMode,
    UnsupportedSchemaVersion,
    RawSecretRejected {
        field: String,
    },
    InvalidRetryPolicy {
        reason_code: String,
    },
    HoldNoReceipt(FakeReceiptHoldReason),
    RetryExhausted {
        evidence: MockSubmissionTransportEvidence,
    },
    MalformedResponse {
        evidence: MockSubmissionTransportEvidence,
    },
    TerminalClientError {
        reason_code: String,
        evidence: MockSubmissionTransportEvidence,
    },
    ManualReview {
        reason_code: String,
        evidence: MockSubmissionTransportEvidence,
    },
    Rejected {
        reason_code: String,
        evidence: MockSubmissionTransportEvidence,
    },
    CandidateReceipt {
        receipt: FakeBackendReceipt,
        evidence: MockSubmissionTransportEvidence,
    },
}

fn escape_json_string(value: &str) -> String {
    let mut escaped = String::new();
    for ch in value.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            c if c.is_control() => escaped.push_str(&format!("\\u{:04x}", c as u32)),
            c => escaped.push(c),
        }
    }
    escaped
}

const RAW_SECRET_NEEDLES: &[&str] = &[
    "ghp_",
    "github_pat_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "glpat-",
    "Bearer ",
    "bearer ",
    "-----BEGIN ",
    "sk_live_",
    "sk_test_",
    "AKIA",
    "xoxb-",
    "xoxp-",
];

fn looks_like_raw_secret(value: &str) -> bool {
    RAW_SECRET_NEEDLES
        .iter()
        .any(|needle| value.contains(needle))
}

#[must_use]
pub fn replay_mock_submission_transport(
    record: &SubmissionRecord,
    manifest: &FakeSubmissionReceiptManifest,
    scenario: &MockSubmissionTransportScenario,
) -> MockSubmissionTransportDecision {
    if scenario.network_request_enabled {
        return MockSubmissionTransportDecision::NetworkBlockedByDefault;
    }
    if scenario.live_external_action {
        return MockSubmissionTransportDecision::LiveExternalActionBlocked;
    }
    if scenario.github_mutation_made {
        return MockSubmissionTransportDecision::MutationBlocked;
    }
    if scenario.transport_mode != MOCK_SUBMISSION_TRANSPORT_MODE {
        return MockSubmissionTransportDecision::UnsupportedTransportMode;
    }
    if scenario.schema_version != MOCK_SUBMISSION_TRANSPORT_SCHEMA_VERSION {
        return MockSubmissionTransportDecision::UnsupportedSchemaVersion;
    }

    if looks_like_raw_secret(&scenario.endpoint.endpoint_ref_id) {
        return MockSubmissionTransportDecision::RawSecretRejected {
            field: "endpoint_ref_id".to_string(),
        };
    }
    if let Some(cred) = scenario.endpoint.credential_ref_id.as_deref() {
        if looks_like_raw_secret(cred) {
            return MockSubmissionTransportDecision::RawSecretRejected {
                field: "credential_ref_id".to_string(),
            };
        }
    }
    if looks_like_raw_secret(&scenario.scenario_id) {
        return MockSubmissionTransportDecision::RawSecretRejected {
            field: "scenario_id".to_string(),
        };
    }

    let policy = &scenario.retry_policy;
    if policy.max_attempts == 0 || policy.max_attempts > 5 {
        return MockSubmissionTransportDecision::InvalidRetryPolicy {
            reason_code: "max-attempts-out-of-range".to_string(),
        };
    }
    if policy.multiplier_denominator == 0 {
        return MockSubmissionTransportDecision::InvalidRetryPolicy {
            reason_code: "multiplier-denominator-zero".to_string(),
        };
    }
    if policy.multiplier_numerator == 0 {
        return MockSubmissionTransportDecision::InvalidRetryPolicy {
            reason_code: "multiplier-numerator-zero".to_string(),
        };
    }

    let mut attempt_count: u32 = 0;
    let mut backoff_schedule: Vec<u32> = Vec::new();
    let max_attempts = policy.max_attempts as u32;

    for response in &scenario.responses {
        if attempt_count >= max_attempts {
            break;
        }
        attempt_count += 1;

        match &response.kind {
            MockSubmissionTransportResponseKind::AcceptedReceipt(receipt) => {
                let evidence = build_evidence(
                    scenario,
                    attempt_count,
                    backoff_schedule.clone(),
                    "MOCK_TRANSPORT_CANDIDATE_RECEIPT",
                    None,
                );
                return translate_accepted_receipt(record, manifest, receipt.clone(), evidence);
            }
            MockSubmissionTransportResponseKind::ManualReviewResponse { reason_code } => {
                let evidence = build_evidence(
                    scenario,
                    attempt_count,
                    backoff_schedule,
                    "MOCK_TRANSPORT_MANUAL_REVIEW",
                    Some(reason_code.as_str()),
                );
                return MockSubmissionTransportDecision::ManualReview {
                    reason_code: reason_code.clone(),
                    evidence,
                };
            }
            MockSubmissionTransportResponseKind::RejectedResponse { reason_code } => {
                let evidence = build_evidence(
                    scenario,
                    attempt_count,
                    backoff_schedule,
                    "MOCK_TRANSPORT_REJECTED",
                    Some(reason_code.as_str()),
                );
                return MockSubmissionTransportDecision::Rejected {
                    reason_code: reason_code.clone(),
                    evidence,
                };
            }
            MockSubmissionTransportResponseKind::ClientErrorTerminal { reason_code, .. } => {
                let evidence = build_evidence(
                    scenario,
                    attempt_count,
                    backoff_schedule,
                    "MOCK_TRANSPORT_TERMINAL_CLIENT_ERROR",
                    Some(reason_code.as_str()),
                );
                return MockSubmissionTransportDecision::TerminalClientError {
                    reason_code: reason_code.clone(),
                    evidence,
                };
            }
            MockSubmissionTransportResponseKind::MalformedResponseBody => {
                let evidence = build_evidence(
                    scenario,
                    attempt_count,
                    backoff_schedule,
                    "MOCK_TRANSPORT_MALFORMED_RESPONSE",
                    None,
                );
                return MockSubmissionTransportDecision::MalformedResponse { evidence };
            }
            MockSubmissionTransportResponseKind::ServerErrorRetriable { .. }
            | MockSubmissionTransportResponseKind::TimeoutFixture => {
                if attempt_count < max_attempts {
                    let retry_index = attempt_count - 1;
                    backoff_schedule.push(compute_backoff_ms(policy, retry_index));
                }
                continue;
            }
        }
    }

    let evidence = build_evidence(
        scenario,
        attempt_count,
        backoff_schedule,
        "MOCK_TRANSPORT_RETRY_EXHAUSTED",
        None,
    );
    MockSubmissionTransportDecision::RetryExhausted { evidence }
}

fn translate_accepted_receipt(
    record: &SubmissionRecord,
    manifest: &FakeSubmissionReceiptManifest,
    receipt: FakeBackendReceipt,
    base_evidence: MockSubmissionTransportEvidence,
) -> MockSubmissionTransportDecision {
    match evaluate_fake_submission_receipt(record, manifest, Some(&receipt)) {
        FakeReceiptDecision::CandidateConfirm(_) => {
            MockSubmissionTransportDecision::CandidateReceipt {
                receipt,
                evidence: base_evidence,
            }
        }
        FakeReceiptDecision::HoldNoReceipt(reason) => {
            MockSubmissionTransportDecision::HoldNoReceipt(reason)
        }
        FakeReceiptDecision::Reject { reason_code } => MockSubmissionTransportDecision::Rejected {
            evidence: with_classification(
                base_evidence,
                "MOCK_TRANSPORT_REJECTED",
                Some(reason_code.as_str()),
            ),
            reason_code,
        },
        FakeReceiptDecision::ManualReview { reason_code } => {
            MockSubmissionTransportDecision::ManualReview {
                evidence: with_classification(
                    base_evidence,
                    "MOCK_TRANSPORT_MANUAL_REVIEW",
                    Some(reason_code.as_str()),
                ),
                reason_code,
            }
        }
    }
}

fn with_classification(
    mut evidence: MockSubmissionTransportEvidence,
    classification: &str,
    reason_code: Option<&str>,
) -> MockSubmissionTransportEvidence {
    evidence.terminal_classification = classification.to_string();
    evidence.terminal_reason_code = reason_code.map(str::to_string);
    evidence
}

fn build_evidence(
    scenario: &MockSubmissionTransportScenario,
    attempt_count: u32,
    backoff_schedule: Vec<u32>,
    classification: &str,
    reason_code: Option<&str>,
) -> MockSubmissionTransportEvidence {
    let retry_count = attempt_count
        .saturating_sub(1)
        .min(backoff_schedule.len() as u32);
    MockSubmissionTransportEvidence {
        scenario_id: scenario.scenario_id.clone(),
        transport_mode: MOCK_SUBMISSION_TRANSPORT_MODE.to_string(),
        attempt_count,
        retry_count,
        selected_backoff_schedule_ms: backoff_schedule,
        terminal_classification: classification.to_string(),
        terminal_reason_code: reason_code.map(str::to_string),
        authoritative: false,
        network_request_enabled: false,
        live_external_action: false,
        github_mutation_made: false,
        audit_event_id: format!("audit_mock_submission_transport_{}", scenario.scenario_id),
    }
}

fn compute_backoff_ms(policy: &MockSubmissionTransportRetryPolicy, retry_index: u32) -> u32 {
    // Saturating exponentiation; deterministic and fixture-local.
    let mut numerator: u64 = policy.base_delay_ms as u64;
    let mut denominator: u64 = 1;
    for _ in 0..retry_index {
        numerator = numerator.saturating_mul(policy.multiplier_numerator as u64);
        denominator = denominator.saturating_mul(policy.multiplier_denominator as u64);
    }
    let raw = if denominator == 0 {
        policy.max_delay_ms as u64
    } else {
        numerator / denominator
    };
    raw.min(policy.max_delay_ms as u64) as u32
}
