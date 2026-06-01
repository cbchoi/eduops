---
title: Server-backed Submission Roadmap
version: 0.1.2
status: draft-plan
created: 2026-06-01
owner: develop
quality_context: ISO 9001 draft documented information
traceability:
  upstream:
    - SWENG-EDUTECH-STATE-TABLES
    - SWENG-EDUTECH-REPO-WORKFLOW
    - SWENG-EDUTECH-ACM
    - EDUOPS-M5-AUTH-SPEC-BLOCKER
    - EDUOPS-M5-SLICE-D-ASSIGNMENT-SUBMISSION-EVIDENCE
---

# Server-backed Submission Roadmap

## 1. Purpose

This roadmap defines a controlled path from the existing fixture-local M5 assignment/submission state machine to a future server-backed submission receipt claim. It is a planning and Ralph-control artifact. It does not authorize live network calls, credential lookup, GitHub mutation, repository administration, production backend deployment, or official submission-state promotion.

The target product outcome is a submission flow in which a local student workspace checkpoint becomes a queued submission, a transport adapter delivers a bounded manifest to an approved backend endpoint, and the backend returns an authoritative receipt that can promote the local submission state from `pushed` to `confirmed` only after manifest validation.

## 2. Current baseline

The current repository already contains fixture-local foundations:

- `docs/02-design-planning/state-machine-implementation-tables.md` §4 distinguishes `queued`, `pushed`, and `confirmed`; `confirmed` requires `backend.confirm_receipt` and manifest validation.
- `docs/02-design-planning/state-machine-implementation-tables.md` §6 defines `authoritative_received_at` as backend confirmation time for fake/local beta and future server-backed flows.
- `docs/02-design-planning/repository-permission-workflow.md` §6 describes the student submission workflow and submission metadata shape.
- `docs/06-implementation/m5-slice-d-assignment-submission-evidence.md` accepts the existing M5 scope only as fixture-local and explicitly excludes live GitHub push and server-backed submission receipt.
- `docs/06-implementation/m5-auth-spec-blocker.md` records `EDUOPS-DEC-M5-AUTH-SPEC-DEFERRED`; production scoped authorization and server-backed receipt remain blocked until an authorized human owner closes the policy/specification gap.

## 3. Claim ladder

| Level | Claim | Required evidence | Ralph authority |
|---|---|---|---|
| SB-0 | Roadmap and queue are controlled. | This roadmap, `ralph.md` queue rows, docs validation. | Allowed as docs/control. |
| SB-1 | Authorization specification is accepted for local-safe implementation. | `authorization-implementation-specification.md`, decision record closing or superseding `EDUOPS-DEC-M5-AUTH-SPEC-DEFERRED`, STD/RTM references. | Requires owner-policy authority; Ralph may draft only after explicit authority. |
| SB-2 | Backend receipt manifest contract is specified. | HOW-level manifest/envelope spec defining request, response, receipt validation, denial codes, redaction, canonical JSON, and fake/local adapter semantics. | Allowed as docs/control after SB-1 or as a non-authoritative draft with explicit blocker wording. |
| SB-3 | Fixture-local backend receipt simulator is implemented. | RED/GREEN tests for queued→pushed→confirmed using fake/local backend response only. | Allowed after SB-2, no network. |
| SB-4 | Server adapter boundary is implemented behind a fail-closed interface. | Tests proving network-disabled default, credential-reference-only configuration, timeout/retry/error mapping, and no state promotion without validated receipt. | Local-safe implementation allowed only with mock/fake transport. |
| SB-5 | User-executed live server-backed canary produces a receipt. | Human-run command transcript or evidence package with redacted endpoint/credential references and validated manifest/receipt. | User-managed; Ralph must not execute live network or credential lookup. |
| SB-6 | Accepted-constrained server-backed submission receipt claim. | Human approval of SB-5 evidence plus STD/RTM/evidence summary update preserving scope limits. | Docs/control processing allowed after human-provided evidence. |

## 4. Work packages

### SB-0 — Roadmap and Ralph queue seed

1. Add this roadmap and link it from `docs/README.md` and `docs/INDEX.md`.
2. Add Ralph queue rows that select the next safe planning task.
3. Validate docs links, JSON parsing, `git diff --check`, and `npm run m0:check`.

### SB-1 — Scoped authorization specification closure

