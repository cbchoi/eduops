const RAW_PAT_PREFIX = /(^|\b)(ghp_|github_pat_)[a-z0-9_]+/i;
const URL_CREDENTIAL_FORM = /:\/\/[^/\s]*:[^@\s]+@/;
const RAW_URL_FORM = /^https?:\/\//i;
const EMAIL_LIKE = /[\w.+-]+@[\w.-]+\.[\w.-]+/;
const LONG_DIGIT_RUN = /(^|\D)\d{6,}(\D|$)/;

const NO_LIVE_FLAGS = [
  'externalCallMade',
  'githubMutationMade',
  'cloneReadonlyExecuted',
  'rawSecretObserved',
  'rawRepositoryUrlDisplayed',
  'remoteConfigurationAllowed',
  'credentialLookupAllowed',
  'studentCloneDelegatedToEduOps',
];

const STATUS_LABEL = {
  not_requested: 'Not requested',
  pending_review: 'Pending review',
  approved: 'Approved',
  denied: 'Denied',
  expired: 'Expired',
  blocked: 'Blocked',
};

const STATUS_SYMBOL = {
  not_requested: '○',
  pending_review: '…',
  approved: '✓',
  denied: '✗',
  expired: '⌛',
  blocked: '■',
};

const DECISION_ACTIONS = ['approve', 'deny', 'request-more-info'];

const ACTION_DESCRIPTORS = {
  approve: {
    controlId: 'approve',
    label: 'Approve clone-readonly request',
    ariaLabel: 'Approve clone-readonly request',
  },
  deny: {
    controlId: 'deny',
    label: 'Deny clone-readonly request',
    ariaLabel: 'Deny clone-readonly request',
  },
  'request-more-info': {
    controlId: 'request-more-info',
    label: 'Request more information',
    ariaLabel: 'Request more information from requester',
  },
  'view-pending-status': {
    controlId: 'view-pending-status',
    label: 'View pending status',
    ariaLabel: 'View pending review status (read-only)',
  },
  'view-approval': {
    controlId: 'view-approval',
    label: 'View approval record',
    ariaLabel: 'View approval record (read-only)',
  },
  'copy-evidence-id': {
    controlId: 'copy-evidence-id',
    label: 'Copy evidence id',
    ariaLabel: 'Copy approval evidence id to clipboard',
  },
  'view-approved-dry-run-plan-summary': {
    controlId: 'view-approved-dry-run-plan-summary',
    label: 'View approved dry-run plan summary',
    ariaLabel: 'View approved dry-run plan summary (read-only)',
  },
  'view-approved-summary': {
    controlId: 'view-approved-summary',
    label: 'View approved summary',
    ariaLabel: 'View approved summary (read-only)',
  },
  'view-reason': {
    controlId: 'view-reason',
    label: 'View reason',
    ariaLabel: 'View denial reason (read-only)',
  },
};

