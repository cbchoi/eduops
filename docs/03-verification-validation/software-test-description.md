---
title: Software Test Description
document_id: SWENG-EDUTECH-STD
version: 1.0.0
status: draft
date: 2026-05-14
owner: pre-develop
quality_context: ISO 9001 draft documented information
---

# Software Test Description

## 1. Purpose

This document defines implementation-readiness tests for the EduOps baseline. It complements the V&V plan by listing concrete fixture scenarios and acceptance expectations.

## 2. Test environment assumptions

- Local project fixture with one course, one section, one instructor, one TA, one admin/operator, and at least five students.
- GitHub operations may be simulated by a local Git backend until live connector approval.
- Rendering tests use local fixtures and do not depend on remote-only rendering.
- Evaluation tests use safe C/C++ sample programs and resource-limited harnesses.

## 3. Test case seed set

| Test ID | Scenario | Expected evidence |
|---|---|---|
| STD-001 | Import valid roster | Roster import record, file hash, accepted rows |
| STD-002 | Reject invalid roster rows | Rejected row report, no invalid active student |
| STD-003 | Student claims GitHub identity | Pending binding record |
| STD-004 | Instructor approves identity | Bound student record and duplicate check evidence |
| STD-005 | Provision workspace | Workspace path, submission namespace, permission evidence |
| STD-006 | Publish assignment version | Assignment version ref/SHA and release record |
| STD-007 | Student opens assignment | Read-only assignment view and rendered graph/table/image artifacts |
| STD-008 | Student edits workspace | Workspace commit only modifies allowed paths |
| STD-009 | Student receives assignment update | Update notice and assignment-only sync |
| STD-010 | Workspace preservation | Student work unchanged after assignment sync |
| STD-011 | Student submits | Submission branch/tag/snapshot/metadata exist |
| STD-012 | Offline queued submission | Queued state not shown as confirmed |
| STD-013 | Remote confirmation | Pushed/confirmed states become visible only after backend evidence |
| STD-014 | C program passes evaluation | Toolchain profile, logs, result evidence |
| STD-015 | C++ compile failure | Controlled failure evidence and feedback candidate |
| STD-016 | Infinite loop/malicious fixture | Timeout/resource-limit evidence |
| STD-017 | TA reviews submission | Review note/rubric draft without unauthorized controls |
| STD-018 | Instructor releases feedback | Release record and student-visible feedback |
| STD-019 | Student UI cannot access instructor controls | UI and backend permission denial evidence |
| STD-020 | Instructor UI cannot edit student workspace silently | Blocked action or authorized override flow |
| STD-021 | Large table renders | Responsive table view and export consistency |
| STD-022 | Graph renders with fallback | Source, renderer profile, snapshot/fallback evidence |
| STD-023 | Missing image detected | Warning, blocked export or explicit missing evidence |
| STD-024 | Audit export | Grade/evidence/audit package with SHAs and redaction |
| STD-025 | Manual override | Reason/scope/actor/before-after audit record |
| STD-026 | Default-deny access control | Missing role/scope/resource/action denies protected request |
| STD-027 | Direct-call permission bypass attempt | Backend/application authorization denies action hidden from UI |
| STD-028 | Authorization decision audit | Identity/export/override decisions produce authorization decision records |

## 4. Requirements-to-test traceability

| Requirement group | Test coverage |
|---|---|
| Course/student management | STD-001..STD-005 |
| Assignment/workspace/sync | STD-006..STD-010 |
| Submission/evidence | STD-011..STD-013, STD-024 |
| Evaluation | STD-014..STD-016 |
| Review/feedback | STD-017..STD-018 |
| Role separation and access control | STD-019..STD-020, STD-026..STD-028 |
| Rendering | STD-007, STD-021..STD-023 |
| Recovery/manual override | STD-025 |

## 5. Acceptance baseline

A prototype is not implementation-ready until all fixture tests have a pass/fail harness, expected evidence files, and documented known gaps. Live GitHub or live evaluation side effects require separate approval after local fixture gates pass.

## 6. Classroom benchmark fixture tests

| Test ID | Trace | Test objective | Acceptance seed |
|---|---|---|---|
| STD-029 | EDUOPS-FR-036, EDUOPS-NFR-015 | Verify 30-student course operations dashboard and roster/provisioning status counts. | Dashboard counts match fixture records and exception queue. |
| STD-030 | EDUOPS-FR-037 | Verify repository/evidence view hides Git CLI complexity while preserving SHA/branch/status traceability. | Instructor can reconstruct a submission from UI evidence. |
| STD-031 | EDUOPS-FR-038 | Verify bulk operations with per-record exception handling. | Valid records complete; invalid records remain blocked with reason/audit. |
| STD-032 | EDUOPS-FR-039, EDUOPS-FR-040 | Verify assignment publication/update preview, diff, acknowledgement, and no-overwrite evidence. | `workspace/**` unchanged and update evidence complete. |
| STD-033 | EDUOPS-FR-041 | Verify unified feedback release/export flow. | Draft feedback hidden until release; export links evaluation/rubric evidence. |

## 7. Student knowledge and export fixture tests

| Test ID | Trace | Test objective | Acceptance seed |
|---|---|---|---|
| STD-034 | EDUOPS-FR-042 | Verify Notion-style execution blocks and required-block validation. | Planning, decision, experiment, code, graph, table, image, and reflection blocks validate and export to canonical Markdown. |
| STD-035 | EDUOPS-FR-043, EDUOPS-NFR-017 | Verify student-owned knowledge workspace. | `knowledge/**` notes, links, references, and index are student-editable, privacy-scoped, and not overwritten by assignment sync. |
| STD-036 | EDUOPS-FR-044, EDUOPS-FR-046, EDUOPS-NFR-016 | Verify DOCX report export. | DOCX preserves Korean/English text, headings, code, tables, images, citations, and manifest hash/source SHA. |
| STD-037 | EDUOPS-FR-045, EDUOPS-FR-046, EDUOPS-NFR-016 | Verify HWP/HWPX export or controlled fallback. | HWPX/HWP output validates required content or records explicit converter/profile warning without losing canonical evidence. |
| STD-038 | EDUOPS-FR-046, EDUOPS-NFR-017 | Verify export privacy/redaction and manifest evidence. | Export manifest includes source SHA, template version, tool profile, content hash, warnings, redaction profile, actor, and timestamp. |

## 8. Editor fixture tests

| Test ID | Trace | Test objective | Acceptance seed |
|---|---|---|---|
| STD-039 | EDUOPS-FR-047, EDUOPS-FR-051 | Verify controlled block editor capabilities. | Text, code, table, graph, image, reference, experiment, decision, reflection, and report placeholder blocks preserve block IDs and payloads. |
| STD-040 | EDUOPS-FR-048 | Verify autosave/checkpoint/undo/redo/history recovery. | Student restores a prior checkpoint linked to Git evidence without Git CLI. |
| STD-041 | EDUOPS-FR-049 | Verify editor validation. | Required blocks, citations, assets, report sections, privacy/redaction, deadline, and export readiness checks produce actionable results. |
| STD-042 | EDUOPS-FR-050 | Verify editor permission enforcement. | Student cannot edit assignment originals/protected metadata; instructor cannot silently edit student content; direct-call bypass is denied. |
| STD-043 | EDUOPS-NFR-018 | Verify Korean IME and editor performance. | Korean/English mixed text, large table, diagram, image, code/log blocks remain responsive under the accepted performance budget. |
| STD-044 | EDUOPS-NFR-019 | Verify editor JSON/Markdown/rendered/export round-trip. | Round-trip preserves content or records explicit loss/warning records and export manifest references. |

## 9. Claude review gap-closure test seeds

| Test ID | Scenario | Expected evidence |
|---|---|---|
| STD-045 | Knowledge topology submission inclusion | `knowledge/**` sync protection, submission scope, metadata, and privacy redaction evidence |
| STD-046 | Canonical block schema validation | Stable block IDs, types, privacy classes, source payloads, export bindings, and validation states |
| STD-047 | Export fidelity acceptance | DOCX/HWPX/HWP derived output maps required blocks and records warning/loss categories |
| STD-048 | Evaluation execution profile | Advisory local pre-check cannot become official evidence; official runner records sandbox/toolchain/log evidence |
| STD-049 | Canonical state machine transitions | Queued, pushed, confirmed, evaluated, reopened, and feedback states are enforced separately from lifecycle |
| STD-050 | GitHub feasibility dry-run | Auth model, rate-limit, retry, naming privacy, and token-reference checks pass in sandbox/dry-run |
| STD-051 | Korean text handling | IME composition, Unicode normalization, font fallback, search/hash stability, and export records pass |
| STD-052 | Accessibility baseline | Keyboard, focus, screen-reader labels, alt text, and non-color-only indicators pass core workflows |
| STD-053 | Roster schema identity binding | UTF-8 roster import, duplicate detection, GitHub claim approval, and provisioning evidence pass |
| STD-054 | Performance budget | Editor/autosave/Git/dashboard/export/evaluation P50/P95 seed measurements are recorded |
| STD-055 | Repository retention | Generated reports/logs/assets follow retention/LFS/artifact policy and do not bloat canonical evidence unnecessarily |

## 10. Notion-style storage test seeds

