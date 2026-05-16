---
title: HISYS EduOps Platform Index
document_id: SWENG-EDUTECH-INDEX
version: 2.4.0
status: draft
date: 2026-05-14
owner: pre-develop
quality_context: ISO 9001 draft documented information
---

# Controlled Draft Index

| Category | Document | Purpose |
|---|---|---|
| Requirements | [Requirements record](01-requirements/requirements-record.md) | Product-level design inputs and acceptance criteria |
| Requirements | [Requirements analysis](01-requirements/requirements-analysis.md) | Detailed analysis of Windows/Linux desktop, GitHub-first, C/C++ evaluation, student management, modes, scenarios, and LMS-excluded baseline |
| Requirements | [Implementation requirements gap register](01-requirements/implementation-requirements-gap-register.md) | Candidate implementation requirements not yet fully promoted into SRS/IDD/STD |
| Requirements | [Requirements breakdown structure](01-requirements/requirements-breakdown-structure.md) | Systematic grouping of student lifecycle, operating modes, and derived requirements |
| Requirements | [Requirements traceability matrix](01-requirements/requirements-traceability-matrix.md) | SRS-to-design-to-test matrix and TDD readiness status for every FR/NFR row |
| Requirements | [Development constraints](01-requirements/development-constraints.md) | Desktop, Windows, GitHub, student-management, C/C++ toolchain, privacy, repository, and release constraints |
| Research analysis | [Classroom benchmark analysis](00-research-analysis/classroom-benchmark-analysis.md) | GitHub Classroom and Google Classroom benchmark for course/student-management efficiency and EduOps differentiation |
| Research analysis | [Claude implementation requirements gap review](00-research-analysis/claude-implementation-requirements-gap-review.md) | Claude read-only review of missing, misclassified, or under-specified implementation requirements |
| Research analysis | [Claude configuration requirements review](00-research-analysis/claude-configuration-requirements-review.md) | Claude developer-perspective review of missing configuration contracts before beta implementation |
| Research analysis | [Requirements consistency review](00-research-analysis/requirements-consistency-review.md) | Read-only review of requirement contradictions, stale open questions, section/control defects, and recommended cleanup actions |
| Research analysis | [SRS traceability and TDD readiness review](00-research-analysis/srs-traceability-tdd-readiness-review.md) | Review of whether SRS supports exact traceability and test-first implementation |
| Research analysis | [Beta readiness evaluator loop record](00-research-analysis/beta-readiness-evaluator-loop.md) | Claude/Codex evaluator loop approving SLICE-A beta-directed development start after P0 contract closure |
| Research analysis | [Claude design milestone analysis](00-research-analysis/claude-design-milestone-analysis.md) | Claude Code read-only advisory review of current design documents and milestone structure |
| Research analysis | [Codex demo UI readiness analysis](00-research-analysis/codex-demo-ui-readiness-analysis.md) | Codex read-only advisory review of whether the milestone structure can produce a demonstrable desktop UI |
| Research analysis | [Claude demo UI readiness validation](00-research-analysis/claude-demo-ui-readiness-validation.md) | Claude Code read-only validation of the Codex UI-readiness verdict and M1A corrective gate |
| Research analysis | [Hisys codebase analysis](00-research-analysis/hisys-codebase-analysis.md) | Hisys codebase-domain run and advisory implementation-readiness synthesis for the EduOps develop repository |
| Research analysis | [Full source-inspection decision pass](00-research-analysis/full-source-inspection-decision-pass.md) | Full local tree/source/document inspection decision pass returning `NO_GO_FOR_EXECUTABLE_UI_DEMO` until M0 scaffold exists |
| Design planning | [Design and development plan](02-design-planning/design-and-development-plan.md) | Design stages, responsibilities, review gates, and outputs |
| Design planning | [Service concept](02-design-planning/service-concept.md) | Initial architecture and workflow concept |
| Design planning | [Git-backed Notion-style assignment concept](02-design-planning/git-backed-notion-assignment-concept.md) | Document-first branch-based concept model and repository structures |
| Design planning | [Repository permission and assignment workflow](02-design-planning/repository-permission-workflow.md) | Permission model, sync workflow, submission branch, update model, and conflict prevention |
| Design planning | [Data API and document model](02-design-planning/data-api-document-model.md) | Database, API, document, validation, module, and tech-stack analysis |
| Design planning | [Fast native desktop UI baseline](02-design-planning/fast-native-desktop-ui-baseline.md) | conditional Next.js/web-stack allowance, fast UI principles, performance expectations, platform-specific UI allowance, and open UI implementation questions |
| Design planning | [Graph table image rendering profile](02-design-planning/graph-table-image-rendering-profile.md) | Controlled rendering contract for graphs, tables, images, fallbacks, evidence, and verification fixtures |
| Design planning | [Role-separated UI and feature model](02-design-planning/role-separated-ui-feature-model.md) | Distinct student, instructor/professor, TA, and admin UI surfaces, permissions, and feature sets |
| Design planning | [Rendering engine strategy](02-design-planning/rendering-engine-strategy.md) | Conditional Next.js/web technology stance and HTML5/SVG/Canvas/WebGL/custom-renderer strategy |
| Design planning | [Rendering engine cost and reuse analysis](02-design-planning/rendering-engine-cost-reuse-analysis.md) | Cost/time/reuse estimate for rendering adapter, reusable core, and full custom engine options |
| Design planning | [Classroom efficiency optimization plan](02-design-planning/classroom-efficiency-optimization-plan.md) | Workflow/UI/fixture plan for Google-Classroom-like course management, GitHub-Classroom-like evidence, and EduOps local-first controls |
| Design planning | [Student knowledge system and export profile](02-design-planning/student-knowledge-export-profile.md) | Notion-style assignment execution, student-owned knowledge-system formation, and controlled DOCX/HWP/HWPX export profile |
| Design planning | [Notion-style editing requirements profile](02-design-planning/notion-style-editing-requirements-profile.md) | Controlled editor requirements for block editing, autosave, validation, Git evidence, Korean IME, export round-trip, and role/path permissions |
| Design planning | [Software design description](02-design-planning/software-design-description.md) | Architecture, components, state model, repository topology, and SRS-to-design mapping |
| Design planning | [Interface design description](02-design-planning/interface-design-description.md) | Logical interfaces for course, roster, assignment, workspace, rendering, submission, evaluation, feedback, audit, and override |
| Design planning | [Student UI workflow specification](02-design-planning/student-ui-workflow-spec.md) | Student-focused dashboard, assignment, workspace, validation, submit, feedback, and sync flows |
| Design planning | [Instructor UI workflow specification](02-design-planning/instructor-ui-workflow-spec.md) | Instructor/professor course, roster, authoring, publication, monitoring, review, feedback, export, and recovery flows |
| Design planning | [Role permission matrix](02-design-planning/role-permission-matrix.md) | Role and scope permissions for student, instructor, TA, admin, evaluator, and sync worker |
| Design planning | [Access control and authorization model](02-design-planning/access-control-authorization-model.md) | Scoped RBAC/policy model, protected resources, authorization decision records, and access-control fixture requirements |
| Design planning | [Technology stack decision record](02-design-planning/technology-stack-decision-record.md) | Accepted Windows/Linux desktop-first/local-first beta stack and closure for DEC-009/DEC-010 |
| Design planning | [Canonical domain IDL](02-design-planning/canonical-domain-idl.md) | Schema-like Course, roster, assignment, document, submission, evaluation, export, audit, and diagnostic records |
| Design planning | [Process topology and IPC contract](02-design-planning/process-topology-and-ipc-contract.md) | Desktop shell, local backend, worker, adapter, persistence layers and command/query envelope |
| Design planning | [Module and package layout](02-design-planning/module-and-package-layout.md) | Planned source tree, package ownership, dependency direction, and forbidden dependencies |
| Design planning | [Internal API contract](02-design-planning/internal-api-contract.md) | First beta command/query signatures, result envelope, error model, audit and idempotency fields |
| Design planning | [State machine implementation tables](02-design-planning/state-machine-implementation-tables.md) | Code-authoritative transition tables for lifecycle, assignment, submission, conflicts, and time |
| Design planning | [Configuration contract](02-design-planning/configuration-contract.md) | Configuration hierarchy, schema, workspace-root, profiles, migration, and audit contract |
| Design planning | [Credential storage contract](02-design-planning/credential-storage-contract.md) | OS-protected credential-reference, rotation, revocation, and no-raw-secret contract |
| Design planning | [Usage scenarios](02-design-planning/usage-scenarios.md) | End-to-end user scenarios starting from student registration |
| V&V | [Verification and validation plan](03-verification-validation/verification-validation-plan.md) | Planned evidence for requirements and scenario/risk controls |
| V&V | [Software test description](03-verification-validation/software-test-description.md) | Concrete fixture test cases and requirements-to-test traceability |
| V&V | [Fixture corpus and harness plan](03-verification-validation/fixture-corpus-and-harness-plan.md) | SLICE-A/B/C local fixture gates, deterministic privacy-safe fixtures, and artifact outputs |
| V&V | [Configuration fixture plan](03-verification-validation/configuration-fixture-plan.md) | Deterministic config merge, secret leak, migration, invalid-config, and offline isolation gates |
| V&V | [UI shell demonstration test cards](03-verification-validation/ui-shell-demo-test-cards.md) | Tauri/WebView2 shell launch, IPC, SLICE-A UI action, evidence-view, and no-live-action test cards |
| V&V | [Demonstration usage scenarios](03-verification-validation/demonstration-usage-scenarios.md) | Presenter-facing M1A and DEMO-1 usage scenarios, screen flows, evidence expectations, and non-claims |
| V&V | [Working demonstration and evidence plan](03-verification-validation/working-demonstration-evidence-plan.md) | Controlled demo levels, DEMO-1 script, evidence package layout, and acceptance criteria for showing EduOps works |
| Implementation | [Productization roadmap](06-implementation/productization-roadmap.md) | Increment plan from local fixture MVP through GitHub clone-only integration |
| Implementation | [Implementation milestones](06-implementation/implementation-milestones.md) | Claude/Codex-reviewed M0..M8 implementation milestone structure with M1A UI shell demonstration gate |
| Implementation | [M0 source scaffold evidence](06-implementation/m0-source-scaffold-evidence.md) | TDD evidence and validation commands for the initial Rust/npm/fixture source scaffold |
| Implementation | [M1 SLICE-A local skeleton evidence](06-implementation/m1-slice-a-local-skeleton-evidence.md) | Gate result and controlled evidence summary for `GATE-SLICE-A-LOCAL-SKELETON` |
| Implementation | [M1A local UI shell prerequisite evidence](06-implementation/m1a-local-ui-shell-prerequisite-evidence.md) | Local UI shell prerequisite evidence and checkpoint record before full desktop gate closure |
| Implementation | [M1A desktop gate closure evidence](06-implementation/m1a-desktop-gate-closure-evidence.md) | Accepted Linux desktop evidence and blocker review for `GATE-UI-SHELL-DEMO-SLICE-A` |
| Implementation | [M2 configuration and credential reference evidence](06-implementation/m2-configuration-credential-evidence.md) | Gate result and controlled evidence summary for deterministic configuration merge, credential references, invalid-config fail-safe behavior, and offline zero-call fixtures |
| Implementation | [M3 editor adapter bridge specification gap closure](06-implementation/m3-bridge-spec-blocker.md) | Recorded blocker deferring editor adapter bridge specification and constraining the M3 gate scope to canonical domain/storage/projection acceptance only |
| Implementation | [M3 SLICE-B canonical document gate evidence](06-implementation/m3-slice-b-canonical-document-evidence.md) | Constrained-scope gate result and controlled evidence summary for canonical block document, operation journal replay, local materialization, and Korean code/table projection |
| Implementation | [M4 SLICE-C roster, identity, and workspace gate evidence](06-implementation/m4-slice-c-roster-identity-workspace-evidence.md) | Constrained-scope gate result and controlled evidence summary for deterministic roster import with PII-safe redaction, identity binding lifecycle with override evidence, local workspace provisioning, and default-deny cross-student access-control isolation |
| Implementation | [M5 scoped submission and review authorization specification gap closure](06-implementation/m5-auth-spec-blocker.md) | Recorded blocker deferring scoped submission/review authorization implementation specification and constraining the M5 gate scope to fixture-local assignment publication, submission state-machine, and repository conflict guard |
| Implementation | [M5 SLICE-D assignment publication, submission, and repository conflict gate evidence](06-implementation/m5-slice-d-assignment-submission-evidence.md) | Constrained-scope gate result and controlled evidence summary for deterministic assignment release/version, submission state machine with distinct queued/pushed/confirmed states, and repository conflict guard rejecting assignment-update writes outside `assignment/**` |
| Implementation | [M6 evaluation runner I/O contract specification gap closure](06-implementation/m6-runner-io-spec-blocker.md) | Historical blocker record for the M6 runner I/O contract; superseded by the accepted fixture-local contract. |
| Implementation | [M6 SLICE-E advisory C/C++ runner gate evidence](06-implementation/m6-slice-e-advisory-cpp-runner-evidence.md) | Constrained-scope gate result and controlled evidence summary for fixture-local advisory runner I/O, command-plan derivation, evidence-manifest canonicalization, and sandbox policy boundary; no host process execution, no real compiler invocation, no live external action |
| Implementation | [M7 SLICE-F GitHub clone-only adapter gate evidence](06-implementation/m7-slice-f-github-clone-only-evidence.md) | Constrained-scope gate result and controlled evidence summary for fixture-local GitHub adapter mode-gate enumeration, privacy naming evaluation, and clone-evidence envelope with credential-leakage scanning; no live GitHub action, no real network call, no clone-readonly approval, no submission-state promotion |
| Implementation | [M7 mock-http fixture replay gate evidence](06-implementation/m7-mockhttp-evidence.md) | Constrained-scope gate result and controlled evidence summary for fixture-local mock HTTP scenario/response/retry-policy type contract, deterministic retry/backoff replay producing canonical-JSON `GitHubMockReplayEvidence`, and clone-readonly/privacy-naming/raw-secret fail-closed safety guards; no live GitHub readiness, real network round-trip, clone-readonly approval, credential lookup, production retry tuning, or submission/provisioning state promotion |
| Implementation | [M7 clone-readonly integration-point gate evidence](06-implementation/m7-clone-readonly-evidence.md) | Constrained-scope gate result and controlled evidence summary for fixture-local clone-readonly allowlist/approval/credential-status/dry-run-plan integration point with hardcoded non-mutation literals and fail-closed safety guards; live `clone-readonly` execution remains separately approved by a human-executed runbook |
| Implementation | [M7 clone-readonly approval workflow UX gate evidence](06-implementation/m7-approval-ux-evidence.md) | Constrained-scope gate result and controlled evidence summary for fixture-local `ApprovalWorkflowViewModel` state model and deterministic clone-readonly approval review screen render with hardcoded no-live flags, redacted source-hash/credential-fingerprint display, role/status-driven enabled/disabled decision controls, accessibility labels, and pre-render raw-secret/raw-URL/email/long-digit rejection; no real human approval workflow deployment, real credential resolution, live GitHub action, or DEMO-1 acceptance |
| Design | [Professor CSV roster + repository URL intake specification](02-design-planning/professor-csv-intake-specification.md) | Constrained fixture-local HOW-level spec for professor-mode CSV intake adding `github_repository_url` to the roster schema; redaction to FNV-1a 64 source-URL hash, PII redaction, deterministic canonical JSON + SHA-256 manifest evidence, fail-closed pre-parse and post-construction raw-secret/URL scans; no live HTTPS/SSH probe, real `git clone`, credential resolution, repository administration, or DEMO-1 acceptance |
| Implementation | [M7 professor CSV roster + repository URL intake gate evidence](06-implementation/m7-prof-csv-intake-evidence.md) | Constrained-scope gate result and controlled evidence summary for fixture-local `intake_professor_csv` parser with PROF_CSV_* rejection codes, FNV-1a 64 source-URL envelope, PII SHA-256 redaction, hardcoded no-live flags, sorted-key canonical JSON + SHA-256, and `scan_professor_csv_evidence_for_raw_secrets` post-construction scan; no live HTTPS/SSH probe, real `git clone`, credential resolution, repository administration, real CSV upload UI, or DEMO-1 acceptance |
| Implementation | [M7 professor CSV byte parser gate evidence](06-implementation/m7-prof-csv-intake-byte-evidence.md) | Constrained-scope gate result and controlled evidence summary for fixture-local `intake_professor_csv_from_bytes` byte→row parser with UTF-8 decode (`PROF_CSV_INVALID_UTF8`), header validation (`PROF_CSV_HEADER_MISSING`/`PROF_CSV_UNKNOWN_COLUMN_REJECTED`/`PROF_CSV_DUPLICATE_HEADER_COLUMN`/`PROF_CSV_REQUIRED_COLUMN_MISSING`), Hangul NFC composition across every text-bearing field, pre-decode byte-stream `scan_csv_bytes_for_raw_secrets` rejecting PAT-prefix / URL-credential-form with `PROF_CSV_RAW_SECRET_REJECTED`, and delegation to the row-input pipeline; no full-Unicode NFC, no RFC 4180 quoted-string grammar, no live HTTPS/SSH probe, real `git clone`, credential resolution, repository administration, real CSV upload UI, or DEMO-1 acceptance |
| Implementation | [M7 professor CSV byte parser RFC 4180 grammar gate evidence](06-implementation/m7-prof-csv-intake-byte-rfc4180-evidence.md) | Constrained-scope gate result and controlled evidence summary for fixture-local `parse_rfc4180_records` private state-machine helper (BetweenFields/Unquoted/Quoted/QuotedAfterQuote) supporting double-quoted fields, embedded commas / CRLF, the `""` escape, `PROF_CSV_UNCLOSED_QUOTED_FIELD` rejection on unclosed quotes, and `PROF_CSV_QUOTED_FIELD_TRAILING_GARBAGE` rejection on trailing characters after a closing quote; refactored `intake_professor_csv_from_bytes` to delegate to the new parser while preserving pre-decode `scan_csv_bytes_for_raw_secrets` firing order, all existing rejection codes, NFC normalization, and row-input pipeline delegation; no full-Unicode NFC, no SSH PEM blob / password-form detection, no legacy `\r`-only terminator, no live HTTPS/SSH probe, real `git clone`, credential resolution, repository administration, real CSV upload UI, or DEMO-1 acceptance |
| Implementation | [M7 professor CSV byte parser error-message redaction audit gate evidence](06-implementation/m7-prof-csv-intake-byte-error-msg-audit-evidence.md) | Constrained-scope gate result and controlled evidence summary for fixture-local error-message redaction audit over every `PROF_CSV_*` rejection code reachable through `intake_professor_csv_from_bytes`, asserting top-level and row-level messages do not echo offending source-byte substrings; no live HTTPS/SSH probe, real `git clone`, credential resolution, repository administration, real CSV upload UI, or DEMO-1 acceptance |
| Implementation | [M7 approval UX predecessor reference integration gate evidence](06-implementation/m7-approval-ux-intake-link-evidence.md) | Constrained-scope gate result and controlled evidence summary for fixture-local approval workflow VM extension with optional `professorCsvIntakeEvidenceId`/`cloneReadonlyDryRunPlanId` predecessor reference fields plus defensive guards rejecting raw repository URL / email / GitHub PAT / URL-credential substrings, and conditional `<section data-predecessor-references="true">` block nested inside the no-live-action section with `<dl>`/`<dt data-kind=...>`/`<dd>` rows; no live GitHub action, real credential resolution, real network, real `git clone`/`fetch`/`push`/`ls-remote`, repository administration, notification delivery, submission/provisioning state promotion, Tauri shell wiring, or DEMO-1 acceptance |
| Implementation | [M7 approval UX predecessor block accessibility hardening gate evidence](06-implementation/m7-approval-ux-predecessor-a11y-harden-evidence.md) | Constrained-scope gate result and controlled evidence summary for fixture-local interactive accessibility hardening audit over the predecessor evidence references block emitted by `apps/desktop-ui/src/approvalWorkflowRender.mjs`, covering the full 6 roles × 6 approval statuses × 4 predecessor combinations (144 outputs) with 9 structural HTML + accessibility invariants per output (block presence gating, section aria-label / data-predecessor-references attributes, single `<dl>` + heading, dt/dd pair count, data-kind values, intake-before-plan ordering, nested-inside-no-live-action structural placement, forbidden-pattern absence, byte-identical determinism); no production approval deployment, real credential resolution, live GitHub action, real network round-trip, real `git clone`/`fetch`/`push`/`ls-remote`, Tauri shell wiring of `renderApprovalWorkflowScreen`, end-to-end interactive accessibility audit, desktop screenshot capture, or DEMO-1 acceptance |
| Design | [Student pre-cloned local-checkout reader specification](02-design-planning/student-pre-cloned-local-checkout-reader-specification.md) | Constrained fixture-local HOW-level spec for the post-approval reader of a student-prepared local checkout under the per-student workspace boundary `<student-workspace>/local-checkouts/<repo-id>/`; defines `StudentLocalCheckoutReadRequest` input contract with approved dry-run plan id predecessor and `student_local_checkout` approval-mode gate, `STUDENT_LOCAL_CHECKOUT_*` rejection codes for path escape / read outside workspace / expected file missing / file size cap / invalid UTF-8 / raw secret / approval missing / not authorized, `StudentLocalCheckoutReadEvidence` envelope with hardcoded `local_checkout_read_executed=true` and all other no-live flags `false`, deterministic canonical JSON + SHA-256, FNV-1a 64 path/label hashes, pre-construction and post-construction raw-secret/path-escape scans; no real git clone/fetch/push/ls-remote, no network, no credential resolution, no repository administration, no real desktop file-picker UI, no submission/provisioning promotion, no evaluation authority, no DEMO-1 acceptance |
| Implementation | [M7 student pre-cloned local-checkout reader gate evidence](06-implementation/m7-student-local-checkout-reader-evidence.md) | Constrained-scope gate result and controlled evidence summary for fixture-local in-process student local-checkout reader `read_student_local_checkout` accepting `StudentLocalCheckoutReadRequest` with `audit_clone_readonly_plan_*` predecessor id and `approval_predecessor_mode="student_local_checkout"`, performing `std::fs::read` inside the per-student workspace boundary, applying FNV-1a 64 path/label redaction and per-file SHA-256, classifying content via leading-4096-byte heuristic, emitting deterministic sorted-key canonical JSON + in-crate SHA-256 `StudentLocalCheckoutReadEvidence` with hardcoded no-live literals; fail-closed safety guards include top-level rejection of approval-plan-missing / mode-mismatch / unknown-role / pre-construction request raw-secret scan, per-file rejection records for path-escape (lex-only) / expected-file-missing / metadata-based size-cap / invalid-UTF-8 / content-scan raw secret abort; no live HTTPS/SSH probe, real `git clone`/`fetch`/`push`/`ls-remote`, real credential resolution, repository administration, real desktop file-picker UI, real authorization-predecessor lookup, network call, submission/provisioning state promotion, evaluation-result authority, defensive READ_OUTSIDE_WORKSPACE canonical-path comparison duplicate, symlink-target inspection, strict not-symlink/not-device/not-directory file-kind check, post-construction evidence-text raw-secret scan, full-Unicode NFC, password-form key-value detection, SHA-256 source-URL audit hash upgrade, or DEMO-1 acceptance |
| Implementation | [M7 student pre-cloned local-checkout reader post-construction evidence scan gate evidence](06-implementation/m7-student-local-checkout-reader-evidence-scan-evidence.md) | Constrained-scope gate result and controlled evidence summary for fixture-local belt-and-suspenders `scan_local_checkout_evidence_for_raw_secrets` post-construction sweep walking every text-bearing field on the constructed `StudentLocalCheckoutReadEvidence` (schema_version, read_id, approved_dry_run_plan_id, FNV-1a 64 workspace/relative-repo path hashes, requested_by_role, requested_at_utc, canonical_json, evidence_sha256, every audit_event_id, every accepted record's path_hash/content_sha256/content_kind/audit_event_id, every rejected record's reason_code/redacted_path_hash/redacted_reason) and rejecting any byte-stream PAT prefix / URL credential form / SSH PEM blob hit with STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED; `read_student_local_checkout` wired to invoke the scan immediately before returning Ok(evidence); closes m7-student-local-checkout-reader-evidence.md §7 item 1; no live HTTPS/SSH probe, real `git clone`/`fetch`/`push`/`ls-remote`, real credential resolution, repository administration, real desktop file-picker UI, network call, submission/provisioning state promotion, defensive READ_OUTSIDE_WORKSPACE canonical-path comparison, symlink-target inspection, strict file-kind check, password-form key-value detection, SHA-256 source-URL audit hash upgrade, shared FNV-1a 64 helper extraction, or DEMO-1 acceptance |
| Implementation | [Queue-end planning analysis](06-implementation/queue-end-planning-analysis.md) | Root-cause analysis and corrective control requiring Ralph to run a queue-refill planning checkpoint before stopping at an empty queue |
| Design | [Exporter implementation specification](02-design-planning/exporter-implementation-specification.md) | Constrained fixture-local M8 export type contract: ExportRequest/ExportResult/ExportArtifact/ExportManifest, warning codes, manifest-only evidence, deterministic hashes, and non-claims for real DOCX/HWPX/host/live/DEMO behavior |
| Implementation | [M8 exporter implementation specification gap closure](06-implementation/m8-export-spec-blocker.md) | Recorded blocker deferring exporter implementation specification (writer profile registry, ExportManifest schema, fidelity thresholds, warning code enumeration, privacy/redaction profile) and keeping M8 unclaimed under Ralph |
| Implementation | [M8 SLICE-G export fixture gate evidence](06-implementation/m8-slice-g-export-fixture-evidence.md) | Constrained-scope gate result and controlled evidence summary for fixture-local export type contract, manifest-only fixture adapter with deterministic canonical hashing, placeholder/fallback artifact records, and fail-closed safety guards (deferred writer profiles, raw-secret scan, unsupported block records); no real DOCX/HWPX, host process, live external action, fidelity authority, privacy authority, or DEMO-1 acceptance |
| Implementation | [M1A desktop gate closure runbook](06-implementation/m1a-desktop-gate-closure-runbook.md) | User-executed Windows/Linux desktop evidence capture procedure for closing `GATE-UI-SHELL-DEMO-SLICE-A` |
| Implementation | [Ralph milestone execution alignment](06-implementation/ralph-milestone-execution-alignment.md) | Ralph-safe task order, stop conditions, and milestone gate alignment for autonomous implementation loops |
| Implementation | [Implementation readiness gap analysis](06-implementation/implementation-readiness-gap-analysis.md) | Codex/Claude/Hermes synthesis of implementation blockers and HOW-level gaps |
| Implementation | [Implementation executability improvement plan](06-implementation/implementation-executability-improvement-plan.md) | P0/P1 controlled-document backlog and vertical-slice implementation plan |
| Risk | [Risk register](04-risk-management/risk-register.md) | Product, operational, privacy, C/C++ execution, GitHub, student-management, and academic-integrity risks |
| Decisions | [Decision log](05-decisions/decision-log.md) | Accepted and open design-input decisions |

