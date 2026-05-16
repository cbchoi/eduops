import assert from 'node:assert/strict';
import { createApprovalWorkflowViewModel } from '../src/approvalWorkflow.mjs';
import { renderApprovalWorkflowScreen } from '../src/approvalWorkflowRender.mjs';

const professorPending = createApprovalWorkflowViewModel({
  workflowId: 'wf_m7_professor_csv_001',
  actorRole: 'course_admin',
  approvalStatus: 'pending_review',
  cloneInputMode: 'professor_csv',
  sourceRepoUrlHash: 'a1b2c3d4e5f60718',
  requestedRef: 'refs/heads/main',
  credentialStatus: 'present',
  credentialFingerprintHint: 'gh_fgp_7c2a',
  privacyDecisionCount: 2,
  csvRosterFieldCount: 4,
  csvRepositoryUrlField: 'github_repository_url',
});

const pendingHtml = renderApprovalWorkflowScreen(professorPending);

// No-live-action notice with Korean banner and English boundary text
assert.match(pendingHtml, /<section [^>]*aria-label="No live action notice"/);
assert.match(pendingHtml, /role="status"/);
assert.match(pendingHtml, /사용자 관리 GitHub/);
assert.match(pendingHtml, /User-managed GitHub boundary/);
assert.match(pendingHtml, /data-runtime-boundary="user-managed-github"/);
assert.match(pendingHtml, /data-no-live-action="true"/);

