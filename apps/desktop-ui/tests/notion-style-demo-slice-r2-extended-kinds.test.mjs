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
  'extended-kinds.json',
);
const fixtureText = readFileSync(fixturePath, 'utf8');
const fixture = JSON.parse(fixtureText);

// §3 envelope sanity asserted against the committed extended-kinds fixture bytes.
assert.strictEqual(fixture.liveExternalAction, false);
assert.strictEqual(fixture.networkRequestEnabled, false);
assert.strictEqual(fixture.runtimeBoundary, 'fixture-local');
assert.strictEqual(fixture.schemaVersion, '0.1.0');
assert.ok(Array.isArray(fixture.blocks) && fixture.blocks.length === 5);

// Fixture exercises all five v0.2.0/R2 admitted extended kinds.
const kinds = new Set(fixture.blocks.map((b) => b.kind));
for (const required of ['mermaid', 'decision', 'reflection', 'report-placeholder', 'reference']) {
  assert.ok(kinds.has(required), `fixture must include at least one ${required} block`);
}

const html = renderNotionStyleDemoSliceScreen(fixture);

// §4 rule 1: root wrapper invariants reflect the fixture's ownerScope.
assert.match(html, /<main id="notion-style-demo-slice"[^>]*data-live-external-action="false"/);
assert.match(html, /<main id="notion-style-demo-slice"[^>]*data-runtime-boundary="fixture-local"/);
assert.match(
  html,
  new RegExp(`<main id="notion-style-demo-slice"[^>]*data-owner-scope="${fixture.ownerScope}"`),
);
const closingMain = html.match(/<\/main>/g);
assert.strictEqual(closingMain?.length, 1);

// §4 rule 2: each section appears exactly once.
for (const sectionName of ['header', 'no-live-action', 'block-stream', 'diagnostics-panel']) {
  const matches = html.match(new RegExp(`data-section="${sectionName}"`, 'g'));
  assert.strictEqual(matches?.length, 1);
}

// §4 rule 5: one block wrapper per fixture block in fixture order.
const blockSectionRe = /<section data-block-kind="[^"]+" data-block-id="[^"]+" data-order-key="[^"]+">/g;
const blockSectionMatches = html.match(blockSectionRe);
assert.strictEqual(blockSectionMatches?.length, fixture.blocks.length);
let prevIdx = -1;
for (const block of fixture.blocks) {
  const idx = html.indexOf(`data-block-id="${block.blockId}"`);
  assert.ok(idx > prevIdx, `expected ${block.blockId} after the previous block`);
  prevIdx = idx;
}

// §3.3 mermaid: inert <pre data-inert="true"><code>...</code></pre> with escaped source.
assert.match(
  html,
  /<section data-block-kind="mermaid" data-block-id="blk_mermaid_r2_001"[^>]*>\s*<pre data-block-kind="mermaid" data-inert="true">\s*<code>[\s\S]*?<\/code>\s*<\/pre>\s*<\/section>/,
);
assert.match(html, /<code>flowchart TD\n {2}A\[fixture-local\] --&gt; B\[inert text-only\]\n {2}B --&gt; C\[no Mermaid runtime\]<\/code>/);

// §3.3 decision: title / status / summary.
assert.match(
  html,
  /<section data-block-kind="decision" data-block-id="blk_decision_r2_001"[^>]*>\s*<h2 data-decision-title>R2 결정 데모<\/h2>\s*<p data-decision-status>decision_status=accepted<\/p>\s*<p data-decision-summary>v0\.2\.0\/R2 확장 블록 종류 5종을 fixture-local inert 텍스트 렌더로 채택<\/p>\s*<\/section>/,
);

// §3.3 reflection: prompt / body.
assert.match(
  html,
  /<section data-block-kind="reflection" data-block-id="blk_reflection_r2_001"[^>]*>\s*<p data-reflection-prompt>오늘 학습한 내용을 자유롭게 정리하세요\.<\/p>\s*<p data-reflection-body>fixture-local 렌더 계약은 외부 라이브러리 없이 inert 텍스트 출력만 보장합니다\.<\/p>\s*<\/section>/,
);

// §3.3 report-placeholder: label / placeholder.
assert.match(
  html,
  /<section data-block-kind="report-placeholder" data-block-id="blk_report_placeholder_r2_001"[^>]*>\s*<p data-report-placeholder-label>주간 보고 자리표시자<\/p>\s*<p data-report-placeholder-text>보고서 본문은 별도의 보고서 생성 단계에서 채워집니다\.<\/p>\s*<\/section>/,
);

// §3.3 reference: label / target (non-URL identifier).
assert.match(
  html,
  /<section data-block-kind="reference" data-block-id="blk_reference_r2_001"[^>]*>\s*<p data-reference-label>관련 블록<\/p>\s*<p data-reference-target>reference_target=blk_heading_baseline_001<\/p>\s*<\/section>/,
);

