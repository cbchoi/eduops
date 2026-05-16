import assert from 'node:assert/strict';
import { createApprovalWorkflowViewModel } from '../src/approvalWorkflow.mjs';

const baseInput = {
  workflowId: 'wf_m7_intake_link_001',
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

// 1. Predecessor reference fields default to null when absent from input.
const withoutPredecessors = createApprovalWorkflowViewModel(baseInput);
assert.equal(
  withoutPredecessors.professorCsvIntakeEvidenceId,
  null,
  'professorCsvIntakeEvidenceId must default to null when input field is absent',
);
assert.equal(
  withoutPredecessors.cloneReadonlyDryRunPlanId,
  null,
  'cloneReadonlyDryRunPlanId must default to null when input field is absent',
);

// 2. Redacted predecessor reference ids are carried through the VM unchanged.
const intakeId = 'audit_prof_csv_intake_intake_byte_001';
const planId = 'audit_clone_readonly_plan_plan_byte_001';
const withPredecessors = createApprovalWorkflowViewModel({
  ...baseInput,
  professorCsvIntakeEvidenceId: intakeId,
  cloneReadonlyDryRunPlanId: planId,
});
assert.equal(withPredecessors.professorCsvIntakeEvidenceId, intakeId);
assert.equal(withPredecessors.cloneReadonlyDryRunPlanId, planId);

// 3. Empty-string inputs normalize to null.
const emptyStrings = createApprovalWorkflowViewModel({
  ...baseInput,
  professorCsvIntakeEvidenceId: '',
  cloneReadonlyDryRunPlanId: '',
});
assert.equal(emptyStrings.professorCsvIntakeEvidenceId, null);
assert.equal(emptyStrings.cloneReadonlyDryRunPlanId, null);

// 4. Defensive guards reject raw repository URL form, raw email, raw PAT prefix, and URL
// credential form on each new predecessor field.
const unsafeFixtures = [
  { value: 'https://github.com/some/repo.git', label: 'raw https URL form' },
  { value: 'http://github.com/some/repo.git', label: 'raw http URL form' },
  { value: 'git@github.com:some/repo.git', label: 'raw ssh URL form' },
  { value: 'user@example.test', label: 'raw email substring' },
  { value: 'ghp_NOTAREALTOKEN', label: 'GitHub PAT prefix lowercase' },
  { value: 'GHP_UPPERCASE', label: 'GitHub PAT prefix uppercase' },
  { value: 'github_pat_NOTAREAL', label: 'GitHub fine-grained PAT prefix' },
  { value: 'audit_https://attacker:secret@host.example.test/path', label: 'URL credential form' },
];

for (const field of ['professorCsvIntakeEvidenceId', 'cloneReadonlyDryRunPlanId']) {
  for (const { value, label } of unsafeFixtures) {
    assert.throws(
      () =>
        createApprovalWorkflowViewModel({
          ...baseInput,
          [field]: value,
        }),
      /must not contain raw/i,
      `${field} must reject ${label} (${value})`,
    );
  }
}

// 5. Existing behavior remains intact: rejected raw URL in sourceRepoUrlHash still throws and the
// new predecessor fields do not become accessible.
assert.throws(
  () =>
    createApprovalWorkflowViewModel({
      ...baseInput,
      sourceRepoUrlHash: 'https://github.com/example/raw-url.git',
      professorCsvIntakeEvidenceId: 'audit_prof_csv_intake_clean',
    }),
  /sourceRepoUrlHash must be a redacted hash envelope/,
);

// 6. Whitespace-only inputs normalize to null (treat as absent rather than reject as raw value).
const whitespaceOnly = createApprovalWorkflowViewModel({
  ...baseInput,
  professorCsvIntakeEvidenceId: '   ',
  cloneReadonlyDryRunPlanId: '\t\n',
});
assert.equal(whitespaceOnly.professorCsvIntakeEvidenceId, null);
assert.equal(whitespaceOnly.cloneReadonlyDryRunPlanId, null);

console.log('m7_approval_ux_intake_link_state=ok');
