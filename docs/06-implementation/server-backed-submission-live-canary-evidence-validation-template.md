---
title: Server-backed Submission Live Canary Evidence Validation Template
document_id: EDUOPS-SB-5-LIVE-CANARY-EVIDENCE-VALIDATION-TEMPLATE
version: 0.1.0
status: candidate-for-review
created: 2026-06-01
owner: develop
quality_context: ISO 9001 draft documented information
traceability:
  upstream:
    - EDUOPS-SERVER-BACKED-SUBMISSION-ROADMAP
    - EDUOPS-SB-5-LIVE-CANARY-RUNBOOK
    - SWENG-EDUTECH-SERVER-BACKED-SUBMISSION-RECEIPT-CONTRACT
    - EDUOPS-M5-AUTH-SPEC-BLOCKER
---

# Server-backed Submission Live Canary Evidence Validation Template

## 1. Purpose and status

This document is a **docs/control validation packet template** for a future SB-5 human-run live canary evidence package. It defines how Ralph/Hermes may review a human-provided, already-redacted evidence package locally after the accountable operator runs the live canary outside Ralph/Hermes using the [Server-backed submission live canary runbook template](server-backed-submission-live-canary-runbook.md).

Status: `candidate-for-review`. This template is not live canary evidence, does not claim that SB-5 has run or passed, and cannot be used as SB-6 accepted-constrained evidence without a human-provided package plus explicit human approval.

## 2. Ralph/Hermes validation boundary

Ralph/Hermes may perform only local, passive validation over supplied text/files already present in the workspace or pasted as redacted excerpts:

1. check that required fields listed in Section 4 are present;
2. check local file existence for referenced redacted artifacts;
3. check that digest-like fields have a digest-shaped value when a digest is required;
4. check that timestamps are UTC-shaped strings;
5. check that statuses and acceptance-boundary tokens are from the allowed sets;
6. scan the supplied redacted text for obvious forbidden raw-secret/raw-PII patterns;
7. produce a candidate validation report using Section 9.

Ralph/Hermes must not:

1. run the live canary or any live HTTP command;
2. open sockets, perform DNS, send HTTP, call GitHub, or contact any backend service;
3. look up, read, refresh, rotate, store, print, or validate live credentials/tokens;
4. derive raw endpoint URLs from endpoint references or configuration keys;
5. access a keychain, browser profile, CI secret store, shell history, `.env`, or credential manager to complete missing evidence;
6. repair redaction by fetching or reconstructing sensitive material;
7. promote `pushed` to `confirmed` or update official academic/submission state;
8. accept SB-6 unless the human supplies the evidence package and explicitly approves SB-6 review/processing.

## 3. Candidate validation disposition

A validation result is one of the following:

| Disposition | Meaning | Allowed follow-up |
|---|---|---|
| `candidate-valid-for-human-review` | The redacted packet appears structurally complete and locally safe to review. | Human may decide whether to approve SB-6 review. |
| `candidate-incomplete` | Required fields or referenced redacted files are missing. | Human supplies missing redacted evidence or records a canary failure. |
| `candidate-failed-closed` | A status/hash/receipt/redaction/scope rule failed. | Do not claim SB-5; record failure summary. |
| `candidate-rejected-redaction` | Raw secret, raw endpoint, credential-bearing URL, raw student identifier, email, cookie, bearer token, private key, or other forbidden content appears. | Stop; do not commit/paste the packet; human redacts/remediates outside Ralph/Hermes and may resubmit. |
| `not-run-by-human` | Packet indicates the live canary was not executed by an accountable human. | Template remains PREP only; no SB-5 claim. |

A structurally valid candidate packet is still not SB-6. SB-6 processing requires a separate human statement that the redacted SB-5 evidence is approved for SB-6 review.

## 4. Required human-supplied/redacted fields

The validator expects a human-supplied packet with these fields. Ralph/Hermes must not invent or infer missing values.

