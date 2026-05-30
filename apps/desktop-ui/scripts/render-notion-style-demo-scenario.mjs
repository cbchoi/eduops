import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { renderNotionStyleDemoSliceScreen } from '../src/notionStyleDemoSliceRender.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const desktopUiRoot = dirname(here);
const repoRoot = dirname(dirname(desktopUiRoot));

const FIXTURES_DIR = join(
  desktopUiRoot,
  'tests',
  'fixtures',
  'notion-style-demo-slice',
);

export const NOTION_STYLE_DEMO_SCENARIO_FIXTURE_NAMES = Object.freeze([
  'baseline',
  'extended-kinds',
  'minimal-r2',
  'mermaid-only',
  'r3-inert-media-metadata',
  'image-only-r3',
  'asset-media-kind-r3',
  'experiment-status-r3',
]);

const FIXTURE_NAME_SET = new Set(NOTION_STYLE_DEMO_SCENARIO_FIXTURE_NAMES);
const DEFAULT_FIXTURE_NAME = 'baseline';

const PAGE_TITLE = 'Notion-Style Desktop Demo Slice — EduOps MVP Preview';

const NOTION_LIKE_STYLE = [
  ':root { color-scheme: light; }',
  'html, body { margin: 0; padding: 0; }',
  'body {',
  '  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", "Apple SD Gothic Neo", "Noto Sans KR", sans-serif;',
  '  background: #f7f6f3;',
  '  color: #37352f;',
  '  line-height: 1.5;',
  '}',
  '#notion-style-demo-slice {',
  '  max-width: 900px;',
  '  margin: 32px auto;',
  '  padding: 48px 56px;',
  '  background: #ffffff;',
  '  border: 1px solid #ebebea;',
  '  border-radius: 6px;',
  '  box-shadow: 0 1px 3px rgba(15, 15, 15, 0.06);',
  '}',
  '#notion-style-demo-slice h1 { font-size: 36px; margin: 0 0 8px; font-weight: 700; }',
  '#notion-style-demo-slice h2 { font-size: 28px; margin: 24px 0 8px; }',
  '#notion-style-demo-slice h3 { font-size: 22px; margin: 20px 0 8px; }',
  '#notion-style-demo-slice section[data-section="header"] p { color: #787774; font-size: 13px; margin: 2px 0; }',
  '#notion-style-demo-slice section[data-section="no-live-action"] {',
  '  margin: 16px 0 24px;',
  '  padding: 12px 16px;',
  '  background: #fff7d6;',
  '  border-left: 4px solid #d9a800;',
  '  border-radius: 4px;',
  '  color: #5a4400;',
  '}',
  '#notion-style-demo-slice section[data-section="block-stream"] section { margin: 12px 0; }',
  '#notion-style-demo-slice [data-block-kind="paragraph"] p { margin: 8px 0; }',
  '#notion-style-demo-slice [data-block-kind="checklist"] ul { list-style: none; padding-left: 0; margin: 8px 0; }',
  '#notion-style-demo-slice [data-block-kind="checklist"] li { padding: 2px 0; }',
  '#notion-style-demo-slice [data-block-kind="code"] pre {',
  '  background: #f7f6f3; border: 1px solid #ebebea; border-radius: 4px;',
  '  padding: 12px 16px; overflow-x: auto;',
  '  font-family: "SFMono-Regular", Consolas, "Liberation Mono", Menlo, monospace;',
  '  font-size: 13px;',
  '}',
  '#notion-style-demo-slice [data-block-kind="table"] table { border-collapse: collapse; width: 100%; }',
  '#notion-style-demo-slice [data-block-kind="table"] th,',
  '#notion-style-demo-slice [data-block-kind="table"] td {',
  '  border: 1px solid #ebebea; padding: 6px 10px; text-align: left;',
  '}',
  '#notion-style-demo-slice [data-block-kind="table"] th { background: #f7f6f3; font-weight: 600; }',
  '#notion-style-demo-slice section[data-section="diagnostics-panel"] {',
  '  margin-top: 28px; padding: 12px 16px;',
  '  background: #f7f6f3; border: 1px dashed #ebebea; border-radius: 4px;',
  '  font-size: 12px; color: #5b5a57;',
  '}',
  '#notion-style-demo-slice section[data-section="diagnostics-panel"] dl { margin: 0; display: grid; grid-template-columns: max-content 1fr; gap: 4px 12px; }',
  '#notion-style-demo-slice section[data-section="diagnostics-panel"] dt { font-weight: 600; }',
  '#notion-style-demo-slice section[data-section="diagnostics-panel"] dd { margin: 0; }',
  'header[data-section="mvp-preview-header"] {',
  '  max-width: 900px; margin: 24px auto 0; padding: 12px 56px 0;',
  '  font-size: 12px; color: #6b6962;',
  '}',
  'header[data-section="mvp-preview-header"] p { margin: 2px 0; }',
  '#notion-style-demo-slice[data-editor-mode="fixture-local-inline-block"] [contenteditable="true"] {',
  '  outline: 1px solid transparent; border-radius: 4px; padding: 2px 4px;',
  '}',
  '#notion-style-demo-slice[data-editor-mode="fixture-local-inline-block"] [contenteditable="true"]:focus {',
  '  outline-color: #2f80ed; background: #f7fbff;',
  '}',
  '#notion-style-demo-slice [data-editor-toolbar] { display: flex; gap: 6px; margin: 2px 0 6px; opacity: 0.72; }',
  '#notion-style-demo-slice [data-editor-toolbar] button { border: 1px solid #d9d8d4; background: #ffffff; border-radius: 4px; font-size: 11px; padding: 2px 6px; }',
  '#notion-style-demo-slice section[data-section="fixture-local-editor-status"] {',
  '  margin-top: 20px; padding: 12px 16px; border: 1px solid #d9e8ff; background: #f7fbff; border-radius: 4px;',
  '  font-size: 12px; color: #284b70;',
  '}',
  '#notion-style-demo-slice textarea[data-editor-json-output] { width: 100%; min-height: 96px; font-family: "SFMono-Regular", Consolas, monospace; font-size: 11px; }',
].join('\n  ');