1. Author or import an owner-approved `docs/02-design-planning/authorization-implementation-specification.md` covering the items listed in `m5-auth-spec-blocker.md` §4.
2. Add a decision record in `docs/05-decisions/` that closes or supersedes `EDUOPS-DEC-M5-AUTH-SPEC-DEFERRED` for the specific local-safe server-backed submission path.
3. Update STD/RTM references to identify the specification as the acceptance source.

Stop condition: if owner-policy authority is not present, Ralph records a controlled stop and does not invent the authorization policy.

### SB-2 — Backend receipt manifest and transport contract

1. Define `SubmissionReceiptManifest` canonical JSON fields: schema version, course id, assignment id, redacted student/workspace identifiers, assignment version, workspace checkpoint hash, submission snapshot hash, submitted-at time, client diagnostics, and audit correlation id.
2. Define `BackendReceipt` fields: receipt id, authoritative received time, accepted manifest hash, server policy version, status (`accepted`, `manual_review`, `rejected`), denial/review reason, and audit event ids.
3. Define fail-closed validation rules: schema version mismatch, non-canonical JSON, missing required fields, hash mismatch, non-UTC authoritative time, unsupported status, raw secret/URL credential, and PII outside approved redacted/hash fields.
4. Define transport adapters: fake/local simulator, mock HTTP replay, and future live HTTP client. The live client remains disabled by default and requires user-executed authority.

### SB-3 — Fixture-local simulator implementation

1. Write RED tests for a fake backend receipt simulator that accepts a canonical manifest and returns a deterministic receipt.
2. Implement the smallest domain/service code needed to keep `queued`, `pushed`, and `confirmed` distinct.
3. Assert that `confirmed` is unreachable unless the receipt validates against the manifest hash and policy version.
4. Run focused Rust tests and `npm run m0:check`.

### SB-4 — Fail-closed server adapter boundary

1. Add adapter configuration types that carry endpoint references and credential reference ids without resolving credentials.
2. Add mock transport tests for timeout, 4xx/5xx, malformed JSON, replayed receipt id, hash mismatch, manual-review response, and rejected response.
3. Prove network-disabled default behavior in tests.
4. Preserve no live external action in all automated validations.

### SB-5 — User-executed live canary packet

The candidate PREP templates are [Server-backed submission live canary runbook template](server-backed-submission-live-canary-runbook.md) and [Server-backed submission live canary evidence validation template](server-backed-submission-live-canary-evidence-validation-template.md). They are docs/control only and do not mean the canary has run, been validated, or been accepted.

1. Produce a user-run command block and evidence template.
2. Require the user to provide endpoint, credential configuration, and execution environment outside Ralph.
3. Require redaction of endpoint secrets, tokens, query strings, and credential-bearing URLs.
4. Accept only evidence that contains a receipt package, manifest hash, server policy version, and human approval boundary.
5. Validate any human-supplied evidence fail-closed using only local/passive checks; Ralph/Hermes does not run the live canary, perform credential lookup, contact the backend, or accept SB-6 without explicit human evidence and approval.

### SB-6 — Accepted-constrained server-backed submission receipt evidence

1. Parse and validate the human-provided evidence package locally.
2. Update an evidence summary under `docs/06-implementation/`.
3. Update STD/RTM rows to credit the accepted-constrained server-backed receipt claim.
4. Preserve non-claims for production scale, grading/evaluation authority, repository administration, release/installer, and broad live operations.

## 5. Non-claims and boundaries

This roadmap does not authorize:

- live HTTP, GitHub, credential, keychain, SSH, token, or repository-administration actions;
- production backend deployment or server provisioning;
- installer, release, push, publication, or DEMO-1 acceptance;
- official academic submission or grading reliance without accountable human review;
- persistence or display of raw student identifiers beyond controlled redacted/hash fields;
- state promotion from local fake/mock evidence to official server-backed confirmation.

## 6. Next Ralph action

The next safe Ralph action after this roadmap is accepted is `SERVER-BACKED-SUBMISSION-ROADMAP-GATE`, followed by a queue-refill checkpoint that selects either:

1. SB-1 owner-authority capture and authorization-specification closure if the user supplies policy authority; or
2. SB-2 non-authoritative backend receipt manifest contract draft that explicitly preserves the SB-1 blocker; or
3. a controlled stop if the next step would require live network, credential, or policy authority.
