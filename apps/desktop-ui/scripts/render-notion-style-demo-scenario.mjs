import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { renderNotionStyleDemoSliceScreen } from '../src/notionStyleDemoSliceRender.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const desktopUiRoot = dirname(here);
const repoRoot = dirname(dirname(desktopUiRoot));

const BASELINE_FIXTURE_PATH = join(
  desktopUiRoot,
  'tests',
  'fixtures',
  'notion-style-demo-slice',
  'baseline.json',
);

const PAGE_TITLE = 'Notion-Style Desktop Demo Slice — EduOps MVP Preview';
const PREVIEW_SOURCE_FIXTURE = 'baseline.json';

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
].join('\n  ');

export function loadNotionStyleDemoScenarioModel() {
  const fixtureText = readFileSync(BASELINE_FIXTURE_PATH, 'utf8');
  return JSON.parse(fixtureText);
}

export function buildNotionStyleDemoScenarioPreview(model) {
  const innerHtml = renderNotionStyleDemoSliceScreen(model);
  const previewHeader = [
    '<header data-section="mvp-preview-header" aria-label="MVP demo scenario preview header">',
    `  <p data-line="mvp-preview-source">source_fixture=${PREVIEW_SOURCE_FIXTURE}</p>`,
    '  <p data-line="mvp-preview-boundary">preview_runtime_boundary=fixture-local</p>',
    '</header>',
  ].join('\n');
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
    '</body>',
    '</html>',
    '',
  ].join('\n');
}

function isMain() {
  const invokedPath = process.argv[1] ? fileURLToPath(import.meta.url) === process.argv[1] || process.argv[1].endsWith('render-notion-style-demo-scenario.mjs') : false;
  return invokedPath;
}

function parseArgs(argv) {
  const out = { runId: null, outDir: null };
  for (let i = 0; i < argv.length; i += 1) {
    const a = argv[i];
    if (a === '--run-id' && argv[i + 1]) { out.runId = argv[i + 1]; i += 1; }
    else if (a === '--out-dir' && argv[i + 1]) { out.outDir = argv[i + 1]; i += 1; }
  }
  return out;
}

if (isMain()) {
  const args = parseArgs(process.argv.slice(2));
  const runId = args.runId ?? 'local';
  const outDir = args.outDir ?? join(repoRoot, 'build', 'evidence', 'notion-style-demo-scenario', runId);
  const previewPath = join(outDir, 'index.html');
  const html = buildNotionStyleDemoScenarioPreview(loadNotionStyleDemoScenarioModel());
  mkdirSync(outDir, { recursive: true });
  writeFileSync(previewPath, html);
  console.log(`notion-style-demo-scenario-preview=ok path=${previewPath}`);
}