function htmlEscape(value) {
  return String(value)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

function escapeRegExp(value) {
  return String(value).replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

function isFixtureLocalInlineBlockEditor(options) {
  return options?.editorMode === 'fixture-local-inline-block';
}

function renderFixtureLocalEditorToolbar(blockId) {
  const escapedBlockId = htmlEscape(blockId);
  return [
    `<div data-editor-toolbar data-editor-block-id="${escapedBlockId}" aria-label="Fixture-local block controls">`,
    `  <button type="button" data-editor-action="insert-paragraph-after" data-editor-target-block-id="${escapedBlockId}">+ paragraph</button>`,
    `  <button type="button" data-editor-action="delete-block" data-editor-target-block-id="${escapedBlockId}">delete</button>`,
    '</div>',
  ].join('\n');
}

function addEditableAttributes(markup, blockId, field) {
  const attrs = ` contenteditable="true" role="textbox" spellcheck="true" data-editable-block-id="${htmlEscape(blockId)}" data-edit-field="${htmlEscape(field)}"`;
  if (field === 'payload.text') {
    return markup.replace(/<(h[1-6]|p)([^>]*)>/, `<$1$2${attrs}>`);
  }
  return markup;
}

function buildEditablePreviewHtml(innerHtml, model) {
  let editableHtml = innerHtml.replace(
    '<main id="notion-style-demo-slice" data-live-external-action="false"',
    '<main id="notion-style-demo-slice" data-editor-mode="fixture-local-inline-block" data-live-external-action="false"',
  );

  for (const block of model.blocks) {
    if (!['heading', 'paragraph'].includes(block.kind)) continue;
    const escapedBlockId = escapeRegExp(htmlEscape(block.blockId));
    const escapedOrderKey = escapeRegExp(htmlEscape(block.orderKey));
    const sectionPattern = new RegExp(`(<section data-block-kind="${block.kind}" data-block-id="${escapedBlockId}" data-order-key="${escapedOrderKey}">\\n)([\\s\\S]*?)(\\n</section>)`);
    editableHtml = editableHtml.replace(sectionPattern, (_match, open, body, close) => [
      open,
      renderFixtureLocalEditorToolbar(block.blockId),
      addEditableAttributes(body, block.blockId, 'payload.text'),
      close,
    ].join('\n'));
  }

  const statusPanel = [
    '<section data-section="fixture-local-editor-status" aria-label="Fixture-local editor status">',
    '  <p data-line="editor-mode">editor_mode=fixture-local-inline-block</p>',
    '  <p data-line="editor-dirty">editor_dirty=false</p>',
    '  <p data-line="editor-boundary">fixture_local_edit_preview=true</p>',
    '  <textarea data-editor-json-output aria-label="Fixture-local edit preview JSON" readonly>{"dirty":false,"operations":[]}</textarea>',
    '</section>',
  ].join('\n');
  return editableHtml.replace('\n</main>', `\n${statusPanel}\n</main>`);
}

const FIXTURE_LOCAL_EDITOR_SCRIPT = `
(function () {
  const root = document.querySelector('[data-editor-mode="fixture-local-inline-block"]');
  if (!root) return;
  const output = root.querySelector('[data-editor-json-output]');
  const dirty = root.querySelector('[data-line="editor-dirty"]');
  const state = { dirty: false, mode: 'fixture-local-inline-block', operations: [] };
  window.__eduopsNotionStyleEditableState = state;
  function sync() {
    if (dirty) dirty.textContent = 'editor_dirty=' + String(state.dirty);
    if (output) output.value = JSON.stringify(state, null, 2);
  }
  root.addEventListener('input', function (event) {
    const target = event.target.closest('[data-editable-block-id]');
    if (!target) return;
    state.dirty = true;
    state.operations.push({
      kind: 'update_text',
      block_id: target.dataset.editableBlockId,
      field: target.dataset.editField,
      value: target.textContent,
    });
    sync();
  });
  root.addEventListener('click', function (event) {
    const button = event.target.closest('[data-editor-action]');
    if (!button) return;
    state.dirty = true;
    state.operations.push({
      kind: button.dataset.editorAction,
      block_id: button.dataset.editorTargetBlockId,
    });
    sync();
  });
  sync();
}());`.trim();

export function loadNotionStyleDemoScenarioModel(fixtureName = DEFAULT_FIXTURE_NAME) {
  if (typeof fixtureName !== 'string' || !FIXTURE_NAME_SET.has(fixtureName)) {
    throw new Error('NOTION_DEMO_SCENARIO_UNKNOWN_FIXTURE');
  }
  const fixtureText = readFileSync(join(FIXTURES_DIR, `${fixtureName}.json`), 'utf8');
  return JSON.parse(fixtureText);
}

export function buildNotionStyleDemoScenarioPreview(model, options = {}) {
  const sourceFixture = options.sourceFixture ?? DEFAULT_FIXTURE_NAME;
  if (typeof sourceFixture !== 'string' || !FIXTURE_NAME_SET.has(sourceFixture)) {
    throw new Error('NOTION_DEMO_SCENARIO_UNKNOWN_FIXTURE');
  }
  const editorEnabled = isFixtureLocalInlineBlockEditor(options);
  const renderedHtml = renderNotionStyleDemoSliceScreen(model);
  const innerHtml = editorEnabled ? buildEditablePreviewHtml(renderedHtml, model) : renderedHtml;
  const previewHeader = [
    '<header data-section="mvp-preview-header" aria-label="MVP demo scenario preview header">',
    `  <p data-line="mvp-preview-source">source_fixture=${sourceFixture}.json</p>`,
    '  <p data-line="mvp-preview-boundary">preview_runtime_boundary=fixture-local</p>',
    editorEnabled ? '  <p data-line="mvp-preview-editor-mode">preview_editor_mode=fixture-local-inline-block</p>' : null,
    '</header>',
  ].filter(Boolean).join('\n');
  return [
    '<!doctype html>',
    '<html lang="ko" data-preview="notion-style-demo-scenario">',
    '<head>',
    '  <meta charset="utf-8">',
    '  <meta name="viewport" content="width=device-width, initial-scale=1">',
    `  <title>${PAGE_TITLE}</title>`,
    '  <style data-style="notion-style-demo-scenario">',
    `  ${NOTION_LIKE_STYLE}`,
    '  </style>',
    '</head>',
    '<body>',
    previewHeader,
    innerHtml,
    editorEnabled ? '<script data-script="fixture-local-inline-block-editor">' : null,
    editorEnabled ? FIXTURE_LOCAL_EDITOR_SCRIPT : null,
    editorEnabled ? '</script>' : null,
    '</body>',
    '</html>',
    '',
  ].filter((line) => line !== null).join('\n');
}

function isMain() {
  const invokedPath = process.argv[1] ? fileURLToPath(import.meta.url) === process.argv[1] || process.argv[1].endsWith('render-notion-style-demo-scenario.mjs') : false;
  return invokedPath;
}

function parseArgs(argv) {
  const out = { runId: null, outDir: null, fixture: null, allFixtures: false, editorMode: null };
  for (let i = 0; i < argv.length; i += 1) {
    const a = argv[i];
    if (a === '--run-id' && argv[i + 1]) { out.runId = argv[i + 1]; i += 1; }
    else if (a === '--out-dir' && argv[i + 1]) { out.outDir = argv[i + 1]; i += 1; }
    else if (a === '--fixture' && argv[i + 1]) { out.fixture = argv[i + 1]; i += 1; }
    else if (a === '--editor-mode' && argv[i + 1]) { out.editorMode = argv[i + 1]; i += 1; }
    else if (a === '--editable') { out.editorMode = 'fixture-local-inline-block'; }
    else if (a === '--all-fixtures') { out.allFixtures = true; }
  }
  return out;
}

if (isMain()) {
  const args = parseArgs(process.argv.slice(2));
  const runId = args.runId ?? 'local';
  const baseDir = args.outDir ?? join(repoRoot, 'build', 'evidence', 'notion-style-demo-scenario', runId);
  const targets = args.allFixtures
    ? [...NOTION_STYLE_DEMO_SCENARIO_FIXTURE_NAMES]
    : [args.fixture ?? DEFAULT_FIXTURE_NAME];
  mkdirSync(baseDir, { recursive: true });
  for (const fixtureName of targets) {
    const model = loadNotionStyleDemoScenarioModel(fixtureName);
    const html = buildNotionStyleDemoScenarioPreview(model, {
      sourceFixture: fixtureName,
      editorMode: args.editorMode,
    });
    const previewPath = args.allFixtures
      ? join(baseDir, `index.${fixtureName}.html`)
      : (args.fixture ? join(baseDir, `index.${fixtureName}.html`) : join(baseDir, 'index.html'));
    writeFileSync(previewPath, html);
    console.log(`notion-style-demo-scenario-preview=ok fixture=${fixtureName} path=${previewPath}`);
  }
}
