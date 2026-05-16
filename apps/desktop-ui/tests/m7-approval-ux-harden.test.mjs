import assert from 'node:assert/strict';
import { createApprovalWorkflowViewModel, getApprovalActions } from '../src/approvalWorkflow.mjs';
import { renderApprovalWorkflowScreen } from '../src/approvalWorkflowRender.mjs';

const ROLES = ['student', 'instructor', 'ta', 'course_admin', 'platform_admin', 'evaluator'];
const STATUSES = ['not_requested', 'pending_review', 'approved', 'denied', 'blocked', 'expired'];

const HASH_LETTERS = 'abcdef';
const HASH_DIGITS = '0123456789';
function HASH_BY_INDEX(i) {
  const out = [];
  for (let k = 0; k < 16; k += 1) {
    if (k % 2 === 0) {
      out.push(HASH_LETTERS[(i + k) % HASH_LETTERS.length]);
    } else {
      out.push(HASH_DIGITS[(i + k * 3) % HASH_DIGITS.length]);
    }
  }
  return out.join('');
}

function countMatches(haystack, needle) {
  if (needle.length === 0) return 0;
  let count = 0;
  let from = 0;
  while (true) {
    const idx = haystack.indexOf(needle, from);
    if (idx < 0) break;
    count += 1;
    from = idx + needle.length;
  }
  return count;
}

function regexCount(haystack, pattern) {
  const flagged = pattern.flags.includes('g') ? pattern : new RegExp(pattern.source, pattern.flags + 'g');
  return (haystack.match(flagged) ?? []).length;
}

