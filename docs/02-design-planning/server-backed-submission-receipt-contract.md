---
title: Server-backed Submission Receipt Contract
version: 0.1.0
status: draft-contract
created: 2026-06-01
owner: develop
quality_context: ISO 9001 draft documented information
authority_boundary: non-authoritative local-safe contract draft; does not close EDUOPS-DEC-M5-AUTH-SPEC-DEFERRED
traceability:
  upstream:
    - SWENG-EDUTECH-STATE-TABLES
    - SWENG-EDUTECH-REPO-WORKFLOW
    - SWENG-EDUTECH-ACM
    - EDUOPS-M5-AUTH-SPEC-BLOCKER
    - Server-backed Submission Roadmap SB-2
---

# Server-backed Submission Receipt Contract

## 1. Purpose

This document defines a local-safe draft contract for the backend receipt manifest and receipt envelope needed by a future server-backed submission flow. It is the SB-2 contract draft from the [Server-backed submission roadmap](../06-implementation/server-backed-submission-roadmap.md).

This contract is **non-authoritative** until the scoped authorization blocker is closed by an accountable owner. It provides stable implementation handles for fixture-local simulator tests and fail-closed adapter design without authorizing live network calls, credential lookup, backend provisioning, GitHub mutation, or official submission promotion.

## 2. Controlled boundary

| Boundary | Rule |
|---|---|
| Authorization blocker | `EDUOPS-DEC-M5-AUTH-SPEC-DEFERRED` remains active. This contract cannot promote official submission/review authorization. |
| Live network | Automated Ralph/Hermes validation must not call a live endpoint. |
| Credentials | Records may reference `credential_ref_id`; raw secrets, tokens, key material, and credential-bearing URLs are forbidden. |
| Student identifiers | Use redacted/hash fields only; raw student identifiers are forbidden in manifest/receipt evidence. |
| State promotion | Fixture-local fake/mock receipts may exercise code paths but may not be treated as official server-backed confirmation. |
| Human gate | A future live canary must be user-executed and human-approved before accepted-constrained server-backed receipt evidence is recorded. |

## 3. SubmissionReceiptManifest canonical JSON

### 3.1 Envelope fields

A manifest is canonical sorted-key JSON with UTF-8 encoding and no insignificant whitespace in its hash input.

| Field | Type | Required | Rule |
|---|---:|---:|---|
| `schema_version` | string | yes | Literal `0.1.0`. |
| `manifest_id` | string | yes | `manifest_submission_<12-hex-or-longer>`; stable within one attempt. |
| `course_id` | string | yes | Existing controlled course identifier; no raw email or URL. |
| `assignment_id` | string | yes | Existing controlled assignment identifier. |
| `assignment_version` | string | yes | Immutable version id from the M5 assignment release registry. |
| `workspace_checkpoint_hash` | string | yes | `sha256:<64-hex>` over the accepted workspace checkpoint package. |
| `submission_snapshot_hash` | string | yes | `sha256:<64-hex>` over canonical submission snapshot metadata. |
| `student_id_hash` | string | yes | `fnv1a64:<16-hex>` or `sha256:<64-hex>`; raw student id is forbidden. |
| `submitted_at` | string | yes | UTC RFC3339 timestamp when the local queue command was accepted. |
| `client_correlation_id` | string | yes | `corr_<12-hex-or-longer>` for audit linking. |
| `audit_event_id` | string | yes | `audit_submission_manifest_<12-hex-or-longer>`. |
| `credential_ref_id` | string | no | Reference id only; no raw secret, no URL userinfo, no query string. |
| `diagnostics` | object | yes | Closed object in §3.2. |

### 3.2 Diagnostics object

| Field | Type | Required | Rule |
|---|---:|---:|---|
| `live_external_action` | boolean | yes | `false` in fixture-local/mocked evidence; live canary sets this only in user-provided evidence. |
| `network_request_enabled` | boolean | yes | `false` for Ralph/Hermes automated validation. |
| `github_mutation_made` | boolean | yes | Must be `false` unless a separately approved user-executed run records otherwise. |
| `client_clock_drift_ms` | integer | yes | Diagnostic only; cannot decide official lateness by itself. |
| `transport_mode` | string | yes | One of `fake-local`, `mock-http`, `user-executed-live-http`. |

## 4. BackendReceipt canonical JSON

