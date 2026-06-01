import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { writeFileSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';

const repoRoot = dirname(dirname(dirname(dirname(fileURLToPath(import.meta.url)))));
const scriptPath = join(repoRoot, 'apps', 'desktop-ui', 'scripts', 'sb5-evidence-packet-validate.mjs');

function runHelper(jsonPath) {
  return spawnSync(process.execPath, [scriptPath, jsonPath], {
    cwd: repoRoot,
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'pipe'],
  });
}

function parseReport(result) {
  try {
    return JSON.parse(result.stdout);
  } catch (_err) {
    assert.fail(`validator stdout must be valid JSON; stdout=${JSON.stringify(result.stdout)}; stderr=${result.stderr}`);
  }
}

const hash64 = '0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef';
const validPacket = {
  evidence_package_id: 'sb5-evidence-redacted-001',
  human_operator_ref: 'course-owner-approval-ref',
  operator_approval_ref: 'approval-sb5-001',
  human_run_attestation: 'I attest that the live canary was executed by an accountable human outside Ralph/Hermes.',
  backend_environment_label: 'controlled-pilot-env',
  endpoint_ref_redacted: 'endpoint-ref-sha256-aaaaaaaa',
  credential_ref_id: 'credential-ref-01',
  credential_status: 'present',
  run_started_at_utc: '2026-06-01T01:00:00Z',
  run_completed_at_utc: '2026-06-01T01:01:00Z',
  command_transcript_redacted: 'artifacts/sb5/redacted-transcript.txt',
  manifest_schema_version: '0.1.0',
  manifest_sha256: `sha256:${hash64}`,
  submission_snapshot_sha256: `sha256:${hash64}`,
  workspace_checkpoint_sha256: `sha256:${hash64}`,
  student_id_hash: `sha256:${hash64}`,
  backend_receipt_id_redacted: 'receipt-ref-redacted-001',
  backend_receipt_status: 'accepted',
  authoritative_received_at_utc: '2026-06-01T01:01:01Z',
  accepted_manifest_sha256: `sha256:${hash64}`,
  server_policy_version: 'policy-v1',
  backend_audit_event_ids_redacted: ['audit-ref-redacted-001'],
  client_audit_correlation_id: 'client-correlation-redacted-001',
  receipt_validation_result: 'valid',
  failure_summary: 'not-collected',
  human_acceptance_boundary: 'candidate-only',
  redaction_attestation: 'No raw secrets, credential-bearing URLs, cookies, bearer tokens, private keys, raw student ids, raw emails, or raw endpoint query strings are included.',
};

const tempDir = mkdtempSync(join(tmpdir(), 'sb5-evidence-packet-validate-'));

function writeJson(name, data) {
  const p = join(tempDir, name);
  writeFileSync(p, typeof data === 'string' ? data : JSON.stringify(data, null, 2));
  return p;
}

