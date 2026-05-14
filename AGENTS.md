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

## Iteration-limit rule

Hermes iteration limits and Discord context compaction are expected runtime constraints. Do not attempt one large unbounded Ralph run. Each loop should complete at most one coherent RED/GREEN/reflection/commit unit unless `ralph.md` explicitly identifies several small already-safe units and the runtime budget remains sufficient.

If interrupted or resumed, start from `ralph.md` and Git state rather than from conversation memory.

## Safety boundary

Do not perform live external actions, remote pushes, destructive Git operations, credential changes, publication, deployment, or user-data deletion. If such action is needed, stop and prepare a user-executed command instruction instead.

## Current repo boundary

- Repository path: `/home/cbchoi/workspaces/sysailab/develop/repos/eduops`
- Branch: `main`
- Remote: none by default
- Runtime evidence under `build/` is transient and ignored unless `ralph.md` or a controlled document says otherwise.
