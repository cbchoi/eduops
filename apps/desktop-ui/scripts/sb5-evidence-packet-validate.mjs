// Passive, offline SB-5 live-canary evidence-packet validator.
// Reads one already-redacted JSON packet from argv[2] and emits one JSON report
// line. It never opens sockets, performs DNS/HTTP, looks up credentials, or
// mutates submission state.

import { readFileSync } from 'node:fs';

const VALIDATOR_BOUNDARY = 'no-live-http-network-dns-socket-github-credential-lookup';

const REQUIRED_FIELDS = [
  'evidence_package_id',
  'human_operator_ref',
  'operator_approval_ref',
  'human_run_attestation',
  'backend_environment_label',
  'endpoint_ref_redacted',
  'credential_ref_id',
  'credential_status',
  'run_started_at_utc',
  'run_completed_at_utc',
  'command_transcript_redacted',
  'manifest_schema_version',
  'manifest_sha256',
  'submission_snapshot_sha256',
  'workspace_checkpoint_sha256',
  'student_id_hash',
  'backend_receipt_id_redacted',
  'backend_receipt_status',
  'server_policy_version',
  'backend_audit_event_ids_redacted',
  'client_audit_correlation_id',
  'receipt_validation_result',
  'human_acceptance_boundary',
  'redaction_attestation',
];

const CREDENTIAL_STATUS = new Set(['present', 'scoped', 'expired', 'missing', 'unknown']);
const RECEIPT_STATUS = new Set(['accepted', 'manual_review', 'rejected']);
const RECEIPT_VALIDATION_RESULT = new Set(['valid', 'invalid', 'not-run-by-ralph', 'not-collected']);
const HUMAN_ACCEPTANCE_BOUNDARY = new Set(['candidate-only', 'approved-for-sb6-review']);

const UTC_TIMESTAMP = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/;
const SHA256 = /^(?:sha256:)?[0-9a-f]{64}$/i;
const STUDENT_HASH = /^(?:sha256:[0-9a-f]{64}|fnv1a64:[0-9a-f]{16})$/i;

