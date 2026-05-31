import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = dirname(here);
const distIndexPath = join(root, 'dist', 'index.html');

execFileSync(process.execPath, [join(root, 'scripts', 'build.mjs')], {
  cwd: root,
  encoding: 'utf8',
  stdio: ['ignore', 'pipe', 'pipe'],
});

const html = readFileSync(distIndexPath, 'utf8');

assert.match(html, /^<!doctype html>/, 'built WebView entry must be a complete HTML document');
assert.match(html, /<html lang="ko" data-preview="notion-style-demo-scenario">/);
assert.match(
  html,
  /<main id="notion-style-demo-slice" data-editor-mode="fixture-local-inline-block"/,
  'Tauri WebView entry should load the editable fixture-local Notion-style demo slice, not the legacy static M1A shell',
);
assert.match(html, /data-runtime-boundary="fixture-local"/);
assert.match(html, /source_fixture=baseline\.json/);
assert.match(html, /preview_editor_mode=fixture-local-inline-block/);
assert.match(html, /__eduopsNotionStyleEditableState/);
assert.match(html, /data-editable-block-id="blk_heading_baseline_001"/);
assert.match(html, /data-editable-block-id="blk_paragraph_baseline_001"/);
assert.match(html, /data-editor-json-output/);
assert.match(html, /live_external_action=false/);
assert.doesNotMatch(html, /https?:\/\//);
assert.doesNotMatch(html, /git@/);
assert.doesNotMatch(html, new RegExp('gh' + 'p_', 'i'));
assert.doesNotMatch(html, new RegExp('github' + '_pat_', 'i'));
assert.doesNotMatch(html, /:\/\/[^/\s]*:[^/\s]*@/);
assert.doesNotMatch(html, /[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/);
assert.doesNotMatch(html, /-----BEG[I]N/);

console.log('desktop-webview-notion-style-connection=ok');
