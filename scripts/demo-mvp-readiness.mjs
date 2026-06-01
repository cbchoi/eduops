#!/usr/bin/env node
import { spawnSync } from 'node:child_process';
import process from 'node:process';

const args = new Set(process.argv.slice(2));
const dryRun = args.has('--dry-run');
const runId = dryRun ? 'demo-mvp-readiness-dry-run' : 'demo-mvp-readiness';

function runStep(label, command, commandArgs) {
  const result = spawnSync(command, commandArgs, {
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  if (result.status !== 0) {
    process.stderr.write(`demo_mvp_readiness_step=${label} status=failed\n`);
    if (result.stdout) process.stderr.write(result.stdout);
    if (result.stderr) process.stderr.write(result.stderr);
    process.exit(result.status ?? 1);
  }
  return result.stdout.trim();
}

const previewTestOut = runStep(
  'notion-preview-test',
  'node',
  ['apps/desktop-ui/tests/notion-style-demo-scenario-preview.test.mjs'],
);
const editableTestOut = runStep(
  'notion-editable-preview-test',
  'node',
  ['apps/desktop-ui/tests/notion-style-demo-scenario-editable-preview.test.mjs'],
);
const smokeOut = runStep(
  'desktop-smoke',
  'npm',
  ['run', 'desktop:smoke', '--silent'],
);
const renderOut = runStep(
  'notion-preview-render',
  'node',
  ['apps/desktop-ui/scripts/render-notion-style-demo-scenario.mjs', '--run-id', runId, '--editable'],
);

let smoke;
try {
  smoke = JSON.parse(smokeOut);
} catch (error) {
  process.stderr.write(`demo_mvp_readiness_step=desktop-smoke status=failed reason=invalid-json ${error.message}\n`);
  process.exit(1);
}

const previewPathMatch = renderOut.match(/path=(.+)$/m);
if (!previewPathMatch) {
  process.stderr.write('demo_mvp_readiness_step=notion-preview-render status=failed reason=missing-preview-path\n');
  process.exit(1);
}

const previewTestOk = previewTestOut.includes('notion-style-demo-scenario-preview=ok');
const editableTestOk = editableTestOut.includes('notion-style-demo-scenario-editable-preview=ok');
if (!previewTestOk || !editableTestOk) {
  process.stderr.write('demo_mvp_readiness_step=preview-tests status=failed reason=missing-success-marker\n');
  process.exit(1);
}
if (
  smoke.status !== 'candidate-for-review'
  || smoke.live_external_action !== false
  || smoke.network_request_enabled !== false
) {
  process.stderr.write('demo_mvp_readiness_step=desktop-smoke status=failed reason=unsafe-or-final-claim\n');
  process.exit(1);
}

const lines = [
  'demo_mvp_readiness=ok',
  `mode=${dryRun ? 'dry-run-local' : 'local'}`,
  `notion_preview_test=${previewTestOk ? 'ok' : 'failed'}`,
  `notion_editable_preview_test=${editableTestOk ? 'ok' : 'failed'}`,
  `desktop_smoke_status=${smoke.status}`,
  `git_branch=${smoke.git_branch}`,
  `live_external_action=${String(smoke.live_external_action)}`,
  `network_request_enabled=${String(smoke.network_request_enabled)}`,
  `preview_html_path=${previewPathMatch[1]}`,
  'claim_boundary=fixture-local-candidate-only',
];

process.stdout.write(`${lines.join('\n')}\n`);