const PAT_PREFIX = /(?:ghp_|github_pat_|gho_|ghu_|ghs_|ghr_|glpat-)/i;
const URL_CREDENTIAL_FORM = /:\/\/[^\s/]*:[^\s/@]+@/;
const RAW_ENDPOINT = /(?:https?:\/\/|git@|ssh:\/\/)/i;
const AUTH_HEADER = /(?:\bBearer\s+[A-Za-z0-9._~+/=-]{12,}|\bAuthorization:\s*\S+)/i;
const COOKIE = /\bCookie\s*:/i;
const PRIVATE_KEY = /-----BEGIN (?:OPENSSH|RSA|EC|DSA|ED25519)? ?PRIVATE KEY-----/i;
const AWS_KEY = /\bAKIA[0-9A-Z]{16}\b/;
const SLACK_TOKEN = /\bxox[baprs]-[A-Za-z0-9-]+\b/;
const RAW_EMAIL = /[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/;
const RAW_STUDENT_TOKEN = /\b(?:stu(?:dent)?[_-]?\d{3,}|roster[_-]?\d{3,}|student\s+name)\b/i;
const FORBIDDEN_CLAIM = /(?:production\s+rollout|deployment|release|DEMO-?1\s+acceptance|official\s+grading|official\s+submission|pushed\s*(?:-|→|to)\s*confirmed|automatic(?:ally)?\s+.*confirmed|ralph\/hermes\s+ran\s+the\s+live\s+canary)/i;
const NEGATED_HUMAN_ATTESTATION = /(?:not\s+(?:executed|run)\s+by\s+(?:an?\s+)?(?:accountable\s+)?human|no\s+human\s+(?:executed|ran)|ralph\/hermes\s+(?:executed|ran)\s+the\s+live\s+canary)/i;

function emit(report, exitCode) {
  process.stdout.write(JSON.stringify(report));
  process.stdout.write('\n');
  process.exit(exitCode);
}

function check(status, findings = []) {
  return { status, findings };
}

function baseReport(source) {
  return {
    source,
    validator_boundary: VALIDATOR_BOUNDARY,
    required_fields: check('fail', []),
    redaction_scan: check('fail', []),
    digest_shape_checks: check('fail', []),
    timestamp_shape_checks: check('fail', []),
    receipt_consistency_checks: check('not-checkable', []),
    human_run_attestation: 'missing',
    human_acceptance_boundary: 'missing',
    disposition: 'candidate-failed-closed',
    sb5_claim: 'not-claimed',
    sb6_claim: 'not-accepted',
    non_claims: 'no official grading/submission reliance, no deployment/release/DEMO acceptance, no credential/backend/GitHub authority, no automatic pushed-to-confirmed promotion',
  };
}

function isMissing(value) {
  return value === undefined || value === null || value === '';
}

function isPlainObject(value) {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

function normalizeDigest(value) {
  if (typeof value !== 'string') return null;
  return value.startsWith('sha256:') ? value.slice('sha256:'.length).toLowerCase() : value.toLowerCase();
}

function collectStrings(value, path, out) {
  if (typeof value === 'string') {
    out.push([path, value]);
    return;
  }
  if (Array.isArray(value)) {
    value.forEach((v, idx) => collectStrings(v, `${path}[${idx}]`, out));
    return;
  }
  if (value && typeof value === 'object') {
    for (const [key, subValue] of Object.entries(value)) {
      collectStrings(subValue, `${path}.${key}`, out);
    }
  }
}

function scanRedaction(packet) {
  const strings = [];
  collectStrings(packet, 'packet', strings);
  const findings = [];
  for (const [path, value] of strings) {
    if (PAT_PREFIX.test(value)) findings.push(`${path}:pat-prefix`);
    if (URL_CREDENTIAL_FORM.test(value)) findings.push(`${path}:url-credential-form`);
    if (AUTH_HEADER.test(value)) findings.push(`${path}:authorization-header-or-bearer-token`);
    if (COOKIE.test(value)) findings.push(`${path}:cookie-header`);
    if (PRIVATE_KEY.test(value)) findings.push(`${path}:private-key`);
    if (AWS_KEY.test(value)) findings.push(`${path}:aws-key-like-token`);
    if (SLACK_TOKEN.test(value)) findings.push(`${path}:slack-token-like-token`);
    if (RAW_ENDPOINT.test(value)) findings.push(`${path}:raw-endpoint-url`);
    if (RAW_EMAIL.test(value)) findings.push(`${path}:raw-email`);
    if (FORBIDDEN_CLAIM.test(value)) findings.push(`${path}:forbidden-acceptance-or-promotion-claim`);
    if (path !== 'packet.student_id_hash' && RAW_STUDENT_TOKEN.test(value)) {
      findings.push(`${path}:raw-student-identifier`);
    }
  }
  return findings;
}

function validatePacket(packet, source) {
  const report = baseReport(source);

  if (!isPlainObject(packet)) {
    report.required_fields = check('fail', ['packet:not-json-object']);
    report.disposition = 'candidate-failed-closed';
    return { report, exitCode: 2 };
  }

  const missing = REQUIRED_FIELDS.filter((field) => isMissing(packet[field]));
  if (missing.length === 0) {
    report.required_fields = check('pass', []);
  } else {
    report.required_fields = check('fail', missing.map((field) => `missing:${field}`));
  }

  const attestation = String(packet.human_run_attestation || '').toLowerCase();
  if (NEGATED_HUMAN_ATTESTATION.test(attestation)) {
    report.human_run_attestation = 'ambiguous';
  } else if (attestation.includes('human') && attestation.includes('outside ralph/hermes')) {
    report.human_run_attestation = 'present';
  } else if (isMissing(packet.human_run_attestation)) {
    report.human_run_attestation = 'missing';
  } else {
    report.human_run_attestation = 'ambiguous';
  }

  if (HUMAN_ACCEPTANCE_BOUNDARY.has(packet.human_acceptance_boundary)) {
    report.human_acceptance_boundary = packet.human_acceptance_boundary;
  } else if (isMissing(packet.human_acceptance_boundary)) {
    report.human_acceptance_boundary = 'missing';
  } else {
    report.human_acceptance_boundary = 'ambiguous';
  }

  const redactionFindings = scanRedaction(packet);
  report.redaction_scan = check(redactionFindings.length === 0 ? 'pass' : 'fail', redactionFindings);

  const digestFindings = [];
  for (const field of ['manifest_sha256', 'submission_snapshot_sha256', 'workspace_checkpoint_sha256']) {
    if (!SHA256.test(packet[field] || '')) digestFindings.push(`${field}:malformed-sha256`);
  }
  if (!STUDENT_HASH.test(packet.student_id_hash || '')) {
    digestFindings.push('student_id_hash:malformed-redacted-hash');
  }
  if (['accepted', 'manual_review'].includes(packet.backend_receipt_status) && !SHA256.test(packet.accepted_manifest_sha256 || '')) {
    digestFindings.push('accepted_manifest_sha256:missing-or-malformed');
  }
  report.digest_shape_checks = check(digestFindings.length === 0 ? 'pass' : 'fail', digestFindings);

  const timestampFindings = [];
  for (const field of ['run_started_at_utc', 'run_completed_at_utc']) {
    if (!UTC_TIMESTAMP.test(packet[field] || '')) timestampFindings.push(`${field}:not-utc-timestamp`);
  }
  if (packet.backend_receipt_status === 'accepted' && !UTC_TIMESTAMP.test(packet.authoritative_received_at_utc || '')) {
    timestampFindings.push('authoritative_received_at_utc:missing-or-not-utc-timestamp');
  }
  if (UTC_TIMESTAMP.test(packet.run_started_at_utc || '') && UTC_TIMESTAMP.test(packet.run_completed_at_utc || '')) {
    if (Date.parse(packet.run_completed_at_utc) < Date.parse(packet.run_started_at_utc)) {
      timestampFindings.push('run_completed_at_utc:earlier-than-start');
    }
  }
  report.timestamp_shape_checks = check(timestampFindings.length === 0 ? 'pass' : 'fail', timestampFindings);

  const tokenFindings = [];
  if (packet.manifest_schema_version !== '0.1.0') tokenFindings.push('manifest_schema_version:unsupported-token');
  if (!CREDENTIAL_STATUS.has(packet.credential_status)) tokenFindings.push('credential_status:unsupported-token');
  if (!RECEIPT_STATUS.has(packet.backend_receipt_status)) tokenFindings.push('backend_receipt_status:unsupported-token');
  if (!RECEIPT_VALIDATION_RESULT.has(packet.receipt_validation_result)) tokenFindings.push('receipt_validation_result:unsupported-token');
  if (!HUMAN_ACCEPTANCE_BOUNDARY.has(packet.human_acceptance_boundary)) tokenFindings.push('human_acceptance_boundary:unsupported-token');

  const receiptFindings = [...tokenFindings];
  const manifestDigest = normalizeDigest(packet.manifest_sha256);
  const acceptedDigest = normalizeDigest(packet.accepted_manifest_sha256);
  if (packet.backend_receipt_status === 'accepted') {
    if (packet.receipt_validation_result !== 'valid') {
      receiptFindings.push('receipt_validation_result:not-valid-for-accepted-receipt');
    }
    if (manifestDigest && acceptedDigest && manifestDigest !== acceptedDigest) {
      receiptFindings.push('accepted_manifest_sha256:mismatch-with-manifest_sha256');
    }
  }
  if (packet.receipt_validation_result === 'valid' && packet.backend_receipt_status !== 'accepted') {
    receiptFindings.push('receipt_validation_result:valid-without-accepted-receipt');
  }
  if (['expired', 'missing', 'unknown'].includes(packet.credential_status) && isMissing(packet.failure_summary)) {
    receiptFindings.push('credential_status:requires-failure-summary');
  }
  if (['manual_review', 'rejected'].includes(packet.backend_receipt_status) && isMissing(packet.failure_summary)) {
    receiptFindings.push('backend_receipt_status:requires-failure-summary');
  }
  if (['invalid', 'not-run-by-ralph', 'not-collected'].includes(packet.receipt_validation_result) && isMissing(packet.failure_summary)) {
    receiptFindings.push('receipt_validation_result:requires-failure-summary');
  }
  if (['expired', 'missing', 'unknown'].includes(packet.credential_status) && packet.human_acceptance_boundary !== 'candidate-only') {
    receiptFindings.push('credential_status:requires-candidate-only-boundary');
  }
  if (packet.human_acceptance_boundary === 'approved-for-sb6-review' && isMissing(packet.operator_approval_ref)) {
    receiptFindings.push('approved-for-sb6-review:missing-operator-approval-ref');
  }
  report.receipt_consistency_checks = check(receiptFindings.length === 0 ? 'pass' : 'fail', receiptFindings);

  if (report.redaction_scan.status === 'fail') {
    report.disposition = 'candidate-rejected-redaction';
    return { report, exitCode: 2 };
  }
  if (report.human_run_attestation !== 'present') {
    report.disposition = 'not-run-by-human';
    return { report, exitCode: 1 };
  }
  if (
    report.required_fields.status === 'fail' ||
    report.digest_shape_checks.status === 'fail' ||
    report.timestamp_shape_checks.status === 'fail' ||
    report.receipt_consistency_checks.status === 'fail'
  ) {
    report.disposition = packet.backend_receipt_status === 'accepted' ? 'candidate-failed-closed' : 'candidate-incomplete';
    return { report, exitCode: 2 };
  }

  report.disposition = 'candidate-valid-for-human-review';
  report.sb5_claim = 'candidate-only-human-reviewable';
  report.sb6_claim = packet.human_acceptance_boundary === 'approved-for-sb6-review'
    ? 'eligible-for-human-approved-sb6-review-only-if-approved'
    : 'not-accepted';
  return { report, exitCode: 0 };
}

const source = process.argv[2];
if (!source) {
  const report = baseReport('<missing-argv>');
  report.required_fields = check('fail', ['missing:packet-path-argv']);
  report.disposition = 'candidate-incomplete';
  emit(report, 2);
}

let parsed;
try {
  parsed = JSON.parse(readFileSync(source, 'utf8'));
} catch (err) {
  const report = baseReport(source);
  report.required_fields = check('fail', [`parse-error:${err.message}`]);
  report.disposition = 'candidate-failed-closed';
  emit(report, 2);
}

const { report, exitCode } = validatePacket(parsed, source);
emit(report, exitCode);