## Traceability seed

- Concept source: Discord pre-develop thread `sweng_edutech`, user idea dated 2026-05-12.
- Product name: HISYS EduOps Platform.
- Current baseline: Windows/Linux desktop Git-backed Notion-style assignment management platform with branch-based submissions, fast controlled UI direction, controlled graph/table/image rendering, role-separated student/instructor UI, scoped access control, student registration scenarios, student management, explicit operating modes, C/C++ as an evaluation profile, LMS excluded, P0 implementation contracts added, configuration/credential contracts added, requirements consistency review recorded, RTM/TDD readiness controls added, local fixture gates required, and GitHub Classroom / Google Classroom benchmark references added for efficiency optimization without promoting LMS/live integrations; differentiation expanded to Notion-style assignment execution, student knowledge-system creation, and DOCX/HWP export, with controlled editor requirements added as a core product capability.

## 2026-05-14 P0 implementation-contract additions

| Category | Document | Purpose |
|---|---|---|
| Design & Planning | [Technology stack decision record](02-design-planning/technology-stack-decision-record.md) | Accepted stack decisions for Tauri/Rust/TypeScript/SQLite/GitHub/runner |
| Design & Planning | [DEC-OS-001 Windows and Linux desktop target](02-design-planning/dec-os-001-windows-linux-desktop-target.md) | Accepted OS target update and M1A gate impact for Windows/Linux desktop evidence |
| Design planning | [Canonical domain IDL](02-design-planning/canonical-domain-idl.md) | Defines first implementation schemas for domain and evidence records |
| Design planning | [Process topology and IPC contract](02-design-planning/process-topology-and-ipc-contract.md) | Defines process boundaries, lifecycle, command/query envelopes, and no-external-process rule |
| Design planning | [Module and package layout](02-design-planning/module-and-package-layout.md) | Defines source tree and forbidden dependency directions |
| Design planning | [Internal API contract](02-design-planning/internal-api-contract.md) | Defines first beta commands, queries, errors, audit, and idempotency |
| V&V | [Fixture corpus and harness plan](03-verification-validation/fixture-corpus-and-harness-plan.md) | Defines SLICE-A/B/C fixture gates and privacy-safe deterministic artifact outputs |
| Design planning | [State machine implementation tables](02-design-planning/state-machine-implementation-tables.md) | Defines lifecycle, assignment, submission, conflict, and time transition semantics |
| Design planning | [Configuration contract](02-design-planning/configuration-contract.md) | Defines configuration scopes, precedence, schema/versioning, workspace-root, and profile controls |
| Design planning | [Credential storage contract](02-design-planning/credential-storage-contract.md) | Defines OS-protected credential references and no-raw-secret behavior |
| V&V | [Configuration fixture plan](03-verification-validation/configuration-fixture-plan.md) | Defines G-CFR configuration and credential verification gates |
| V&V | [UI shell demonstration test cards](03-verification-validation/ui-shell-demo-test-cards.md) | Defines TC-UI-SHELL-001..003 and GATE-UI-SHELL-DEMO-SLICE-A |
| V&V | [Demonstration usage scenarios](03-verification-validation/demonstration-usage-scenarios.md) | Defines SCN-M1A-001 and DEMO-1 usage scenarios for presenter-facing validation |