| Field | Type | Required | Rule |
|---|---:|---:|---|
| `schema_version` | string | yes | Literal `0.1.0`. |
| `receipt_id` | string | yes | `receipt_submission_<12-hex-or-longer>`. |
| `accepted_manifest_hash` | string | yes | `sha256:<64-hex>` over canonical `SubmissionReceiptManifest`. |
| `authoritative_received_at` | string | yes | UTC RFC3339 backend receipt time. |
| `server_policy_version` | string | yes | Closed policy/version token supplied by the backend or fake simulator. |
| `status` | string | yes | One of `accepted`, `manual_review`, `rejected`. |
| `reason_code` | string | no | Required for `manual_review` or `rejected`; closed codes in §5. |
| `audit_event_ids` | array[string] | yes | At least one `audit_backend_receipt_*` id. |
| `live_external_action` | boolean | yes | `false` for fake/mock automated validation; live canary evidence is user-managed. |

## 5. Closed reason and denial codes

| Code | Applies to | Meaning |
|---|---|---|
| `manifest-schema-version-unsupported` | rejected | Manifest schema is not accepted. |
| `manifest-non-canonical-json` | rejected | Manifest bytes are not canonical sorted-key JSON. |
| `manifest-hash-mismatch` | rejected | Receipt hash does not match manifest bytes. |
| `manifest-required-field-missing` | rejected | Required manifest field absent. |
| `manifest-raw-secret-rejected` | rejected | Raw credential/token/key material detected. |
| `manifest-raw-student-id-rejected` | rejected | Raw student identifier detected outside approved hash fields. |
| `manifest-time-drift-manual-review` | manual_review | Time drift exceeds policy threshold. |
| `submission-ref-conflict-manual-review` | manual_review | Target submission ref conflict requires human decision. |
| `server-policy-manual-review` | manual_review | Server policy asks for review without terminal rejection. |

## 6. Receipt validation predicates

A receipt can promote local state from `pushed` to `confirmed` only when all predicates hold:

1. manifest canonical hash equals `BackendReceipt.accepted_manifest_hash`;
2. receipt `schema_version` is accepted;
3. receipt `status == "accepted"`;
4. `authoritative_received_at` is valid UTC RFC3339;
5. `server_policy_version` is non-empty and belongs to the configured allowed set;
6. every `audit_event_ids[]` item uses the `audit_backend_receipt_` prefix;
7. no raw secret, credential-bearing URL, raw email, raw student id, PEM block, or GitHub PAT prefix appears in any text-bearing field;
8. automated Ralph/Hermes evidence has `live_external_action=false` and `transport_mode != "user-executed-live-http"`.

If any predicate fails, the state remains `pushed`, `queued`, `rejected`, or `manual_review` according to the existing state-machine guard; it must not silently become `confirmed`.

## 7. Transport modes

| Mode | Source | Allowed in Ralph automation | Use |
|---|---|---:|---|
| `fake-local` | In-process deterministic simulator | yes | Unit/contract tests for manifest/receipt validation. |
| `mock-http` | Committed fixture replay | yes | Adapter error/retry/response-shape tests without live calls. |
| `user-executed-live-http` | Human-run live canary | no | Future evidence package after explicit user-managed authority. |

## 8. Future TDD rows

The next implementation rows should be small and ordered:

1. `SERVER-BACKED-SUBMISSION-RECEIPT-CONTRACT-STD-RTM-PREP` — credit this contract as a non-authoritative SB-2 draft while preserving the SB-1 blocker.
2. `SERVER-BACKED-SUBMISSION-FAKE-RECEIPT-T1` — add RED/GREEN fake-local manifest/receipt validator tests in the domain crate.
3. `SERVER-BACKED-SUBMISSION-MOCK-TRANSPORT-T1` — add mock transport denial/retry/malformed-response tests after fake-local validator is green.
4. `SERVER-BACKED-SUBMISSION-LIVE-CANARY-RUNBOOK-PREP` — produce a user-executable command/evidence template, but do not run it.

## 9. Non-claims

This contract does not close the authorization blocker, define production authorization policy, deploy or call a backend, resolve credentials, mutate GitHub or any remote repository, send an official submission, grade or evaluate a submission, or accept live canary evidence. It is a local-safe contract draft for future fixture-local implementation and later human-gated live evidence processing.
