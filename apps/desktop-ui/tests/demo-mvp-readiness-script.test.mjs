import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { join } from 'node:path';

const repoRoot = new URL('../../..', import.meta.url).pathname;
const pkg = JSON.parse(readFileSync(join(repoRoot, 'package.json'), 'utf8'));

assert.equal(
  pkg.scripts['demo:mvp'],
  'node scripts/demo-mvp-readiness.mjs',
  'root package.json must expose one presenter-facing demo:mvp readiness command',
);

const result = spawnSync('node', ['scripts/demo-mvp-readiness.mjs', '--dry-run'], {
  cwd: repoRoot,
  encoding: 'utf8',
  stdio: ['ignore', 'pipe', 'pipe'],
});

assert.equal(result.status, 0, result.stderr || result.stdout);
assert.match(result.stdout, /demo_mvp_readiness=ok/);
assert.match(result.stdout, /preview_html_path=/);
assert.match(result.stdout, /desktop_smoke_status=candidate-for-review/);
assert.match(result.stdout, /live_external_action=false/);
assert.match(result.stdout, /network_request_enabled=false/);
assert.doesNotMatch(result.stdout, /https?:\/\//);
assert.doesNotMatch(result.stdout, /ghp_|github_pat_|-----BEGIN/i);

console.log('demo-mvp-readiness-script=ok');