## 2026-05-13 Claude review gap-closure additions

| Category | Document | Purpose |
|---|---|---|
| Design planning | [Knowledge topology and submission policy](02-design-planning/knowledge-topology-submission-policy.md) | Integrates `knowledge/**` into repository topology, sync, submission, privacy, and evidence rules |
| Design planning | [Editor stack trade study](02-design-planning/editor-stack-trade-study.md) | Fixture-gated comparison of editor stack candidates and spike selection criteria |
| Design planning | [Editor block schema baseline](02-design-planning/block-schema.md) | Canonical block schema independent of editor vendor internals |
| Design planning | [HWP and HWPX export strategy](02-design-planning/hwp-export-strategy.md) | HWPX-first Korean document export route, converter profiles, and manifest controls |
| Design planning | [Export fidelity acceptance criteria](02-design-planning/export-fidelity-acceptance.md) | Defines canonical-to-derived round-trip, loss categories, and export acceptance thresholds |
| Design planning | [Evaluation execution profile](02-design-planning/evaluation-execution-profile.md) | Official/advisory evaluation locations, Windows sandbox controls, and evidence schema |
| Design planning | [Evaluation runner I/O contract](02-design-planning/evaluation-runner-io-contract.md) | Fixture-local advisory C/C++ runner input, command, resource-limit, sandbox, result, diagnostic, and evidence manifest contract for M6 |
| Design planning | [Canonical state machine profile](02-design-planning/state-machine-canonical.md) | Separates student lifecycle, submission state, and assignment release/update state |
| Design planning | [Student knowledge policy](02-design-planning/knowledge-policy.md) | Privacy, academic integrity, reuse, retention, and visibility policy for `knowledge/**` |
| Research analysis | [GitHub API feasibility analysis](00-research-analysis/github-api-feasibility.md) | GitHub Classroom benchmark KPI feasibility, auth, rate-limit, scale, and outage analysis |
| Design planning | [GitHub topology and token model](02-design-planning/github-topology-and-token-model.md) | GitHub org/repository topology, naming privacy, and token handling model |
| Design planning | [Roster schema and identity policy](02-design-planning/roster-schema-and-identity-policy.md) | Controlled CSV/JSON roster fields, encoding, validation, and GitHub identity binding |
| Design planning | [Performance budget](02-design-planning/performance-budget.md) | Initial P50/P95 budgets for editor, dashboard, export, Git, and evaluation operations |
| Design planning | [Korean text handling profile](02-design-planning/korean-text-handling-profile.md) | Korean IME, Unicode normalization, font fallback, search/hash stability controls |
| Design planning | [Accessibility baseline](02-design-planning/accessibility-baseline.md) | Keyboard, focus, screen-reader, visual indicator, and artifact alternative requirements |
| Design planning | [Repository retention and LFS policy](02-design-planning/repository-retention-and-lfs-policy.md) | Repository growth, binary artifact, generated report, archive, and LFS controls |

