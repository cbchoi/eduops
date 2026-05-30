import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  buildNotionStyleDemoScenarioPreview,
  loadNotionStyleDemoScenarioModel,
} from '../scripts/render-notion-style-demo-scenario.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const baselineFixturePath = join(
  here,
  'fixtures',
  'notion-style-demo-slice',
  'baseline.json',
);
const baselineFixture = JSON.parse(readFileSync(baselineFixturePath, 'utf8'));

const previewHtml = buildNotionStyleDemoScenarioPreview(
  loadNotionStyleDemoScenarioModel('baseline'),
  { sourceFixture: 'baseline', editorMode: 'fixture-local-inline-block' },
);

assert.match(previewHtml, /data-editor-mode="fixture-local-inline-block"/);
assert.match(previewHtml, /data-section="fixture-local-editor-status"/);
assert.match(previewHtml, /editor_dirty=false/);
assert.match(previewHtml, /contenteditable="true"/);
assert.match(previewHtml, /role="textbox"/);
assert.match(previewHtml, /data-editable-block-id="blk_heading_baseline_001"/);
assert.match(previewHtml, /data-edit-field="payload.text"/);
assert.match(previewHtml, /data-editor-action="insert-paragraph-after"/);
assert.match(previewHtml, /data-editor-action="delete-block"/);
assert.match(previewHtml, /<script data-script="fixture-local-inline-block-editor">/);
assert.match(previewHtml, /window\.__eduopsNotionStyleEditableState/);
assert.match(previewHtml, /<textarea[^>]+data-editor-json-output/);
assert.match(previewHtml, /fixture_local_edit_preview/);

const editableBlockIds = [...previewHtml.matchAll(/data-editable-block-id="([^"]+)"/g)].map((m) => m[1]);
for (const block of baselineFixture.blocks) {
  if (['heading', 'paragraph'].includes(block.kind)) {
    assert.ok(
      editableBlockIds.includes(block.blockId),
      `expected ${block.kind} block ${block.blockId} to expose an inline editable text field`,
    );
  }
}

assert.doesNotMatch(previewHtml, /https?:\/\//);
assert.doesNotMatch(previewHtml, /ghp_/i);
assert.doesNotMatch(previewHtml, /github_pat_/i);
assert.doesNotMatch(previewHtml, /:\/\/[^/\s]*:[^/\s]*@/);
assert.doesNotMatch(previewHtml, /[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/);
assert.doesNotMatch(previewHtml, /-----BEGIN/);

const previewHtml2 = buildNotionStyleDemoScenarioPreview(
  loadNotionStyleDemoScenarioModel('baseline'),
  { sourceFixture: 'baseline', editorMode: 'fixture-local-inline-block' },
);
assert.strictEqual(previewHtml, previewHtml2, 'expected editable preview output to remain byte-deterministic');

const regexMetacharacterModel = structuredClone(baselineFixture);
regexMetacharacterModel.blocks[0] = {
  ...regexMetacharacterModel.blocks[0],
  blockId: 'blk[demo].*+?<&"',
  orderKey: 'ord(section).*+?<&"',
};
const regexMetacharacterPreview = buildNotionStyleDemoScenarioPreview(
  regexMetacharacterModel,
  { sourceFixture: 'baseline', editorMode: 'fixture-local-inline-block' },
);
assert.match(regexMetacharacterPreview, /data-editor-mode="fixture-local-inline-block"/);
assert.match(regexMetacharacterPreview, /data-editable-block-id="blk\[demo\]\.\*\+\?&lt;&amp;&quot;"/);
assert.match(regexMetacharacterPreview, /data-editor-target-block-id="blk\[demo\]\.\*\+\?&lt;&amp;&quot;"/);
assert.match(regexMetacharacterPreview, /contenteditable="true"/);
assert.doesNotMatch(regexMetacharacterPreview, new RegExp('data-editable-block-id="blk\\\\[demo\\\\]\\\\.\\\\*\\\\+\\\\?<'));

console.log('notion-style-demo-scenario-editable-preview=ok');
