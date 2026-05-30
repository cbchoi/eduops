---
title: Notion-Style Demo Slice — User-Executable Live-Action Readiness Runbook
document_id: EDUOPS-NOTION-STYLE-DEMO-SLICE-LIVE-ACTION-READINESS-RUNBOOK
version: 0.1.0
status: draft
date: 2026-05-30
owner: develop
quality_context: ISO 9001 draft documented information
traceability:
  upstream:
    - EDUOPS-DEC-NOTION-STYLE-DEMO-SLICE-R3
    - EDUOPS-DEC-NOTION-STYLE-DEMO-SLICE-R2
    - EDUOPS-DEC-NOTION-DEMO-SLICE-R1
    - EDUOPS-DEC-067
    - EDUOPS-DEC-066
    - EDUOPS-DEC-065
    - EDUOPS-DEC-064
    - EDUOPS-M3-BRIDGE-SPEC-BLOCKER
    - EDUOPS-NOTION-STYLE-DESKTOP-DEMO-SLICE-SPECIFICATION
  gaps_recorded:
    - Consolidated user-executable readiness packet enumerating non-delegable
      live actions for the Notion-style desktop demo slice; Ralph executes
      none of the listed actions
---

# Notion-Style Demo Slice — User-Executable Live-Action Readiness Runbook

## 0. Document scope

This runbook is a controlled docs/control-only consolidation of the **class
(5) live editor / runtime / GitHub / credential / DEMO / remote actions** that
remain user-managed for the Notion-style desktop demo slice direction
described by [Notion-Style Desktop Demo Slice Specification](../02-design-planning/notion-style-desktop-demo-slice-specification.md)
(v0.3.0/R3 as of 2026-05-30).

This document does **not**:

- authorize any live action by Ralph or by any other automated agent;
- authorize editor toolkit selection (Tiptap, ProseMirror, Lexical, Markdown-first,
  Monaco, custom WYSIWYG, contenteditable substrate, or any rich-text framework)
  — the editor toolkit selection authority recorded in
  [M3 editor adapter bridge specification gap closure](m3-bridge-spec-blocker.md)
  §2 and [Editor Stack Trade Study](../02-design-planning/editor-stack-trade-study.md)
  remains non-delegable and out of Ralph scope;
- adopt any npm package, Cargo dependency, lockfile entry, or build/script step;
- adopt a Mermaid renderer library, syntax highlighter, asset/image loader,
  image decoder, file dialog runtime, filesystem-reader runtime, font loader,
  video/audio player, network client, or any other runtime dependency;
- invoke a real Tauri runtime, desktop window, OS IME capture, screenshot,
  screen-recording, host runtime install, installer publication, Git command,
  credential lookup, network call, remote action, repository administration,
  submission/provisioning state promotion, evaluation authority, or DEMO-1
  acceptance;
- supersede the `EDUOPS-DEC-064` / `EDUOPS-DEC-065` / `EDUOPS-DEC-066` /
  `EDUOPS-DEC-067` non-claim boundaries or the [M3 editor adapter bridge
  specification gap closure](m3-bridge-spec-blocker.md) §2 / §9 non-delegable
  human-authority items;
- close any open milestone gate, blocker, or human-authority item.

Acceptance of this runbook is acceptance of the **enumeration of
user-executable non-delegable actions** only. Each enumerated action remains
user-managed; Ralph performs none of them.

## 1. Purpose

A future EduOps demo cycle may exercise the Notion-style desktop demo slice
against a real desktop runtime, a real editor toolkit, a real GitHub remote,
real credentials, real screenshots, and a real DEMO-1 acceptance flow. None of
these are local-safe Ralph actions: each one crosses the non-delegable
boundary recorded in `EDUOPS-DEC-064` / `EDUOPS-DEC-065` / `EDUOPS-DEC-066` /
`EDUOPS-DEC-067` or in [M3 editor adapter bridge specification gap closure](m3-bridge-spec-blocker.md)
§2 / §9.

Without a single consolidated user-executable packet, the non-delegable items
remain scattered across multiple decision records, blocker files, and the
specification's §7 non-claims. This runbook is the single discoverable entry
point a user can read once and execute against, returning evidence that a
future Ralph wake can consume on the next loop.

## 2. Scope — enumerated class (5) live actions

The following table enumerates every class (5) live action surfaced by the
Notion-style desktop demo slice direction. Each row names the controlling
authority anchor, the pre-execution gates the user must clear, the
user-executable action category, the expected safe outputs, and the post-run
reporting-back format that Ralph can consume on the next loop. Action category
names are intentionally **descriptive only**; this runbook does not embed
arbitrary commands, package names, version pins, or scripts that would
encourage automation across the user-managed boundary.