| Test ID | Scenario | Expected evidence |
|---|---|---|
| STD-056 | Save canonical document | Editor JSON snapshot, Markdown projection, hashes, schema version, and Git checkpoint link exist |
| STD-057 | Replay operation journal after crash | Latest autosaved revision restored with no block ID loss |
| STD-058 | Reorder and edit blocks | Stable block IDs preserve feedback, validation, export bindings, and evidence refs |
| STD-059 | Rebuild local indexes | Search/render/block indexes deleted and rebuilt from canonical JSON/Markdown/assets |
| STD-060 | Submit/export materialized revision | Submission/export rejects stale in-memory state and uses checkpointed canonical revision |

## 11. Storage gap-closure test seeds

| Test ID | Scenario | Expected evidence |
|---|---|---|
| STD-061 | Markdown projection profile determinism | LF/NFC/GFM-compatible output and identical hash across repeated runs |
| STD-062 | Lossy typed block projection | Projection manifest records warning/fallback while JSON preserves full semantics |
| STD-063 | Artifact Git inclusion policy | Canonical JSON/MD/manifest tracked; indexes/autosaves/journals ignored or materialized by rule |
| STD-064 | Block identity clone/split/merge/delete | Bindings and lineage preserved through template update and tombstone lifecycle |
| STD-065 | Schema migration and downgrade rejection | Older schema migrates with audit; downgrade and failed migration are blocked/quarantined |
| STD-066 | Asset privacy and search filter | `student_private` asset/content excluded from unauthorized search/LFS/export |
| STD-067 | Local storage cleanup | Withdrawal/archive/device-handoff fixture removes or protects journals, autosaves, indexes |

## 12. Implementation executability tests

| Test ID | Scenario | Acceptance expectation |
|---|---|---|
| STD-068 | P0 implementation contract presence check | Technology stack, process topology, module/package layout, canonical domain IDL, internal API contract, fixture harness, and state-machine implementation documents exist and are linked. |
| STD-069 | Vertical-slice gate check | SLICE-A/B plans reference fake/local adapters and block live GitHub/evaluation actions. |
| STD-070 | Machine-checkable contract readiness check | P0/P1 documents identify schemas, signatures, fixture paths, or validation commands required before implementation. |

## 13. Gap-register promotion tests

| Test ID | Scenario | Acceptance expectation |
|---|---|---|
| STD-071 | Gap-register status synchronization | P0 implementation candidates are marked with status and trace to `EDUOPS-FR-067` or related promoted requirements. |
| STD-072 | Local fixture gate definition | [Fixture corpus and harness plan](fixture-corpus-and-harness-plan.md) defines SLICE-A/B/C IDs, pass/fail criteria, artifacts, commands, and no-live-action blockers. |
| STD-073 | Privacy-safe fixture data | [Fixture corpus and harness plan](fixture-corpus-and-harness-plan.md) defines deterministic fixture rules with no real PII, credentials, or live service identifiers. |
| STD-074 | State/time/conflict promotion check | [State machine implementation tables](../02-design-planning/state-machine-implementation-tables.md) promote transition tables, sync conflict handling, and authoritative time semantics before student/submission implementation slices. |

## 14. Working demonstration tests

| Test ID | Scenario | Acceptance expectation |
|---|---|---|
| STD-075 | DEMO-1 local fixture run | One instructor, one privacy-safe student, one assignment, one workspace edit, one checkpoint, one local submission snapshot, one advisory C++ result, and one export manifest complete without live external action. |
| STD-076 | Demo evidence package | `run-summary.json`, command log, validation log, artifacts, Git evidence, and warning/limitation records are present. |
| STD-077 | Demo claim boundary | DEMO-0 is labeled as storyboard only; DEMO-1/2 are local fixture demonstrations; DEMO-3 is sandbox-only and not production integration evidence. |

## 15. Configuration contract tests

| Test ID | Trace | Scenario | Acceptance expectation |
|---|---|---|---|
| STD-078 | EDUOPS-CVR-005 | Deterministic configuration merge | App-default, system, user, course, repository, and runtime override fixture inputs produce byte-identical effective config and hash across repeated runs. |
| STD-079 | EDUOPS-CVR-006 | Secret leak scan | Logs, Git files, exports, diagnostics, and generated manifests contain no raw token/secret fixture values. |
| STD-080 | EDUOPS-CVR-007 | Configuration migration | Schema migration preserves required keys, records before/after hashes, and rejects unsafe downgrade. |
| STD-081 | EDUOPS-CVR-008 | Invalid configuration handling | Unknown protected keys and malformed values produce explicit errors and safe read-only or blocked boot behavior. |
| STD-082 | EDUOPS-CVR-009 | Offline isolation | Offline mode fixture records zero live GitHub/network adapter calls. |
| STD-083 | EDUOPS-CNFR-011 | Student protected-config denial | Student actor cannot read credential keys or protected course/repository policy values and a denial audit event is recorded. |


## 16. Traceability and TDD governance tests

| Test ID | Trace | Scenario | Acceptance expectation |
|---|---|---|---|
| STD-084 | EDUOPS-FR-078, EDUOPS-NFR-033 | Requirements traceability matrix completeness | Every SRS `EDUOPS-FR-*` and `EDUOPS-NFR-*` row appears in the RTM with Exact, Grouped, or Gap status; implementation-start candidates must have an exact test or fixture anchor. |
| STD-085 | EDUOPS-FR-079, EDUOPS-NFR-032 | TDD evidence record check | Implementation evidence for a behavior includes requirement ID, design anchor, exact test command, expected RED failure, observed GREEN pass, and refactor/regression command. |

## 17. SRS-derived exact test design matrix

This section adds SRS-derived test-design anchors. These anchors do not replace `STD-001..STD-085`; they provide a per-requirement planning index. Claude read-only review on 2026-05-14 found that these rows are grouped planning anchors, not executable TDD test cards. A behavior is coding-ready only when the selected row is converted into an executable fixture command with requirement-specific expected RED output and GREEN evidence.