## 2026-05-13 Notion-style storage addition

| Category | Document | Purpose |
|---|---|---|
| Design planning | [Notion-style document storage architecture](02-design-planning/notion-style-document-storage-architecture.md) | Hybrid canonical storage model using editor JSON, deterministic Markdown projection, operation journal, local indexes, assets, and Git checkpoints |

## 2026-05-13 storage gap-closure additions

| Category | Document | Purpose |
|---|---|---|
| Design planning | [Repository retention and LFS policy](02-design-planning/repository-retention-and-lfs-policy.md) | Includes Git/LFS/local-only policy for `.eduops.json`, projection manifests, assets, autosaves, journals, and indexes |
| Design planning | [Editor stack trade study](02-design-planning/editor-stack-trade-study.md) | Includes storage architecture conformance gate for editor toolkit selection |


## 2026-05-14 SRS-derived design/test expansion

The current package expands SRS v1.6.0 into [Software Design Description](02-design-planning/software-design-description.md) §14, [Interface Design Description](02-design-planning/interface-design-description.md) §9, [Software Test Description](03-verification-validation/software-test-description.md) §17, and [Requirements Traceability Matrix](01-requirements/requirements-traceability-matrix.md) v0.2.0.


## 2026-05-14 Claude SRS design/STD review disposition

