import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  buildNotionStyleDemoScenarioPreview,
  loadNotionStyleDemoScenarioModel,
} from './render-notion-style-demo-scenario.mjs';

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const outDir = join(root, 'dist');
const source = readFileSync(join(root, 'src', 'main.ts'), 'utf8');

for (const required of [
  'tauri2-webview2-shell',
  'LIVE_EXTERNAL_ACTION = false',
  'DIRECT_UI_FILESYSTEM_ACCESS = false',
  'DIRECT_UI_GIT_ACCESS = false',
  'NETWORK_REQUEST_ENABLED = false',
  'Create local course',
  'course_eduops-m0_2026-spring',
  'audit_course_create_req-ui-slice-a-001',
]) {
  if (!source.includes(required)) {
    throw new Error(`missing controlled UI source token: ${required}`);
  }
}

const sourceFixture = 'baseline';
const html = buildNotionStyleDemoScenarioPreview(
  loadNotionStyleDemoScenarioModel(sourceFixture),
  { sourceFixture, editorMode: 'fixture-local-inline-block' },
);

mkdirSync(outDir, { recursive: true });
writeFileSync(join(outDir, 'index.html'), html);
console.log('desktop-ui_build=ok webview_entry=notion-style-demo-scenario fixture=baseline editor_mode=fixture-local-inline-block');
