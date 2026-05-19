import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const repoRoot = dirname(dirname(dirname(dirname(fileURLToPath(import.meta.url)))));
const scriptPath = join(repoRoot, 'apps', 'desktop-ui', 'scripts', 'desktop-smoke-template.mjs');

function runScript(args) {
  return spawnSync(process.execPath, [scriptPath, ...args], {
    cwd: repoRoot,
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'pipe'],
  });
}

// --dry-run mode: emits deterministic JSON with required fields
const dryRun = runScript(['--dry-run']);
assert.strictEqual(dryRun.status, 0, `--dry-run exit status; stderr=${dryRun.stderr}`);
assert.strictEqual(dryRun.stderr, '', '--dry-run must not emit stderr');

let parsed;
try {
  parsed = JSON.parse(dryRun.stdout);
} catch (err) {
  assert.fail(`--dry-run stdout must be valid JSON: ${err.message}; stdout=${dryRun.stdout}`);
}

const requiredKeys = [
  'status',
  'app_command_used',
  'git_head',
  'git_branch',
  'os_platform',
  'node_version',
  'arch',
  'live_external_action',
  'network_request_enabled',
  'screenshot_path_placeholder',
  'reviewer_attestation_field',
];
for (const key of requiredKeys) {
  assert.ok(key in parsed, `--dry-run JSON missing required key: ${key}`);
}

assert.strictEqual(parsed.status, 'candidate-for-review');
assert.strictEqual(parsed.app_command_used, '<dry-run-inert>');
assert.strictEqual(parsed.live_external_action, false);
assert.strictEqual(parsed.network_request_enabled, false);
assert.strictEqual(parsed.screenshot_path_placeholder, '<not_captured>');
assert.strictEqual(parsed.reviewer_attestation_field, '<pending>');
assert.strictEqual(parsed.os_platform, process.platform);
assert.strictEqual(parsed.node_version, process.version);
assert.strictEqual(parsed.arch, process.arch);

// git_head should be a hex string of length >= 7
assert.match(parsed.git_head, /^[0-9a-f]{7,}$/, `git_head must be hex; got ${parsed.git_head}`);
// git_branch should be non-empty
assert.ok(typeof parsed.git_branch === 'string' && parsed.git_branch.length > 0, 'git_branch must be a non-empty string');

// Defensive: no raw URL / PAT / credential / email substring in stdout
assert.doesNotMatch(dryRun.stdout, /https?:\/\//);
assert.doesNotMatch(dryRun.stdout, /git@/);
assert.doesNotMatch(dryRun.stdout, /ghp_/i);
assert.doesNotMatch(dryRun.stdout, /github_pat_/i);
assert.doesNotMatch(dryRun.stdout, /:\/\/[^/\s]*:[^/\s]*@/);
assert.doesNotMatch(dryRun.stdout, /[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/);

// Determinism: two --dry-run invocations on the same Git HEAD produce byte-identical stdout
const dryRun2 = runScript(['--dry-run']);
assert.strictEqual(dryRun2.status, 0);
assert.strictEqual(dryRun.stdout, dryRun2.stdout, 'two --dry-run invocations must be byte-identical');

// Reject any non-`--dry-run` invocation (no args)
const noArgs = runScript([]);
assert.notStrictEqual(noArgs.status, 0, 'no-args invocation must fail');
assert.match(noArgs.stderr, /dry-run/, 'rejection stderr must mention --dry-run');

// Reject unknown flag
const unknown = runScript(['--capture']);
assert.notStrictEqual(unknown.status, 0, 'unknown flag must fail');
assert.match(unknown.stderr, /dry-run/, 'rejection stderr must mention --dry-run for unknown args');

console.log('desktop-smoke-template=ok');
