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
  'r3-inert-media-metadata.json',
);
const fixtureText = readFileSync(fixturePath, 'utf8');
const fixture = JSON.parse(fixtureText);

// §3 envelope sanity asserted against the committed R3 fixture bytes.
assert.strictEqual(fixture.liveExternalAction, false);
assert.strictEqual(fixture.networkRequestEnabled, false);
assert.strictEqual(fixture.runtimeBoundary, 'fixture-local');
assert.strictEqual(fixture.schemaVersion, '0.1.0');
assert.ok(Array.isArray(fixture.blocks) && fixture.blocks.length === 3);

// Fixture exercises all three v0.3.0/R3 admitted inert metadata kinds.
const kinds = new Set(fixture.blocks.map((b) => b.kind));
for (const required of ['image', 'asset', 'experiment']) {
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
const blockSectionRe = /<section data-block-kind="[^"]+" data-block-id="[^"]+" data-order-key="[^"]+"/g;
const blockSectionMatches = html.match(blockSectionRe);
assert.strictEqual(blockSectionMatches?.length, fixture.blocks.length);
let prevIdx = -1;
for (const block of fixture.blocks) {
  const idx = html.indexOf(`data-block-id="${block.blockId}"`);
  assert.ok(idx > prevIdx, `expected ${block.blockId} after the previous block`);
  prevIdx = idx;
}

// §4 rule 5 / §3.4: every R3 block wrapper carries data-inert="true".
for (const block of fixture.blocks) {
  const wrapperRe = new RegExp(
    `<section data-block-kind="${block.kind}" data-block-id="${block.blockId}" data-order-key="${block.orderKey}" data-inert="true">`,
  );
  assert.match(html, wrapperRe, `expected data-inert="true" on R3 ${block.kind} wrapper`);
}

// §3.4 / §4 rule 5: NO <img>/<picture>/<source>/<video>/<audio>/<embed>/<object>/<iframe>
// element anywhere in the render.
for (const forbidden of ['<img', '<picture', '<source', '<video', '<audio', '<embed', '<object', '<iframe']) {
  assert.ok(
    !html.includes(forbidden),
    `expected no ${forbidden} element in R3 inert metadata-only render`,
  );
}

// §3.4 image: asset-id / alt / caption / status text-only paragraphs.
assert.match(
  html,
  /<section data-block-kind="image" data-block-id="blk_image_r3_001"[^>]*data-inert="true">\s*<p data-image-asset-id>image_asset_id=asset_image_r3_placeholder_001<\/p>\s*<p data-image-alt>실험 결과 그래프 자리표시자 \(이미지 로드 없음\)<\/p>\s*<p data-image-caption>이미지는 fixture-local 메타데이터만 보여줍니다\. 실제 이미지 로드는 별도 R4 권한에서 다룹니다\.<\/p>\s*<p data-image-status>image_status=placeholder<\/p>\s*<\/section>/,
);

// §3.4 asset: id / label / mediaKind / status text-only paragraphs.
assert.match(
  html,
  /<section data-block-kind="asset" data-block-id="blk_asset_r3_001"[^>]*data-inert="true">\s*<p data-asset-id>asset_id=asset_doc_r3_placeholder_001<\/p>\s*<p data-asset-label>주간 보고서 PDF 자리표시자<\/p>\s*<p data-asset-media-kind>asset_media_kind=pdf<\/p>\s*<p data-asset-status>asset_status=pending-asset-authority<\/p>\s*<\/section>/,
);

// §3.4 experiment: title / id / status / summary.
assert.match(
  html,
  /<section data-block-kind="experiment" data-block-id="blk_experiment_r3_001"[^>]*data-inert="true">\s*<h2 data-experiment-title>R3 비활성 실험 메타데이터 데모<\/h2>\s*<p data-experiment-id>experiment_id=exp_r3_inert_metadata_demo_001<\/p>\s*<p data-experiment-status>experiment_status=planned<\/p>\s*<p data-experiment-summary>fixture-local inert 메타데이터 실험: 실제 실험은 실행되지 않으며 외부 attestation도 사용하지 않습니다\.<\/p>\s*<\/section>/,
);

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
assert.strictEqual(html, html2);

// §5 token enum: unsupported image.status rejected.
assert.throws(
  () =>
    renderNotionStyleDemoSliceScreen({
      ...fixture,
      blocks: [
        {
          blockId: 'blk_image_bad_status',
          kind: 'image',
          orderKey: '0000000010',
          payload: {
            assetId: 'asset_x',
            alt: 'x',
            caption: 'x',
            status: 'illegal_status',
          },
        },
      ],
    }),
  /NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN/,
);

// §5 token enum: unsupported asset.mediaKind rejected.
assert.throws(
  () =>
    renderNotionStyleDemoSliceScreen({
      ...fixture,
      blocks: [
        {
          blockId: 'blk_asset_bad_media',
          kind: 'asset',
          orderKey: '0000000010',
          payload: {
            assetId: 'asset_x',
            label: 'x',
            mediaKind: 'illegal_media',
            status: 'placeholder',
          },
        },
      ],
    }),
  /NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN/,
);

// §5 token enum: unsupported asset.status rejected.
assert.throws(
  () =>
    renderNotionStyleDemoSliceScreen({
      ...fixture,
      blocks: [
        {
          blockId: 'blk_asset_bad_status',
          kind: 'asset',
          orderKey: '0000000010',
          payload: {
            assetId: 'asset_x',
            label: 'x',
            mediaKind: 'pdf',
            status: 'illegal_status',
          },
        },
      ],
    }),
  /NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN/,
);

