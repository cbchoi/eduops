import assert from 'node:assert/strict';
import {
  createApprovalWorkflowViewModel,
  getApprovalActions,
  summarizeCloneInputMode,
} from '../src/approvalWorkflow.mjs';

const professorPending = createApprovalWorkflowViewModel({
  workflowId: 'wf_m7_professor_csv_001',
  actorRole: 'course_admin',
  approvalStatus: 'pending_review',
  cloneInputMode: 'professor_csv',
  sourceRepoUrlHash: 'a1b2c3d4e5f60718',
  requestedRef: 'refs/heads/main',
  credentialStatus: 'present',
  credentialFingerprintHint: 'gh_fgp_7c2a',
  csvRosterFieldCount: 4,
  csvRepositoryUrlField: 'github_repository_url',
});

assert.deepEqual(professorPending.availableActions, [
  'approve',
  'deny',
  'request-more-info',
]);
assert.equal(professorPending.operationClass, 'clone-only');
assert.equal(professorPending.cloneInputMode, 'professor_csv');
assert.equal(professorPending.runtimeBoundary, 'user-managed-github');
assert.equal(professorPending.externalCallMade, false);
assert.equal(professorPending.githubMutationMade, false);
assert.equal(professorPending.cloneReadonlyExecuted, false);
assert.equal(professorPending.rawSecretObserved, false);
assert.equal(professorPending.rawRepositoryUrlDisplayed, false);
assert.equal(professorPending.remoteConfigurationAllowed, false);
assert.equal(professorPending.credentialLookupAllowed, false);
assert.equal(professorPending.studentCloneDelegatedToEduOps, false);
assert.equal(professorPending.csvRepositoryUrlField, 'github_repository_url');
assert.equal(professorPending.localCheckoutPathRequired, false);
assert.match(professorPending.noLiveActionBanner, /사용자 관리 GitHub/);
assert.match(summarizeCloneInputMode(professorPending), /CSV/);

const studentLocalCheckout = createApprovalWorkflowViewModel({
  workflowId: 'wf_m7_student_local_001',
  actorRole: 'student',
  approvalStatus: 'approved',
  cloneInputMode: 'student_local_checkout',
  sourceRepoUrlHash: 'b1b2c3d4e5f60718',
  requestedRef: 'refs/heads/main',
  credentialStatus: 'not_required',
  localCheckoutPathLabel: 'student-local-checkout',
});

assert.deepEqual(studentLocalCheckout.availableActions, []);
assert.equal(studentLocalCheckout.localCheckoutPathRequired, true);
assert.equal(studentLocalCheckout.localCheckoutPathLabel, 'student-local-checkout');
assert.equal(studentLocalCheckout.studentCloneDelegatedToEduOps, false);
assert.equal(studentLocalCheckout.remoteConfigurationAllowed, false);
assert.equal(studentLocalCheckout.credentialLookupAllowed, false);
assert.match(summarizeCloneInputMode(studentLocalCheckout), /already cloned/);

assert.deepEqual(getApprovalActions('course_admin', 'blocked'), ['view-reason']);
assert.deepEqual(getApprovalActions('ta', 'pending_review'), ['view-pending-status']);
assert.deepEqual(getApprovalActions('student', 'pending_review'), []);

assert.throws(
  () => createApprovalWorkflowViewModel({
    workflowId: 'wf_raw_url_rejected',
    actorRole: 'course_admin',
    approvalStatus: 'pending_review',
    cloneInputMode: 'professor_csv',
    sourceRepoUrlHash: 'https://github.com/example/raw-url.git',
    requestedRef: 'refs/heads/main',
    credentialStatus: 'present',
  }),
  /sourceRepoUrlHash must be a redacted hash envelope/,
);

console.log('m7_approval_ux_state=ok');
