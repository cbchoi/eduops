---
title: Server-backed Submission Live Canary Runbook Template
document_id: EDUOPS-SB-5-LIVE-CANARY-RUNBOOK
version: 0.1.0
status: candidate-for-review
created: 2026-06-01
owner: develop
quality_context: ISO 9001 draft documented information
traceability:
  upstream:
    - EDUOPS-SERVER-BACKED-SUBMISSION-ROADMAP
    - SWENG-EDUTECH-SERVER-BACKED-SUBMISSION-RECEIPT-CONTRACT
    - EDUOPS-M5-AUTH-SPEC-BLOCKER
    - EDUOPS-M5-SLICE-D-ASSIGNMENT-SUBMISSION-EVIDENCE
---

# Server-backed Submission Live Canary Runbook Template

## 1. Purpose and status

This document is a **PREP/template** for the future SB-5 claim in the [Server-backed submission roadmap](server-backed-submission-roadmap.md): "User-executed live server-backed canary produces a receipt." It gives a human operator a bounded evidence packet shape to fill after running an approved live canary outside Ralph/Hermes. The paired [Server-backed submission live canary evidence validation template](server-backed-submission-live-canary-evidence-validation-template.md) defines the later local/passive validation packet for human-provided redacted evidence.

Status: `candidate-for-review`. This document does **not** claim that SB-5 has run, passed, or been accepted. It is not SB-6 evidence and does not close `EDUOPS-DEC-M5-AUTH-SPEC-DEFERRED`.

## 2. Ralph/Hermes authority boundary

Ralph/Hermes may:

1. maintain this runbook and evidence template;
2. validate human-supplied files after the human places them in the repository or provides redacted excerpts;
3. update docs/control traceability after explicit human approval of the evidence package.

Ralph/Hermes must not:

1. execute the live canary command;
2. open sockets, perform DNS, send HTTP, call GitHub, or contact any backend service;
3. look up, read, refresh, rotate, store, print, or validate live credentials/tokens;
4. derive or reconstruct raw endpoint URLs, query strings, bearer tokens, cookies, SSH keys, or student identifiers;
5. promote local submission state from `pushed` to `confirmed` based on this template alone;
6. treat this candidate packet as official academic submission, grading, release, deployment, DEMO-1, or production-readiness acceptance.

If the next step requires any live command, credential lookup, backend configuration, official course action, remote mutation, or academic acceptance, the human operator performs it outside Ralph/Hermes and supplies only redacted evidence afterward.

## 3. Preconditions before any human-run canary

The human operator must confirm each precondition before running a live canary:

| ID | Required precondition | Human confirmation placeholder |
|---|---|---|
| SB5-PRE-001 | SB-2 receipt contract and SB-4 mock/fail-closed adapter boundary are available as the intended request/receipt shape. | `<confirmed-by / date / evidence-ref>` |
| SB5-PRE-002 | The course owner or authorized operator has approved a live server-backed canary for the named non-production or controlled pilot context. | `<approval-ref>` |
| SB5-PRE-003 | The backend endpoint, tenant/course scope, credential reference, and server policy version are approved by the accountable human owner. | `<policy-ref>` |
| SB5-PRE-004 | The canary will use a bounded fixture/pilot submission and will not affect official grading unless separately approved outside this runbook. | `<scope-ref>` |
| SB5-PRE-005 | Raw secrets, raw student identifiers, credential-bearing URLs, cookies, and bearer tokens will not be pasted into this repository or into Ralph/Hermes chat. | `<redaction-attestation>` |
| SB5-PRE-006 | Rollback/stop contact and expected backend-safe result are known to the human operator. | `<contact-or-procedure-ref>` |

## 4. Non-delegable human authority

The following fields must be supplied or attested by a human operator; Ralph/Hermes must not invent or infer them:

- accountable operator name/role or approval reference;
- backend environment label and redacted endpoint reference;
- credential reference id and credential status, without raw credential material;
- command transcript or execution wrapper output, redacted before sharing;
- receipt package and server policy version returned by the backend;
- decision whether the canary evidence may be used for SB-6 accepted-constrained traceability;
- decision whether any academic/official submission state may be relied on outside this repository.