// §5 token enum: unsupported experiment.status rejected.
assert.throws(
  () =>
    renderNotionStyleDemoSliceScreen({
      ...fixture,
      blocks: [
        {
          blockId: 'blk_experiment_bad_status',
          kind: 'experiment',
          orderKey: '0000000010',
          payload: {
            experimentId: 'exp_x',
            title: 'x',
            status: 'illegal_status',
            summary: 'x',
          },
        },
      ],
    }),
  /NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN/,
);

// §3.4 closed-key: src/url/path/href/data/bytes/blob on image rejected as UNKNOWN_KEY.
for (const forbidden of ['src', 'url', 'path', 'href', 'data', 'bytes', 'blob']) {
  assert.throws(
    () =>
      renderNotionStyleDemoSliceScreen({
        ...fixture,
        blocks: [
          {
            blockId: `blk_image_${forbidden}_key`,
            kind: 'image',
            orderKey: '0000000010',
            payload: {
              assetId: 'asset_x',
              alt: 'x',
              caption: 'x',
              status: 'placeholder',
              [forbidden]: 'should be rejected as unknown key',
            },
          },
        ],
      }),
    /NOTION_DEMO_SLICE_UNKNOWN_KEY/,
    `expected unknown-key rejection for image.${forbidden}`,
  );
}

// §3.4 closed-key: src/url/path on asset rejected as UNKNOWN_KEY.
for (const forbidden of ['src', 'url', 'path', 'href']) {
  assert.throws(
    () =>
      renderNotionStyleDemoSliceScreen({
        ...fixture,
        blocks: [
          {
            blockId: `blk_asset_${forbidden}_key`,
            kind: 'asset',
            orderKey: '0000000010',
            payload: {
              assetId: 'asset_x',
              label: 'x',
              mediaKind: 'pdf',
              status: 'placeholder',
              [forbidden]: 'should be rejected as unknown key',
            },
          },
        ],
      }),
    /NOTION_DEMO_SLICE_UNKNOWN_KEY/,
    `expected unknown-key rejection for asset.${forbidden}`,
  );
}

// §5 redaction: raw HTTPS URL in image.assetId rejected.
assert.throws(
  () =>
    renderNotionStyleDemoSliceScreen({
      ...fixture,
      blocks: [
        {
          blockId: 'blk_image_url',
          kind: 'image',
          orderKey: '0000000010',
          payload: {
            assetId: 'https://example.invalid/image.png',
            alt: 'invalid',
            caption: 'invalid',
            status: 'placeholder',
          },
        },
      ],
    }),
  /NOTION_DEMO_SLICE_RAW_SECRET_REJECTED/,
);

// §5 redaction: SSH PEM blob in experiment.summary rejected.
assert.throws(
  () =>
    renderNotionStyleDemoSliceScreen({
      ...fixture,
      blocks: [
        {
          blockId: 'blk_experiment_pem',
          kind: 'experiment',
          orderKey: '0000000010',
          payload: {
            experimentId: 'exp_x',
            title: 'x',
            status: 'planned',
            summary: '-----BEGIN OPENSSH PRIVATE KEY-----',
          },
        },
      ],
    }),
  /NOTION_DEMO_SLICE_RAW_SECRET_REJECTED/,
);

// §5 closed-key: unknown payload key rejected on each R3 kind (generic extraKey).
for (const [kind, basePayload] of [
  ['image', { assetId: 'a', alt: 'x', caption: 'x', status: 'placeholder' }],
  ['asset', { assetId: 'a', label: 'x', mediaKind: 'pdf', status: 'placeholder' }],
  ['experiment', { experimentId: 'e', title: 'x', status: 'planned', summary: 'x' }],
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

// §5 closed-key: missing required payload key rejected on each R3 kind.
for (const [kind, partialPayload] of [
  ['image', { assetId: 'a', alt: 'x' }],
  ['asset', { assetId: 'a', label: 'x' }],
  ['experiment', { experimentId: 'e', title: 'x' }],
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

// HTML escape over R3 fields: tags in image.alt / asset.label / experiment.title must
// be escaped, never emitted raw.
const escapeModel = {
  ...fixture,
  blocks: [
    {
      blockId: 'blk_image_escape',
      kind: 'image',
      orderKey: '0000000010',
      payload: {
        assetId: 'asset_x',
        alt: '<img-like & "alt">',
        caption: '<caption>',
        status: 'placeholder',
      },
    },
    {
      blockId: 'blk_experiment_escape',
      kind: 'experiment',
      orderKey: '0000000020',
      payload: {
        experimentId: 'exp_x',
        title: '<exp & "title">',
        status: 'planned',
        summary: '<summary>',
      },
    },
  ],
};
const escapedHtml = renderNotionStyleDemoSliceScreen(escapeModel);
assert.match(escapedHtml, /<p data-image-alt>&lt;img-like &amp; &quot;alt&quot;&gt;<\/p>/);
assert.match(escapedHtml, /<p data-image-caption>&lt;caption&gt;<\/p>/);
assert.match(escapedHtml, /<h2 data-experiment-title>&lt;exp &amp; &quot;title&quot;&gt;<\/h2>/);
assert.doesNotMatch(escapedHtml, /<img-like &/);
assert.doesNotMatch(escapedHtml, /<exp &/);
// Even with escape inputs, the forbidden raw descendant elements must never appear.
for (const forbidden of ['<img ', '<picture ', '<source ', '<video ', '<audio ', '<embed ', '<object ', '<iframe ']) {
  assert.ok(!escapedHtml.includes(forbidden));
}

console.log('notion-style-demo-slice-r3-inert-media-metadata=ok');