| Field | Required | Allowed local check | Fail-closed condition |
|---|---:|---|---|
| `evidence_package_id` | yes | Non-empty opaque id; no raw PII/URL/secret. | Missing or contains forbidden content. |
| `human_operator_ref` | yes | Role/name reference or approval id, redacted as required. | Missing or raw private contact data. |
| `operator_approval_ref` | yes | Non-empty approval reference. | Missing or not tied to accountable authority. |
| `human_run_attestation` | yes | Explicit statement that the human, not Ralph/Hermes, ran the canary. | Missing, false, or ambiguous. |
| `backend_environment_label` | yes | Label only. | Raw hostname/URL when policy forbids it. |
| `endpoint_ref_redacted` | yes | Hash/config key/reference only. | Raw URL, query string, username/password, cookie, or token. |
| `credential_ref_id` | yes | Reference id only. | Raw credential/token/key/password/cookie. |
| `credential_status` | yes | One of `present`, `scoped`, `expired`, `missing`, `unknown`. | Unsupported token or raw credential material. |
| `run_started_at_utc` | yes | UTC timestamp shape, e.g. `YYYY-MM-DDTHH:MM:SSZ`. | Missing or non-UTC-shaped timestamp. |
| `run_completed_at_utc` | yes | UTC timestamp shape. | Missing or earlier-than-start if ordering is checkable. |
| `command_transcript_redacted` | yes | Path/excerpt exists locally if path is provided; text remains redacted. | Missing, raw endpoint/secret/PII, or indicates Ralph executed live command. |
| `manifest_schema_version` | yes | Non-empty schema token, expected `0.1.0` until superseded. | Missing or incompatible without failure summary. |
| `manifest_sha256` | yes | `sha256:<64-hex>` or `<64-hex>` digest shape. | Missing, malformed, or mismatched when comparison is possible. |
| `submission_snapshot_sha256` | yes | SHA-256 digest shape. | Missing or malformed. |
| `workspace_checkpoint_sha256` | yes | SHA-256 digest shape. | Missing or malformed. |
| `student_id_hash` | yes | `sha256:<64-lower-hex>` or `fnv1a64:<16-lower-hex>`. | Raw student id/name/email/roster id or malformed hash. |
| `backend_receipt_id_redacted` | yes | Receipt id/hash/reference only. | Missing or raw private data. |
| `backend_receipt_status` | yes | One of `accepted`, `manual_review`, `rejected`. | Unsupported status. |
| `authoritative_received_at_utc` | conditional | Required when backend returned a receipt time; UTC shape. | Missing for accepted receipt or non-UTC-shaped. |
| `accepted_manifest_sha256` | conditional | Required for `accepted` or `manual_review`; digest shape. | Missing/malformed or differs from `manifest_sha256` when accepted. |
| `server_policy_version` | yes | Non-empty version/id only. | Missing or exposes secret/internal config. |
| `backend_audit_event_ids_redacted` | yes | Redacted ids/hashes only. | Missing or raw audit payload/PII. |
| `client_audit_correlation_id` | yes | Opaque correlation id. | Missing or raw PII/secret. |
| `receipt_validation_result` | yes | One of `valid`, `invalid`, `not-run-by-ralph`, `not-collected`. | Unsupported token; `valid` without accepted receipt/hash consistency. |
| `failure_summary` | conditional | Required for non-accepted, missing, invalid, or redaction-failed results. | Missing when required or contains forbidden content. |
| `human_acceptance_boundary` | yes | One of `candidate-only`, `approved-for-sb6-review`. | Missing, ambiguous, or claims SB-6 without approval. |
| `redaction_attestation` | yes | Explicit no-raw-secret/no-PII statement. | Missing or contradicted by packet contents. |

## 5. Local fail-closed checks

The packet fails closed if any check below fails:

1. no `human_run_attestation` or the attestation suggests Ralph/Hermes ran the live canary;
2. required fields are missing and not explicitly explained as `not-collected` after a failure mode;
3. any raw endpoint URL, query string, authorization header, bearer token, cookie, API key, SSH private key, password, credential-bearing URL, GitHub PAT-like token, Slack token-like token, AWS key-like token, or PEM block appears;
4. any raw student identifier, raw email, roster id, account id, or student name appears outside approved redacted/hash fields;
5. digest fields are missing or malformed;
6. `backend_receipt_status=accepted` but `accepted_manifest_sha256` is absent, malformed, or locally inconsistent with `manifest_sha256` when both are provided in the same format;
7. `receipt_validation_result=valid` while receipt status is not `accepted`;
8. `credential_status` is `expired`, `missing`, or `unknown` without a failure summary and candidate-only boundary;
9. `human_acceptance_boundary=approved-for-sb6-review` is claimed without an explicit human approval reference; `candidate-only` remains the valid default for local Ralph/Hermes review packets that do not claim SB-6 readiness;
10. any packet text claims production rollout, deployment, release, DEMO-1 acceptance, official grading/submission reliance, or automatic `pushed` to `confirmed` promotion.

## 6. Redaction rules

Before the packet is provided to Ralph/Hermes or committed:

1. replace raw HTTP/HTTPS/SSH endpoints with endpoint references, hashes, or configuration keys;
2. remove query strings, bearer tokens, cookies, authorization headers, API keys, SSH private keys, passwords, and credential-bearing URLs;
3. replace raw student identifiers, emails, names, roster ids, and account ids with approved hashes or redacted labels;
4. preserve non-secret fields needed for validation: hashes, schema versions, timestamps, status codes, reason codes, server policy versions, and redacted audit ids;
5. keep unredacted transcripts outside the repository under accountable human control;
6. do not paste raw evidence into Ralph/Hermes chat for redaction assistance.

## 7. Non-claims

This template does not claim or authorize:

- SB-5 execution, pass, acceptance, or backend availability;
- SB-6 accepted-constrained server-backed receipt evidence;
- closure of `EDUOPS-DEC-M5-AUTH-SPEC-DEFERRED` or any production authorization policy;
- live network, credential, GitHub, backend, keychain, DNS, or HTTP action by Ralph/Hermes;
- official academic submission, grading, or lateness determination;
- production deployment, server provisioning, release, installer, publication, or DEMO-1 acceptance;
- automatic local-state promotion from `pushed` to `confirmed`.

## 8. Human-provided packet skeleton

```yaml
sb5_live_canary_evidence_packet:
  evidence_package_id: "<redacted-id>"
  human_operator_ref: "<role-or-approval-ref>"
  operator_approval_ref: "<approval-ref>"
  human_run_attestation: "I attest that the live canary was executed by an accountable human outside Ralph/Hermes."
  backend_environment_label: "<env-label>"
  endpoint_ref_redacted: "<endpoint-ref-hash-or-config-key>"
  credential_ref_id: "<credential-reference-id-not-secret>"
  credential_status: "<present|scoped|expired|missing|unknown>"
  run_started_at_utc: "<YYYY-MM-DDTHH:MM:SSZ>"
  run_completed_at_utc: "<YYYY-MM-DDTHH:MM:SSZ>"
  command_transcript_redacted: "<path-or-redacted-excerpt>"
  manifest_schema_version: "0.1.0"
  manifest_sha256: "sha256:<64-lower-hex>"
  submission_snapshot_sha256: "sha256:<64-lower-hex>"
  workspace_checkpoint_sha256: "sha256:<64-lower-hex>"
  student_id_hash: "<sha256:64-lower-hex|fnv1a64:16-lower-hex>"
  backend_receipt_id_redacted: "<receipt-id-or-hash>"
  backend_receipt_status: "<accepted|manual_review|rejected>"
  authoritative_received_at_utc: "<timestamp-or-not-collected>"
  accepted_manifest_sha256: "sha256:<64-lower-hex-or-not-collected>"
  server_policy_version: "<policy-version>"
  backend_audit_event_ids_redacted:
    - "<audit-id-or-hash>"
  client_audit_correlation_id: "<correlation-id>"
  receipt_validation_result: "<valid|invalid|not-run-by-ralph|not-collected>"
  failure_summary: "<required-if-any-failure-or-non-accepted-status>"
  human_acceptance_boundary: "<candidate-only|approved-for-sb6-review>"
  redaction_attestation: "No raw secrets, credential-bearing URLs, cookies, bearer tokens, private keys, raw student ids, raw emails, or raw endpoint query strings are included."
```

## 9. Ralph/Hermes report-back shape

A fixture-local helper may be used for passive JSON packet validation:

```bash
node apps/desktop-ui/scripts/sb5-evidence-packet-validate.mjs <path-to-redacted-sb5-evidence-packet.json>
```

The helper reads only the supplied local JSON file, emits one JSON report line, and does not run live HTTP/network/DNS/socket/GitHub commands, look up credentials, mutate submission state, or promote SB-5/SB-6 claims. It is validated by `apps/desktop-ui/tests/sb5-evidence-packet-validate.test.mjs` and implements bounded structural, redaction, digest, timestamp, receipt-consistency, schema-token, human-attestation, and forbidden-claim checks for already-redacted packets. It does not collect missing live evidence, verify credentials, reconstruct endpoints, or convert candidate evidence into SB-5/SB-6 acceptance.

When Ralph/Hermes reviews a supplied packet, report back in this shape without adding unverified claims:

```text
SB-5 evidence validation report (local/passive)
- source: <file path or redacted excerpt label>
- validator_boundary: no live HTTP/network/DNS/socket/GitHub/credential lookup was performed
- required_fields: <pass|fail> (<missing-fields-or-none>)
- redaction_scan: <pass|fail> (<finding-types-or-none>)
- digest_shape_checks: <pass|fail> (<finding-types-or-none>)
- timestamp_shape_checks: <pass|fail> (<finding-types-or-none>)
- receipt_consistency_checks: <pass|fail|not-checkable> (<finding-types-or-none>)
- human_run_attestation: <present|missing|ambiguous>
- human_acceptance_boundary: <candidate-only|approved-for-sb6-review|missing|ambiguous>
- disposition: <candidate-valid-for-human-review|candidate-incomplete|candidate-failed-closed|candidate-rejected-redaction|not-run-by-human>
- sb5_claim: <not-claimed|candidate-only-human-reviewable>
- sb6_claim: <not-accepted|eligible-for-human-approved-sb6-review-only-if-approved>
- non_claims: no official grading/submission reliance, no deployment/release/DEMO acceptance, no credential/backend/GitHub authority, no automatic pushed-to-confirmed promotion
```

If no human-provided evidence package exists, the only valid report is: `SB-5 evidence not supplied; no validation performed; SB-5 and SB-6 remain unaccepted.`
