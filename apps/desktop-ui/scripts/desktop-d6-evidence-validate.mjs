// Fixture-local schema-validation helper for D6 user-observed launch evidence
// packages. Reads a `run-summary.json` path from argv, parses it, audits the
// 38-key closed schema from `docs/02-design-planning/
// desktop-d6-launch-evidence-shape-specification.md` §3.2 (plus the optional
// keys admitted in §3.2.1 since v0.3.0), evaluates the §5 acceptance
// predicate, runs §6 redaction rules 1-7 with the §6.1 (v0.2.0) per-field
// whitelist for rule 6 and the §6.2 (v0.3.0) rule 7 policy for the optional
// `student_id_hash` field, and emits one JSON line on stdout. Pure read-only
// — never launches, captures, or installs anything.

import { readFileSync } from 'node:fs';

function emitAndExit(report, exitCode) {
  process.stdout.write(JSON.stringify(report));
  process.stdout.write('\n');
  process.exit(exitCode);
}

const SCHEMA_KEYS = [
  'adapter_modes',
  'app_command_used',
  'app_version',
  'arch',
  'audit_event_id',
  'capture_artifact_kind',
  'capture_artifact_path',
  'capture_artifact_sha256',
  'desktop_capture_environment',
  'external_call_made',
  'git_branch',
  'git_head',
  'github_mutation_made',
  'host_runtime_pkgconfig_status',
  'human_attestation_visible_ui_fields',
  'ipc_health',
  'live_external_action',
  'network_request_enabled',
  'node_version',
  'npm_version',
  'os',
  'os_platform',
  'platform',
  'platform_match',
  'platform_webview_runtime',
  'platform_webview_runtime_accepted',
  'remote_origin_url',
  'required_human_evidence_remaining',
  'reviewer_owner',
  'rust_toolchain',
  'schema_version',
  'status',
  'tauri_cli_version',
  'tauri_version',
  'tc_ui_shell_001',
  'tc_ui_shell_002',
  'tc_ui_shell_003',
  'xdg_session_type',
];