| ID | Action category | Controlling authority anchor | Pre-execution gates | Expected safe outputs | Post-run reporting-back format |
|---|---|---|---|---|---|
| LA-1 | Editor toolkit selection | [M3 editor adapter bridge specification gap closure](m3-bridge-spec-blocker.md) §2; [Editor Stack Trade Study](../02-design-planning/editor-stack-trade-study.md) | (a) user re-reads bridge §2.2 non-claims and the trade study; (b) user records the selection in a new decision-log entry; (c) no other action proceeds until LA-1 is recorded | a controlled `docs/05-decisions/<date>-editor-toolkit-selection-decision.md` entry naming the selected toolkit, the bridge §2.2 non-claims preserved, and the next milestone-gated dependency-adoption decision required before any real runtime adoption | a single Discord/tmux post quoting the new decision-log entry path + commit hash; Ralph on next wake reads the decision and converts it into a controlled `M3-EDITOR-TOOLKIT-ADOPTION-PREP` row only if `EDUOPS-DEC-067` "no dependency installation" non-claim is separately superseded by a paired decision |
| LA-2 | Real editor runtime adoption and dependency installation | `EDUOPS-DEC-067` "no dependency installation" non-claim; LA-1 must be recorded first | (a) LA-1 decision-log entry recorded; (b) user records a paired dependency-adoption decision-log entry that explicitly supersedes the relevant `EDUOPS-DEC-067` non-claim subset; (c) the dependency-adoption decision names the lockfile/build-step impact and the rollback path | a controlled `docs/05-decisions/<date>-editor-runtime-dependency-adoption-decision.md` entry plus the user-staged lockfile change (committed by the user, not Ralph) | Discord/tmux post quoting the new decision-log entry path, the lockfile commit hash, and the supersession scope; Ralph on next wake reads both decisions and may seed runtime-adoption RED/GREEN rows |
| LA-3 | Real Tauri runtime invocation and desktop launch | [M3 editor adapter bridge specification gap closure](m3-bridge-spec-blocker.md) §9; [Desktop D6 user-observed launch capture runbook](desktop-d6-launch-capture-runbook.md); `EDUOPS-DEC-066` | (a) LA-1 + LA-2 recorded; (b) user follows the existing D6 runbook host prerequisites and the fail-closed preflight; (c) no live external network call is enabled by the runtime configuration | the user-captured artifacts named by the D6 runbook (launch log, placeholder template populated, manifest.sha256, reviewer attestation) under `build/evidence/desktop-d6/<run-id>/` | Discord/tmux post quoting the D6 runbook §12 closure flow output + the run-id; Ralph on next wake reads the runbook closure flow and only updates the D6 evidence trace if the user-provided attestation passes the existing D6 validators |
| LA-4 | OS IME capture and Korean composition observation | bridge §9 Korean IME composition hooks; [Editor adapter bridge TC-004 fixture source contract specification](../02-design-planning/editor-adapter-bridge-tc-004-fixture-source-contract-specification.md) | (a) LA-1 + LA-2 + LA-3 recorded; (b) user records the OS IME profile (locale, IME engine, version) in a new decision-log entry; (c) the captured trace is redaction-clean per the spec §5 redaction rules | a controlled `docs/05-decisions/<date>-os-ime-capture-decision.md` plus a user-captured redaction-clean trace under `build/evidence/ime/<run-id>/` | Discord/tmux post quoting the decision and the run-id; Ralph on next wake may seed a controlled `TC-004-IMPLEMENTATION-PREP` row only after LA-1 / LA-2 / LA-3 are all recorded |
| LA-5 | Screenshot, screen-recording, and visual evidence capture | [Desktop D6 user-observed launch capture runbook](desktop-d6-launch-capture-runbook.md); `EDUOPS-DEC-066` | (a) LA-3 evidence is present; (b) the captured screenshot/recording is redaction-clean and contains no raw GitHub PAT, URL credential form, raw email, or SSH PEM blob; (c) the captured media is filed under `build/evidence/desktop-d6/<run-id>/` | the user-captured media files matching the D6 runbook §6/§7 placeholder template paths and the manifest.sha256 | Discord/tmux post quoting the manifest.sha256 path, the reviewer attestation, and the redaction-clean checklist outcome; Ralph on next wake reads the manifest and only updates STD-MB-DESKTOP-D6-* trace if the existing D6 validators pass |
| LA-6 | Live GitHub remote action (clone, fetch, push, PR) | `EDUOPS-DEC-064` / `EDUOPS-DEC-065`; M7 clone-only-mode boundary; current `crates/eduops_git` fake/mock surface | (a) LA-1 + LA-2 recorded; (b) user records a live-GitHub authorization decision-log entry explicitly superseding the relevant clone-only-mode boundary subset; (c) the live action is logged with the operation kind, the target remote, and the operation outcome; (d) no raw secret is ever copied into any document | a controlled `docs/05-decisions/<date>-live-github-authorization-decision.md` plus a user-captured run log under `build/evidence/github/<run-id>/` | Discord/tmux post quoting the decision path and the run-id; Ralph on next wake reads the decision and the run log and may seed a controlled `M7-LIVE-PROBE-PREP` row only when the clone-only-mode boundary is explicitly superseded |
| LA-7 | Credential lookup, mutation, and keychain access | `EDUOPS-DEC-065` "no credential lookup" non-claim; [Credential storage contract](../02-design-planning/credential-storage-contract.md) | (a) LA-1 + LA-2 + LA-6 recorded; (b) user records a credential-authorization decision-log entry explicitly superseding the relevant `EDUOPS-DEC-065` non-claim subset; (c) the user follows the credential-reference contract and no raw secret is ever copied into any document or evidence file | a controlled `docs/05-decisions/<date>-credential-authorization-decision.md` plus a user-captured rotation/revocation log under `build/evidence/credential/<run-id>/` redaction-clean per §5 | Discord/tmux post quoting the decision path, the run-id, and the redaction-clean checklist outcome; Ralph on next wake reads the decision only |
| LA-8 | DEMO-1 acceptance, installer publication, release | [Build/packaging/release engineering](build-packaging-release-engineering.md); `EDUOPS-DEC-064` / `EDUOPS-DEC-066`; M8 DEMO authority | (a) LA-1 .. LA-7 all recorded with redaction-clean evidence; (b) user records a DEMO-1 acceptance decision-log entry explicitly superseding the relevant M8 authority; (c) installer publication, release artifacts, and DEMO-1 acceptance follow the build/packaging/release engineering plan; (d) no Ralph commit creates or publishes any artifact under this row | a controlled `docs/05-decisions/<date>-demo-1-acceptance-decision.md` plus the user-captured installer/release artifacts under `build/evidence/demo-1/<run-id>/` | Discord/tmux post quoting the decision path, the installer/release-artifact hashes, and the redaction-clean checklist outcome; Ralph on next wake reads the decision only and remains stopped until the next safe local-class row is authorized |

