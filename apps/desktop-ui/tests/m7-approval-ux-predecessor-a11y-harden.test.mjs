import assert from 'node:assert/strict';
import { createApprovalWorkflowViewModel } from '../src/approvalWorkflow.mjs';
import { renderApprovalWorkflowScreen } from '../src/approvalWorkflowRender.mjs';

const ROLES = ['student', 'instructor', 'ta', 'course_admin', 'platform_admin', 'evaluator'];
const STATUSES = ['not_requested', 'pending_review', 'approved', 'denied', 'blocked', 'expired'];
const PREDECESSOR_COMBOS = [
  { kind: 'neither', emitIntake: false, emitPlan: false },
  { kind: 'intake-only', emitIntake: true, emitPlan: false },
  { kind: 'plan-only', emitIntake: false, emitPlan: true },
  { kind: 'both', emitIntake: true, emitPlan: true },
];

const SAFE_HASH = 'a1b2c3d4e5f6a7b8';

const FORBIDDEN_PATTERNS = [
  { name: 'raw GitHub PAT prefix (ghp_)', re: /ghp_[a-z0-9]/i },
  { name: 'raw GitHub PAT prefix (github_pat_)', re: /github_pat_[a-z0-9]/i },
  { name: 'URL credential form (://user:token@)', re: /:\/\/[^/\s]*:[^@\s]+@/ },
  { name: 'raw HTTPS or HTTP URL', re: /https?:\/\//i },
  { name: 'raw SSH URL form (git@)', re: /(^|\s)git@/i },
  { name: 'long digit run', re: /(^|\D)\d{6,}(\D|$)/ },
  { name: 'raw email substring', re: /[\w.+-]+@[\w-]+\.[\w.-]+/ },
];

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

let auditedCombinations = 0;
const collectedOutputs = [];

for (const [roleIndex, role] of ROLES.entries()) {
  for (const [statusIndex, status] of STATUSES.entries()) {
    for (const [comboIndex, combo] of PREDECESSOR_COMBOS.entries()) {
      const flatIndex =
        roleIndex * STATUSES.length * PREDECESSOR_COMBOS.length +
        statusIndex * PREDECESSOR_COMBOS.length +
        comboIndex;
      const flatIndexLabel = String(flatIndex).padStart(4, '0');
      const workflowId = `wf_m7_pred_a11y_${role}_${status}_${combo.kind}_${flatIndexLabel}`;
      const intakeId = combo.emitIntake
        ? `audit_prof_csv_intake_${role}_${status}_${flatIndexLabel}`
        : null;
      const planId = combo.emitPlan
        ? `audit_clone_readonly_plan_${role}_${status}_${flatIndexLabel}`
        : null;

      const model = createApprovalWorkflowViewModel({
        workflowId,
        actorRole: role,
        approvalStatus: status,
        cloneInputMode: 'professor_csv',
        sourceRepoUrlHash: SAFE_HASH,
        requestedRef: 'refs/heads/main',
        credentialStatus:
          status === 'blocked'
            ? 'revoked'
            : status === 'denied'
              ? 'missing'
              : 'present',
        credentialFingerprintHint: role === 'student' ? null : 'gh_fgp_abcd',
        privacyDecisionCount: 1,
        blockingReasons:
          status === 'blocked'
            ? ['BLOCKED_CREDENTIAL_REVOKED']
            : status === 'denied'
              ? ['BLOCKED_CREDENTIAL_MISSING']
              : [],
        csvRosterFieldCount: 4,
        csvRepositoryUrlField: 'github_repository_url',
        professorCsvIntakeEvidenceId: intakeId,
        cloneReadonlyDryRunPlanId: planId,
      });

      const html = renderApprovalWorkflowScreen(model);
      collectedOutputs.push(html);
      auditedCombinations += 1;

      const ctx = `${role}/${status}/${combo.kind}`;
      const hasAnyPredecessor = !!(intakeId || planId);

      // 1. Block presence is gated on at least one predecessor id being present.
      const blockMarker = 'data-predecessor-references="true"';
      const blockCount = countMatches(html, blockMarker);
      if (hasAnyPredecessor) {
        assert.equal(
          blockCount,
          1,
          `${ctx}: exactly one predecessor references block must appear when at least one id is present`,
        );
      } else {
        assert.equal(
          blockCount,
          0,
          `${ctx}: predecessor references block must be absent when both ids are null`,
        );
        assert.equal(
          countMatches(html, 'Predecessor evidence references'),
          0,
          `${ctx}: predecessor references heading must be absent when both ids are null`,
        );
      }

      if (hasAnyPredecessor) {
        // 2. The block <section> carries the documented aria-label and data attribute.
        assert.match(
          html,
          /<section aria-label="Predecessor evidence references" data-predecessor-references="true">/,
          `${ctx}: predecessor section must carry the documented aria-label and data attribute`,
        );

        // 3. The block contains exactly one <dl> wrapping the dt/dd pairs.
        const sectionMatch = html.match(
          /<section aria-label="Predecessor evidence references"[^>]*>([\s\S]*?)<\/section>/,
        );
        assert.ok(sectionMatch, `${ctx}: predecessor section parses`);
        const sectionInner = sectionMatch[1];
        assert.equal(
          countMatches(sectionInner, '<dl>'),
          1,
          `${ctx}: exactly one <dl> inside the predecessor section`,
        );
        assert.equal(
          countMatches(sectionInner, '</dl>'),
          1,
          `${ctx}: exactly one </dl> inside the predecessor section`,
        );
        assert.equal(
          countMatches(sectionInner, '<h2>Predecessor evidence references</h2>'),
          1,
          `${ctx}: exactly one heading inside the predecessor section`,
        );

        // 4. dt/dd pair count matches the number of populated predecessor fields.
        const expectedPairs = (intakeId ? 1 : 0) + (planId ? 1 : 0);
        assert.equal(
          countMatches(sectionInner, '<dt '),
          expectedPairs,
          `${ctx}: ${expectedPairs} <dt> elements expected inside the predecessor block`,
        );
        assert.equal(
          countMatches(sectionInner, '</dt>'),
          expectedPairs,
          `${ctx}: matching </dt> count inside the predecessor block`,
        );
        assert.equal(
          countMatches(sectionInner, '<dd>'),
          expectedPairs,
          `${ctx}: ${expectedPairs} <dd> elements expected inside the predecessor block`,
        );
        assert.equal(
          countMatches(sectionInner, '</dd>'),
          expectedPairs,
          `${ctx}: matching </dd> count inside the predecessor block`,
        );

        // 5. data-kind attribute values present only for populated fields.
        if (intakeId) {
          assert.equal(
            countMatches(sectionInner, 'data-kind="professor-csv-intake-evidence"'),
            1,
            `${ctx}: exactly one professor-csv-intake-evidence kind when intake id is present`,
          );
          assert.ok(
            sectionInner.includes(intakeId),
            `${ctx}: intake id must appear inside the predecessor block`,
          );
        } else {
          assert.equal(
            countMatches(sectionInner, 'data-kind="professor-csv-intake-evidence"'),
            0,
            `${ctx}: no professor-csv-intake-evidence kind when intake id is absent`,
          );
        }
        if (planId) {
          assert.equal(
            countMatches(sectionInner, 'data-kind="clone-readonly-dry-run-plan"'),
            1,
            `${ctx}: exactly one clone-readonly-dry-run-plan kind when plan id is present`,
          );
          assert.ok(
            sectionInner.includes(planId),
            `${ctx}: plan id must appear inside the predecessor block`,
          );
        } else {
          assert.equal(
            countMatches(sectionInner, 'data-kind="clone-readonly-dry-run-plan"'),
            0,
            `${ctx}: no clone-readonly-dry-run-plan kind when plan id is absent`,
          );
        }

        // 6. Deterministic intake-before-plan ordering when both are present.
        if (intakeId && planId) {
          const intakePos = sectionInner.indexOf('data-kind="professor-csv-intake-evidence"');
          const planPos = sectionInner.indexOf('data-kind="clone-readonly-dry-run-plan"');
          assert.ok(intakePos >= 0, `${ctx}: intake-evidence dt must be locatable`);
          assert.ok(planPos >= 0, `${ctx}: clone-readonly-dry-run-plan dt must be locatable`);
          assert.ok(
            intakePos < planPos,
            `${ctx}: intake-evidence must appear before clone-readonly-dry-run-plan when both are present`,
          );
        }

        // 7. The block is nested INSIDE the no-live-action section and appears BEFORE the
        // request-intake section so it inherits the no-live-action accessibility context.
        const noLiveStart = html.indexOf('aria-label="No live action notice"');
        const blockStart = html.indexOf(blockMarker);
        const requestStart = html.indexOf('aria-label="Request intake summary"');
        assert.ok(noLiveStart >= 0, `${ctx}: no-live-action notice must exist`);
        assert.ok(
          blockStart > noLiveStart,
          `${ctx}: predecessor block must start after the no-live-action notice begins`,
        );
        assert.ok(
          requestStart > blockStart,
          `${ctx}: predecessor block must appear before the request intake summary so it sits inside the no-live container`,
        );
      }

      // 8. No forbidden raw-URL / PAT / URL-credential / email / long-digit substrings appear
      //    anywhere in the rendered output, regardless of role / status / predecessor combination.
      for (const forbidden of FORBIDDEN_PATTERNS) {
        assert.equal(
          forbidden.re.test(html),
          false,
          `${ctx}: forbidden pattern ${forbidden.name} must not appear in render output`,
        );
      }

      // 9. Render is deterministic: a repeated call with the same model returns byte-identical HTML.
      const htmlAgain = renderApprovalWorkflowScreen(model);
      assert.equal(
        htmlAgain,
        html,
        `${ctx}: render output must be deterministic across repeated calls with the same model`,
      );
    }
  }
}

assert.equal(
  auditedCombinations,
  ROLES.length * STATUSES.length * PREDECESSOR_COMBOS.length,
  'coverage matrix exhausted',
);
assert.equal(
  auditedCombinations,
  144,
  'coverage matrix is 6 roles × 6 statuses × 4 predecessor combinations',
);

const aggregated = collectedOutputs.join('\n');
for (const forbidden of FORBIDDEN_PATTERNS) {
  assert.equal(
    forbidden.re.test(aggregated),
    false,
    `aggregated corpus: forbidden pattern ${forbidden.name} must not appear`,
  );
}

console.log(
  `m7_approval_ux_predecessor_a11y_harden=ok combinations=${auditedCombinations}`,
);