- [Claude SRS-derived design and STD review](00-research-analysis/claude-srs-design-std-review.md) records a read-only `PASS_WITH_FINDINGS` review.
- Disposition: no baseline contradiction; RTM/STD wording corrected from apparent exact coverage to grouped planning coverage; production coding remains blocked until executable SLICE-A test cards exist.


## 2026-05-14 GitHub integration implementation requirement disposition

- [GitHub Integration Implementation Requirements Review](00-research-analysis/github-integration-implementation-requirements-review.md): product-level SRS is sufficient for direction, but GitHub modules require implementation-level adapter requirements before coding.
- [GitHub Adapter Specification](02-design-planning/github-adapter-specification.md): defines fake/local, mock, dry-run, sandbox, and live modes; credential-reference boundary; operations; result fields; errors; audit; and `GH-FIX-*` TDD gates.


## GitHub adapter SRS promotion note

SRS §19 promotes GitHub adapter implementation requirements and downstream traceability into SDD §15, IDD §10, STD §18/§19, and RTM §8.


## 2026-05-14 GitHub adapter SDD progress

- [GitHub Adapter Software Design Description](02-design-planning/github-adapter-software-design-description.md): detailed SDD for `EDUOPS-FR-080..084` and `EDUOPS-NFR-034..036`, including component decomposition, mode state machine, operation design, data structures, submission-state boundary, privacy naming, retry/error behavior, security/audit, module placement, and implementation slices.
- [Software Design Description](02-design-planning/software-design-description.md) §15 now references the detailed GitHub adapter SDD as the controlled design handoff.


