import { spawnSync } from 'node:child_process';

function rejectAndExit(message) {
  process.stderr.write(`desktop-smoke-template: ${message}\n`);
  process.stderr.write('usage: node desktop-smoke-template.mjs --dry-run\n');
  process.exit(1);
}

const argv = process.argv.slice(2);
if (argv.length !== 1 || argv[0] !== '--dry-run') {
  rejectAndExit('requires exactly --dry-run; no real launch or screenshot capture is authorized by this template');
}

function readGit(args) {
  const result = spawnSync('git', args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
  if (result.status !== 0) {
    rejectAndExit(`git ${args.join(' ')} failed: ${result.stderr.trim()}`);
  }
  return result.stdout.trim();
}

const gitHead = readGit(['rev-parse', 'HEAD']);
const gitBranch = readGit(['rev-parse', '--abbrev-ref', 'HEAD']);

const summary = {
  status: 'candidate-for-review',
  app_command_used: '<dry-run-inert>',
  git_head: gitHead,
  git_branch: gitBranch,
  os_platform: process.platform,
  node_version: process.version,
  arch: process.arch,
  live_external_action: false,
  network_request_enabled: false,
  screenshot_path_placeholder: '<not_captured>',
  reviewer_attestation_field: '<pending>',
};

process.stdout.write(JSON.stringify(summary, null, 2));
process.stdout.write('\n');