const FORBIDDEN_PATTERNS = [
  { name: 'raw GitHub PAT prefix (ghp_)', re: /ghp_[a-z0-9]/i },
  { name: 'raw GitHub PAT prefix (github_pat_)', re: /github_pat_[a-z0-9]/i },
  { name: 'URL credential form (://user:token@)', re: /:\/\/[^/\s]*:[^@\s]+@/ },
  { name: 'raw repository URL', re: /https?:\/\//i },
  { name: 'long digit run', re: /(^|\D)\d{6,}(\D|$)/ },
];

let auditedCombinations = 0;
const collectedOutputs = [];

for (const [roleIndex, role] of ROLES.entries()) {
  for (const [statusIndex, status] of STATUSES.entries()) {
    const workflowId = `wf_m7_harden_${role}_${status}_${String(roleIndex * STATUSES.length + statusIndex).padStart(3, '0')}`;
    const hash = HASH_BY_INDEX(roleIndex + statusIndex);
    const model = createApprovalWorkflowViewModel({
      workflowId,
      actorRole: role,
      approvalStatus: status,
      cloneInputMode: 'professor_csv',
      sourceRepoUrlHash: hash,
      requestedRef: 'refs/heads/main',
      credentialStatus: status === 'blocked' ? 'revoked' : status === 'denied' ? 'missing' : 'present',
      credentialFingerprintHint: role === 'student' ? null : 'gh_fgp_abcd',
      privacyDecisionCount: 1,
      blockingReasons: status === 'blocked'
        ? ['BLOCKED_CREDENTIAL_REVOKED', 'BLOCKED_APPROVAL_EXPIRED']
        : status === 'denied'
          ? ['BLOCKED_CREDENTIAL_MISSING']
          : [],
      csvRosterFieldCount: 4,
      csvRepositoryUrlField: 'github_repository_url',
    });
    const html = renderApprovalWorkflowScreen(model);
    collectedOutputs.push(html);
    auditedCombinations += 1;

    const ctx = `${role}/${status}`;

    assert.equal(countMatches(html, '<article '), 1, `${ctx}: exactly one <article>`);
    assert.equal(countMatches(html, '</article>'), 1, `${ctx}: exactly one </article>`);
    assert.match(html, /<article [^>]*data-no-live-action="true"/, `${ctx}: article carries data-no-live-action=true`);
    assert.match(html, /<article [^>]*data-runtime-boundary="user-managed-github"/, `${ctx}: article carries user-managed-github boundary`);
    assert.match(html, new RegExp(`<article [^>]*data-approval-status="${status}"`), `${ctx}: article carries approval status`);
    assert.match(html, new RegExp(`<article [^>]*data-workflow-id="${workflowId}"`), `${ctx}: article carries workflow id`);

    assert.equal(
      countMatches(html, 'aria-label="No live action notice"'),
      1,
      `${ctx}: exactly one no-live-action notice section`,
    );
    assert.match(html, /aria-label="No live action notice"[^>]*role="status"/, `${ctx}: no-live notice carries role=status`);
    assert.match(html, /사용자 관리 GitHub/, `${ctx}: Korean no-live banner present`);
    assert.match(html, /User-managed GitHub boundary/, `${ctx}: English boundary text present`);

    assert.equal(
      countMatches(html, 'aria-label="Decision panel"'),
      1,
      `${ctx}: exactly one decision panel`,
    );
    assert.equal(
      countMatches(html, 'role="group" aria-label="Approval decision controls"'),
      1,
      `${ctx}: exactly one decision controls group`,
    );

    for (const action of ['approve', 'deny', 'request-more-info']) {
      assert.equal(
        countMatches(html, `id="action-${action}"`),
        1,
        `${ctx}: decision action ${action} appears exactly once`,
      );
      const buttonMatch = html.match(new RegExp(`<button[^>]*id="action-${action}"[^>]*>`));
      assert.ok(buttonMatch, `${ctx}: decision action ${action} button is well formed`);
      assert.match(buttonMatch[0], /aria-label="[^"]+"/, `${ctx}: ${action} has aria-label`);
      assert.match(buttonMatch[0], new RegExp(`data-action="${action}"`), `${ctx}: ${action} has data-action`);
      assert.match(buttonMatch[0], /aria-disabled="(true|false)"/, `${ctx}: ${action} has aria-disabled`);
      assert.match(buttonMatch[0], /data-state="(status-not-pending|enabled|not-authorized-or-blocked)"/, `${ctx}: ${action} has data-state`);
    }

    const expectedActions = getApprovalActions(role, status);
    const decisionSet = new Set(['approve', 'deny', 'request-more-info']);
    const expectedDecisionActions = expectedActions.filter((a) => decisionSet.has(a));
    for (const action of ['approve', 'deny', 'request-more-info']) {
      const buttonMatch = html.match(new RegExp(`<button[^>]*id="action-${action}"[^>]*>`))[0];
      if (status === 'pending_review' && expectedDecisionActions.includes(action)) {
        assert.match(buttonMatch, /aria-disabled="false"/, `${ctx}: ${action} should be enabled when pending and authorized`);
        assert.match(buttonMatch, /data-state="enabled"/, `${ctx}: ${action} state=enabled`);
      } else if (status === 'pending_review') {
        assert.match(buttonMatch, /aria-disabled="true"/, `${ctx}: ${action} disabled when pending but unauthorized`);
        assert.match(buttonMatch, /data-state="not-authorized-or-blocked"/, `${ctx}: ${action} state=not-authorized-or-blocked`);
      } else {
        assert.match(buttonMatch, /aria-disabled="true"/, `${ctx}: ${action} disabled when status not pending`);
        assert.match(buttonMatch, /data-state="status-not-pending"/, `${ctx}: ${action} state=status-not-pending`);
      }
    }

    if (status === 'approved') {
      assert.match(html, /aria-label="Dry-run plan preview" data-visible="true"/, `${ctx}: dry-run plan visible when approved`);
      assert.match(html, /external_call_made[\s\S]*?false/, `${ctx}: dry-run plan shows external_call_made=false`);
      assert.match(html, /github_mutation_made[\s\S]*?false/, `${ctx}: dry-run plan shows github_mutation_made=false`);
      assert.match(html, /clone_readonly_executed[\s\S]*?false/, `${ctx}: dry-run plan shows clone_readonly_executed=false`);
    } else {
      assert.match(html, /aria-label="Dry-run plan preview" data-visible="false"/, `${ctx}: dry-run plan hidden when not approved`);
    }

    assert.match(html, new RegExp(`data-status="${status}"`), `${ctx}: review panel records status data attribute`);
    assert.match(html, new RegExp(hash), `${ctx}: redacted hash present`);

    assert.match(html, new RegExp(`audit_clone_readonly_approval_${workflowId}`), `${ctx}: deterministic audit id present`);

    for (const forbidden of FORBIDDEN_PATTERNS) {
      assert.equal(
        forbidden.re.test(html),
        false,
        `${ctx}: forbidden pattern ${forbidden.name} present in render output`,
      );
    }

    const allButtonsMatch = html.matchAll(/<button[^>]*>/g);
    for (const buttonOpen of allButtonsMatch) {
      assert.match(buttonOpen[0], /aria-label="[^"]+"/, `${ctx}: every button has aria-label`);
      assert.match(buttonOpen[0], /data-action="[^"]+"/, `${ctx}: every button has data-action`);
    }
  }
}

assert.equal(auditedCombinations, ROLES.length * STATUSES.length, 'coverage matrix exhausted');
assert.equal(auditedCombinations, 36, 'coverage matrix is 6 roles × 6 statuses');

const studentLocal = createApprovalWorkflowViewModel({
  workflowId: 'wf_m7_harden_student_local_100',
  actorRole: 'student',
  approvalStatus: 'approved',
  cloneInputMode: 'student_local_checkout',
  sourceRepoUrlHash: 'a1b2c3d4e5f60718',
  requestedRef: 'refs/heads/main',
  credentialStatus: 'not_required',
  localCheckoutPathLabel: 'student-local-checkout',
});
const studentLocalHtml = renderApprovalWorkflowScreen(studentLocal);
assert.match(studentLocalHtml, /Student supplied pre-cloned local checkout/);
for (const forbidden of FORBIDDEN_PATTERNS) {
  assert.equal(forbidden.re.test(studentLocalHtml), false, `student local-checkout: forbidden pattern ${forbidden.name} present`);
}
assert.equal(countMatches(studentLocalHtml, 'aria-label="Decision panel"'), 1);
for (const action of ['approve', 'deny', 'request-more-info']) {
  const buttonOpen = studentLocalHtml.match(new RegExp(`<button[^>]*id="action-${action}"[^>]*>`))[0];
  assert.match(buttonOpen, /aria-disabled="true"/, `student local-checkout: ${action} disabled`);
  assert.match(buttonOpen, /data-state="status-not-pending"/, `student local-checkout: ${action} state=status-not-pending (approved)`);
}

const aggregated = collectedOutputs.join('\n');
for (const forbidden of FORBIDDEN_PATTERNS) {
  assert.equal(forbidden.re.test(aggregated), false, `aggregated corpus: forbidden pattern ${forbidden.name} present`);
}

console.log(`m7_approval_ux_harden=ok combinations=${auditedCombinations}`);