// §4 rules 3/4/6 literal substrings.
assert.match(html, /live_external_action=false/);
assert.match(html, /network_request_enabled=false/);
assert.match(html, /runtime_boundary=fixture-local/);
assert.match(html, new RegExp(`block_count=${fixture.blocks.length}`));
assert.match(html, new RegExp(`document_id=${fixture.documentId}`));
assert.match(html, new RegExp(`owner_scope=${fixture.ownerScope}`));
assert.match(html, new RegExp(`audit_event_id=${fixture.auditEventId}`));

// §4 rule 9 / §5 rule 6: no raw URL / PAT / email / PEM / URL-credential / SSH bytes anywhere.
assert.doesNotMatch(html, /https?:\/\//);
assert.doesNotMatch(html, /ghp_/i);
assert.doesNotMatch(html, /github_pat_/i);
assert.doesNotMatch(html, /:\/\/[^/\s]*:[^/\s]*@/);
assert.doesNotMatch(html, /[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/);
assert.doesNotMatch(html, /-----BEGIN/);

// §4 rule 8: byte-deterministic re-render.
const html2 = renderNotionStyleDemoSliceScreen(JSON.parse(fixtureText));
assert.strictEqual(html, html2);

// §5 token enum: unsupported decision.status rejected.
assert.throws(
  () =>
    renderNotionStyleDemoSliceScreen({
      ...fixture,
      blocks: [
        {
          blockId: 'blk_decision_bad_status',
          kind: 'decision',
          orderKey: '0000000010',
          payload: {
            title: 'invalid',
            status: 'illegal_status',
            summary: 'should be rejected',
          },
        },
      ],
    }),
  /NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN/,
);

// §5 redaction: raw HTTPS URL in reference.target rejected.
assert.throws(
  () =>
    renderNotionStyleDemoSliceScreen({
      ...fixture,
      blocks: [
        {
          blockId: 'blk_reference_url',
          kind: 'reference',
          orderKey: '0000000010',
          payload: {
            label: 'invalid reference',
            target: 'https://example.invalid/repo',
          },
        },
      ],
    }),
  /NOTION_DEMO_SLICE_RAW_SECRET_REJECTED/,
);

// §5 redaction: SSH PEM blob in mermaid.source rejected.
assert.throws(
  () =>
    renderNotionStyleDemoSliceScreen({
      ...fixture,
      blocks: [
        {
          blockId: 'blk_mermaid_pem',
          kind: 'mermaid',
          orderKey: '0000000010',
          payload: { source: '-----BEGIN OPENSSH PRIVATE KEY-----' },
        },
      ],
    }),
  /NOTION_DEMO_SLICE_RAW_SECRET_REJECTED/,
);

// §5 closed-key: unknown payload key rejected on each R2 kind.
for (const [kind, basePayload] of [
  ['mermaid', { source: 'flowchart TD' }],
  ['decision', { title: 't', status: 'accepted', summary: 's' }],
  ['reflection', { prompt: 'p', body: 'b' }],
  ['report-placeholder', { label: 'l', placeholder: 'p' }],
  ['reference', { label: 'l', target: 'tid' }],
]) {
  assert.throws(
    () =>
      renderNotionStyleDemoSliceScreen({
        ...fixture,
        blocks: [
          {
            blockId: `blk_${kind}_extra_key`,
            kind,
            orderKey: '0000000010',
            payload: { ...basePayload, extraKey: 'nope' },
          },
        ],
      }),
    /NOTION_DEMO_SLICE_UNKNOWN_KEY/,
    `expected unknown-key rejection for ${kind}`,
  );
}

// §5 closed-key: missing required payload key rejected on each R2 kind.
for (const [kind, partialPayload] of [
  ['mermaid', {}],
  ['decision', { title: 't', status: 'accepted' }],
  ['reflection', { prompt: 'p' }],
  ['report-placeholder', { label: 'l' }],
  ['reference', { label: 'l' }],
]) {
  assert.throws(
    () =>
      renderNotionStyleDemoSliceScreen({
        ...fixture,
        blocks: [
          {
            blockId: `blk_${kind}_missing`,
            kind,
            orderKey: '0000000010',
            payload: partialPayload,
          },
        ],
      }),
    /NOTION_DEMO_SLICE_KIND_PAYLOAD_MISMATCH/,
    `expected missing-key rejection for ${kind}`,
  );
}

// HTML escape over R2 fields: tags in decision.title / reflection.body / report-placeholder.label
// / reference.label / mermaid.source must be escaped, never emitted raw.
const escapeModel = {
  ...fixture,
  blocks: [
    {
      blockId: 'blk_decision_escape',
      kind: 'decision',
      orderKey: '0000000010',
      payload: {
        title: '<demo & "title">',
        status: 'proposed',
        summary: '<summary>',
      },
    },
  ],
};
const escapedHtml = renderNotionStyleDemoSliceScreen(escapeModel);
assert.match(escapedHtml, /<h2 data-decision-title>&lt;demo &amp; &quot;title&quot;&gt;<\/h2>/);
assert.match(escapedHtml, /<p data-decision-summary>&lt;summary&gt;<\/p>/);
assert.doesNotMatch(escapedHtml, /<demo &/);

console.log('notion-style-demo-slice-r2-extended-kinds=ok');