// Request intake summary with redacted source hash, not raw URL
assert.match(pendingHtml, /aria-label="Request intake summary"/);
assert.match(pendingHtml, /Source repository hash \(redacted\)/);
assert.match(pendingHtml, /a1b2c3d4e5f60718/);
assert.doesNotMatch(pendingHtml, /https?:\/\//);
assert.match(pendingHtml, /Privacy decisions evaluated[\s\S]*?2/);

// Review panel: redacted credential fingerprint hint, status badge with non-color symbol
assert.match(pendingHtml, /aria-label="Review panel"/);
assert.match(pendingHtml, /Credential fingerprint hint \(redacted\)/);
assert.match(pendingHtml, /gh_fgp_7c2a/);
assert.match(pendingHtml, /data-credential-status="present"/);
assert.match(pendingHtml, /data-status="pending_review"/);
assert.match(pendingHtml, /aria-hidden="true">…/);

// Decision panel: course_admin + pending_review enables approve/deny/request-more-info
assert.match(pendingHtml, /aria-label="Decision panel"/);
assert.match(pendingHtml, /role="group" aria-label="Approval decision controls"/);
assert.match(pendingHtml, /id="action-approve"[^>]*aria-disabled="false"/);
assert.match(pendingHtml, /id="action-approve"[^>]*aria-label="Approve clone-readonly request"/);
assert.match(pendingHtml, /id="action-deny"[^>]*aria-disabled="false"/);
assert.match(pendingHtml, /id="action-request-more-info"[^>]*aria-disabled="false"/);

// Dry-run plan preview hidden until approved
assert.match(pendingHtml, /aria-label="Dry-run plan preview" data-visible="false"/);

// Audit preview shows deterministic audit id
assert.match(pendingHtml, /aria-label="Audit preview"/);
assert.match(pendingHtml, /audit_clone_readonly_approval_wf_m7_professor_csv_001/);

// TA on pending_review: decision triad disabled and view-pending-status surfaced
const taPending = createApprovalWorkflowViewModel({
  workflowId: 'wf_m7_professor_csv_002',
  actorRole: 'ta',
  approvalStatus: 'pending_review',
  cloneInputMode: 'professor_csv',
  sourceRepoUrlHash: 'b1b2c3d4e5f60718',
  requestedRef: 'refs/heads/main',
  credentialStatus: 'present',
  csvRosterFieldCount: 4,
});

const taHtml = renderApprovalWorkflowScreen(taPending);
assert.match(taHtml, /id="action-approve"[^>]*data-state="not-authorized-or-blocked"/);
assert.match(taHtml, /id="action-approve"[^>]*aria-disabled="true"/);
assert.match(taHtml, /id="action-deny"[^>]*aria-disabled="true"/);
assert.match(taHtml, /id="action-request-more-info"[^>]*aria-disabled="true"/);
assert.match(taHtml, /data-action="view-pending-status"/);

// Approved + course_admin: decision triad disabled with status-not-pending; plan preview visible
const approvedAdmin = createApprovalWorkflowViewModel({
  workflowId: 'wf_m7_professor_csv_003',
  actorRole: 'course_admin',
  approvalStatus: 'approved',
  cloneInputMode: 'professor_csv',
  sourceRepoUrlHash: 'c1b2c3d4e5f60718',
  requestedRef: 'refs/heads/main',
  credentialStatus: 'present',
});

const approvedHtml = renderApprovalWorkflowScreen(approvedAdmin);
assert.match(approvedHtml, /id="action-approve"[^>]*data-state="status-not-pending"/);
assert.match(approvedHtml, /id="action-approve"[^>]*aria-disabled="true"/);
assert.match(approvedHtml, /aria-label="Dry-run plan preview" data-visible="true"/);
assert.match(approvedHtml, /external_call_made[\s\S]*?false/);
assert.match(approvedHtml, /github_mutation_made[\s\S]*?false/);
assert.match(approvedHtml, /clone_readonly_executed[\s\S]*?false/);
assert.match(approvedHtml, /data-action="view-approval"/);
assert.match(approvedHtml, /data-action="copy-evidence-id"/);

// Denied + instructor: status badge, blocking reason rendered, view-reason action
const deniedInstructor = createApprovalWorkflowViewModel({
  workflowId: 'wf_m7_professor_csv_004',
  actorRole: 'instructor',
  approvalStatus: 'denied',
  cloneInputMode: 'professor_csv',
  sourceRepoUrlHash: 'd1b2c3d4e5f60718',
  requestedRef: 'refs/heads/main',
  credentialStatus: 'missing',
  blockingReasons: ['BLOCKED_CREDENTIAL_MISSING'],
});

const deniedHtml = renderApprovalWorkflowScreen(deniedInstructor);
assert.match(deniedHtml, /data-status="denied"/);
assert.match(deniedHtml, /BLOCKED_CREDENTIAL_MISSING/);
assert.match(deniedHtml, /data-action="view-reason"/);
assert.match(deniedHtml, /id="action-approve"[^>]*aria-disabled="true"/);

// Blocked + course_admin: approve forced disabled; both blocking reasons listed
const blockedAdmin = createApprovalWorkflowViewModel({
  workflowId: 'wf_m7_professor_csv_005',
  actorRole: 'course_admin',
  approvalStatus: 'blocked',
  cloneInputMode: 'professor_csv',
  sourceRepoUrlHash: 'e1b2c3d4e5f60718',
  requestedRef: 'refs/heads/main',
  credentialStatus: 'revoked',
  blockingReasons: ['BLOCKED_CREDENTIAL_REVOKED', 'BLOCKED_APPROVAL_EXPIRED'],
});

const blockedHtml = renderApprovalWorkflowScreen(blockedAdmin);
assert.match(blockedHtml, /data-status="blocked"/);
assert.match(blockedHtml, /id="action-approve"[^>]*aria-disabled="true"/);
assert.match(blockedHtml, /BLOCKED_CREDENTIAL_REVOKED/);
assert.match(blockedHtml, /BLOCKED_APPROVAL_EXPIRED/);

// Student local-checkout mode: no approval actions; clone-input mode label visible
const studentLocalCheckout = createApprovalWorkflowViewModel({
  workflowId: 'wf_m7_student_local_001',
  actorRole: 'student',
  approvalStatus: 'approved',
  cloneInputMode: 'student_local_checkout',
  sourceRepoUrlHash: 'f1b2c3d4e5f60718',
  requestedRef: 'refs/heads/main',
  credentialStatus: 'not_required',
  localCheckoutPathLabel: 'student-local-checkout',
});

const studentHtml = renderApprovalWorkflowScreen(studentLocalCheckout);
assert.match(studentHtml, /id="action-approve"[^>]*aria-disabled="true"/);
assert.match(studentHtml, /id="action-deny"[^>]*aria-disabled="true"/);
assert.match(studentHtml, /id="action-request-more-info"[^>]*aria-disabled="true"/);
assert.match(studentHtml, /Student supplied pre-cloned local checkout/);

// Determinism: rendering the same model twice produces identical output
const second = renderApprovalWorkflowScreen(approvedAdmin);
assert.equal(second, approvedHtml);

// Defensive guards: refuse to render raw credential value or raw repository URL anywhere
assert.throws(
  () =>
    renderApprovalWorkflowScreen({
      ...professorPending,
      credentialFingerprintHint: 'ghp_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA',
    }),
  /raw credential/i,
);

assert.throws(
  () =>
    renderApprovalWorkflowScreen({
      ...professorPending,
      requestedRef: 'https://github.com/example/leak.git',
    }),
  /raw repository URL|raw URL/i,
);

assert.throws(
  () => renderApprovalWorkflowScreen({ ...professorPending, externalCallMade: true }),
  /externalCallMade/,
);

assert.throws(
  () => renderApprovalWorkflowScreen({ ...professorPending, runtimeBoundary: 'live-github' }),
  /runtimeBoundary/,
);

assert.throws(
  () => renderApprovalWorkflowScreen({ ...professorPending, operationClass: 'push' }),
  /operationClass/,
);

console.log('m7_approval_ux_render=ok');
