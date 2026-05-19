import { strict as assert } from 'node:assert';
import { spawnSync } from 'node:child_process';
import { readFileSync, existsSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(here, '..', '..', '..');
const rootPackageJsonPath = path.join(repoRoot, 'package.json');

function readPackageJson() {
  const raw = readFileSync(rootPackageJsonPath, 'utf8');
  return JSON.parse(raw);
}

function preflightPath(name) {
  return path.join(repoRoot, 'scripts', name);
}

function runPreflight(file) {
  return spawnSync(process.execPath, [file], {
    cwd: repoRoot,
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'pipe'],
    env: { ...process.env, PATH: '/usr/bin:/bin' },
  });
}

const pkg = readPackageJson();
const scripts = pkg.scripts ?? {};

assert.ok(
  Object.prototype.hasOwnProperty.call(scripts, 'desktop:prepare'),
  'root package.json must declare a desktop:prepare script',
);
assert.match(
  scripts['desktop:prepare'],
  /m0:ui-build/,
  'desktop:prepare must delegate to the existing m0:ui-build script (no new build authority)',
);

assert.ok(
  Object.prototype.hasOwnProperty.call(scripts, 'desktop:smoke'),
  'root package.json must declare a desktop:smoke script',
);
assert.match(
  scripts['desktop:smoke'],
  /desktop-smoke-template\.mjs/,
  'desktop:smoke must delegate to the existing apps/desktop-ui/scripts/desktop-smoke-template.mjs --dry-run template',
);
assert.match(
  scripts['desktop:smoke'],
  /--dry-run/,
  'desktop:smoke must pass --dry-run to the smoke template (the template fails closed without it)',
);

assert.ok(
  Object.prototype.hasOwnProperty.call(scripts, 'desktop:dev'),
  'root package.json must declare a desktop:dev script',
);
assert.match(
  scripts['desktop:dev'],
  /desktop-dev-preflight\.mjs/,
  'desktop:dev must delegate to scripts/desktop-dev-preflight.mjs (fail-closed wrapper)',
);

assert.ok(
  Object.prototype.hasOwnProperty.call(scripts, 'desktop:build'),
  'root package.json must declare a desktop:build script',
);
assert.match(
  scripts['desktop:build'],
  /desktop-build-preflight\.mjs/,
  'desktop:build must delegate to scripts/desktop-build-preflight.mjs (fail-closed wrapper)',
);

const devPreflight = preflightPath('desktop-dev-preflight.mjs');
const buildPreflight = preflightPath('desktop-build-preflight.mjs');

assert.ok(
  existsSync(devPreflight),
  'scripts/desktop-dev-preflight.mjs must exist',
);
assert.ok(
  existsSync(buildPreflight),
  'scripts/desktop-build-preflight.mjs must exist',
);

for (const file of [devPreflight, buildPreflight]) {
  const src = readFileSync(file, 'utf8');
  assert.match(
    src,
    /cargo-tauri|cargo tauri/,
    `${path.basename(file)} must reference the cargo-tauri / cargo tauri CLI detection`,
  );
  assert.match(
    src,
    /DEC-OS-001/,
    `${path.basename(file)} must reference DEC-OS-001 so the fail-closed error points to the host runtime prerequisite record`,
  );
  assert.match(
    src,
    /process\.exit\(1\)|exit code 1|exitCode = 1/,
    `${path.basename(file)} must exit non-zero when the Tauri CLI / host runtime is absent`,
  );
  assert.doesNotMatch(
    src,
    /spawnSync\(\s*['"`]cargo['"`]\s*,\s*\[['"`]tauri['"`]\s*,\s*['"`]dev['"`]/,
    `${path.basename(file)} must not unconditionally spawn cargo tauri dev — actual launch belongs to a user-executed gate`,
  );
  assert.doesNotMatch(
    src,
    /spawnSync\(\s*['"`]cargo['"`]\s*,\s*\[['"`]tauri['"`]\s*,\s*['"`]build['"`]/,
    `${path.basename(file)} must not unconditionally spawn cargo tauri build — actual installer publication belongs to a user-executed gate`,
  );
}

const devResult = runPreflight(devPreflight);
assert.notEqual(
  devResult.status,
  0,
  'scripts/desktop-dev-preflight.mjs must fail closed when the host does not have the Tauri CLI on PATH',
);
const devCombined = `${devResult.stdout ?? ''}${devResult.stderr ?? ''}`;
assert.match(
  devCombined,
  /Tauri CLI/,
  'dev preflight must mention the Tauri CLI prerequisite',
);
assert.match(
  devCombined,
  /DEC-OS-001/,
  'dev preflight must point operators to DEC-OS-001',
);

const buildResult = runPreflight(buildPreflight);
assert.notEqual(
  buildResult.status,
  0,
  'scripts/desktop-build-preflight.mjs must fail closed when the host does not have the Tauri CLI on PATH',
);
const buildCombined = `${buildResult.stdout ?? ''}${buildResult.stderr ?? ''}`;
assert.match(
  buildCombined,
  /Tauri CLI/,
  'build preflight must mention the Tauri CLI prerequisite',
);
assert.match(
  buildCombined,
  /DEC-OS-001/,
  'build preflight must point operators to DEC-OS-001',
);

process.stdout.write('desktop-launch-scripts=ok\n');
