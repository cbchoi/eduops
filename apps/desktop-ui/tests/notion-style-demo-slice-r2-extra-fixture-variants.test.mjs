import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { renderNotionStyleDemoSliceScreen } from '../src/notionStyleDemoSliceRender.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const fixturesDir = join(here, 'fixtures', 'notion-style-demo-slice');

// Spec §2 "Committed fixture artifact" RED-test shape — exercise additional R2 variants
// against the unchanged renderer to confirm the closed render contract accepts
// kind-uniform and minimal R2 fixtures equally.
const variants = [
  { name: 'minimal-r2.json', expectedKinds: new Set(['mermaid']) },
  { name: 'mermaid-only.json', expectedKinds: new Set(['mermaid']) },
];

for (const variant of variants) {
  const fixturePath = join(fixturesDir, variant.name);
  const fixtureText = readFileSync(fixturePath, 'utf8');
  const fixture = JSON.parse(fixtureText);

  // §3 envelope sanity.
  assert.strictEqual(fixture.liveExternalAction, false, `${variant.name}: liveExternalAction must be false`);
  assert.strictEqual(fixture.networkRequestEnabled, false, `${variant.name}: networkRequestEnabled must be false`);
  assert.strictEqual(fixture.runtimeBoundary, 'fixture-local', `${variant.name}: runtimeBoundary must be fixture-local`);
  assert.strictEqual(fixture.schemaVersion, '0.1.0', `${variant.name}: schemaVersion must equal canonical 0.1.0`);
  assert.ok(Array.isArray(fixture.blocks) && fixture.blocks.length >= 1, `${variant.name}: blocks must be non-empty`);

  const actualKinds = new Set(fixture.blocks.map((b) => b.kind));
  assert.deepStrictEqual(
    [...actualKinds].sort(),
    [...variant.expectedKinds].sort(),
    `${variant.name}: expected kind-uniform variant exercising ${[...variant.expectedKinds].join(', ')}`,
  );

  const html = renderNotionStyleDemoSliceScreen(fixture);

  // §4 rule 1: root wrapper invariants.
  assert.match(html, /<main id="notion-style-demo-slice"[^>]*data-live-external-action="false"/);
  assert.match(html, /<main id="notion-style-demo-slice"[^>]*data-runtime-boundary="fixture-local"/);
  assert.match(
    html,
    new RegExp(`<main id="notion-style-demo-slice"[^>]*data-owner-scope="${fixture.ownerScope}"`),
  );
  const closingMain = html.match(/<\/main>/g);
  assert.strictEqual(closingMain?.length, 1, `${variant.name}: expected exactly one </main>`);

  // §4 rule 2: each section appears exactly once.
  for (const sectionName of ['header', 'no-live-action', 'block-stream', 'diagnostics-panel']) {
    const matches = html.match(new RegExp(`data-section="${sectionName}"`, 'g'));
    assert.strictEqual(matches?.length, 1, `${variant.name}: expected one data-section="${sectionName}"`);
  }

  // §4 rule 5: one block wrapper per fixture block, fixture order preserved.
  const blockSectionRe = /<section data-block-kind="[^"]+" data-block-id="[^"]+" data-order-key="[^"]+"/g;
  const blockSectionMatches = html.match(blockSectionRe);
  assert.strictEqual(blockSectionMatches?.length, fixture.blocks.length, `${variant.name}: block wrapper count`);
  let prevIdx = -1;
  for (const block of fixture.blocks) {
    const idx = html.indexOf(`data-block-id="${block.blockId}"`);
    assert.ok(idx > prevIdx, `${variant.name}: expected ${block.blockId} after previous block`);
    prevIdx = idx;
  }

  // §3.3 mermaid: inert <pre data-inert="true"><code>…</code></pre> for every mermaid block.
  for (const block of fixture.blocks.filter((b) => b.kind === 'mermaid')) {
    const wrapperRe = new RegExp(
      `<section data-block-kind="mermaid" data-block-id="${block.blockId}"[^>]*>\\s*<pre data-block-kind="mermaid" data-inert="true">\\s*<code>`,
    );
    assert.match(html, wrapperRe, `${variant.name}: missing inert mermaid wrapper for ${block.blockId}`);
  }

  // §4 rules 3/4/6 literal substrings.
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

  // §4 rule 8: byte-deterministic re-render.
  const html2 = renderNotionStyleDemoSliceScreen(JSON.parse(fixtureText));
  assert.strictEqual(html, html2, `${variant.name}: expected byte-deterministic render`);
}

console.log(`notion-style-demo-slice-r2-extra-fixture-variants=ok variants=${variants.length}`);
