import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  NOTION_STYLE_DEMO_SCENARIO_FIXTURE_NAMES,
  buildNotionStyleDemoScenarioPreview,
  loadNotionStyleDemoScenarioModel,
} from '../scripts/render-notion-style-demo-scenario.mjs';
import { renderNotionStyleDemoSliceScreen } from '../src/notionStyleDemoSliceRender.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const fixturesDir = join(here, 'fixtures', 'notion-style-demo-slice');

const EXPECTED_NAMES = [
  'baseline',
  'extended-kinds',
  'minimal-r2',
  'mermaid-only',
  'r3-inert-media-metadata',
  'image-only-r3',
  'asset-media-kind-r3',
  'experiment-status-r3',
];

assert.deepStrictEqual(
  [...NOTION_STYLE_DEMO_SCENARIO_FIXTURE_NAMES].sort(),
  [...EXPECTED_NAMES].sort(),
  'expected exported fixture-name set to cover every committed Notion-style demo slice fixture',
);

// Default invocation continues to return the baseline fixture for back-compat.
const defaultModel = loadNotionStyleDemoScenarioModel();
const baselineFromDisk = JSON.parse(readFileSync(join(fixturesDir, 'baseline.json'), 'utf8'));
assert.deepStrictEqual(defaultModel, baselineFromDisk, 'default load must return baseline.json');

// Each named fixture loads, renders, embeds the renderer output verbatim, and
// surfaces its name in the MVP-preview header strip.
for (const name of EXPECTED_NAMES) {
  const fromDisk = JSON.parse(readFileSync(join(fixturesDir, `${name}.json`), 'utf8'));
  const loaded = loadNotionStyleDemoScenarioModel(name);
  assert.deepStrictEqual(loaded, fromDisk, `${name}: loaded model must equal the committed JSON`);

  const inner = renderNotionStyleDemoSliceScreen(loaded);
  const preview = buildNotionStyleDemoScenarioPreview(loaded, { sourceFixture: name });

  assert.match(preview, /^<!doctype html>/);
  assert.match(preview, /<html lang="ko" data-preview="notion-style-demo-scenario">/);
  assert.match(preview, /<\/html>\s*$/);
  assert.ok(
    preview.includes(inner),
    `${name}: preview must embed the renderNotionStyleDemoSliceScreen output verbatim`,
  );
  const headerLine = `<p data-line="mvp-preview-source">source_fixture=${name}.json</p>`;
  assert.ok(
    preview.includes(headerLine),
    `${name}: preview must surface the selected fixture name in the MVP-preview header (looked for ${headerLine})`,
  );

  // No-live invariants survive across every named fixture.
  assert.match(preview, /data-runtime-boundary="fixture-local"/);
  assert.match(preview, /data-live-external-action="false"/);
  assert.match(preview, /runtime_boundary=fixture-local/);
  assert.match(preview, /live_external_action=false/);

  // §4 rule 9 / §5 rule 6: no raw URL / PAT / email / PEM / URL-credential / SSH bytes.
  assert.doesNotMatch(preview, /https?:\/\//);
  assert.doesNotMatch(preview, /ghp_/i);
  assert.doesNotMatch(preview, /github_pat_/i);
  assert.doesNotMatch(preview, /:\/\/[^/\s]*:[^/\s]*@/);
  assert.doesNotMatch(preview, /[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/);
  assert.doesNotMatch(preview, /-----BEGIN/);

  // Determinism per fixture.
  const preview2 = buildNotionStyleDemoScenarioPreview(loaded, { sourceFixture: name });
  assert.strictEqual(preview, preview2, `${name}: preview must be byte-deterministic`);
}

// Unknown fixture name fails closed.
assert.throws(
  () => loadNotionStyleDemoScenarioModel('does-not-exist'),
  /NOTION_DEMO_SCENARIO_UNKNOWN_FIXTURE/,
  'expected unknown fixture name to throw NOTION_DEMO_SCENARIO_UNKNOWN_FIXTURE',
);

// Default sourceFixture label remains 'baseline' for back-compat when caller
// omits it (and the loaded model is the baseline fixture).
const previewWithoutLabel = buildNotionStyleDemoScenarioPreview(defaultModel);
assert.ok(
  previewWithoutLabel.includes('<p data-line="mvp-preview-source">source_fixture=baseline.json</p>'),
  'default preview header must label the baseline fixture',
);

console.log(`notion-style-demo-scenario-fixture-selection=ok fixtures=${EXPECTED_NAMES.length}`);
