const APPROVER_ROLES = new Set(['course_admin', 'platform_admin']);
const VIEW_PENDING_ROLES = new Set(['instructor', 'ta']);
const HEX_64_ENVELOPE = /^[a-f0-9]{16}$/i;

const RAW_REPO_URL_FORM = /(?:^|[^a-z])(?:https?:\/\/|git@)/i;
const RAW_EMAIL_SUBSTRING = /[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/;
const RAW_PAT_PREFIX = /(?:^|[^A-Za-z0-9])(?:ghp_|github_pat_)/i;
const URL_CREDENTIAL_FORM = /:\/\/[^/\s]*:[^/\s]*@/;

function isApprover(role) {
  return APPROVER_ROLES.has(role);
}

function validateHashEnvelope(value) {
  if (!HEX_64_ENVELOPE.test(String(value ?? ''))) {
    throw new Error('sourceRepoUrlHash must be a redacted hash envelope');
  }
}

function validatePredecessorReferenceId(value, fieldName) {
  if (value === null || value === undefined) {
    return null;
  }
  const s = String(value);
  if (s.trim().length === 0) {
    return null;
  }
  if (RAW_REPO_URL_FORM.test(s)) {
    throw new Error(`${fieldName} must not contain raw repository URL form`);
  }
  if (RAW_EMAIL_SUBSTRING.test(s)) {
    throw new Error(`${fieldName} must not contain raw email substring`);
  }
  if (RAW_PAT_PREFIX.test(s)) {
    throw new Error(`${fieldName} must not contain raw GitHub PAT prefix`);
  }
  if (URL_CREDENTIAL_FORM.test(s)) {
    throw new Error(`${fieldName} must not contain raw URL credential form`);
  }
  return s;
}

export function getApprovalActions(actorRole, approvalStatus) {
  if (approvalStatus === 'pending_review') {
    if (isApprover(actorRole)) {
      return ['approve', 'deny', 'request-more-info'];
    }
    if (VIEW_PENDING_ROLES.has(actorRole)) {
      return ['view-pending-status'];
    }
    return [];
  }

  if (approvalStatus === 'approved') {
    if (isApprover(actorRole)) {
      return ['view-approval', 'copy-evidence-id'];
    }
    if (actorRole === 'instructor') {
      return ['view-approved-dry-run-plan-summary'];
    }
    if (actorRole === 'ta' || actorRole === 'evaluator') {
      return ['view-approved-summary'];
    }
    return [];
  }

  if (approvalStatus === 'denied' || approvalStatus === 'blocked' || approvalStatus === 'expired') {
    if (isApprover(actorRole) || actorRole === 'instructor') {
      return ['view-reason'];
    }
    if (actorRole === 'ta' || actorRole === 'evaluator') {
      return ['view-reason'];
    }
    return [];
  }

  return [];
}

function cloneInputFields(input) {
  if (input.cloneInputMode === 'professor_csv') {
    return {
      csvRosterFieldCount: Number(input.csvRosterFieldCount ?? 0),
      csvRepositoryUrlField: input.csvRepositoryUrlField ?? 'github_repository_url',
      localCheckoutPathRequired: false,
      localCheckoutPathLabel: null,
      inputModeLabel: 'Professor CSV roster and repository URL intake',
    };
  }

  if (input.cloneInputMode === 'student_local_checkout') {
    return {
      csvRosterFieldCount: 0,
      csvRepositoryUrlField: null,
      localCheckoutPathRequired: true,
      localCheckoutPathLabel: input.localCheckoutPathLabel ?? 'student-local-checkout',
      inputModeLabel: 'Student supplied pre-cloned local checkout',
    };
  }

  throw new Error(`unsupported clone input mode: ${input.cloneInputMode}`);
}

export function createApprovalWorkflowViewModel(input) {
  validateHashEnvelope(input.sourceRepoUrlHash);
  const professorCsvIntakeEvidenceId = validatePredecessorReferenceId(
    input.professorCsvIntakeEvidenceId,
    'professorCsvIntakeEvidenceId',
  );
  const cloneReadonlyDryRunPlanId = validatePredecessorReferenceId(
    input.cloneReadonlyDryRunPlanId,
    'cloneReadonlyDryRunPlanId',
  );
  const modeFields = cloneInputFields(input);
  const availableActions = getApprovalActions(input.actorRole, input.approvalStatus);

  return {
    workflowId: input.workflowId,
    actorRole: input.actorRole,
    approvalStatus: input.approvalStatus,
    cloneInputMode: input.cloneInputMode,
    sourceRepoUrlHash: input.sourceRepoUrlHash,
    requestedRef: input.requestedRef,
    operationClass: 'clone-only',
    credentialStatus: input.credentialStatus,
    credentialFingerprintHint: input.credentialFingerprintHint ?? null,
    privacyDecisionCount: Number(input.privacyDecisionCount ?? 0),
    blockingReasons: input.blockingReasons ?? [],
    availableActions,
    auditPreviewIds: [`audit_clone_readonly_approval_${input.workflowId}`],
    runtimeBoundary: 'user-managed-github',
    noLiveActionBanner: '사용자 관리 GitHub 경계: EduOps는 live credential, remote 설정, GitHub mutation, push를 수행하지 않습니다.',
    externalCallMade: false,
    githubMutationMade: false,
    cloneReadonlyExecuted: false,
    rawSecretObserved: false,
    rawRepositoryUrlDisplayed: false,
    remoteConfigurationAllowed: false,
    credentialLookupAllowed: false,
    studentCloneDelegatedToEduOps: false,
    professorCsvIntakeEvidenceId,
    cloneReadonlyDryRunPlanId,
    ...modeFields,
  };
}

export function summarizeCloneInputMode(model) {
  if (model.cloneInputMode === 'professor_csv') {
    return `Professor CSV mode: roster rows use ${model.csvRepositoryUrlField}; URLs are redacted or hashed in evidence.`;
  }
  if (model.cloneInputMode === 'student_local_checkout') {
    return `Student local-checkout mode: student already cloned the repository and EduOps runs in ${model.localCheckoutPathLabel}.`;
  }
  return 'Unknown clone input mode';
}