function escapeHtml(value) {
  return String(value ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

function assertSafeDisplayValue(field, value) {
  if (value == null) return;
  const text = String(value);
  if (RAW_PAT_PREFIX.test(text) || URL_CREDENTIAL_FORM.test(text)) {
    throw new Error(`approval UX must not display raw credential value in ${field}`);
  }
  if (RAW_URL_FORM.test(text)) {
    throw new Error(`approval UX must not display raw repository URL in ${field}`);
  }
  if (EMAIL_LIKE.test(text)) {
    throw new Error(`approval UX must not display raw email-like value in ${field}`);
  }
  if (LONG_DIGIT_RUN.test(text)) {
    throw new Error(`approval UX must not display long digit identifier in ${field}`);
  }
}

function describeAction(action) {
  return ACTION_DESCRIPTORS[action] ?? {
    controlId: action,
    label: action,
    ariaLabel: action,
  };
}

function renderDecisionButton(actionId, model, statusIsPending) {
  const descriptor = describeAction(actionId);
  const available = (model.availableActions ?? []).includes(actionId);
  const allowed = statusIsPending && available;
  const disabled = !allowed;
  const state = !statusIsPending
    ? 'status-not-pending'
    : allowed
    ? 'enabled'
    : 'not-authorized-or-blocked';
  return (
    `<button type="button" id="action-${escapeHtml(descriptor.controlId)}" ` +
    `aria-label="${escapeHtml(descriptor.ariaLabel)}" ` +
    `data-action="${escapeHtml(actionId)}" ` +
    `data-state="${state}" ` +
    (disabled ? 'disabled aria-disabled="true"' : 'aria-disabled="false"') +
    `>${escapeHtml(descriptor.label)}</button>`
  );
}

function renderReadOnlyAction(actionId) {
  const descriptor = describeAction(actionId);
  return (
    `<li><button type="button" ` +
    `aria-label="${escapeHtml(descriptor.ariaLabel)}" ` +
    `data-action="${escapeHtml(actionId)}">${escapeHtml(descriptor.label)}</button></li>`
  );
}

export function renderApprovalWorkflowScreen(model) {
  if (!model || typeof model !== 'object') {
    throw new Error('renderApprovalWorkflowScreen requires an ApprovalWorkflowViewModel');
  }

  for (const flag of NO_LIVE_FLAGS) {
    if (model[flag] !== false) {
      throw new Error(`approval UX cannot render when ${flag} is not false`);
    }
  }
  if (model.runtimeBoundary !== 'user-managed-github') {
    throw new Error('approval UX requires runtimeBoundary=user-managed-github');
  }
  if (model.operationClass !== 'clone-only') {
    throw new Error('approval UX requires operationClass=clone-only');
  }

  assertSafeDisplayValue('workflowId', model.workflowId);
  assertSafeDisplayValue('actorRole', model.actorRole);
  assertSafeDisplayValue('requestedRef', model.requestedRef);
  assertSafeDisplayValue('credentialFingerprintHint', model.credentialFingerprintHint);
  assertSafeDisplayValue('csvRepositoryUrlField', model.csvRepositoryUrlField);
  assertSafeDisplayValue('localCheckoutPathLabel', model.localCheckoutPathLabel);
  assertSafeDisplayValue('professorCsvIntakeEvidenceId', model.professorCsvIntakeEvidenceId);
  assertSafeDisplayValue('cloneReadonlyDryRunPlanId', model.cloneReadonlyDryRunPlanId);
  for (const reason of model.blockingReasons ?? []) {
    assertSafeDisplayValue('blockingReasons', reason);
  }
  for (const auditId of model.auditPreviewIds ?? []) {
    assertSafeDisplayValue('auditPreviewIds', auditId);
  }

  const status = String(model.approvalStatus);
  const statusLabel = STATUS_LABEL[status] ?? status;
  const statusSymbol = STATUS_SYMBOL[status] ?? '?';
  const statusIsPending = status === 'pending_review';
  const showApprovedPlan = status === 'approved';

  const inputModeLabel = model.inputModeLabel ?? 'Unknown clone input mode';
  const privacyDecisions = Number(model.privacyDecisionCount ?? 0);

  const credentialFingerprintRow = model.credentialFingerprintHint
    ? `<dt>Credential fingerprint hint (redacted)</dt><dd>${escapeHtml(model.credentialFingerprintHint)}</dd>`
    : `<dt>Credential fingerprint hint (redacted)</dt><dd data-empty="true">&lt;none&gt;</dd>`;

  const blockingReasonsBlock = (model.blockingReasons?.length ?? 0) > 0
    ? `<ul>${model.blockingReasons.map((r) => `<li>${escapeHtml(r)}</li>`).join('')}</ul>`
    : `<p data-empty="true">&lt;none&gt;</p>`;

  const decisionButtons = DECISION_ACTIONS
    .map((id) => renderDecisionButton(id, model, statusIsPending))
    .join('');

  const planPreview = showApprovedPlan
    ? `<dl>` +
      `<dt>external_call_made</dt><dd>${escapeHtml(String(model.externalCallMade))}</dd>` +
      `<dt>github_mutation_made</dt><dd>${escapeHtml(String(model.githubMutationMade))}</dd>` +
      `<dt>clone_readonly_executed</dt><dd>${escapeHtml(String(model.cloneReadonlyExecuted))}</dd>` +
      `<dt>raw_secret_observed</dt><dd>${escapeHtml(String(model.rawSecretObserved))}</dd>` +
      `</dl>`
    : `<p data-empty="true">Dry-run plan preview becomes visible after approval.</p>`;

  const auditList = (model.auditPreviewIds ?? []).length > 0
    ? `<ul>${model.auditPreviewIds.map((id) => `<li>${escapeHtml(id)}</li>`).join('')}</ul>`
    : `<p data-empty="true">&lt;none&gt;</p>`;

  const decisionSet = new Set(DECISION_ACTIONS);
  const readOnlyActions = (model.availableActions ?? []).filter((id) => !decisionSet.has(id));
  const readOnlySection = readOnlyActions.length > 0
    ? `<section aria-label="Additional actions"><h2>Read-only actions</h2><ul>${readOnlyActions.map(renderReadOnlyAction).join('')}</ul></section>`
    : '';

  const predecessorReferences = [];
  if (model.professorCsvIntakeEvidenceId) {
    predecessorReferences.push({
      kind: 'professor-csv-intake-evidence',
      label: 'Professor CSV intake evidence id',
      value: model.professorCsvIntakeEvidenceId,
    });
  }
  if (model.cloneReadonlyDryRunPlanId) {
    predecessorReferences.push({
      kind: 'clone-readonly-dry-run-plan',
      label: 'Clone-readonly dry-run plan id',
      value: model.cloneReadonlyDryRunPlanId,
    });
  }
  const predecessorReferencesBlock = predecessorReferences.length > 0
    ? `<section aria-label="Predecessor evidence references" data-predecessor-references="true">` +
      `<h2>Predecessor evidence references</h2>` +
      `<dl>` +
      predecessorReferences
        .map(
          (r) =>
            `<dt data-kind="${escapeHtml(r.kind)}">${escapeHtml(r.label)}</dt>` +
            `<dd>${escapeHtml(r.value)}</dd>`,
        )
        .join('') +
      `</dl></section>`
    : '';

  const noLiveSection =
    `<section aria-label="No live action notice" role="status" data-no-live-action="true" data-runtime-boundary="${escapeHtml(model.runtimeBoundary)}">` +
    `<strong>${escapeHtml(model.noLiveActionBanner)}</strong>` +
    `<p>User-managed GitHub boundary: EduOps does not configure remotes, resolve credentials, run git clone/fetch/push, or perform repository administration on the user's behalf.</p>` +
    predecessorReferencesBlock +
    `</section>`;

  const requestIntakeSection =
    `<section aria-label="Request intake summary"><h2>Request intake</h2><dl>` +
    `<dt>Workflow id</dt><dd>${escapeHtml(model.workflowId)}</dd>` +
    `<dt>Actor role</dt><dd>${escapeHtml(model.actorRole)}</dd>` +
    `<dt>Operation class</dt><dd>${escapeHtml(model.operationClass)}</dd>` +
    `<dt>Source repository hash (redacted)</dt><dd>${escapeHtml(model.sourceRepoUrlHash)}</dd>` +
    `<dt>Requested ref</dt><dd>${escapeHtml(model.requestedRef)}</dd>` +
    `<dt>Clone input mode</dt><dd>${escapeHtml(inputModeLabel)}</dd>` +
    `<dt>Privacy decisions evaluated</dt><dd>${privacyDecisions}</dd>` +
    `</dl></section>`;

  const reviewSection =
    `<section aria-label="Review panel"><h2>Review</h2><dl>` +
    `<dt>Approval status</dt><dd data-status="${escapeHtml(status)}">` +
    `<span aria-hidden="true">${escapeHtml(statusSymbol)}</span> ${escapeHtml(statusLabel)}</dd>` +
    `<dt>Credential reference status</dt><dd data-credential-status="${escapeHtml(model.credentialStatus)}">${escapeHtml(model.credentialStatus)}</dd>` +
    credentialFingerprintRow +
    `</dl><section aria-label="Blocking reasons"><h3>Blocking reasons</h3>${blockingReasonsBlock}</section></section>`;

  const decisionSection =
    `<section aria-label="Decision panel"><h2>Decision</h2>` +
    `<div role="group" aria-label="Approval decision controls">${decisionButtons}</div>` +
    `</section>`;

  const planSection =
    `<section aria-label="Dry-run plan preview" data-visible="${showApprovedPlan}"><h2>Dry-run plan preview</h2>${planPreview}</section>`;

  const auditSection =
    `<section aria-label="Audit preview"><h2>Audit preview</h2>${auditList}</section>`;

  return (
    `<article aria-label="Clone-readonly approval review" ` +
    `data-workflow-id="${escapeHtml(model.workflowId)}" ` +
    `data-approval-status="${escapeHtml(status)}" ` +
    `data-runtime-boundary="user-managed-github" ` +
    `data-no-live-action="true">` +
    noLiveSection +
    requestIntakeSection +
    reviewSection +
    decisionSection +
    planSection +
    auditSection +
    readOnlySection +
    `</article>`
  );
}
