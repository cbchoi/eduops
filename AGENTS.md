# EduOps Agent Instructions

This repository is managed through the EduOps develop workflow and the Ralph loop control file at `ralph.md`.

## Mandatory Ralph behavior

When a user asks for any of the following in this repository or in the EduOps Discord develop thread:

- `ralph`
- `ralph loop`
- `ralph 실행`
- `go`
- `continue`
- milestone execution such as `M1A`, `M2`, or later controlled increments

Hermes/Ralph must treat `ralph.md` as the authoritative execution plan before doing implementation work.

Required sequence:

1. Load the `ralph-loop-control` skill.
2. Read `ralph.md` from the repository root.
3. Reconstruct repository state with:
   - `git status --short --branch`
   - `git rev-parse --short HEAD`
   - `git log --oneline -12`
4. Read the current task queue and latest Reflection Log entry in `ralph.md`.
5. Execute the next selected safe task from `ralph.md`, not an inferred task from chat context alone.
6. Use Prepare -> Do -> Reflection.
7. For behavior changes, use RED -> GREEN -> validation.
8. Update `ralph.md` with task result, quality gates, success likelihood, and continue/stop decision.
9. Commit each completed coherent increment locally after gates pass.
10. Stop with a durable resume checkpoint when iteration/context limits, validation failures, low success likelihood, or unsafe actions are encountered.

## Iteration-limit and tmux-continuation rule

Hermes iteration limits and Discord context compaction are expected runtime constraints. Ordinary in-thread `ralph go` / `continue` requests should complete at most one coherent RED/GREEN/reflection/commit unit unless `ralph.md` explicitly identifies several small already-safe units and the runtime budget remains sufficient.

For tmux-backed EduOps Ralph runs, the cadence is different: continue through the selected safe `next` row, subsequent safe `pending` rows, and milestone auto-expansion checkpoints until an explicit stop condition occurs. A clean local commit or safe checkpoint is not itself a stop condition when `ralph.md` still contains a safe `next` or prerequisite-satisfied `pending` row. Before stopping, tmux-backed Ralph must re-read `ralph.md`, check the Active Task Queue for remaining safe rows, and record the concrete stop reason. If a safe next task exists and runtime remains, continue instead of reporting completion.

If PREP finds a missing HOW-level specification or implementation contract, tmux-backed Ralph should author it automatically as a documentation/control checkpoint when existing controlled requirements, design, verification, milestone, and blocker anchors are sufficient and the change does not alter product scope, authorize live/external behavior, grant credential/security authority, or require a non-delegable action. Link the specification from RTM/STD/README/INDEX/milestones, update `ralph.md`, validate, commit, and continue. Ask for human confirmation only for product-scope changes, live/external/credential authority, contradictory anchors, or non-delegable/user-executed actions.

If interrupted or resumed, start from `ralph.md` and Git state rather than from conversation memory.

## Safety boundary

Do not perform live external actions, remote pushes, destructive Git operations, credential changes, publication, deployment, or user-data deletion. If such action is needed, stop and prepare a user-executed command instruction instead.

## Current repo boundary

- Repository path: `/home/cbchoi/workspaces/sysailab/develop/repos/eduops`
- Branch: `main`
- Remote: none by default
- Runtime evidence under `build/` is transient and ignored unless `ralph.md` or a controlled document says otherwise.
