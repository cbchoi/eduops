import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  buildNotionStyleDemoScenarioPreview,
  loadNotionStyleDemoScenarioModel,
} from '../scripts/render-notion-style-demo-scenario.mjs';
import { renderNotionStyleDemoSliceScreen } from '../src/notionStyleDemoSliceRender.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const baselineFixturePath = join(
  here,
  'fixtures',
  'notion-style-demo-slice',
  'baseline.json',
);

const baselineFixture = JSON.parse(readFileSync(baselineFixturePath, 'utf8'));
const baselineRender = renderNotionStyleDemoSliceScreen(baselineFixture);

const loadedModel = loadNotionStyleDemoScenarioModel();
assert.deepStrictEqual(
  loadedModel,
  baselineFixture,
  'expected loadNotionStyleDemoScenarioModel() to return the committed baseline fixture model',
);

const previewHtml = buildNotionStyleDemoScenarioPreview(loadedModel);

assert.match(previewHtml, /^<!doctype html>/, 'expected preview to start with <!doctype html>');
assert.match(previewHtml, /<html lang="ko" data-preview="notion-style-demo-scenario">/);
assert.match(previewHtml, /<\/html>\s*$/, 'expected preview to end with </html>');

assert.match(previewHtml, /<title>Notion-Style Desktop Demo Slice — EduOps MVP Preview<\/title>/);
assert.match(previewHtml, /<meta charset="utf-8">/);
assert.match(previewHtml, /<meta name="viewport" content="width=device-width, initial-scale=1">/);

// Notion-like CSS scaffold must be inline (no external resource fetch).
assert.match(previewHtml, /<style data-style="notion-style-demo-scenario">/);
assert.match(previewHtml, /font-family:/);
assert.match(previewHtml, /#notion-style-demo-slice/);

// The preview must wrap the unchanged renderer output verbatim — re-using the
// fixture-local render seam, not a parallel rendering path.
assert.ok(
  previewHtml.includes(baselineRender),
  'expected preview to embed the renderNotionStyleDemoSliceScreen output verbatim',
);

// Spec-derived runtime-boundary / no-live-action / diagnostic invariants.
assert.match(previewHtml, /data-runtime-boundary="fixture-local"/);
assert.match(previewHtml, /data-live-external-action="false"/);
assert.match(previewHtml, /data-section="no-live-action"/);
assert.match(previewHtml, /data-section="block-stream"/);
assert.match(previewHtml, /data-section="diagnostics-panel"/);
assert.match(previewHtml, /runtime_boundary=fixture-local/);
assert.match(previewHtml, /live_external_action=false/);
assert.match(previewHtml, /network_request_enabled=false/);

// MVP preview header band — visible scenario label tying the screen back to
// the controlled MVP plan boundary.
assert.match(previewHtml, /data-section="mvp-preview-header"/);
assert.match(previewHtml, /<p data-line="mvp-preview-source">source_fixture=baseline\.json<\/p>/);
assert.match(previewHtml, /<p data-line="mvp-preview-boundary">preview_runtime_boundary=fixture-local<\/p>/);

// Block-stream coverage of the five M3 baseline payload kinds present in
// baseline.json.
const blockSectionRe = /<section data-block-kind="[^"]+" data-block-id="[^"]+" data-order-key="[^"]+">/g;
const blockSections = previewHtml.match(blockSectionRe);
assert.strictEqual(
  blockSections?.length,
  baselineFixture.blocks.length,
  `expected ${baselineFixture.blocks.length} block wrappers in the preview; got ${blockSections?.length ?? 0}`,
);

// §4 rule 9 / §5 rule 6: no raw URL / PAT / email / PEM / URL-credential / SSH
// bytes in the generated preview HTML.
assert.doesNotMatch(previewHtml, /https?:\/\//);
assert.doesNotMatch(previewHtml, /ghp_/i);
assert.doesNotMatch(previewHtml, /github_pat_/i);
assert.doesNotMatch(previewHtml, /:\/\/[^/\s]*:[^/\s]*@/);
assert.doesNotMatch(previewHtml, /[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/);
assert.doesNotMatch(previewHtml, /-----BEGIN/);

// Determinism — repeated invocation produces byte-identical output.
const previewHtml2 = buildNotionStyleDemoScenarioPreview(loadNotionStyleDemoScenarioModel());
assert.strictEqual(previewHtml, previewHtml2, 'expected byte-deterministic preview output');

console.log('notion-style-demo-scenario-preview=ok');
