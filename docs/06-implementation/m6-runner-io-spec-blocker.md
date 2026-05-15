---
title: M6 Evaluation Runner I/O Contract Specification Gap Closure
document_id: EDUOPS-M6-RUNNER-IO-SPEC-BLOCKER
version: 0.1.0
status: blocker-recorded
date: 2026-05-15
owner: develop
quality_context: ISO 9001 draft documented information
traceability:
  upstream:
    - SWENG-EDUTECH-IMPLEMENTATION-MILESTONES
    - SWENG-EDUTECH-EVAL-EXEC
    - SWENG-EDUTECH-PROCESS-IPC
    - SWENG-EDUTECH-DOMAIN-IDL
  gaps_recorded:
    - Evaluation runner I/O contract (M6 row in implementation-milestones §6)
---

# M6 Evaluation Runner I/O Contract Specification Gap Closure

## 1. Purpose

This document records the controlled gap-closure decision for the evaluation runner I/O contract specification before the M6 SLICE-E advisory C/C++ runner gate is claimed. The "Evaluation runner I/O contract" entry in the milestone-gated gap table of [Implementation milestones §6](implementation-milestones.md) is listed as `Required before M6` with the rationale that the runner must define command layout, resource limits, sandbox boundary, and evidence schema before code.

[Evaluation execution profile](../02-design-planning/evaluation-execution-profile.md) defines execution profiles (student local pre-check, instructor/lab runner, GitHub Actions, self-hosted runner), Windows sandbox control candidates (Job Object limits, AppContainer/low-integrity process options, filesystem allowlists, network blocking, timeout, memory/process limits, working-directory isolation, log redaction), and evaluation-evidence schema seeds (assignment version, submission commit SHA, compiler/toolchain profile, command line and environment profile hash, timeout/memory/process/filesystem/network policies, stdout/stderr/log hashes, test result summary and raw result references, sandbox violations and manual review flags) at a design-level draft. It does not yet contain:

- a concrete `RunRequest` / `RunResult` / `RunnerEvidence` type contract for the `eduops_runner::RunnerAdapter` trait covering command layout, argv, stdin/stdout/stderr handling, environment variable allowlist, working-directory isolation, and toolchain profile selection;
- a controlled `ResourceLimitsProfile` schema for timeout (wall + CPU), peak memory, process count, file descriptor count, output byte cap, and filesystem allowlist with deterministic canonical JSON;
- a controlled `SandboxProfile` specification for Linux (rlimit/seccomp filter list/namespace allowlist/cgroup limits/network-deny) and Windows (Job Object limits, AppContainer/low-integrity profile, network blocking, filesystem allowlist), with explicit fail-closed behavior on configuration mismatch;
- a controlled `EvaluationEvidence` JSON manifest schema with sorted canonical keys, SHA-256 over stdout/stderr/log artifacts, sandbox-violation records, manual-review flags, and audit-event linkage;
- error/timeout/OOM/sandbox-violation classification with deterministic `runner_error_code` enumeration distinct from `EDUOPS_IO_*` and `EDUOPS_GATE_*`;
- audit evidence requirements covering pre-execution authorization, command-line/environment hash recording, and post-execution evidence handoff per the [process topology and IPC contract](../02-design-planning/process-topology-and-ipc-contract.md) request/response envelope;
- a fail-closed offline rule consistent with AC-009 of the [access-control authorization model](../02-design-planning/access-control-authorization-model.md) for runner adapters that cannot prove sandbox configuration.

Authoring or commissioning the evaluation runner I/O contract crosses a design/decision boundary that requires human review of policy authority, OS sandboxing strategy, toolchain selection (gcc/clang/MSVC), resource-limit policy across Windows/Linux/macOS hosts, evaluation-evidence retention/redaction policy, and academic integrity safeguards (advisory vs official-evaluation separation). The Ralph loop must not author or accept that specification directly under its non-delegable safety boundary because:

- system-level sandboxing (seccomp BPF, namespace unshare, cgroup limits, Windows Job Objects, AppContainer manifests) requires careful host-policy review and falls outside Ralph's local fixture-only execution boundary;
- compiler invocation, real C/C++ host execution, and external toolchain binding require build-host/policy authority;
- unsafe C/C++ execution is identified as a primary risk in `implementation-milestones.md` §M6 and `EDUOPS-R-004`/`EDUOPS-R-033`;
- official/advisory evaluation-evidence separation is an academic policy boundary owned by a human authority.

## 2. Decision

| Field | Value |
|---|---|
| Decision ID | `EDUOPS-DEC-M6-RUNNER-IO-SPEC-DEFERRED` |
| Decision date | 2026-05-15 |
| Status | blocker-recorded; M6 gate not claimable under Ralph |
| Authority required | human design owner with sandbox policy, toolchain selection, and academic integrity authority |
| Ralph delegation | not authorized to author the specification or implement runner behavior |

The evaluation runner I/O contract specification is deferred to a separate controlled document/decision pass. The M6 SLICE-E advisory C/C++ runner milestone remains unclaimed under Ralph until the runner I/O contract is authored and accepted by an authorized human owner.

## 3. M6 status under this gap-closure decision

M6 status under this gap-closure decision:

