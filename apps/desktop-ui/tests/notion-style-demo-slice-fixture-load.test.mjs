import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { renderNotionStyleDemoSliceScreen } from '../src/notionStyleDemoSliceRender.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const fixturePath = join(
  here,
  'fixtures',
  'notion-style-demo-slice',
  'baseline.json',
);

const fixtureText = readFileSync(fixturePath, 'utf8');
const fixture = JSON.parse(fixtureText);

// Spec §3 envelope sanity — required no-live and runtime invariants present in the
// committed JSON fixture itself (independent of the render module's own validators).
assert.strictEqual(fixture.liveExternalAction, false, 'fixture liveExternalAction must be false');
assert.strictEqual(fixture.networkRequestEnabled, false, 'fixture networkRequestEnabled must be false');
assert.strictEqual(fixture.runtimeBoundary, 'fixture-local', 'fixture runtimeBoundary must be fixture-local');
assert.strictEqual(fixture.schemaVersion, '0.1.0', 'fixture schemaVersion must equal canonical BLOCK_SCHEMA_VERSION 0.1.0');
assert.ok(Array.isArray(fixture.blocks) && fixture.blocks.length >= 1, 'fixture blocks must be a non-empty array');

// Fixture must exercise the five M3 baseline payload kinds at least once each (§3.2).
const kinds = new Set(fixture.blocks.map((b) => b.kind));
for (const required of ['heading', 'paragraph', 'checklist', 'code', 'table']) {
  assert.ok(kinds.has(required), `fixture must include at least one ${required} block`);
}

const html = renderNotionStyleDemoSliceScreen(fixture);

// §4 rule 1: root wrapper invariants reflect the committed fixture's ownerScope.
assert.match(
  html,
  new RegExp(`<main id="notion-style-demo-slice"[^>]*data-live-external-action="false"`),
);
assert.match(
  html,
  new RegExp(`<main id="notion-style-demo-slice"[^>]*data-runtime-boundary="fixture-local"`),
);
assert.match(
  html,
  new RegExp(`<main id="notion-style-demo-slice"[^>]*data-owner-scope="${fixture.ownerScope}"`),
);
const closingMain = html.match(/<\/main>/g);
assert.strictEqual(closingMain?.length, 1, 'expected exactly one </main> closing tag');

// §4 rule 2: each section appears exactly once.
for (const sectionName of ['header', 'no-live-action', 'block-stream', 'diagnostics-panel']) {
  const matches = html.match(new RegExp(`data-section="${sectionName}"`, 'g'));
  assert.strictEqual(
    matches?.length,
    1,
    `expected exactly one data-section="${sectionName}" marker; got ${matches?.length ?? 0}`,
  );
}

// §4 rule 5: one block wrapper per fixture block, preserved in fixture order.
const blockSectionRe = /<section data-block-kind="[^"]+" data-block-id="[^"]+" data-order-key="[^"]+">/g;
const blockSectionMatches = html.match(blockSectionRe);
assert.strictEqual(
  blockSectionMatches?.length,
  fixture.blocks.length,
  `expected ${fixture.blocks.length} block wrappers; got ${blockSectionMatches?.length ?? 0}`,
);
let prevIdx = -1;
for (const block of fixture.blocks) {
  const idx = html.indexOf(`data-block-id="${block.blockId}"`);
  assert.ok(
    idx > prevIdx,
    `expected block ${block.blockId} after the previous block in render order`,
  );
  prevIdx = idx;
}

// §4 rules 3/4/6: header, no-live banner, diagnostics panel literal substrings.
assert.match(html, new RegExp(`product_name=${fixture.productName.replace(/[.*+?^${}()|[\\]\\\\]/g, '\\\\$&')}`));
assert.match(html, /live_external_action=false/);
assert.match(html, /network_request_enabled=false/);
assert.match(html, /runtime_boundary=fixture-local/);
assert.match(html, new RegExp(`block_count=${fixture.blocks.length}`));
assert.match(html, new RegExp(`document_id=${fixture.documentId}`));
assert.match(html, new RegExp(`owner_scope=${fixture.ownerScope}`));
assert.match(html, new RegExp(`audit_event_id=${fixture.auditEventId}`));

// §4 rule 9 / §5 rule 6: no raw URL / PAT / email / PEM / URL-credential / SSH bytes.
assert.doesNotMatch(html, /https?:\/\//);
assert.doesNotMatch(html, /ghp_/i);
assert.doesNotMatch(html, /github_pat_/i);
assert.doesNotMatch(html, /:\/\/[^/\s]*:[^/\s]*@/);
assert.doesNotMatch(html, /[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/);
assert.doesNotMatch(html, /-----BEGIN/);

// §4 rule 8: determinism — re-parsing the same bytes produces an identical render.
const html2 = renderNotionStyleDemoSliceScreen(JSON.parse(fixtureText));
assert.strictEqual(html, html2, 'expected byte-deterministic render from the committed fixture');

console.log('notion-style-demo-slice-fixture-load=ok');