## 3. Post-run reporting-back format

To make a user-executed action consumable by a future Ralph wake, the reporting-back
post shall include, in order:

1. the action ID (`LA-1` .. `LA-8`);
2. the new decision-log entry path (and the commit hash that introduced it);
3. the run-id directory under `build/evidence/<category>/<run-id>/` if applicable;
4. a one-line redaction-clean confirmation (`redaction_clean=true`);
5. a one-line resume hint naming the next safe `PREP` row Ralph should attempt
   on the next loop, or the explicit "stop" instruction if no safe row remains.

A reporting-back post that omits any of the five items above is **inadmissible**:
the next Ralph wake shall stop with a controlled queue-end record naming the
missing field rather than guessing.

## 4. Non-claims

This runbook does **not**:

- enumerate any specific shell command, package name, version pin, or script;
  embedding such content would tempt automation across the user-managed
  boundary;
- close any open milestone gate, blocker, or human-authority item;
- adopt any editor toolkit runtime, npm package, Cargo dependency, lockfile
  entry, or build/script step;
- adopt a Mermaid renderer library, syntax highlighter, asset/image loader,
  image decoder, file dialog runtime, filesystem-reader runtime, font loader,
  video/audio player, network client, or any other runtime dependency;
- invoke a real Tauri runtime, desktop window, OS IME capture, screenshot,
  screen-recording, host runtime install, installer publication, Git command,
  credential lookup, network call, remote action, repository administration,
  submission/provisioning state promotion, evaluation authority, or DEMO-1
  acceptance;
- supersede any `EDUOPS-DEC-064` / `EDUOPS-DEC-065` / `EDUOPS-DEC-066` /
  `EDUOPS-DEC-067` non-claim, any [M3 editor adapter bridge specification gap
  closure](m3-bridge-spec-blocker.md) §2 / §9 non-delegable item, any [Editor
  Adapter Bridge Specification](../02-design-planning/editor-adapter-bridge-specification.md)
  §2.2 non-claim, or any [Notion-Style Desktop Demo Slice Specification](../02-design-planning/notion-style-desktop-demo-slice-specification.md)
  §0 / §7 non-claim;
- claim acceptance for any action enumerated in §2; the user is the executor,
  Ralph is the consumer of the reporting-back evidence only.

## 5. Change log

| Version | Date | Change |
|---|---|---|
| 0.1.0 | 2026-05-30 | Initial draft authored under `EDUOPS-DEC-NOTION-STYLE-DEMO-SLICE-R3` (owner R3 decision 2026-05-30) and existing `EDUOPS-DEC-067` local-safe authority. Consolidates the eight enumerated class (5) live actions (`LA-1` editor toolkit selection; `LA-2` real editor runtime adoption and dependency installation; `LA-3` real Tauri runtime invocation and desktop launch; `LA-4` OS IME capture and Korean composition observation; `LA-5` screenshot, screen-recording, and visual evidence capture; `LA-6` live GitHub remote action; `LA-7` credential lookup, mutation, and keychain access; `LA-8` DEMO-1 acceptance, installer publication, release) into a single discoverable runbook, names the controlling authority anchor and the pre-execution gates per row, and pins the reporting-back format Ralph consumes on the next loop. Docs/control-only — no live editor/runtime/GitHub/credential/DEMO/remote action invoked, no real Tauri runtime, no OS IME capture, no desktop launch, no installer publication, no DEMO-1 acceptance, no credential resolution, no network call, no remote action, no editor toolkit runtime adoption, no Mermaid renderer adoption, no asset/image loader adoption, no npm/Cargo dependency adopted, no lockfile entry, no build/script step, no `crates/**` source/test file modified, and no `apps/desktop-ui/src/*` source file modified. |