const PAT_PREFIX = /(?:ghp_|github_pat_)/i;
const URL_CREDENTIAL_FORM = /:\/\/[^\s/]*:[^\s/@]+@/;
const RAW_REPOSITORY_URL = /https?:\/\/|git@/;
const SSH_PEM_BLOB = /-----BEGIN (?:OPENSSH|RSA|EC|DSA|EC|ED25519)? ?PRIVATE KEY-----/;
const RAW_EMAIL = /[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/;
const RAW_LONG_DIGIT = /\d{7,}/;

// D6 spec v0.2.0 §6.1 — top-level scalar fields where rule 6 (long-digit
// substring of 7+ contiguous digits) is enforced. Numeric-semantic-exempt
// fields (git_head, capture_artifact_sha256, app_version, node_version,
// npm_version, tauri_version, tauri_cli_version, rust_toolchain,
// platform_webview_runtime, os, schema_version, and the timestamp prefix of
// audit_event_id) are intentionally absent from this list.
const RULE_6_STRICT_FIELDS = new Set([
  'reviewer_owner',
  'app_command_used',
  'desktop_capture_environment',
  'platform',
  'os_platform',
  'arch',
  'host_runtime_pkgconfig_status',
  'ipc_health',
  'capture_artifact_kind',
  'xdg_session_type',
  'status',
  'adapter_modes',
  'git_branch',
]);

const AUDIT_EVENT_ID_TIMESTAMP_PREFIX = /^audit_desktop_d6_launch_\d{8}-\d{6}/;

// D6 spec v0.3.0 §3.2.1 — optional keys admitted by v0.3.0. Only
// `student_id_hash` is authorized today; any other `student_*` key is
// rejected by rule 7 (§6.2). The set is intentionally narrow so that future
// schema extensions go through a controlled `version` bump.
const AUTHORIZED_STUDENT_KEYS = new Set(['student_id_hash']);

// D6 spec v0.3.0 §6.2 — the closed set of allowed value forms for
// `student_id_hash`. `<placeholder>` is permitted by the redaction layer
// but rejected by the §5 accepted-status predicate path (see
// `evaluatePredicate`). Any other value is a rule 7 violation.
const STUDENT_ID_HASH_ALLOWED_FORMS = [
  /^<not-applicable>$/,
  /^<placeholder>$/,
  /^fnv1a64:[0-9a-f]{16}$/i,
  /^sha256:[0-9a-f]{64}$/i,
];

function isPlaceholder(value) {
  return typeof value === 'string' && /<placeholder>/i.test(value);
}

function isPlaceholderShape(value) {
  return typeof value === 'string' && /^<.+>$/.test(value);
}

function looksLikeSha256(value) {
  return typeof value === 'string' && /^[0-9a-f]{64}(?:,[0-9a-f]{64})?$/i.test(value);
}

function scanStringField(fieldName, value, violations, opts) {
  if (typeof value !== 'string') {
    return;
  }
  if (PAT_PREFIX.test(value)) {
    violations.push(`${fieldName}:pat-prefix`);
  }
  if (URL_CREDENTIAL_FORM.test(value)) {
    violations.push(`${fieldName}:url-credential-form`);
  }
  if (RAW_REPOSITORY_URL.test(value)) {
    violations.push(`${fieldName}:raw-repository-url`);
  }
  if (SSH_PEM_BLOB.test(value)) {
    violations.push(`${fieldName}:ssh-pem-blob`);
  }
  if (fieldName === 'reviewer_owner' && RAW_EMAIL.test(value)) {
    violations.push(`${fieldName}:raw-email`);
  }
  if (opts && opts.applyRule6) {
    let target = value;
    if (opts.stripAuditTimestampPrefix) {
      target = value.replace(AUDIT_EVENT_ID_TIMESTAMP_PREFIX, '');
    }
    if (RAW_LONG_DIGIT.test(target)) {
      violations.push(`${fieldName}:long-digit`);
    }
  }
}

function evaluateRule7(parsed) {
  const violations = [];
  for (const key of Object.keys(parsed)) {
    if (!key.startsWith('student_')) {
      continue;
    }
    if (!AUTHORIZED_STUDENT_KEYS.has(key)) {
      violations.push(`${key}:rule7-unauthorized-student-key`);
      continue;
    }
    const value = parsed[key];
    if (typeof value !== 'string') {
      violations.push(`${key}:rule7-non-string-value`);
      continue;
    }
    const matched = STUDENT_ID_HASH_ALLOWED_FORMS.some((re) => re.test(value));
    if (!matched) {
      violations.push(`${key}:rule7-invalid-student-id-hash-form`);
    }
  }
  return violations;
}

function evaluateRedaction(parsed) {
  const violations = [];
  for (const [key, value] of Object.entries(parsed)) {
    if (key.startsWith('student_')) {
      // Rule 7 (§6.2) is the dedicated guard for `student_*` keys; rules 1-6
      // are skipped for these fields because the allowed value forms are
      // already constrained to redacted hashes or the controlled literals
      // `<not-applicable>` / `<placeholder>`, and a 7+ contiguous digit run
      // inside an fnv1a64/sha256 hash is part of the value's legitimate
      // structure (analogous to the §6.1 numeric-semantic-exempt list).
      continue;
    }
    if (Array.isArray(value)) {
      // D6 spec v0.2.0 §6.1: every string element of
      // `required_human_evidence_remaining` is a rule-6 strict field.
      const arrayApplyRule6 = key === 'required_human_evidence_remaining';
      for (let i = 0; i < value.length; i += 1) {
        if (typeof value[i] === 'string') {
          scanStringField(`${key}[${i}]`, value[i], violations, {
            applyRule6: arrayApplyRule6,
          });
        }
      }
    } else if (typeof value === 'string') {
      scanStringField(key, value, violations, {
        applyRule6: RULE_6_STRICT_FIELDS.has(key) || key === 'audit_event_id',
        stripAuditTimestampPrefix: key === 'audit_event_id',
      });
    } else if (value && typeof value === 'object') {
      for (const [subKey, subValue] of Object.entries(value)) {
        if (typeof subValue === 'string') {
          // Nested objects are not part of the §3.2 closed schema; rule 6 is
          // not applied to them so we keep the behavior conservative and only
          // scan rules 1-5.
          scanStringField(`${key}.${subKey}`, subValue, violations, {
            applyRule6: false,
          });
        }
      }
    }
  }
  return violations;
}

function evaluatePredicate(parsed) {
  const violations = [];
  if (parsed.external_call_made !== false) {
    violations.push(`external_call_made must be false; got ${JSON.stringify(parsed.external_call_made)}`);
  }
  if (parsed.github_mutation_made !== false) {
    violations.push(`github_mutation_made must be false; got ${JSON.stringify(parsed.github_mutation_made)}`);
  }
  if (parsed.live_external_action !== false) {
    violations.push(`live_external_action must be false; got ${JSON.stringify(parsed.live_external_action)}`);
  }
  if (parsed.network_request_enabled !== false) {
    violations.push(`network_request_enabled must be false; got ${JSON.stringify(parsed.network_request_enabled)}`);
  }
  if (parsed.remote_origin_url !== '<none>') {
    violations.push(`remote_origin_url must be the literal "<none>"; got ${JSON.stringify(parsed.remote_origin_url)}`);
  }
  if (parsed.tc_ui_shell_001 !== true) {
    violations.push('tc_ui_shell_001 must be true');
  }
  if (parsed.tc_ui_shell_002 !== true) {
    violations.push('tc_ui_shell_002 must be true');
  }
  if (parsed.tc_ui_shell_003 !== true) {
    violations.push('tc_ui_shell_003 must be true');
  }
  if (parsed.human_attestation_visible_ui_fields !== true) {
    violations.push('human_attestation_visible_ui_fields must be true');
  }
  if (parsed.platform_match !== true) {
    violations.push('platform_match must be true');
  }
  if (parsed.platform_webview_runtime_accepted !== true) {
    violations.push('platform_webview_runtime_accepted must be true');
  }
  if (parsed.ipc_health !== 'ok') {
    violations.push(`ipc_health must be "ok"; got ${JSON.stringify(parsed.ipc_health)}`);
  }
  if (!Array.isArray(parsed.required_human_evidence_remaining) || parsed.required_human_evidence_remaining.length !== 0) {
    violations.push('required_human_evidence_remaining must be []');
  }
  if (!looksLikeSha256(parsed.capture_artifact_sha256)) {
    violations.push('capture_artifact_sha256 must be a 64-hex SHA-256 (or two comma-separated for screenshot-and-recording)');
  }
  if (typeof parsed.capture_artifact_path !== 'string' || parsed.capture_artifact_path === '' || isPlaceholderShape(parsed.capture_artifact_path)) {
    violations.push('capture_artifact_path must be present and non-placeholder');
  }
  if (typeof parsed.reviewer_owner !== 'string' || parsed.reviewer_owner === '' || parsed.reviewer_owner === '<pending>' || isPlaceholderShape(parsed.reviewer_owner)) {
    violations.push('reviewer_owner must be a non-placeholder display name (not <pending>)');
  }
  if (typeof parsed.platform_webview_runtime !== 'string' || isPlaceholderShape(parsed.platform_webview_runtime)) {
    violations.push('platform_webview_runtime must be a non-placeholder runtime identifier');
  }
  if (parsed.student_id_hash === '<placeholder>') {
    violations.push('student_id_hash must not be <placeholder> when status is accepted (per D6 spec v0.3.0 §6.2; placeholder packages cannot be accepted)');
  }
  return violations;
}

function main() {
  const argv = process.argv.slice(2);
  if (argv.length !== 1) {
    emitAndExit({
      validation_status: 'usage-error',
      validation_reason: 'expected exactly one positional argument: <path-to-run-summary.json>',
      input_status: null,
      predicate_violations: [],
      redaction_violations: [],
    }, 2);
  }

  const jsonPath = argv[0];
  let raw;
  try {
    raw = readFileSync(jsonPath, 'utf8');
  } catch (err) {
    emitAndExit({
      validation_status: 'read-error',
      validation_reason: `cannot read ${jsonPath}: ${err.message}`,
      input_status: null,
      predicate_violations: [],
      redaction_violations: [],
    }, 2);
  }

  let parsed;
  try {
    parsed = JSON.parse(raw);
  } catch (err) {
    emitAndExit({
      validation_status: 'parse-error',
      validation_reason: `cannot parse JSON: ${err.message}`,
      input_status: null,
      predicate_violations: [],
      redaction_violations: [],
    }, 2);
  }

  if (parsed === null || typeof parsed !== 'object' || Array.isArray(parsed)) {
    emitAndExit({
      validation_status: 'parse-error',
      validation_reason: 'JSON root must be an object',
      input_status: null,
      predicate_violations: [],
      redaction_violations: [],
    }, 2);
  }

  const missingKeys = SCHEMA_KEYS.filter((k) => !(k in parsed));
  if (missingKeys.length > 0) {
    emitAndExit({
      validation_status: 'schema-error',
      validation_reason: `missing schema keys: ${missingKeys.join(', ')}`,
      input_status: parsed.status ?? null,
      predicate_violations: [],
      redaction_violations: [],
    }, 2);
  }

  const redactionViolations = [
    ...evaluateRedaction(parsed),
    ...evaluateRule7(parsed),
  ];
  if (redactionViolations.length > 0) {
    emitAndExit({
      validation_status: 'redaction-violation',
      validation_reason: `D6 spec §6 redaction rules 1-7 violated: ${redactionViolations.join(', ')}`,
      input_status: parsed.status ?? null,
      predicate_violations: [],
      redaction_violations: redactionViolations,
    }, 2);
  }

  const predicateViolations = evaluatePredicate(parsed);
  const inputStatus = parsed.status ?? null;

  if (predicateViolations.length === 0 && inputStatus === 'accepted') {
    emitAndExit({
      validation_status: 'accepted',
      validation_reason: 'predicate satisfied; redaction rules 1-7 clear',
      input_status: inputStatus,
      predicate_violations: [],
      redaction_violations: [],
    }, 0);
  }

  if (inputStatus === 'candidate-for-review' || predicateViolations.length > 0) {
    if (inputStatus !== 'accepted') {
      emitAndExit({
        validation_status: 'candidate-for-review',
        validation_reason: 'input declares candidate-for-review; predicate not yet expected to hold',
        input_status: inputStatus,
        predicate_violations: predicateViolations,
        redaction_violations: [],
      }, 1);
    }

    // status=accepted but predicate violated → predicate-violation (exit 2)
    emitAndExit({
      validation_status: 'predicate-violation',
      validation_reason: `input declares accepted but D6 spec §5 predicate is violated: ${predicateViolations.join('; ')}`,
      input_status: inputStatus,
      predicate_violations: predicateViolations,
      redaction_violations: [],
    }, 2);
  }

  emitAndExit({
    validation_status: 'predicate-violation',
    validation_reason: `unknown input status: ${JSON.stringify(inputStatus)}`,
    input_status: inputStatus,
    predicate_violations: predicateViolations,
    redaction_violations: [],
  }, 2);
}

main();
