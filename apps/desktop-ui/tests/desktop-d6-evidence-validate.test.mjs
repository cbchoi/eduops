import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { writeFileSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';

const repoRoot = dirname(dirname(dirname(dirname(fileURLToPath(import.meta.url)))));
const scriptPath = join(repoRoot, 'apps', 'desktop-ui', 'scripts', 'desktop-d6-evidence-validate.mjs');
const placeholderTemplate = join(repoRoot, 'docs', '03-verification-validation', 'desktop-d6-launch-evidence-template.json');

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
  } catch (err) {
    assert.fail(`helper stdout must be valid JSON; stdout=${JSON.stringify(result.stdout)}; stderr=${result.stderr}`);
  }
}

const acceptedFixture = {
  adapter_modes: 'fake,local',
  app_command_used: 'npm run desktop:dev',
  app_version: '0.1.0',
  arch: 'x86_64',
  audit_event_id: 'audit_desktop_d6_launch_20260520-010000',
  capture_artifact_kind: 'screenshot',
  capture_artifact_path: 'capture/evidence.png',
  capture_artifact_sha256: '0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef',
  desktop_capture_environment: 'linux-x11',
  external_call_made: false,
  git_branch: 'main',
  git_head: 'abcdef1234567890abcdef1234567890abcdef12',
  github_mutation_made: false,
  host_runtime_pkgconfig_status: 'present',
  human_attestation_visible_ui_fields: true,
  ipc_health: 'ok',
  live_external_action: false,
  network_request_enabled: false,
  node_version: 'v22.0.0',
  npm_version: '10.0.0',
  os: 'Ubuntu 24.04',
  os_platform: 'linux',
  platform: 'linux',
  platform_match: true,
  platform_webview_runtime: 'libwebkit2gtk-4.1-0 2.52.3-0ubuntu0.24.04.1',
  platform_webview_runtime_accepted: true,
  remote_origin_url: '<none>',
  required_human_evidence_remaining: [],
  reviewer_owner: 'Reviewer Name',
  rust_toolchain: 'cargo 1.95.0',
  schema_version: '0.1.0',
  status: 'accepted',
  tauri_cli_version: 'tauri-cli 2.0.0',
  tauri_version: '2.10.3',
  tc_ui_shell_001: true,
  tc_ui_shell_002: true,
  tc_ui_shell_003: true,
  xdg_session_type: 'x11',
};

const tempDir = mkdtempSync(join(tmpdir(), 'd6-evidence-validate-'));

function writeJson(name, data) {
  const p = join(tempDir, name);
  writeFileSync(p, typeof data === 'string' ? data : JSON.stringify(data, null, 2));
  return p;
}