try {
  // Case 1: structurally valid, redacted, human-run candidate packet -> local human-review candidate.
  {
    const p = writeJson('valid-candidate.json', validPacket);
    const r = runHelper(p);
    assert.strictEqual(r.status, 0, `valid candidate should exit 0; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.disposition, 'candidate-valid-for-human-review');
    assert.strictEqual(report.validator_boundary, 'no-live-http-network-dns-socket-github-credential-lookup');
    assert.strictEqual(report.required_fields.status, 'pass');
    assert.strictEqual(report.redaction_scan.status, 'pass');
    assert.strictEqual(report.digest_shape_checks.status, 'pass');
    assert.strictEqual(report.receipt_consistency_checks.status, 'pass');
    assert.strictEqual(report.sb5_claim, 'candidate-only-human-reviewable');
    assert.strictEqual(report.sb6_claim, 'not-accepted');
  }

  // Case 2: missing human-run attestation -> not-run-by-human, not a SB-5 claim.
  {
    const p = writeJson('missing-attestation.json', { ...validPacket, human_run_attestation: '' });
    const r = runHelper(p);
    assert.strictEqual(r.status, 1, `missing human attestation should exit 1; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.disposition, 'not-run-by-human');
    assert.strictEqual(report.human_run_attestation, 'missing');
    assert.strictEqual(report.sb5_claim, 'not-claimed');
  }

  // Case 3: raw endpoint URL credential form in a redacted field -> redaction rejection.
  {
    const p = writeJson('raw-url-credential.json', {
      ...validPacket,
      endpoint_ref_redacted: 'https://user:secret@example.invalid/sb5',
    });
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `raw URL credential form should exit 2; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.disposition, 'candidate-rejected-redaction');
    assert.ok(report.redaction_scan.findings.some((f) => f.includes('url-credential-form')),
      `expected URL credential finding; got ${JSON.stringify(report.redaction_scan.findings)}`);
  }

  // Case 4: accepted receipt with manifest hash mismatch -> fail closed.
  {
    const p = writeJson('hash-mismatch.json', {
      ...validPacket,
      accepted_manifest_sha256: `sha256:${'f'.repeat(64)}`,
    });
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `hash mismatch should exit 2; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.disposition, 'candidate-failed-closed');
    assert.strictEqual(report.receipt_consistency_checks.status, 'fail');
    assert.ok(report.receipt_consistency_checks.findings.some((f) => f.includes('accepted_manifest_sha256')));
  }

  // Case 5: malformed JSON -> failed closed parse error.
  {
    const p = writeJson('malformed.json', '{ not json');
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `malformed JSON should exit 2; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.disposition, 'candidate-failed-closed');
    assert.strictEqual(report.required_fields.status, 'fail');
    assert.ok(report.required_fields.findings.some((f) => f.includes('parse-error')));
  }

  // Case 6: top-level JSON must be an object and still emit a JSON report.
  {
    const p = writeJson('null-packet.json', 'null');
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `null JSON should exit 2; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.disposition, 'candidate-failed-closed');
    assert.ok(report.required_fields.findings.includes('packet:not-json-object'));
  }

  // Case 7: forbidden official acceptance/deployment/promotion claims fail closed.
  {
    const p = writeJson('forbidden-claim.json', {
      ...validPacket,
      failure_summary: 'Operator prose says official grading, production rollout, release, DEMO-1 acceptance, and pushed to confirmed.',
    });
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `forbidden claims should exit 2; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.disposition, 'candidate-rejected-redaction');
    assert.ok(report.redaction_scan.findings.some((f) => f.includes('forbidden-acceptance-or-promotion-claim')),
      `expected forbidden claim finding; got ${JSON.stringify(report.redaction_scan.findings)}`);
  }

  // Case 8: unsupported manifest schema version is rejected by the consistency gate.
  {
    const p = writeJson('unsupported-schema.json', { ...validPacket, manifest_schema_version: '9.9.9' });
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `unsupported schema should exit 2; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.disposition, 'candidate-failed-closed');
    assert.ok(report.receipt_consistency_checks.findings.includes('manifest_schema_version:unsupported-token'));
  }

  // Case 9: negated human-run attestation must not be accepted as human-run evidence.
  {
    const p = writeJson('negated-human-attestation.json', {
      ...validPacket,
      human_run_attestation: 'This was not executed by a human outside Ralph/Hermes.',
    });
    const r = runHelper(p);
    assert.strictEqual(r.status, 1, `negated attestation should exit 1; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.disposition, 'not-run-by-human');
    assert.strictEqual(report.human_run_attestation, 'ambiguous');
    assert.strictEqual(report.sb5_claim, 'not-claimed');
  }

  // Case 10: missing/expired/unknown credentials require candidate-only boundary.
  {
    const p = writeJson('missing-credential-sb6-boundary.json', {
      ...validPacket,
      credential_status: 'missing',
      human_acceptance_boundary: 'approved-for-sb6-review',
      failure_summary: 'Human operator reported credential not available.',
    });
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `missing credential with sb6 boundary should exit 2; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.disposition, 'candidate-failed-closed');
    assert.ok(report.receipt_consistency_checks.findings.includes('credential_status:requires-candidate-only-boundary'));
    assert.strictEqual(report.sb6_claim, 'not-accepted');
  }

  // Case 11: non-accepted or invalid receipt outcomes require failure_summary.
  {
    const p = writeJson('manual-review-no-failure-summary.json', {
      ...validPacket,
      backend_receipt_status: 'manual_review',
      receipt_validation_result: 'invalid',
      failure_summary: '',
    });
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `manual_review invalid without failure_summary should exit 2; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.disposition, 'candidate-incomplete');
    assert.ok(report.receipt_consistency_checks.findings.includes('backend_receipt_status:requires-failure-summary'));
    assert.ok(report.receipt_consistency_checks.findings.includes('receipt_validation_result:requires-failure-summary'));
    assert.strictEqual(report.sb5_claim, 'not-claimed');
  }

  process.stdout.write('sb5-evidence-packet-validate=ok cases=11\n');
} finally {
  rmSync(tempDir, { recursive: true, force: true });
}