- the `eduops_runner` crate retains its `RunnerAdapter` trait stub with `adapter_id()` only; no `RunRequest` / `RunResult` / `RunnerEvidence` types are added;
- no executable RED/GREEN runner-adapter tests are queued under Ralph;
- no host C/C++ compilation, no host process execution, no sandbox configuration code is authored under Ralph;
- the M6 row in the active task queue records this deferral and remains `pending-after-M6-RUNNER-IO-SPEC-and-human-authored-spec` for `M6-GATE`.

This gap closure does not claim, demonstrate, or imply any C/C++ advisory runner behavior. It records the deferral and keeps the active task queue safe.

## 4. Required follow-up before claiming runner adapter implementation

The following work shall be completed by an authorized human owner before any milestone or gate claims advisory C/C++ runner behavior:

1. author `docs/02-design-planning/evaluation-runner-io-contract.md` covering:
   - `RunRequest` / `RunResult` / `RunnerEvidence` type contract for the `RunnerAdapter` trait, including command/argv/env, stdin/stdout/stderr handling, working-directory isolation, and toolchain profile selection (gcc/clang/MSVC and version policy);
   - `ResourceLimitsProfile` canonical JSON schema (wall/CPU timeout, peak memory, process count, file descriptor count, output byte cap, filesystem allowlist) consistent with `evaluation-execution-profile.md` §4–§5;
   - `SandboxProfile` specification for Linux (rlimit/seccomp/namespace/cgroup) and Windows (Job Object limits/AppContainer/network blocking/filesystem allowlist) with fail-closed semantics on configuration mismatch;
   - `EvaluationEvidence` JSON manifest schema with sorted canonical keys, SHA-256 over stdout/stderr/log artifacts, sandbox-violation records, manual-review flags, and audit-event linkage;
   - `runner_error_code` enumeration distinct from `EDUOPS_IO_*` and `EDUOPS_GATE_*`, including timeout/OOM/sandbox-violation/path-escape classifications;
   - audit evidence requirements covering pre-execution authorization and post-execution evidence handoff;
   - fail-closed offline rule consistent with AC-009 of the [access-control authorization model](../02-design-planning/access-control-authorization-model.md);
   - test requirements aligned with the M6 acceptance gates (advisory results cannot be promoted to official grading evidence; timeout/memory/path-traversal negative fixtures pass; runner emits audit evidence before external process start; runner cannot touch host files outside the permitted workspace boundary);
2. author an explicit acceptance/decision record updating the milestone-gated gap table entry from open to closed;
3. update the affected RTM and STD rows to reference the new specification as the runner I/O contract acceptance source;
4. coordinate with the [process topology and IPC contract](../02-design-planning/process-topology-and-ipc-contract.md) for runner-worker boundary and envelope expectations, and with the [canonical domain IDL](../02-design-planning/canonical-domain-idl.md) for evidence-type identity.

Only after these steps may a later Ralph or implementation pass create executable M6 tasks (`M6-T*`) or claim advisory C/C++ runner behavior in an M6 evidence summary.

## 5. Why this is a recorded blocker rather than a closed gap

The Ralph safety boundary prohibits live external action, destructive change, system-level sandbox configuration, and any work that requires authority Ralph does not hold. Authoring the evaluation runner I/O contract specification is a design decision pass that requires:

- sandbox policy authority spanning Linux and Windows host configurations;
- toolchain selection authority (gcc/clang/MSVC and version policy);
- academic integrity authority for advisory vs official-evaluation separation;
- design owner sign-off through the [decision log](../05-decisions/decision-log.md);
- coordination with the [evaluation execution profile](../02-design-planning/evaluation-execution-profile.md), [process topology and IPC contract](../02-design-planning/process-topology-and-ipc-contract.md), [canonical domain IDL](../02-design-planning/canonical-domain-idl.md), and the [risk register](../04-risk-management/risk-register.md) entries for unsafe C/C++ execution.

Recording the gap as a controlled blocker preserves traceability without overclaiming acceptance or inventing implementation work outside Ralph's safety boundary.

## 6. Traceability

| Reference | Source |
|---|---|
| Milestone-gated gap table row | [Implementation milestones §6](implementation-milestones.md) — "Evaluation runner I/O contract" row |
| Evaluation profile baseline | [Evaluation execution profile](../02-design-planning/evaluation-execution-profile.md) |
| Worker boundary / IPC | [Process topology and IPC contract](../02-design-planning/process-topology-and-ipc-contract.md) |
| Domain evidence types | [Canonical domain IDL](../02-design-planning/canonical-domain-idl.md) |
| Risk register | [Risk register](../04-risk-management/risk-register.md) — `EDUOPS-R-004`, `EDUOPS-R-033` |
| Prior gap-closure precedent | [M3 editor adapter bridge specification gap closure](m3-bridge-spec-blocker.md), [M5 scoped submission and review authorization specification gap closure](m5-auth-spec-blocker.md) |

## 7. Non-claims

This document does not author the evaluation runner I/O contract specification, select a compiler toolchain, accept any sandbox configuration, approve any resource-limit policy, close the evaluation runner I/O contract gap, implement runner adapter behavior, invoke a compiler, execute host C/C++ binaries, or claim advisory or official evaluation evidence. It records the deferral and keeps the M6 milestone unclaimed under Ralph.