try {
  // Case 1: placeholder template → candidate-for-review (exit 1)
  {
    const r = runHelper(placeholderTemplate);
    assert.strictEqual(r.status, 1, `placeholder template should exit 1 (candidate); stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'candidate-for-review', `placeholder validation_status: ${JSON.stringify(report)}`);
    assert.strictEqual(report.input_status, 'candidate-for-review');
    assert.ok(Array.isArray(report.predicate_violations) && report.predicate_violations.length > 0,
      'placeholder must report predicate violations (placeholder values present)');
    assert.ok(Array.isArray(report.redaction_violations), 'redaction_violations must be an array');
  }

  // Case 2: minimal accepted fixture → accepted (exit 0)
  {
    const p = writeJson('accepted.json', acceptedFixture);
    const r = runHelper(p);
    assert.strictEqual(r.status, 0, `accepted fixture should exit 0; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'accepted');
    assert.strictEqual(report.input_status, 'accepted');
    assert.deepStrictEqual(report.predicate_violations, []);
    assert.deepStrictEqual(report.redaction_violations, []);
  }

  // Case 3: missing schema key → schema-error (exit 2)
  {
    const broken = { ...acceptedFixture };
    delete broken.tc_ui_shell_001;
    const p = writeJson('missing-key.json', broken);
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `missing key should exit 2; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'schema-error');
    assert.ok(report.validation_reason.includes('tc_ui_shell_001'),
      `schema-error reason should name the missing key; got: ${report.validation_reason}`);
  }

  // Case 4: mutated live_external_action=true → predicate violation (exit 2)
  {
    const mutated = { ...acceptedFixture, live_external_action: true };
    const p = writeJson('mutated-live.json', mutated);
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `mutated live_external_action should exit 2; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'predicate-violation');
    assert.ok(report.predicate_violations.some((v) => v.includes('live_external_action')),
      `predicate violation should name live_external_action; got: ${JSON.stringify(report.predicate_violations)}`);
  }

  // Case 5: planted PAT prefix in a text-bearing field → redaction violation (exit 2)
  {
    const planted = { ...acceptedFixture, reviewer_owner: 'ghp_secrettokenfakefakefakefakefake' };
    const p = writeJson('planted-pat.json', planted);
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `planted PAT should exit 2; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'redaction-violation');
    assert.ok(report.redaction_violations.some((v) => v.includes('pat-prefix')),
      `redaction violation should name pat-prefix; got: ${JSON.stringify(report.redaction_violations)}`);
  }

  // Case 6: planted URL credential form → redaction violation (exit 2)
  {
    const planted = { ...acceptedFixture, notes: 'see https://user:topsecret@host/path' };
    const p = writeJson('planted-url-cred.json', planted);
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `planted URL credential should exit 2; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'redaction-violation');
    assert.ok(report.redaction_violations.some((v) => v.includes('url-credential-form')),
      `redaction violation should name url-credential-form; got: ${JSON.stringify(report.redaction_violations)}`);
  }

  // Case 7: planted raw https:// URL → redaction violation (exit 2)
  {
    const planted = { ...acceptedFixture, app_version: 'see https://example.com/release/0.1.0' };
    const p = writeJson('planted-raw-url.json', planted);
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `planted raw URL should exit 2; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'redaction-violation');
    assert.ok(report.redaction_violations.some((v) => v.includes('raw-repository-url')),
      `redaction violation should name raw-repository-url; got: ${JSON.stringify(report.redaction_violations)}`);
  }

  // Case 8: malformed JSON → parse-error (exit 2)
  {
    const p = writeJson('malformed.json', '{ this is not valid json');
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `malformed JSON should exit 2; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'parse-error');
  }

  // Case 9: planted 8-digit identifier in strict field (reviewer_owner) →
  // D6 spec v0.2.0 §6.1 rule 6 redaction violation (exit 2).
  {
    const planted = { ...acceptedFixture, reviewer_owner: 'John Doe 12345678' };
    const p = writeJson('planted-long-digit.json', planted);
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `planted 8-digit identifier should exit 2; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'redaction-violation');
    assert.ok(
      report.redaction_violations.some((v) => v.includes('reviewer_owner') && v.includes('long-digit')),
      `redaction violation should name reviewer_owner long-digit; got: ${JSON.stringify(report.redaction_violations)}`,
    );
  }

  // Case 10: 40-hex git_head with embedded 10-digit run is exempt from rule 6
  // per D6 spec v0.2.0 §6.1 → accepted exit 0.
  {
    const exempt = {
      ...acceptedFixture,
      git_head: 'abcdef1234567890abcdef1234567890abcdef12',
    };
    const p = writeJson('exempt-git-head.json', exempt);
    const r = runHelper(p);
    assert.strictEqual(r.status, 0, `40-hex git_head should be exempt; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'accepted');
    assert.deepStrictEqual(report.redaction_violations, []);
  }

  // Case 11: 64-hex capture_artifact_sha256 with embedded 10-digit run is
  // exempt from rule 6 per D6 spec v0.2.0 §6.1 → accepted exit 0.
  {
    const exempt = {
      ...acceptedFixture,
      capture_artifact_sha256: '0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef',
    };
    const p = writeJson('exempt-capture-sha.json', exempt);
    const r = runHelper(p);
    assert.strictEqual(r.status, 0, `64-hex capture_artifact_sha256 should be exempt; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'accepted');
    assert.deepStrictEqual(report.redaction_violations, []);
  }

  // Case 12: accepted fixture with optional student_id_hash="<not-applicable>"
  // per D6 spec v0.3.0 §3.2.1 → accepted exit 0.
  {
    const withOptional = { ...acceptedFixture, student_id_hash: '<not-applicable>' };
    const p = writeJson('rule7-not-applicable.json', withOptional);
    const r = runHelper(p);
    assert.strictEqual(r.status, 0, `student_id_hash=<not-applicable> should be accepted; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'accepted');
    assert.deepStrictEqual(report.redaction_violations, []);
  }

  // Case 13: accepted fixture with optional student_id_hash="fnv1a64:<16-hex>"
  // per D6 spec v0.3.0 §3.2.1 → accepted exit 0.
  {
    const withOptional = { ...acceptedFixture, student_id_hash: 'fnv1a64:0123456789abcdef' };
    const p = writeJson('rule7-fnv1a64.json', withOptional);
    const r = runHelper(p);
    assert.strictEqual(r.status, 0, `student_id_hash fnv1a64 form should be accepted; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'accepted');
    assert.deepStrictEqual(report.redaction_violations, []);
  }

  // Case 14: accepted fixture with optional student_id_hash="sha256:<64-hex>"
  // per D6 spec v0.3.0 §3.2.1 → accepted exit 0.
  {
    const withOptional = {
      ...acceptedFixture,
      student_id_hash: 'sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef',
    };
    const p = writeJson('rule7-sha256.json', withOptional);
    const r = runHelper(p);
    assert.strictEqual(r.status, 0, `student_id_hash sha256 form should be accepted; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'accepted');
    assert.deepStrictEqual(report.redaction_violations, []);
  }

  // Case 15: raw 8-digit student id in student_id_hash → D6 spec v0.3.0 §6.2
  // rule 7 redaction violation (exit 2).
  {
    const planted = { ...acceptedFixture, student_id_hash: '12345678' };
    const p = writeJson('rule7-raw-digits.json', planted);
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `raw-digit student_id_hash should exit 2; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'redaction-violation');
    assert.ok(
      report.redaction_violations.some((v) => v.startsWith('student_id_hash:') && v.includes('rule7')),
      `redaction violation should name student_id_hash rule7; got: ${JSON.stringify(report.redaction_violations)}`,
    );
  }

  // Case 16: plain-text name in student_id_hash → rule 7 redaction violation
  // (exit 2). "John Doe" matches none of the four allowed value forms.
  {
    const planted = { ...acceptedFixture, student_id_hash: 'John Doe' };
    const p = writeJson('rule7-plain-text.json', planted);
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `plain-text student_id_hash should exit 2; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'redaction-violation');
    assert.ok(
      report.redaction_violations.some((v) => v.startsWith('student_id_hash:') && v.includes('rule7')),
      `redaction violation should name student_id_hash rule7; got: ${JSON.stringify(report.redaction_violations)}`,
    );
  }

  // Case 17: unauthorized student_* key (any non-student_id_hash) → rule 7
  // redaction violation (exit 2). v0.3.0 §3.2.1 admits only student_id_hash.
  {
    const planted = { ...acceptedFixture, student_name: 'John Doe' };
    const p = writeJson('rule7-unauthorized-key.json', planted);
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `unauthorized student_* key should exit 2; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'redaction-violation');
    assert.ok(
      report.redaction_violations.some((v) => v.startsWith('student_name:') && v.includes('rule7')),
      `redaction violation should name student_name rule7; got: ${JSON.stringify(report.redaction_violations)}`,
    );
  }

  // Case 18: student_id_hash="<placeholder>" with status="accepted" → §5
  // predicate violation (exit 2). The literal "<placeholder>" is allowed in
  // a placeholder package but rejected by the §5 accepted-status path.
  {
    const planted = { ...acceptedFixture, student_id_hash: '<placeholder>' };
    const p = writeJson('rule7-placeholder-on-accepted.json', planted);
    const r = runHelper(p);
    assert.strictEqual(r.status, 2, `<placeholder> on accepted should exit 2; stdout=${r.stdout}; stderr=${r.stderr}`);
    const report = parseReport(r);
    assert.strictEqual(report.validation_status, 'predicate-violation');
    assert.ok(
      report.predicate_violations.some((v) => v.includes('student_id_hash') && v.includes('<placeholder>')),
      `predicate violation should name student_id_hash <placeholder>; got: ${JSON.stringify(report.predicate_violations)}`,
    );
  }

  console.log('desktop-d6-evidence-validate=ok cases=18');
} finally {
  rmSync(tempDir, { recursive: true, force: true });
}
