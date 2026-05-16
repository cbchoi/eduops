import assert from 'node:assert/strict';
import { createApprovalWorkflowViewModel } from '../src/approvalWorkflow.mjs';
import { renderApprovalWorkflowScreen } from '../src/approvalWorkflowRender.mjs';

const baseInput = {
  workflowId: 'wf_m7_intake_link_render_001',
  actorRole: 'course_admin',
  approvalStatus: 'pending_review',
  cloneInputMode: 'professor_csv',
  sourceRepoUrlHash: 'a1b2c3d4e5f60718',
  requestedRef: 'refs/heads/main',
  credentialStatus: 'present',
  credentialFingerprintHint: 'gh_fgp_7c2a',
  csvRosterFieldCount: 4,
  csvRepositoryUrlField: 'github_repository_url',
};

const intakeId = 'audit_prof_csv_intake_intake_byte_001';
const planId = 'audit_clone_readonly_plan_plan_byte_001';

// 1. Absent → render output does NOT include a predecessor-references block.
const withoutRefs = renderApprovalWorkflowScreen(createApprovalWorkflowViewModel(baseInput));
assert.equal(
  withoutRefs.includes('data-predecessor-references'),
  false,
  'predecessor references block must be absent when both fields are null',
);
assert.equal(
  withoutRefs.includes('Predecessor evidence references'),
  false,
  'predecessor references heading must be absent when both fields are null',
);

// 2. intakeId only → exactly one predecessor block, exactly one intake entry, no plan entry.
const withIntakeOnly = renderApprovalWorkflowScreen(
  createApprovalWorkflowViewModel({ ...baseInput, professorCsvIntakeEvidenceId: intakeId }),
);
assert.equal(
  (withIntakeOnly.match(/data-predecessor-references="true"/g) || []).length,
  1,
  'exactly one predecessor references block must appear',
);
assert.match(withIntakeOnly, new RegExp(intakeId));
assert.equal(
  (withIntakeOnly.match(/data-kind="professor-csv-intake-evidence"/g) || []).length,
  1,
  'exactly one professor-csv-intake-evidence entry must appear',
);
assert.equal(
  withIntakeOnly.includes('data-kind="clone-readonly-dry-run-plan"'),
  false,
  'no clone-readonly-dry-run-plan entry when the plan id is null',
);

// 3. planId only → exactly one plan entry, no intake entry.
const withPlanOnly = renderApprovalWorkflowScreen(
  createApprovalWorkflowViewModel({ ...baseInput, cloneReadonlyDryRunPlanId: planId }),
);
assert.match(withPlanOnly, new RegExp(planId));
assert.equal(
  (withPlanOnly.match(/data-kind="clone-readonly-dry-run-plan"/g) || []).length,
  1,
);
assert.equal(withPlanOnly.includes('data-kind="professor-csv-intake-evidence"'), false);

// 4. Both → exactly one block containing exactly one entry each.
const withBoth = renderApprovalWorkflowScreen(
  createApprovalWorkflowViewModel({
    ...baseInput,
    professorCsvIntakeEvidenceId: intakeId,
    cloneReadonlyDryRunPlanId: planId,
  }),
);
assert.match(withBoth, new RegExp(intakeId));
assert.match(withBoth, new RegExp(planId));
assert.equal((withBoth.match(/data-predecessor-references="true"/g) || []).length, 1);
assert.equal((withBoth.match(/data-kind="professor-csv-intake-evidence"/g) || []).length, 1);
assert.equal((withBoth.match(/data-kind="clone-readonly-dry-run-plan"/g) || []).length, 1);

// 5. Predecessor references block is nested INSIDE the no-live-action section.
const noLiveSectionStart = withBoth.indexOf('aria-label="No live action notice"');
const predecessorStart = withBoth.indexOf('data-predecessor-references="true"');
const requestIntakeStart = withBoth.indexOf('aria-label="Request intake summary"');
assert.ok(noLiveSectionStart >= 0, 'no live action section must exist');
assert.ok(predecessorStart > noLiveSectionStart, 'predecessor refs must come after the no-live section start');
assert.ok(
  predecessorStart < requestIntakeStart,
  'predecessor refs must come before the request intake section so they sit inside the no-live notice container',
);

// 6. Predecessor references section carries an aria-label.
assert.match(
  withBoth,
  /aria-label="Predecessor evidence references"/,
  'predecessor references section must carry an aria-label',
);

// 7. The render output never echoes the new fields' raw repository URL form / email / PAT — values
// are already redacted by the VM guard, but the render-side `assertSafeDisplayValue` must also be
// invoked on these fields so direct render() calls with mutated models still reject.
assert.throws(
  () =>
    renderApprovalWorkflowScreen({
      ...createApprovalWorkflowViewModel(baseInput),
      professorCsvIntakeEvidenceId: 'https://github.com/x/y.git',
    }),
  /raw repository URL/i,
  'render-side guard must reject raw repository URL in professorCsvIntakeEvidenceId',
);
assert.throws(
  () =>
    renderApprovalWorkflowScreen({
      ...createApprovalWorkflowViewModel(baseInput),
      cloneReadonlyDryRunPlanId: 'ghp_LEAKED',
    }),
  /raw credential value/i,
  'render-side guard must reject raw PAT prefix in cloneReadonlyDryRunPlanId',
);

// 8. When both fields are absent, the existing structural invariants remain (single no-live
// section, single decision panel) — proven indirectly by the existing harden tests and directly
// here: the no-live section still closes before the request intake section starts.
const withoutBothNoLiveStart = withoutRefs.indexOf('aria-label="No live action notice"');
const withoutBothRequestStart = withoutRefs.indexOf('aria-label="Request intake summary"');
assert.ok(withoutBothNoLiveStart >= 0);
assert.ok(withoutBothRequestStart > withoutBothNoLiveStart);
const closingBeforeRequest = withoutRefs.lastIndexOf('</section>', withoutBothRequestStart);
assert.ok(
  closingBeforeRequest > withoutBothNoLiveStart,
  'no-live section must close before request intake section starts when fields are absent',
);

console.log('m7_approval_ux_intake_link_render=ok');