## 5. User-run command block placeholder

The exact live command is intentionally a placeholder. The human operator or accountable backend owner must replace the placeholders locally and run it outside Ralph/Hermes.

```bash
# USER-EXECUTED ONLY — DO NOT RUN IN RALPH/HERMES.
# Replace placeholders locally. Do not paste raw secrets or credential-bearing URLs into this file.

<eduops-submit-canary-command> \
  --transport user-executed-live-http \
  --endpoint-ref "<redacted-endpoint-ref-or-config-key>" \
  --credential-ref "<credential-reference-id-not-secret>" \
  --manifest "<path-to-canonical-submission-receipt-manifest.json>" \
  --output "<path-to-redacted-sb5-evidence-package>"
```

Expected safe result: the backend returns a receipt package that can be checked against the submitted manifest hash and server policy version. Any non-2xx, timeout, malformed response, hash mismatch, manual-review status, rejected status, or redaction failure remains a canary finding, not an accepted SB-5 claim.

## 6. Evidence package fields

The human-supplied evidence package should contain the following fields or equivalent redacted records. Use `not-collected` only when the failure mode prevented collection and explain why in `failure_summary`.

| Field | Required | Redaction rule | Placeholder |
|---|---:|---|---|
| `evidence_package_id` | yes | No raw student id, URL, token, or email. | `<sb5-evidence-id>` |
| `run_started_at_utc` | yes | UTC timestamp only. | `<YYYY-MM-DDTHH:MM:SSZ>` |
| `run_completed_at_utc` | yes | UTC timestamp only. | `<YYYY-MM-DDTHH:MM:SSZ>` |
| `operator_approval_ref` | yes | Reference id only; no signature image or private contact data. | `<approval-ref>` |
| `backend_environment_label` | yes | Label only; no hostnames if policy treats them sensitive. | `<env-label>` |
| `endpoint_ref_redacted` | yes | Hash or configuration key; no raw URL, query string, username, password, token, or cookie. | `<endpoint-ref-hash-or-key>` |
| `credential_ref_id` | yes | Reference id only; no token, key, password, cookie, or keychain dump. | `<credential-ref-id>` |
| `credential_status` | yes | One of `present`, `scoped`, `expired`, `missing`, `unknown`; no raw credential. | `<status>` |
| `command_transcript_redacted` | yes | Redact endpoint, arguments carrying secrets, headers, cookies, query strings, and personal data. | `<path-or-excerpt>` |
| `manifest_schema_version` | yes | Literal/schema token only. | `<version>` |
| `manifest_sha256` | yes | SHA-256 digest only. | `<sha256>` |
| `submission_snapshot_sha256` | yes | SHA-256 digest only. | `<sha256>` |
| `workspace_checkpoint_sha256` | yes | SHA-256 digest only. | `<sha256>` |
| `backend_receipt_id_redacted` | yes | Receipt id or hash as permitted by policy; no raw private data. | `<receipt-id-or-hash>` |
| `backend_receipt_status` | yes | `accepted`, `manual_review`, or `rejected`. | `<status>` |
| `authoritative_received_at_utc` | conditional | Required if backend returned a receipt time; UTC only. | `<timestamp-or-not-collected>` |
| `accepted_manifest_sha256` | conditional | Required for accepted/manual-review receipt; digest only. | `<sha256-or-not-collected>` |
| `server_policy_version` | yes | Version/id only; no internal secret config. | `<policy-version>` |
| `backend_audit_event_ids_redacted` | yes | Redacted ids/hashes only. | `<ids-or-hashes>` |
| `client_audit_correlation_id` | yes | Correlation id only; no raw PII. | `<correlation-id>` |
| `receipt_validation_result` | yes | One of `valid`, `invalid`, `not-run-by-ralph`, `not-collected`. | `<result>` |
| `failure_summary` | conditional | Required for any non-accepted, missing, invalid, or redaction-failed result. | `<summary>` |
| `human_acceptance_boundary` | yes | Explicitly state whether this is candidate evidence only or approved for SB-6 processing. | `<candidate-only-or-approved-for-review>` |

## 7. Redaction requirements

Before evidence is provided to Ralph/Hermes or committed:

1. replace raw HTTP/HTTPS/SSH endpoints with endpoint references, hashes, or configuration keys;
2. remove query strings, bearer tokens, cookies, authorization headers, API keys, SSH private keys, passwords, and credential-bearing URLs;
3. replace raw student identifiers, emails, names, roster ids, and account ids with approved hashes or redacted labels;
4. preserve hashes, schema versions, timestamps, status codes, denial/review reason codes, and server policy versions needed for validation;
5. keep the unredacted transcript outside the repository under the accountable operator's control;
6. mark any intentionally unavailable field as `not-collected` and provide a non-secret reason.

A redaction failure is a runbook failure mode. Ralph/Hermes must not try to repair redaction by fetching secrets or contacting the backend.

## 8. Failure modes and required disposition

| Failure mode | Evidence disposition | Required next action |
|---|---|---|
| Missing human approval/precondition | Invalid SB-5 packet. | Stop; obtain owner/operator approval outside Ralph. |
| Live command not executed by human | Template remains candidate-only. | Do not claim SB-5. |
| Credential missing/expired/scope denied | Canary failed or blocked. | Human resolves credential status outside Ralph; provide redacted finding only. |
| Timeout/network/DNS/backend unavailable | Canary failed/inconclusive. | Record failure summary; do not retry through Ralph. |
| Malformed receipt or non-canonical manifest | Canary failed. | Record receipt validation failure and reason code. |
| Manifest hash mismatch | Canary failed. | Preserve redacted transcript and hashes; no state promotion. |
| Manual-review or rejected status | Candidate finding only. | Record backend reason and human follow-up boundary. |
| Raw secret/PII found in evidence | Evidence rejected. | Remove from repository/chat, rotate credentials if human policy requires, then resubmit redacted evidence. |
| Operator cannot attest acceptance boundary | Candidate-only. | Do not proceed to SB-6 processing. |

## 9. Acceptance boundary

This template can be accepted only as a **docs/control PREP artifact** for SB-5. Future SB-5 evidence is acceptable for SB-6 processing only when a human supplies a redacted evidence package satisfying Section 6, affirms the Section 3 preconditions, and explicitly states the Section 8 disposition and Section 10 review decision.

Even a successful SB-5 candidate does not by itself authorize:

- production rollout, installer/release/publication, or deployment;
- GitHub/repository administration or mutation;
- credential storage/rotation/lookup by Ralph/Hermes;
- official grading or academic reliance;
- DEMO-1 acceptance;
- automated `pushed` to `confirmed` state promotion without the later SB-6 docs/control gate and accountable human approval.

## 10. Human report-back template

After the human-run canary, provide a redacted report using this shape:

```text
SB-5 human-run canary report (redacted)
- evidence_package_id: <id>
- operator_approval_ref: <approval-ref>
- backend_environment_label: <label>
- endpoint_ref_redacted: <hash-or-config-key>
- credential_ref_id: <credential-ref-id>
- credential_status: <present|scoped|expired|missing|unknown>
- run_started_at_utc: <timestamp>
- run_completed_at_utc: <timestamp>
- manifest_schema_version: <version>
- manifest_sha256: <sha256>
- submission_snapshot_sha256: <sha256>
- workspace_checkpoint_sha256: <sha256>
- backend_receipt_id_redacted: <id-or-hash>
- backend_receipt_status: <accepted|manual_review|rejected>
- authoritative_received_at_utc: <timestamp-or-not-collected>
- accepted_manifest_sha256: <sha256-or-not-collected>
- server_policy_version: <version>
- backend_audit_event_ids_redacted: <ids-or-hashes>
- client_audit_correlation_id: <id>
- receipt_validation_result: <valid|invalid|not-run-by-ralph|not-collected>
- failure_summary: <required-if-any-failure-or-non-accepted-status>
- human_acceptance_boundary: <candidate-only|approved-for-sb6-review>
- redaction_attestation: no raw secrets, credential-bearing URLs, cookies, bearer tokens, private keys, raw student ids, raw emails, or raw endpoint query strings are included
```

Ralph/Hermes may consume the report only after the human provides it. Until then, SB-5 remains unexecuted and unaccepted.
