import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { loadNotionStyleDemoScenarioModel } from './render-notion-style-demo-scenario.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const desktopUiRoot = dirname(here);
const repoRoot = dirname(dirname(desktopUiRoot));

const WIDTH = 1400;
const HEIGHT = 1800;

function svgEscape(value) {
  return String(value)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&apos;');
}

function blockSummaryLines(model) {
  const lines = [];
  for (const block of model.blocks) {
    switch (block.kind) {
      case 'heading':
        lines.push({ size: 26 + Math.max(0, 6 - block.payload.level) * 2, weight: 700, text: block.payload.text });
        break;
      case 'paragraph':
        lines.push({ size: 16, weight: 400, text: block.payload.text });
        break;
      case 'checklist':
        for (const item of block.payload.items) {
          const glyph = item.checked ? '☑' : '☐';
          lines.push({ size: 15, weight: 400, text: `${glyph} ${item.text}` });
        }
        break;
      case 'code':
        lines.push({ size: 13, weight: 500, mono: true, text: `[${block.payload.language}]` });
        for (const code of block.payload.lines) {
          lines.push({ size: 13, weight: 400, mono: true, text: `  ${code}` });
        }
        break;
      case 'table':
        lines.push({ size: 14, weight: 600, mono: true, text: block.payload.header.join(' | ') });
        for (const row of block.payload.rows) {
          lines.push({ size: 14, weight: 400, mono: true, text: row.join(' | ') });
        }
        break;
      default:
        lines.push({ size: 14, weight: 400, text: `[${block.kind}]` });
    }
  }
  return lines;
}

export function buildNotionStyleDemoScenarioScreenshotSvg(model) {
  const lines = blockSummaryLines(model);
  let y = 0;
  const parts = [];
  parts.push(`<svg xmlns="http://www.w3.org/2000/svg" width="${WIDTH}" height="${HEIGHT}" viewBox="0 0 ${WIDTH} ${HEIGHT}">`);
  parts.push(`<rect width="100%" height="100%" fill="#f7f6f3"/>`);
  // MVP preview header strip
  y = 28;
  parts.push(`<text x="80" y="${y}" font-family="Inter, -apple-system, sans-serif" font-size="12" fill="#6b6962">source_fixture=baseline.json    preview_runtime_boundary=fixture-local</text>`);
  y += 12;
  parts.push(`<text x="80" y="${y}" font-family="Inter, -apple-system, sans-serif" font-size="12" fill="#6b6962">run_id=${svgEscape(process.env.RLOO_RUN_ID ?? 'local')}    fallback=true reason=headless_firefox_unavailable</text>`);
  // Notion-like page panel
  const panelX = 80;
  const panelY = 70;
  const panelW = WIDTH - 160;
  const panelH = HEIGHT - panelY - 40;
  parts.push(`<rect x="${panelX}" y="${panelY}" width="${panelW}" height="${panelH}" rx="8" ry="8" fill="#ffffff" stroke="#ebebea"/>`);
  // Header
  y = panelY + 60;
  parts.push(`<text x="${panelX + 48}" y="${y}" font-family="-apple-system, Apple SD Gothic Neo, Noto Sans KR, sans-serif" font-size="36" font-weight="700" fill="#37352f">${svgEscape(model.screenTitle)}</text>`);
  y += 24;
  parts.push(`<text x="${panelX + 48}" y="${y}" font-family="-apple-system, sans-serif" font-size="13" fill="#787774">product_name=${svgEscape(model.productName)}  •  schema_version=${svgEscape(model.schemaVersion)}</text>`);
  y += 30;
  // No-live banner
  parts.push(`<rect x="${panelX + 48}" y="${y - 18}" width="${panelW - 96}" height="56" rx="4" ry="4" fill="#fff7d6" stroke="#d9a800" stroke-width="0" />`);
  parts.push(`<rect x="${panelX + 48}" y="${y - 18}" width="4" height="56" fill="#d9a800"/>`);
  parts.push(`<text x="${panelX + 64}" y="${y + 2}" font-family="-apple-system, Noto Sans KR, sans-serif" font-size="14" fill="#5a4400">${svgEscape(model.noLiveActionBannerText)}</text>`);
  parts.push(`<text x="${panelX + 64}" y="${y + 22}" font-family="monospace" font-size="12" fill="#5a4400">live_external_action=false   runtime_boundary=fixture-local   network_request_enabled=false</text>`);
  y += 56;
  // Block stream
  for (const line of lines) {
    y += line.size + 6;
    if (y > panelY + panelH - 120) break;
    const fontFamily = line.mono
      ? '"SFMono-Regular", Consolas, "Liberation Mono", Menlo, monospace'
      : '-apple-system, "Apple SD Gothic Neo", "Noto Sans KR", sans-serif';
    parts.push(
      `<text x="${panelX + 48}" y="${y}" font-family='${fontFamily}' font-size="${line.size}" font-weight="${line.weight}" fill="#37352f">${svgEscape(line.text)}</text>`,
    );
  }
  // Diagnostics
  y = panelY + panelH - 100;
  parts.push(`<rect x="${panelX + 48}" y="${y}" width="${panelW - 96}" height="80" rx="4" ry="4" fill="#f7f6f3" stroke="#ebebea" stroke-dasharray="3 3"/>`);
  parts.push(`<text x="${panelX + 64}" y="${y + 22}" font-family="monospace" font-size="12" fill="#5b5a57">document_id=${svgEscape(model.documentId)}</text>`);
  parts.push(`<text x="${panelX + 64}" y="${y + 38}" font-family="monospace" font-size="12" fill="#5b5a57">owner_scope=${svgEscape(model.ownerScope)}    audit_event_id=${svgEscape(model.auditEventId)}</text>`);
  parts.push(`<text x="${panelX + 64}" y="${y + 54}" font-family="monospace" font-size="12" fill="#5b5a57">block_count=${model.blocks.length}    runtime_boundary=fixture-local</text>`);
  parts.push(`<text x="${panelX + 64}" y="${y + 70}" font-family="monospace" font-size="11" fill="#9b9a96">eduops mvp demo scenario — fixture-local preview (no live action)</text>`);
  parts.push(`</svg>`);
  return parts.join('\n');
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

const isMain = process.argv[1] && process.argv[1].endsWith('render-notion-style-demo-scenario-screenshot-fallback.mjs');

if (isMain) {
  const args = parseArgs(process.argv.slice(2));
  const runId = args.runId ?? 'local';
  process.env.RLOO_RUN_ID = runId;
  const outDir = args.outDir ?? join(repoRoot, 'build', 'evidence', 'notion-style-demo-scenario', runId);
  const outPath = join(outDir, 'screenshot-fallback.svg');
  const svg = buildNotionStyleDemoScenarioScreenshotSvg(loadNotionStyleDemoScenarioModel());
  mkdirSync(outDir, { recursive: true });
  writeFileSync(outPath, svg);
  console.log(`notion-style-demo-scenario-screenshot-fallback=ok path=${outPath}`);
}