| Test anchor | Requirement ID | Base STD group | Acceptance focus | Expected RED condition |
|---|---|---|---|---|
| `STD-SRS-FR-001` | `EDUOPS-FR-001` | STD-001..STD-005 | Fixture course metadata validates without LMS credentials. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-002` | `EDUOPS-FR-002` | STD-001..STD-005 | Roster import record includes file hash, schema version, actor, timestamp, validation result, and rejected rows. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-003` | `EDUOPS-FR-003` | STD-001..STD-005 | Student registry fixture validates required/optional fields and redaction behavior. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-004` | `EDUOPS-FR-004` | STD-001..STD-005 | Two students cannot be approved with the same GitHub identity unless an override record exists. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-005` | `EDUOPS-FR-005` | STD-001..STD-005 | State-transition tests reject invalid transitions. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-006` | `EDUOPS-FR-006` | STD-001..STD-005 | Provisioning evidence links roster ID, GitHub identity, workspace path, repository/branch, and assignment instance. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-007` | `EDUOPS-FR-007` | STD-001..STD-005 | Student dashboard fixture shows consistent state across assignment, GitHub, and evaluation records. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-008` | `EDUOPS-FR-008` | STD-001..STD-005 | Status changes affect submission eligibility and are audit logged. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-009` | `EDUOPS-FR-009` | STD-006..STD-013 | Instructor can version and reuse a C/C++ problem package across at least two assignment instances. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-010` | `EDUOPS-FR-010` | STD-006..STD-013 | Instance metadata records source problem version, course, section, release window, due date, and C/C++ evaluation profile. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-011` | `EDUOPS-FR-011` | STD-006..STD-013 | Each workspace contains read-only assignment content and a writable C/C++ work area. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-012` | `EDUOPS-FR-012` | STD-006..STD-013 | Attempted edits to assignment areas are blocked or redirected to the workspace area. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-013` | `EDUOPS-FR-013` | STD-006..STD-013 | Commit metadata links student, assignment instance, assignment version, timestamp, and action type. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-014` | `EDUOPS-FR-014` | STD-006..STD-013 | Submission evidence includes commit SHA, assignment version, student workspace snapshot, eligibility/late status, and confirmation state. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-015` | `EDUOPS-FR-015` | STD-006..STD-013 | Update test shows changed assignment files and unchanged student files, with conflict/notice record if needed. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-016` | `EDUOPS-FR-016` | STD-006..STD-013 | Windows desktop notification and in-app change log are generated for an assignment update. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-017` | `EDUOPS-FR-017` | STD-014..STD-018, STD-024 | Evaluation run records input snapshot SHA, compiler/toolchain profile, command, result, logs, and generated feedback. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-018` | `EDUOPS-FR-018` | STD-014..STD-018, STD-024 | Evaluation evidence includes compiler name/version, standard flag, build profile, OS, and timeout/resource limits. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-019` | `EDUOPS-FR-019` | STD-014..STD-018, STD-024 | Review view links submitted files, history, compile/test results, rubric entries, and feedback record. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-020` | `EDUOPS-FR-020` | STD-014..STD-018, STD-024 | Feedback release evidence includes reviewer, rubric version, timestamp, visible result set, and affected student IDs. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-021` | `EDUOPS-FR-021` | STD-014..STD-018, STD-024 | Audit export contains actor, action, timestamp, object ID, Git SHA where applicable, before/after state where applicable, and outcome. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-022` | `EDUOPS-FR-022` | STD-014..STD-018, STD-024 | CSV/JSON exchange fixtures pass validation, redaction, and traceability checks without LMS credentials. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-023` | `EDUOPS-FR-023` | STD-019..STD-028 | A fixture GitHub configuration can be validated without exposing raw secrets. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-024` | `EDUOPS-FR-024` | STD-019..STD-028 | Git backend interface tests pass against a GitHub fixture and a local/self-hosted-Git simulator. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-025` | `EDUOPS-FR-025` | STD-019..STD-028 | Permission matrix tests cover allowed and blocked actions for each mode. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-026` | `EDUOPS-FR-026` | STD-019..STD-028 | UI scenario shows visible mode/context before publish, submit, evaluate, export, and override actions. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-027` | `EDUOPS-FR-027` | STD-019..STD-028 | Confirmation evidence is recorded for high-impact transitions. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-028` | `EDUOPS-FR-028` | STD-019..STD-028 | Offline submission queue test distinguishes queued, pushed, and confirmed states. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-029` | `EDUOPS-FR-029` | STD-019..STD-028 | Override requires actor, reason, scope, timestamp, affected record, and before/after state. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-030` | `EDUOPS-FR-030` | STD-019..STD-028 | Traceability tests map a submission snapshot back to the bank item, assignment version, instance, workspace commit, and submission branch/tag. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-031` | `EDUOPS-FR-031` | STD-019..STD-028 | A fixture assignment round-trips editor JSON to Markdown export and submission branch snapshot. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-032` | `EDUOPS-FR-032` | STD-019..STD-028 | Automatic validation fixtures produce pass/fail evidence for each check. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-033` | `EDUOPS-FR-033` | STD-019..STD-028 | Rendering fixtures verify graph fallback/source, table layout/large-table behavior, image path/caption/missing-file handling, and export/submission evidence consistency. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-034` | `EDUOPS-FR-034` | STD-019..STD-028 | Role UI fixtures verify that each role sees only allowed navigation/actions and that blocked functions are inaccessible through UI and backend permission checks. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-035` | `EDUOPS-FR-035` | STD-019..STD-028 | Access-control fixtures verify default-deny behavior, role/scope checks, high-impact confirmations, audit events, and direct-call denial independent of UI hiding. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-036` | `EDUOPS-FR-036` | STD-029..STD-033 | Dashboard fixture shows counts, exceptions, and drilldowns for a 30-student course. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-037` | `EDUOPS-FR-037` | STD-029..STD-033 | Instructor can inspect repository, branch, SHA, submission, and evaluation evidence from the UI. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-038` | `EDUOPS-FR-038` | STD-029..STD-033 | Batch operation fixture completes valid records and isolates invalid records with reason/evidence. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-039` | `EDUOPS-FR-039` | STD-029..STD-033 | Publication/update fixture produces a preview and audit packet before applying changes. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-040` | `EDUOPS-FR-040` | STD-029..STD-033 | Correction fixture shows `assignment/**` changed, `workspace/**` unchanged, and acknowledgement records present. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-041` | `EDUOPS-FR-041` | STD-029..STD-033 | Feedback release fixture keeps draft feedback hidden and records release/export evidence. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-042` | `EDUOPS-FR-042` | STD-034..STD-038 | Editor JSON, canonical Markdown, and block-validation fixtures preserve required block semantics. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-043` | `EDUOPS-FR-043` | STD-034..STD-038 | Knowledge fixture creates `knowledge/index.md`, linked notes, and source/evidence references without modifying `assignment/**`. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-044` | `EDUOPS-FR-044` | STD-034..STD-038 | DOCX fixture preserves headings, Korean/English text, tables, images, code blocks, citations, and export manifest/hash. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-045` | `EDUOPS-FR-045` | STD-034..STD-038 | HWPX/HWP fixture either validates generated output or records a controlled unsupported-profile warning without losing canonical evidence. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-046` | `EDUOPS-FR-046` | STD-034..STD-038 | Export manifest fixture validates traceability and privacy/redaction fields. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-047` | `EDUOPS-FR-047` | STD-039..STD-044 | Editor fixture supports role-specific authoring/execution/review modes without exposing blocked actions. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-048` | `EDUOPS-FR-048` | STD-039..STD-044 | Student recovery fixture restores a prior checkpoint and links it to a Git commit without Git CLI use. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-049` | `EDUOPS-FR-049` | STD-039..STD-044 | Validation fixture reports actionable missing/invalid blocks and blocks unsafe export/submission. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-050` | `EDUOPS-FR-050` | STD-039..STD-044 | Direct-call and UI-bypass tests deny unauthorized edits independent of UI hiding. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-051` | `EDUOPS-FR-051` | STD-039..STD-044 | Editor fixture preserves these blocks through editor JSON, canonical Markdown, rendered preview, and export mapping. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-001` | `EDUOPS-NFR-001` | STD-001..STD-028, STD-084..STD-085 | Supported OS matrix states Windows and Linux; packaging and desktop smoke tests run on each supported OS family. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-002` | `EDUOPS-NFR-002` | STD-001..STD-028, STD-084..STD-085 | Scripted usability scenario shows save/submit/update flows through UI. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-003` | `EDUOPS-NFR-003` | STD-001..STD-028, STD-084..STD-085 | Audit export can map a submission to Git SHAs and assignment source version. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-004` | `EDUOPS-NFR-004` | STD-001..STD-028, STD-084..STD-085 | Local storage, export, logs, token references, and evaluation artifacts pass privacy review. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-005` | `EDUOPS-NFR-005` | STD-001..STD-028, STD-084..STD-085 | Test harness demonstrates no access outside permitted workspace paths and no uncontrolled process execution. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-006` | `EDUOPS-NFR-006` | STD-001..STD-028, STD-084..STD-085 | Offline scenario records local commits and later syncs without data loss. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-007` | `EDUOPS-NFR-007` | STD-001..STD-028, STD-084..STD-085 | Malicious/buggy fixture programs are contained and produce controlled failure evidence. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-008` | `EDUOPS-NFR-008` | STD-001..STD-028, STD-084..STD-085 | Installation/configuration scenario completes without any LMS connector. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-009` | `EDUOPS-NFR-009` | STD-001..STD-028, STD-084..STD-085 | Student registry, roster import, identity binding, status changes, and export records pass privacy/audit checks. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-010` | `EDUOPS-NFR-010` | STD-001..STD-028, STD-084..STD-085 | Mode-switching and permission tests pass for all defined modes. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-011` | `EDUOPS-NFR-011` | STD-001..STD-028, STD-084..STD-085 | UI responsiveness tests show long-running Git/validation/evaluation jobs execute asynchronously with progress/error reporting and no UI-thread blocking. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-012` | `EDUOPS-NFR-012` | STD-001..STD-028, STD-084..STD-085 | Rendering performance/fallback tests pass for complex graph, wide/large table, local image, missing image, blocked path, and mixed-document fixtures. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-013` | `EDUOPS-NFR-013` | STD-001..STD-028, STD-084..STD-085 | Student, instructor/professor, TA, and admin/operator permission tests confirm that UI hiding is not the sole access-control mechanism. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-014` | `EDUOPS-NFR-014` | STD-001..STD-028, STD-084..STD-085 | Authorization decision records link actor, role, scope, resource, action, decision, reason, timestamp, and audit event where applicable. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-015` | `EDUOPS-NFR-015` | STD-029..STD-044 | Benchmark report records EDUOPS-BM-001..010 measurements and pass/fail evidence. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-016` | `EDUOPS-NFR-016` | STD-029..STD-044 | Export tests compare source commit, manifest hash, rendered content, warnings, and canonical evidence links. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-017` | `EDUOPS-NFR-017` | STD-029..STD-044 | Knowledge promotion/export fixtures verify scope, redaction, citation/source fields, and instructor visibility policy. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-018` | `EDUOPS-NFR-018` | STD-029..STD-044 | Editor performance fixtures verify no normal UI blocking and controlled degradation/warnings. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-019` | `EDUOPS-NFR-019` | STD-029..STD-044 | Round-trip fixtures compare hashes, block IDs, assets, rendered output, and export warnings. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-052` | `EDUOPS-FR-052` | STD-045..STD-055 | Fixture proves assignment sync never overwrites `knowledge/**`, and submitted knowledge artifacts are traceable through submission metadata. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-053` | `EDUOPS-FR-053` | STD-045..STD-055 | Editor spike compares candidate stack against Korean IME, schema, export, performance, accessibility, and packaging gates. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-054` | `EDUOPS-FR-054` | STD-045..STD-055 | Fixture validates block IDs, types, source payloads, privacy class, export bindings, and warning records. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-055` | `EDUOPS-FR-055` | STD-045..STD-055 | Export fixture maps required blocks to output sections and records loss/warning categories. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-056` | `EDUOPS-FR-056` | STD-045..STD-055 | Evaluation fixture records runner profile, sandbox policy, toolchain, logs, resource limits, and authoritative status. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-057` | `EDUOPS-FR-057` | STD-045..STD-055 | UI/API tests reject treating queued/pushed work as confirmed submission and preserve assignment update acknowledgement state. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-058` | `EDUOPS-FR-058` | STD-045..STD-055 | Knowledge policy fixture verifies visibility levels and promotion/redaction decision evidence. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-059` | `EDUOPS-FR-059` | STD-045..STD-055 | GitHub sandbox/dry-run evidence exists before KPI is marked production-ready. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-060` | `EDUOPS-FR-060` | STD-045..STD-055 | Import fixture validates encoding, duplicates, required fields, privacy flags, approval, and provisioning evidence. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-020` | `EDUOPS-NFR-020` | STD-045..STD-055 | Redaction/visibility tests pass for student-private, submission-evidence, course-review, and example-candidate levels. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-021` | `EDUOPS-NFR-021` | STD-045..STD-055 | Candidate cannot pass D5 unless all critical editor fixtures pass or have accepted mitigations. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-022` | `EDUOPS-NFR-022` | STD-045..STD-055 | Export manifest fixture contains all required fields and no silent loss of required blocks. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-023` | `EDUOPS-NFR-023` | STD-045..STD-055 | Performance fixture records hardware profile and verifies seed thresholds or controlled warnings. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-024` | `EDUOPS-NFR-024` | STD-045..STD-055 | Accessibility fixture validates core workflows before classroom pilot. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-061` | `EDUOPS-FR-061` | STD-056..STD-067 | Fixture saves one document and verifies JSON hash, Markdown hash, stable block IDs, and Git checkpoint metadata. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-062` | `EDUOPS-FR-062` | STD-056..STD-067 | Crash-recovery fixture replays journal operations to restore the latest autosaved revision. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-063` | `EDUOPS-FR-063` | STD-056..STD-067 | Fixture deletes local indexes and rebuilds them from canonical JSON/Markdown/assets without evidence loss. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-025` | `EDUOPS-NFR-025` | STD-056..STD-067 | Repeated materialization of the same block graph produces identical JSON/projection hashes under the pinned projection profile: GFM/CommonMark-compatible Markdown, LF line endings, NFC Unicode normalization, stable frontmatter order, deterministic table/list/code-fence formatting, and explicit lossy-block warnings. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-026` | `EDUOPS-NFR-026` | STD-056..STD-067 | Reorder/edit fixture keeps comments, validation, export mappings, and evidence links attached to the intended block IDs. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-064` | `EDUOPS-FR-064` | STD-056..STD-067 | Fixtures preserve comment, feedback, export, validation, and evidence bindings through template cloning, update, reorder, split/merge, and deletion. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-065` | `EDUOPS-FR-065` | STD-056..STD-067 | Migration fixtures upgrade an older schema, reject unsafe downgrade, quarantine failed migration, and preserve hashes/audit records. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-066` | `EDUOPS-FR-066` | STD-056..STD-067 | Repository-policy fixture verifies which artifacts are tracked, ignored, LFS-managed, local-only, encrypted, or exportable by privacy class. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-027` | `EDUOPS-NFR-027` | STD-056..STD-067 | Projection manifest lists lossless/lossy/fallback blocks with severity and the JSON source hash. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-028` | `EDUOPS-NFR-028` | STD-056..STD-067 | Fixture verifies at-rest protection setting, lifecycle deletion trigger, and no instructor/global search exposure for `student_private` content. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-067` | `EDUOPS-FR-067` | STD-068..STD-083 | All P0 documents, including `configuration-contract.md` and `credential-storage-contract.md`, exist, are linked from INDEX, and are referenced by the roadmap before SLICE-A implementation. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-068` | `EDUOPS-FR-068` | STD-068..STD-083 | SLICE-A/B fixture gates pass before any live connector is enabled. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-029` | `EDUOPS-NFR-029` | STD-068..STD-083 | P0/P1 documents include schemas/signatures/commands or explicitly justify manual-only controls. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-069` | `EDUOPS-FR-069` | STD-068..STD-083 | Register rows for P0 candidates include status and promotion trace. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-070` | `EDUOPS-FR-070` | STD-068..STD-083 | `EDUOPS-CVR-001` and `EDUOPS-CVR-002` are promoted into STD/V&V before SLICE-A. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-071` | `EDUOPS-FR-071` | STD-068..STD-083 | P0/P1 documents or SRS sections cover transition tables, sync conflict rules, and time service semantics. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-072` | `EDUOPS-FR-072` | STD-068..STD-083 | Gap register maps each adapter/taxonomy to a candidate ID and target control document. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-073` | `EDUOPS-FR-073` | STD-068..STD-083 | [Configuration Contract](../02-design-planning/configuration-contract.md) defines scopes, precedence, protected keys, schema versioning, migration, and audit behavior. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-074` | `EDUOPS-FR-074` | STD-068..STD-083 | Configuration fixture proves first-run boot and invalid-root handling. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-075` | `EDUOPS-FR-075` | STD-068..STD-083 | [Credential Storage Contract](../02-design-planning/credential-storage-contract.md) and secret-leak fixtures pass. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-076` | `EDUOPS-FR-076` | STD-068..STD-083 | [Internal API Contract](../02-design-planning/internal-api-contract.md) includes configuration and credential command/query signatures. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-077` | `EDUOPS-FR-077` | STD-068..STD-083 | Configuration fixture plan covers the key families before affected implementation slices. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-030` | `EDUOPS-NFR-030` | STD-068..STD-083 | [Configuration Fixture Plan](../03-verification-validation/configuration-fixture-plan.md) defines `CFG-FIX-001..007` and STD-078..083. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-NFR-031` | `EDUOPS-NFR-031` | STD-068..STD-083 | Access-control and configuration fixtures record allowed/denied `ConfigSet` and credential queries. | Requirement-specific executable fixture command is still required; until then this row is a grouped planning anchor, not RED evidence. |
| `STD-SRS-FR-078` | `EDUOPS-FR-078` | STD-084..STD-085 | [Requirements Traceability Matrix](../01-requirements/requirements-traceability-matrix.md) exists, is linked from README/INDEX, and marks each SRS requirement as Exact, Grouped, or Gap before implementation. | A task without RTM/test-first evidence fails the governance check. |
| `STD-SRS-FR-079` | `EDUOPS-FR-079` | STD-084..STD-085 | Implementation task evidence records requirement ID, design anchor, test command, expected RED failure, GREEN pass result, and refactor/regression command. | A task without RTM/test-first evidence fails the governance check. |
| `STD-SRS-NFR-032` | `EDUOPS-NFR-032` | STD-084..STD-085 | Commit or evidence package includes failing-test evidence before the implementation change and passing-test evidence after the minimal implementation. | A task without RTM/test-first evidence fails the governance check. |
| `STD-SRS-NFR-033` | `EDUOPS-NFR-033` | STD-084..STD-085 | RTM row status is Exact or a slice-specific test card exists before coding starts. | A task without RTM/test-first evidence fails the governance check. |

### 17.1 Claude review disposition

The `STD-SRS-*` rows are not proof of executable tests. They identify where each SRS row should be converted into a concrete test card. For implementation, a row must be supplemented with fixture path, exact command, expected failure output for RED, expected evidence path for GREEN, and no-live-action assertion where applicable.

## 18. TDD execution evidence record

For each implemented behavior, the implementation evidence package shall include:

| Field | Required content |
|---|---|
| Requirement ID | One or more `EDUOPS-FR-*` / `EDUOPS-NFR-*` IDs from the SRS. |
| Design anchor | SDD component and IDD interface row. |
| Test anchor | Exact `STD-*` or `STD-SRS-*` anchor. |
| RED command/output | Focused test command and failure output showing the missing behavior. |
| GREEN command/output | Focused test command and passing output after minimal implementation. |
| Refactor/regression command/output | Related/full validation proving no regression. |
| Evidence artifacts | Fixture inputs, run summary, audit event, manifests, hashes, and no-live-action flag where applicable. |


## 18. GitHub adapter implementation fixture gates

These gates refine `STD-050`, `STD-079`, `STD-082`, `STD-084`, and `STD-085` for GitHub integration modules. They are exact fixture targets that must be converted into executable test commands before GitHub adapter source-code implementation.

| Test ID | Trace | Scenario | Acceptance expectation |
|---|---|---|---|
| STD-086 | GH-FIX-001, EDUOPS-CIR-006, EDUOPS-CVR-009 | Fake-local GitHub mode network denial | Test harness proves zero network calls and zero external side effects for fake-local adapter mode. |
| STD-087 | GH-FIX-002, EDUOPS-CIR-006 | Mock HTTP GitHub response handling | Mock server fixtures cover success, auth failure, scope denial, rate limit, secondary rate limit, timeout, and retry ceiling. |
| STD-088 | GH-FIX-003, EDUOPS-FR-059 | GitHub privacy naming policy | Repository, branch, team, and ref names reject raw student IDs or visible PII and use pseudonymous controlled IDs. |
| STD-089 | GH-FIX-004, EDUOPS-FR-075, EDUOPS-NFR-031 | GitHub credential non-leakage | Raw credential fixture values do not appear in logs, Git files, exports, diagnostics, result envelopes, or audit text. |
| STD-090 | GH-FIX-005, EDUOPS-FR-028 | GitHub submission state boundaries | Queued, pushed, and confirmed states remain distinct and cannot be promoted without adapter evidence. |
| STD-091 | GH-FIX-006, EDUOPS-FR-068 | Sandbox/live mutation gate | Repository creation, collaborator invitation, branch protection, webhook/check-run, and submission-ref mutation are blocked until explicit sandbox/live approval. |


## 19. SRS-promoted GitHub adapter requirement anchors

| Test anchor | Requirement ID | Base STD gate | Acceptance focus | Expected RED condition |
|---|---|---|---|---|
| `STD-SRS-FR-080` | `EDUOPS-FR-080` | STD-086, STD-091 | Adapter mode defaults to fake-local and blocks unauthorized sandbox/live modes. | A missing or bypassed adapter-mode gate permits a network call or live mutation attempt. |
| `STD-SRS-FR-081` | `EDUOPS-FR-081` | STD-087 | Required GitHub operations return controlled result envelopes in mock-http mode. | A required operation lacks idempotency, side-effect class, audit fields, or mock response handling. |
| `STD-SRS-FR-082` | `EDUOPS-FR-082` | STD-089 | Credential reference flow never exposes raw credential values. | A raw credential fixture value appears in any adapter-visible artifact. |
| `STD-SRS-FR-083` | `EDUOPS-FR-083` | STD-090 | Queued, pushed, and confirmed submission states remain distinct. | A queued or pushed-only record is represented as confirmed without adapter evidence. |
| `STD-SRS-FR-084` | `EDUOPS-FR-084` | STD-091 | Sandbox/live mutation requires explicit gate approval. | Repository, collaborator, branch-policy, webhook/check-run, or submission-ref mutation proceeds without approval evidence. |
| `STD-SRS-NFR-034` | `EDUOPS-NFR-034` | STD-086, STD-087 | Fake-local and mock-http fixtures pass before sandbox/live connector action. | GitHub code requires a live service to pass local tests. |
| `STD-SRS-NFR-035` | `EDUOPS-NFR-035` | STD-088 | Visible GitHub names avoid raw student identifiers and visible PII. | Raw roster/student identifier appears in planned repository, branch, team, or ref names. |
| `STD-SRS-NFR-036` | `EDUOPS-NFR-036` | STD-087 | Error taxonomy and retry/terminal behavior are deterministic under mock responses. | Rate-limit, auth, scope, timeout, privacy, or gate-denial response is unclassified or silently retried indefinitely. |


## 20. Executable SLICE-A and GH-SLICE-0 test cards

[SLICE-A and GH-SLICE-0 Executable Test Cards](slice-a-executable-test-cards.md) close the first Ralph-loop readiness gap by defining exact commands, fixture paths, RED conditions, GREEN evidence paths, and no-live-action assertions for:

- `TC-SLICE-A-001` local skeleton gate;
- `TC-SLICE-A-002` evidence schema gate;
- `TC-SLICE-A-003` fixture corpus/hash/privacy gate;
- `TC-GH-000` fake-local GitHub no-network gate.

These cards are the only approved entry points for a product-code Ralph loop until additional cards are reviewed and committed.
## 19. M6 advisory C/C++ runner I/O contract fixture tests

These tests close the M6 runner I/O contract entry criterion for fixture-local RED/GREEN implementation. They do not claim official grading evidence, hosted execution, live external action, or host-wide sandbox mutation.

| Test ID | Trace | Test objective | Acceptance seed |
|---|---|---|---|
| STD-M6-001 | EDUOPS-FR-017, EDUOPS-FR-018, SWENG-EDUTECH-EVAL-RUNNER-IO | Validate `RunnerInputPackage` required fields, allowed C/C++ language profiles, source fixture references, and deterministic canonical hash. | Invalid/missing fields and non-C/C++ profiles fail before command planning; identical input packages hash identically. |
| STD-M6-002 | EDUOPS-FR-017, EDUOPS-NFR-029, SWENG-EDUTECH-EVAL-RUNNER-IO | Verify command-plan evidence is recorded before compile/run process start. | Compile/run command plan includes program, argv, cwd, env allowlist, stdin mode, and plan SHA-256. |
| STD-M6-003 | EDUOPS-FR-018, EDUOPS-FR-056, SWENG-EDUTECH-EVAL-RUNNER-IO | Verify compile/run result schema and advisory diagnostics for success and compile failure fixtures. | Compile failure records stderr hash and diagnostic; run stage is skipped; success records separate stdout/stderr hashes. |
| STD-M6-004 | EDUOPS-FR-018, EDUOPS-NFR-029, SWENG-EDUTECH-EVAL-RUNNER-IO | Verify timeout, memory, output-cap, and runtime-error failure modes. | Evidence records limit profile, observed/simulated usage, status code, and manual-review flag when needed. |
| STD-M6-005 | EDUOPS-FR-056, EDUOPS-NFR-029, SWENG-EDUTECH-EVAL-RUNNER-IO | Verify sandbox boundary negative fixtures for path traversal, network disabled, and unavailable controls. | Runner fails before execution for path escape or missing required controls and records zero network calls. |
| STD-M6-006 | EDUOPS-FR-017, EDUOPS-FR-018, SWENG-EDUTECH-EVAL-RUNNER-IO | Verify `RunnerEvidenceManifest` canonical schema and non-claims. | Manifest has `advisory_only=true`, `official_grading_evidence=false`, `live_external_action=false`, `network_adapter_calls=0`, `host_wide_sandbox_mutation=false`. |

## M8 constrained exporter test addendum

`STD-047` is extended for the constrained M8 fixture-local exporter scope by [Exporter implementation specification](../02-design-planning/exporter-implementation-specification.md). The first executable Ralph tests shall cover:

- `M8-T1`: `ExportRequest`, `ExportResult`, `ExportArtifact`, `ExportManifest`, target format, writer profile, status, and export warning code type contracts.
- `M8-T2`: manifest-only fixture adapter with deterministic canonical manifest hashing and placeholder/fallback artifact records.
- `M8-T3`: fail-closed guards for deferred writer profiles, host process request, live external action, DEMO-1 claim, unsupported blocks, and raw-secret leakage.

Acceptance boundary: these tests may assert `external_call_made=false`, `host_process_invoked=false`, and `demo_claim_made=false`; they shall not assert real DOCX/HWPX generation, visual fidelity acceptance, Hancom/LibreOffice/UNO execution, server-side conversion, or DEMO-1 closure.

## M7 mock-http fixture test addendum

`STD-087`, `STD-088`, `STD-089`, `STD-090`, and `STD-091` are extended for the constrained M7 mock-http fixture scope by [GitHub mock-HTTP fixture format specification](../02-design-planning/github-mock-http-fixture-specification.md). The first executable Ralph tests shall cover:

- `M7-MOCKHTTP-T1`: mock scenario, response, retry-policy, evidence-envelope type contracts, validation, and canonical evidence hash.
- `M7-MOCKHTTP-T2`: deterministic retry/backoff replay, terminal/retriable error classification, rate-limit and outage fixture handling, and no wall-clock sleeping.
- `M7-MOCKHTTP-T3`: fail-closed guards for write methods, non-clone operations, clone-readonly requests without approval, live/external flags, GitHub mutation flags, and raw-secret leakage.

Acceptance boundary: these tests may assert `adapter_mode=mock-http`, `operation_class=clone-only`, `external_call_made=false`, `external_side_effect_made=false`, `github_mutation_made=false`, and `live_external_action=false`; they shall not assert live GitHub readiness, real network behavior, credential lookup, production retry tuning, clone-readonly approval, or submission/provisioning state promotion.

## M7 clone-readonly integration-point test addendum

`STD-086`, `STD-088`, `STD-089`, `STD-090`, and `STD-091` are extended for the constrained M7 clone-readonly integration-point scope by [GitHub clone-readonly integration-point boundary specification](../02-design-planning/github-clone-readonly-integration-point-specification.md). The first executable Ralph tests shall cover:

- `M7-CLONE-READONLY-GATE-T1`: allowlist record, gate approval envelope, credential-reference status contract, dry-run clone plan request/envelope type contracts, and the decision pipeline functions (`evaluate_clone_readonly_allowlist`, `evaluate_clone_readonly_approval`, `evaluate_clone_readonly_credential_status`, `assemble_clone_readonly_dry_run_plan`) returning the §5 classifications and a canonical-JSON plan with hardcoded non-mutation flags.
- `M7-CLONE-READONLY-GATE-T2`: fail-closed safety guards including defensive non-`CloneReadonly` rejection, no-push/no-mutation invariants, privacy-naming pre-check delegation to `evaluate_privacy_naming`, and `scan_clone_readonly_evidence_for_raw_secrets` over every text-bearing record/plan field.

Acceptance boundary: these tests may assert `adapter_mode=clone-readonly`, `operation_class=clone-only`, `external_call_made=false`, `external_side_effect_made=false`, `github_mutation_made=false`, `live_external_action=false`, `clone_readonly_executed=false`, and `no_raw_secret_observed=true`; they shall not assert live GitHub readiness, real network behavior, real `git clone`/`git fetch` execution, credential lookup/rotation, production retry/backoff tuning, human approval workflow authority, submission/provisioning state promotion, or DEMO-1 acceptance. Live `clone-readonly` execution remains separately approved by a human-executed runbook.

## M7 clone-readonly approval workflow UX test addendum

`STD-050`, `STD-052`, `STD-079`, `STD-083`, `STD-086`, `STD-088`, `STD-089`, and `STD-091` are extended for the constrained fixture-local approval workflow UX scope by [Clone-readonly human approval workflow UX specification](../02-design-planning/clone-readonly-approval-workflow-ux-specification.md). The first executable Ralph tests shall cover:

| Test ID | Trace | Test objective | Acceptance seed |
|---|---|---|---|
| STD-M7-APPROVAL-UX-001 | EDUOPS-FR-025, EDUOPS-FR-026, EDUOPS-NFR-010 | Validate approval UX role/status/action matrix. | Only `course_admin` and `platform_admin` can approve a pending fixture request; instructor/TA/student/evaluator actions are limited by role. |
| STD-M7-APPROVAL-UX-002 | EDUOPS-FR-023, EDUOPS-FR-024, EDUOPS-NFR-035 | Validate redacted clone-readonly request summary display. | UI model shows source hash, requested ref, credential-reference status, and privacy-decision count without raw URL/PII/secret strings. |
| STD-M7-APPROVAL-UX-003 | EDUOPS-NFR-004, EDUOPS-NFR-013, EDUOPS-NFR-035 | Validate fail-closed blocked/expired/missing-credential states. | Approve action is disabled and reason codes are shown when approval is denied, expired, blocked, or credential status is missing/expired/revoked for a private clone. |
| STD-M7-APPROVAL-UX-004 | EDUOPS-FR-021, EDUOPS-FR-025, EDUOPS-NFR-010 | Validate approval UX evidence and non-claims. | Fixture evidence records predecessor dry-run plan id/hash, approval action, audit preview ids, accessibility labels, and hardcoded `external_call_made=false`/`github_mutation_made=false`/`clone_readonly_executed=false`. |

Acceptance boundary: these tests may assert local UI state, deterministic fixture evidence, redacted display fields, accessibility labels, and no-live-action indicators. They shall not assert live GitHub readiness, real network behavior, real `git clone`/`git fetch` execution, credential lookup/rotation, production notification delivery, external identity provider integration, submission/provisioning state promotion, or DEMO-1 acceptance.

## M7 student pre-cloned local-checkout reader test addendum

`STD-M7-STUDENT-LOCAL-CHECKOUT-READER-001`, `STD-M7-STUDENT-LOCAL-CHECKOUT-READER-002`, and `STD-M7-STUDENT-LOCAL-CHECKOUT-READER-003` are introduced for the constrained fixture-local student pre-cloned local-checkout reader scope by [Student pre-cloned local-checkout reader specification](../02-design-planning/student-pre-cloned-local-checkout-reader-specification.md). The executable Ralph tests shall cover:

| Test ID | Trace | Test objective | Acceptance seed |
|---|---|---|---|
| STD-M7-STUDENT-LOCAL-CHECKOUT-READER-001 | EDUOPS-FR-002, EDUOPS-FR-003, EDUOPS-FR-004, EDUOPS-NFR-035 | Validate the fixture-local student local-checkout reader input contract, deterministic envelope, and per-file redaction. | `read_student_local_checkout` accepts a `StudentLocalCheckoutReadRequest` with `approval_predecessor_mode='student_local_checkout'` and an `audit_clone_readonly_plan_*`-prefixed `approved_dry_run_plan_id`, reads expected files under `<workspace_root_path>/<relative_repo_path>/`, redacts `workspace_path_label` and `relative_repo_path` to FNV-1a 64 envelopes, redacts each file path to a per-file `path_hash`, computes per-file `content_sha256` (in-crate SHA-256), classifies content as `text-utf8` or `binary-opaque` via a leading-4096-byte heuristic, emits deterministic sorted-key canonical JSON + in-crate `evidence_sha256`, builds per-file `audit_student_local_checkout_file_<read_id>_<idx>_<path_hash_short>` audit ids plus a per-read `audit_student_local_checkout_read_<read_id>` audit id, and returns a `StudentLocalCheckoutReadEvidence` with hardcoded `external_call_made=false`/`external_side_effect_made=false`/`github_mutation_made=false`/`live_external_action=false`/`clone_readonly_executed=false`/`network_call_made=false`/`credential_resolved=false`/`local_checkout_read_executed=true`/`no_raw_secret_observed=true`/`no_raw_repository_url_persisted=true` literals. Implemented by `crates/eduops_domain/tests/m7_student_local_checkout_reader_contract.rs` (6 cases). |
| STD-M7-STUDENT-LOCAL-CHECKOUT-READER-002 | EDUOPS-FR-023, EDUOPS-FR-024, EDUOPS-NFR-004, EDUOPS-NFR-013, EDUOPS-NFR-035 | Validate the spec §4 / §6 fail-closed safety guards. | Top-level rejections abort emission with `STUDENT_LOCAL_CHECKOUT_APPROVAL_PLAN_MISSING` (missing or wrong-prefix approved dry-run plan id), `STUDENT_LOCAL_CHECKOUT_INPUT_MODE_MISMATCH` (`approval_predecessor_mode != "student_local_checkout"`), `STUDENT_LOCAL_CHECKOUT_NOT_AUTHORIZED` (unknown role), `STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED` (pre-construction request scan over every text-bearing request field hits a raw GitHub PAT prefix, URL credential form, raw HTTPS/HTTP/SSH URL, raw email, or SSH PEM blob), and `STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED` again via per-file content scan over the read byte buffer. Per-file rejection records emit `STUDENT_LOCAL_CHECKOUT_PATH_ESCAPE` (lex-only `..` segment / absolute / root / prefix / NUL byte), `STUDENT_LOCAL_CHECKOUT_EXPECTED_FILE_MISSING` (metadata or read error), `STUDENT_LOCAL_CHECKOUT_FILE_SIZE_EXCEEDED` (metadata `len() > safe_read_byte_cap`), and `STUDENT_LOCAL_CHECKOUT_INVALID_UTF8` (text-classified file with full-file UTF-8 decode failure). Every `redacted_reason` contains the rejection code only; no offending bytes are echoed. Implemented by `crates/eduops_domain/tests/m7_student_local_checkout_reader_safety_contract.rs` (17 cases). |
| STD-M7-STUDENT-LOCAL-CHECKOUT-READER-003 | EDUOPS-FR-023, EDUOPS-FR-024, EDUOPS-NFR-004, EDUOPS-NFR-013, EDUOPS-NFR-035 | Validate the spec §6 belt-and-suspenders post-construction evidence-text scan and the defensive rule 5 canonical-path comparison guard. | `scan_local_checkout_evidence_for_raw_secrets(&StudentLocalCheckoutReadEvidence)` walks every text-bearing evidence field (schema_version, read_id, approved_dry_run_plan_id, FNV-1a 64 workspace/relative-repo path hashes, requested_by_role, requested_at_utc, canonical_json, evidence_sha256, every `audit_event_ids[i]`, every accepted record's path_hash/content_sha256/content_kind/audit_event_id, every rejected record's reason_code/redacted_path_hash/redacted_reason) and rejects any byte-stream PAT prefix / URL credential form / SSH PEM blob hit with `STUDENT_LOCAL_CHECKOUT_RAW_SECRET_REJECTED`; `read_student_local_checkout` invokes the scan immediately before `Ok(evidence)`. After each successful `std::fs::read`, the reader canonicalizes `abs_path` and (lazily) the workspace boundary `<workspace_root_path>/<relative_repo_path>/` via `std::fs::canonicalize` and aborts emission with `STUDENT_LOCAL_CHECKOUT_READ_OUTSIDE_WORKSPACE` whenever the canonical absolute path does not `Path::starts_with` the canonical boundary; canonicalize failures on either path also abort with the same code for defense-in-depth against canonicalize-time TOCTOU. Implemented by `crates/eduops_domain/tests/m7_student_local_checkout_reader_evidence_scan_contract.rs` (12 cases) and `crates/eduops_domain/tests/m7_student_local_checkout_reader_read_outside_workspace_contract.rs` (4 `#[cfg(unix)]`-gated cases using `std::os::unix::fs::symlink`). |

Acceptance boundary: these tests may assert local fixture-only filesystem reads inside a temporary workspace boundary, deterministic canonical JSON + in-crate SHA-256 hashes, FNV-1a 64 path/label redaction, per-file SHA-256 content redaction, text/binary content classification heuristics, hardcoded no-live evidence flags, fail-closed `STUDENT_LOCAL_CHECKOUT_*` rejection codes, code-only rejection text, post-construction evidence-text raw-secret rejection, defensive rule-5 canonical-path comparison rejection, and `#[cfg(unix)]`-gated symlink-escape detection. They shall not assert live HTTPS/SSH probe of any GitHub repository URL, real `git clone`/`git fetch`/`git push`/`git ls-remote` execution, real credential resolution / token refresh / rotation / storage modification, repository administration, real desktop file-picker UI / drag-and-drop / Tauri shell wiring, real authorization-predecessor lookup against a live identity provider, network call of any kind, submission/provisioning state promotion, evaluation-result authority, distinct rule-4 escaping-symlink `PATH_ESCAPE` classification (the new rule-5 guard catches escaping symlinks under `READ_OUTSIDE_WORKSPACE`; the distinct rule-4 classification refinement remains deferred per spec authority), strict rule-6 not-symlink / not-device / not-directory file-kind check, password-form key-value detection beyond the explicitly-enumerated SSH PEM blob headers, full-Unicode NFC normalization, SHA-256 source-URL audit hash upgrade beyond the existing FNV-1a 64 envelope, shared FNV-1a 64 helper extraction across `eduops_domain` and `eduops_git`, additional predecessor reference kinds in the approval workflow VM, or DEMO-1 acceptance.

## MB-DESKTOP desktop-app development plan test addendum

`STD-MB-DESKTOP-D1-CONFIG-001`, `STD-MB-DESKTOP-D5-HOME-001`, and `STD-MB-DESKTOP-D4-SMOKE-TEMPLATE-001` are introduced for the constrained fixture-local milestone-bootstrap desktop-app development plan scope by [Desktop App Development Plan](../06-implementation/desktop-app-development-plan.md). The implemented executable Ralph tests shall cover:

| Test ID | Trace | Test objective | Acceptance seed |
|---|---|---|---|
| STD-MB-DESKTOP-D1-CONFIG-001 | EDUOPS-NFR-004, EDUOPS-NFR-013, EDUOPS-NFR-035 | Validate the fixture-local Tauri configuration file presence and four structural property contract assertions per desktop-app development plan §6 D1 Step 1. | `apps/desktop/tauri.conf.json` exists and is read by `std::fs::read_to_string`; `productName` value segment contains `EduOps`; `frontendDist` value segment references `../desktop-ui/dist`; configuration does not declare any `"updater"` key, any `"publish"` key, an `http://` URL, or an `https://` URL; configured window `"title"` value contains `EduOps Desktop`. Implemented by `apps/desktop/tests/desktop_tauri_config.rs` (4 cases: `desktop_tauri_config_product_name_contains_eduops`, `desktop_tauri_config_frontend_dist_references_desktop_ui_dist`, `desktop_tauri_config_has_no_updater_publish_or_external_url`, `desktop_tauri_config_window_title_equals_eduops_desktop`). The existing `apps/desktop/tests/ui_shell_launch_health.rs` M1A session-capability test remains green. No Tauri runtime crate adopted; no Cargo dependency added beyond existing path deps; no binary entrypoint introduced. |
| STD-MB-DESKTOP-D5-HOME-001 | EDUOPS-FR-002, EDUOPS-FR-021, EDUOPS-NFR-004, EDUOPS-NFR-010, EDUOPS-NFR-013, EDUOPS-NFR-035 | Validate the fixture-local desktop home screen four-section deterministic HTML render per desktop-app development plan §6 D5 (header / instructor panel / student panel / diagnostics panel) plus structural HTML and accessibility invariants. | `apps/desktop-ui/src/desktopHomeRender.mjs` exports `renderDesktopHomeScreen(model)` and produces a deterministic HTML string with exactly one `data-section="header"` / `"instructor-panel"` / `"student-panel"` / `"diagnostics-panel"` marker each, each `<section>` carrying an `aria-label`, the header containing `<h1>EduOps Desktop</h1>` plus `live_external_action=false` / `adapter_modes=fake,local` / `ui_shell=tauri2-webview2-shell` lines, exactly one `data-no-live-action="true"` attribute, the instructor panel emitting the `create-local-course` button with `aria-label` / `aria-disabled="true"` / `disabled` / `data-state="no-live-action"` attributes plus the redacted SLICE-A evidence preview (`course_eduops-m0_2026-spring`, `audit_course_create_req-ui-slice-a-001`) plus a `data-non-claim="live-github-controls"` notice with `github_mutation_made=false`, the student panel emitting a `data-state="read-only"` placeholder plus `direct_ui_filesystem_access=false` / `direct_ui_git_access=false` lines, the diagnostics panel emitting `ipc_health=ok` / `app_version=<value>` / `runtime_boundary=fixture-local` / `evidence_path=build/evidence/slice-a/local-skeleton` / `network_request_enabled=false` lines, the rendered output containing the `live_external_action=false` literal substring, the rendered output containing no `https?://` / `git@` / `ghp_` / `github_pat_` / URL-credential (`://...:...@`) / email-shaped substring, byte-identical output across repeated calls with the same model, and structural invariants preserved when rendering an alternate model (different `appVersion`). Implemented by `apps/desktop-ui/tests/desktop-home-render.test.mjs` (deterministic structural HTML + accessibility audit; passes `desktop-home-render=ok` against the controlled SLICE-A action evidence shape). No new Cargo dependency; no Tauri runtime crate adoption; no IPC invocation; no binary entrypoint; no live external action; no credential lookup; no network call. |
| STD-MB-DESKTOP-D4-SMOKE-TEMPLATE-001 | EDUOPS-NFR-004, EDUOPS-NFR-013, EDUOPS-NFR-035 | Validate the fixture-local desktop smoke evidence template Node script with the `--dry-run`-only contract per desktop-app development plan §6 D4. | `apps/desktop-ui/scripts/desktop-smoke-template.mjs` accepts only the `--dry-run` flag, reads Git HEAD via `git rev-parse HEAD` and Git branch via `git rev-parse --abbrev-ref HEAD` (read-only subprocess calls), and writes a deterministic `run-summary.json` JSON object to stdout with the 11 required keys `status` / `app_command_used` / `git_head` / `git_branch` / `os_platform` / `node_version` / `arch` / `live_external_action` / `network_request_enabled` / `screenshot_path_placeholder` / `reviewer_attestation_field` (insertion-ordered, two-space-indented); hardcoded values are `status="candidate-for-review"` / `app_command_used="<dry-run-inert>"` / `live_external_action=false` / `network_request_enabled=false` / `screenshot_path_placeholder="<not_captured>"` / `reviewer_attestation_field="<pending>"`; `os_platform` / `node_version` / `arch` match `process.platform` / `process.version` / `process.arch`; `git_head` is hex of length ≥ 7; `git_branch` is a non-empty string; stdout contains no `https?://` / `git@` / `ghp_` / `github_pat_` / URL-credential / email-shaped substring; two consecutive `--dry-run` invocations on the same Git HEAD produce byte-identical stdout; no-args invocations and unknown-flag invocations fail with non-zero status and a stderr message mentioning `dry-run`. Implemented by `apps/desktop-ui/tests/desktop-smoke-template.test.mjs` (spawns the script via `child_process.spawnSync` with `process.execPath`; passes `desktop-smoke-template=ok`). No real desktop launch; no real screenshot capture; no real `cargo tauri dev`/`build` invocation; no Git mutation; no network call; no remote action. |
| STD-MB-DESKTOP-D3-ENTRYPOINT-001 | EDUOPS-FR-002, EDUOPS-NFR-004, EDUOPS-NFR-013, EDUOPS-NFR-035 | Validate the fixture-local first path-B Tauri 2 binary entrypoint wiring and the opt-in `tauri-app` feature boundary per [Desktop Entrypoint Dependency Adoption Authorized Decision](../02-design-planning/desktop-entrypoint-dependency-adoption-authorized-decision.md) §3-§5 and desktop-app development plan §6 D3. | `apps/desktop/src/main.rs` exists and declares `fn main`; calls `tauri::Builder::default()` and `tauri::generate_context!()`; references `query_session_capabilities` (the only authorized IPC command surface for the first increment); contains none of `updater` / `fs_scope` / `shell_scope` / `tauri_plugin_updater` / `tauri_plugin_shell` / `tauri_plugin_fs` / `tauri_plugin_http` / `tauri_plugin_dialog` / `tauri_plugin_store` / `http_request` / `reqwest`. `apps/desktop/Cargo.toml` declares a `[[bin]]` target with `path = "src/main.rs"` and `required-features = ["tauri-app"]`; declares optional `tauri 2` / `serde 1` / `serde_json 1` runtime dependencies, optional `tauri-build 2` `[build-dependencies]` entry, and an opt-in `tauri-app` feature that activates all four; does not depend on any forbidden Tauri plugin. `apps/desktop/build.rs` invokes `tauri_build::build()` only under `#[cfg(feature = "tauri-app")]`, short-circuiting when the feature is not enabled. Default `cargo check -p eduops_desktop` and `cargo check --workspace` build the library only and never link the Tauri runtime crate; the opt-in `cargo check --features tauri-app` path is documented to fail closed at pkg-config for `gio-2.0` / `javascriptcoregtk-4.1` until the host installs WebKitGTK 4.1 per [DEC-OS-001 Windows and Linux Desktop Target](../02-design-planning/dec-os-001-windows-linux-desktop-target.md) (user-executed gate). Implemented by `apps/desktop/tests/desktop_entrypoint.rs` (5 cases: `desktop_binary_entrypoint_main_rs_exists`, `desktop_binary_entrypoint_main_rs_wires_tauri_builder`, `desktop_binary_entrypoint_main_rs_preserves_session_capability_only`, `desktop_cargo_toml_declares_minimal_tauri_dependency_set`, `desktop_build_rs_invokes_tauri_build`). The existing `apps/desktop/tests/ui_shell_launch_health.rs` M1A session-capability test remains green; the existing `apps/desktop/tests/desktop_tauri_config.rs` 4 cases remain green. |
| STD-MB-DESKTOP-D2-NPM-SCRIPTS-001 | EDUOPS-NFR-004, EDUOPS-NFR-013, EDUOPS-NFR-035 | Validate the fixture-local D2 npm desktop scripts and the fail-closed Tauri-CLI preflight wrappers per [Desktop Entrypoint Dependency Adoption Authorized Decision](../02-design-planning/desktop-entrypoint-dependency-adoption-authorized-decision.md) §6 and desktop-app development plan §6 D2. | Root `package.json` declares `desktop:prepare` (delegates to `npm run m0:ui-build`), `desktop:smoke` (delegates to `node apps/desktop-ui/scripts/desktop-smoke-template.mjs --dry-run`), `desktop:dev` (delegates to `node scripts/desktop-dev-preflight.mjs`), and `desktop:build` (delegates to `node scripts/desktop-build-preflight.mjs`). `scripts/desktop-dev-preflight.mjs` and `scripts/desktop-build-preflight.mjs` exist; each wrapper source references `cargo-tauri` / `cargo tauri` detection, `DEC-OS-001`, and a `process.exit(1)` fail-closed branch; each wrapper does NOT contain an unconditional `spawnSync('cargo', ['tauri', 'dev', ...])` / `spawnSync('cargo', ['tauri', 'build', ...])` call; each wrapper probes `cargo tauri --version` and, on failure, emits a fail-closed stderr message containing `Tauri CLI` and `DEC-OS-001` plus the install hint and probe stderr, then `process.exit(1)`; on success, each wrapper prints the detected version and the user-executable `cargo tauri dev|build --manifest-path apps/desktop/Cargo.toml --features tauri-app` command and exits 0 without spawning the real launch / installer build. Implemented by `apps/desktop-ui/tests/desktop-launch-scripts.test.mjs` (structural assertions over `package.json` and wrapper sources plus runtime assertions spawning each wrapper and verifying the fail-closed exit code and stderr; passes `desktop-launch-scripts=ok`). The wrappers never spawn `cargo tauri dev`/`build` themselves even when the CLI is present — real launch and installer build remain user-executed gates per authorization §6. |
| STD-MB-DESKTOP-D6-EVIDENCE-VALIDATE-001 | EDUOPS-NFR-004, EDUOPS-NFR-013, EDUOPS-NFR-035 | Validate the fixture-local D6 user-observed launch evidence schema-validation helper per [Desktop D6 User-Observed Launch Evidence Shape Specification](../02-design-planning/desktop-d6-launch-evidence-shape-specification.md) §3.2 / §5 / §6 and the [Desktop D6 User-Observed Launch Capture Runbook](../06-implementation/desktop-d6-launch-capture-runbook.md). | `apps/desktop-ui/scripts/desktop-d6-evidence-validate.mjs` exists and is invoked via `node apps/desktop-ui/scripts/desktop-d6-evidence-validate.mjs <path-to-run-summary.json>`. The helper reads the file with `readFileSync`, parses it as JSON, audits that all 38 D6 spec §3.2 keys are present (`adapter_modes`, `app_command_used`, `app_version`, `arch`, `audit_event_id`, `capture_artifact_kind`, `capture_artifact_path`, `capture_artifact_sha256`, `desktop_capture_environment`, `external_call_made`, `git_branch`, `git_head`, `github_mutation_made`, `host_runtime_pkgconfig_status`, `human_attestation_visible_ui_fields`, `ipc_health`, `live_external_action`, `network_request_enabled`, `node_version`, `npm_version`, `os`, `os_platform`, `platform`, `platform_match`, `platform_webview_runtime`, `platform_webview_runtime_accepted`, `remote_origin_url`, `required_human_evidence_remaining`, `reviewer_owner`, `rust_toolchain`, `schema_version`, `status`, `tauri_cli_version`, `tauri_version`, `tc_ui_shell_001`, `tc_ui_shell_002`, `tc_ui_shell_003`, `xdg_session_type`), runs D6 spec §6 redaction rules 1–5 (PAT prefix `/(?:ghp_|github_pat_)/i`; URL credential form `/:\/\/[^\s/]*:[^\s/@]+@/`; raw HTTPS/HTTP/SSH URL `/https?:\/\/|git@/`; SSH PEM blob `/-----BEGIN .*PRIVATE KEY-----/`; raw email applied to `reviewer_owner` only — rules 6 long-digit and 7 student id are deferred per spec note), and evaluates the §5 acceptance predicate (every hardcoded no-live boolean equals `false`, `remote_origin_url` equals the literal `"<none>"`, `tc_ui_shell_001..003` all true, `human_attestation_visible_ui_fields` true, `platform_match` true, `platform_webview_runtime_accepted` true, `ipc_health` equals `"ok"`, `required_human_evidence_remaining` is `[]`, `capture_artifact_sha256` is `/^[0-9a-f]{64}(?:,[0-9a-f]{64})?$/i`, `capture_artifact_path` non-empty and non-placeholder, `reviewer_owner` not `<pending>` and not placeholder-shaped, `platform_webview_runtime` not placeholder-shaped). The helper emits one JSON line on stdout with `validation_status` ∈ {`accepted`, `candidate-for-review`, `schema-error`, `predicate-violation`, `redaction-violation`, `parse-error`, `read-error`, `usage-error`}, `validation_reason`, `input_status`, `predicate_violations`, and `redaction_violations`; exit codes are 0 for accepted, 1 for candidate-for-review, 2 otherwise. The helper is purely read-only — no `writeFileSync`, no `spawn`/`spawnSync`, no `fetch`, no `cargo` invocation, no host runtime install, no real launch, no screenshot capture, no IPC call. Implemented by `apps/desktop-ui/tests/desktop-d6-evidence-validate.test.mjs` (8 cases: placeholder template → candidate-for-review exit 1; minimal accepted fixture covering all 38 keys → accepted exit 0; missing schema key → schema-error exit 2 naming the missing key; mutated `live_external_action=true` → predicate-violation exit 2 naming the violation; planted PAT prefix → redaction-violation exit 2 naming pat-prefix; planted URL credential form → redaction-violation exit 2 naming url-credential-form; planted raw `https://` URL → redaction-violation exit 2 naming raw-repository-url; malformed JSON → parse-error exit 2; passes `desktop-d6-evidence-validate=ok cases=8`). Docs/control scaffolding supporting this helper: the D6 evidence-shape spec at `e656b8e` defines the 38-key schema and the acceptance predicate; the placeholder JSON template `docs/03-verification-validation/desktop-d6-launch-evidence-template.json` at `8263f8a` is the canonical input shape; the user-executed capture runbook at `fa57f01` is the reference for the user-executed flow that the helper validates. The helper never opens or closes the D6 gate; gate closure is a separate Ralph follow-up that authors `docs/06-implementation/desktop-d6-launch-gate-evidence.md` after the user returns real captured evidence per the runbook §5 and D6 spec §9. |

Acceptance boundary: these tests may assert local fixture-only Tauri configuration file presence and structural properties (`apps/desktop/tauri.conf.json`), deterministic four-section desktop home screen HTML render with structural HTML + accessibility invariants (`apps/desktop-ui/src/desktopHomeRender.mjs` + `apps/desktop-ui/tests/desktop-home-render.test.mjs`), the fixture-local desktop smoke evidence template `--dry-run`-only schema (`apps/desktop-ui/scripts/desktop-smoke-template.mjs` + `apps/desktop-ui/tests/desktop-smoke-template.test.mjs`), the first path-B Tauri 2 binary entrypoint wiring under the opt-in `tauri-app` feature (`apps/desktop/src/main.rs` + `apps/desktop/build.rs` + `apps/desktop/Cargo.toml` opt-in feature + `apps/desktop/tests/desktop_entrypoint.rs`), the D2 npm desktop scripts with fail-closed Tauri-CLI preflight wrappers (root `package.json` + `scripts/desktop-dev-preflight.mjs` + `scripts/desktop-build-preflight.mjs` + `apps/desktop-ui/tests/desktop-launch-scripts.test.mjs`), and the D6 user-observed launch evidence schema-validation helper (`apps/desktop-ui/scripts/desktop-d6-evidence-validate.mjs` + `apps/desktop-ui/tests/desktop-d6-evidence-validate.test.mjs`) with its docs/control scaffolding (`desktop-d6-launch-evidence-shape-specification.md`, `desktop-d6-launch-evidence-template.json`, `desktop-d6-launch-capture-runbook.md`). Tauri 2 Cargo dependency adoption is bounded to the opt-in `tauri-app` feature (optional `tauri 2` / `serde 1` / `serde_json 1` runtime deps; optional `tauri-build 2` build-dep; `[[bin]] required-features = ["tauri-app"]`); the default `cargo check --workspace` gate stays clean offline and never compiles the Tauri runtime crate or its WebKitGTK transitive dependencies. The `desktop:dev` / `desktop:build` preflight wrappers never spawn `cargo tauri dev` / `cargo tauri build` themselves. The D6 evidence-validation helper is purely read-only — no `writeFileSync`, no `spawn`/`spawnSync`, no `fetch`, no `cargo` invocation, no host runtime install. These tests shall not assert real `cargo tauri dev` / `cargo tauri build` execution, real `cargo check --features tauri-app` invocation, real WebKitGTK / WebView2 runtime installation, real desktop window display, real Tauri IPC invocation beyond the existing `query_session_capabilities` M1A session-capability command (no additional IPC command surface is authorized by the first path-B increment per authorization §2), real screenshot capture, real screen-recording, end-to-end interactive accessibility audit with real screen-reader, keyboard navigation simulation on a real desktop window, installer publication, DEMO-1 acceptance, real reviewer attestation workflow, real credential resolution / token refresh / rotation / storage modification, network call of any kind, remote action, repository administration, submission/provisioning state promotion, evaluation-result authority, real D6 user-observed launch capture, real `desktop-d6-launch-gate-evidence.md` authorship (a separate Ralph follow-up gated by user-returned evidence), D6 spec §6 rules 6 (long-digit) or 7 (student id) enablement (authorized only by a controlled D6 spec version bump that lists the field whitelist), or user-managed external-repo boundary actions per `EDUOPS-DEC-064`/`EDUOPS-DEC-065` and the desktop-app development plan §5 boundary record. The desktop-app development plan §6 D6 user-observed launch gate remains explicitly user-executed and out of Ralph scope.