## 2026-05-14 Ralph-loop readiness review

- [Ralph Loop Readiness Review](00-research-analysis/ralph-loop-readiness-review.md): Claude and Codex advisory review concluded the current package should not yet run a product-code Ralph loop. The next approved loop is a controlled documentation/test-card closure loop for executable SLICE-A/GH-SLICE-0 test cards, fixture/harness schema, and build/dev baseline.


## 2026-05-14 Ralph-loop closure package

- [SLICE-A and GH-SLICE-0 Executable Test Cards](03-verification-validation/slice-a-executable-test-cards.md)
- [Build, Packaging, and Release Engineering Baseline](06-implementation/build-packaging-release-engineering.md)
- [Git Adapter Specification](02-design-planning/git-adapter-specification.md)
- [Local Storage Adapter Specification](02-design-planning/local-storage-adapter-specification.md)
- Fixture corpus: `fixtures/shared/`, `fixtures/slice-a/`, `fixtures/github/fake-local-no-network/`, `fixtures/schema/run-summary.schema.json`


## 2026-05-14 GitHub clone-only clarification

- [GitHub Clone-Only Baseline Review](00-research-analysis/github-clone-only-baseline-review.md)
- [GitHub Adapter Specification](02-design-planning/github-adapter-specification.md) — clone-only adapter contract
- [GitHub Adapter Software Design Description](02-design-planning/github-adapter-software-design-description.md) — clone-only SDD

| Design | [GitHub mock-HTTP fixture format specification](02-design-planning/github-mock-http-fixture-specification.md) | Constrained M7 mock replay format, deterministic retry/backoff policy, rate-limit/error fixtures, clone-only evidence, and no-live/no-mutation/non-secret boundary |
| Design | [GitHub clone-readonly integration-point boundary specification](02-design-planning/github-clone-readonly-integration-point-specification.md) | Constrained M7 follow-up allowlist record, gate approval envelope, credential-reference status contract, dry-run clone plan envelope, fixture-only fail-closed safety guards, and user-executed live-run boundary; live `clone-readonly` execution remains separately approved |
| Design | [Clone-readonly human approval workflow UX specification](02-design-planning/clone-readonly-approval-workflow-ux-specification.md) | Fixture-local approval review UX state model, role/action matrix, no-live-action indicators, redacted credential/reference display, audit preview, and accessibility acceptance before clone-readonly UI implementation |
