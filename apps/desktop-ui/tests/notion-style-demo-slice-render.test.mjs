import assert from 'node:assert/strict';
import { renderNotionStyleDemoSliceScreen } from '../src/notionStyleDemoSliceRender.mjs';

const model = {
  auditEventId: 'audit_notion_demo_slice_001',
  blocks: [
    {
      blockId: 'blk_heading_001',
      kind: 'heading',
      orderKey: '0000000010',
      payload: { level: 1, text: '실험 보고서 데모' },
    },
    {
      blockId: 'blk_paragraph_001',
      kind: 'paragraph',
      orderKey: '0000000020',
      payload: { text: '이 문서는 fixture-local Notion-style demo slice 입니다.' },
    },
    {
      blockId: 'blk_checklist_001',
      kind: 'checklist',
      orderKey: '0000000030',
      payload: {
        items: [
          { checked: true, text: '캔버스 초기화' },
          { checked: false, text: 'TC-006 롤백 점검' },
        ],
      },
    },
    {
      blockId: 'blk_code_001',
      kind: 'code',
      orderKey: '0000000040',
      payload: {
        language: 'rust',
        lines: [
          'fn main() {',
          '    println!("hello, eduops");',
          '}',
        ],
      },
    },
    {
      blockId: 'blk_table_001',
      kind: 'table',
      orderKey: '0000000050',
      payload: {
        header: ['항목', '값'],
        rows: [
          ['runtime_boundary', 'fixture-local'],
          ['live_external_action', 'false'],
        ],
      },
    },
  ],
  documentId: 'doc_notion_demo_slice_001',
  liveExternalAction: false,
  networkRequestEnabled: false,
  noLiveActionBannerText: '이 화면은 fixture-local 데모 슬라이스이며 외부 작업을 수행하지 않습니다.',
  ownerScope: 'report_templates',
  productName: 'EduOps Desktop',
  runtimeBoundary: 'fixture-local',
  schemaVersion: '0.1.0',
  screenTitle: 'Notion-Style Desktop Demo Slice',
};

const html = renderNotionStyleDemoSliceScreen(model);

// Top wrapper invariants (§4 rule 1)
assert.match(html, /<main id="notion-style-demo-slice"[^>]*data-live-external-action="false"/);
assert.match(html, /<main id="notion-style-demo-slice"[^>]*data-runtime-boundary="fixture-local"/);
assert.match(html, /<main id="notion-style-demo-slice"[^>]*data-owner-scope="report_templates"/);
const closingMain = html.match(/<\/main>/g);
assert.strictEqual(closingMain?.length, 1, 'expected exactly one </main> closing tag');

// Sections present exactly once (§4 rule 2)
for (const sectionName of ['header', 'no-live-action', 'block-stream', 'diagnostics-panel']) {
  const matches = html.match(new RegExp(`data-section="${sectionName}"`, 'g'));
  assert.strictEqual(
    matches?.length,
    1,
    `expected exactly one data-section="${sectionName}" marker; got ${matches?.length ?? 0}`,
  );
}

// Header section (§4 rule 3)
assert.match(html, /<section [^>]*data-section="header"[^>]*aria-label="[^"]+"/);
assert.match(
  html,
  /<section [^>]*data-section="header"[\s\S]*?<h1[^>]*>Notion-Style Desktop Demo Slice<\/h1>/,
);
assert.match(html, /<section [^>]*data-section="header"[\s\S]*?product_name=EduOps Desktop/);
assert.match(html, /<section [^>]*data-section="header"[\s\S]*?schema_version=0\.1\.0/);

// No-live-action banner (§4 rule 4)
assert.match(html, /<section [^>]*data-section="no-live-action"[^>]*role="status"/);
assert.match(html, /<section [^>]*data-section="no-live-action"[^>]*aria-label="[^"]+"/);
assert.match(html, /<section [^>]*data-section="no-live-action"[\s\S]*?live_external_action=false/);
assert.match(html, /<section [^>]*data-section="no-live-action"[\s\S]*?runtime_boundary=fixture-local/);
assert.match(html, /<section [^>]*data-section="no-live-action"[\s\S]*?network_request_enabled=false/);
assert.match(
  html,
  /<section [^>]*data-section="no-live-action"[\s\S]*?이 화면은 fixture-local 데모 슬라이스이며 외부 작업을 수행하지 않습니다\./,
);

// Block stream wrappers (§4 rule 5) - one per block
const blockSectionRe = /<section data-block-kind="[^"]+" data-block-id="[^"]+" data-order-key="[^"]+">/g;
const blockSectionMatches = html.match(blockSectionRe);
assert.strictEqual(blockSectionMatches?.length, 5, 'expected exactly five block wrappers');

// Block order preserved
const orderIdx = (id) => html.indexOf(`data-block-id="${id}"`);
assert.ok(orderIdx('blk_heading_001') < orderIdx('blk_paragraph_001'));
assert.ok(orderIdx('blk_paragraph_001') < orderIdx('blk_checklist_001'));
assert.ok(orderIdx('blk_checklist_001') < orderIdx('blk_code_001'));
assert.ok(orderIdx('blk_code_001') < orderIdx('blk_table_001'));

// Heading
assert.match(
  html,
  /<section data-block-kind="heading" data-block-id="blk_heading_001"[^>]*>\s*<h1[^>]*>실험 보고서 데모<\/h1>\s*<\/section>/,
);

// Paragraph
assert.match(
  html,
  /<section data-block-kind="paragraph" data-block-id="blk_paragraph_001"[^>]*>\s*<p[^>]*>이 문서는 fixture-local Notion-style demo slice 입니다\.<\/p>\s*<\/section>/,
);

// Checklist
assert.match(html, /<ul data-block-kind="checklist"[^>]*>/);
assert.match(html, /<li[^>]*aria-checked="true"[^>]*>\[x\] 캔버스 초기화<\/li>/);
assert.match(html, /<li[^>]*aria-checked="false"[^>]*>\[ \] TC-006 롤백 점검<\/li>/);

// Code
assert.match(html, /<pre data-block-kind="code" data-language="rust"[^>]*>\s*<code>/);
assert.match(html, /<span data-line>fn main\(\) \{<\/span>/);
assert.match(html, /<span data-line>    println!\(&quot;hello, eduops&quot;\);<\/span>/);
assert.match(html, /<span data-line>\}<\/span>/);

// Table
assert.match(html, /<table data-block-kind="table"[^>]*>/);
assert.match(html, /<thead>\s*<tr>\s*<th>항목<\/th>\s*<th>값<\/th>\s*<\/tr>\s*<\/thead>/);
assert.match(html, /<tbody>[\s\S]*?<tr>\s*<td>runtime_boundary<\/td>\s*<td>fixture-local<\/td>\s*<\/tr>/);
assert.match(html, /<tbody>[\s\S]*?<tr>\s*<td>live_external_action<\/td>\s*<td>false<\/td>\s*<\/tr>/);

// Diagnostics panel (§4 rule 6)
assert.match(html, /<section [^>]*data-section="diagnostics-panel"[^>]*aria-label="[^"]+"/);
assert.match(html, /<section [^>]*data-section="diagnostics-panel"[\s\S]*?document_id=doc_notion_demo_slice_001/);
assert.match(html, /<section [^>]*data-section="diagnostics-panel"[\s\S]*?owner_scope=report_templates/);
assert.match(html, /<section [^>]*data-section="diagnostics-panel"[\s\S]*?audit_event_id=audit_notion_demo_slice_001/);
assert.match(html, /<section [^>]*data-section="diagnostics-panel"[\s\S]*?block_count=5/);
assert.match(html, /<section [^>]*data-section="diagnostics-panel"[\s\S]*?runtime_boundary=fixture-local/);

// HTML escape (§4 rule 7): escaping check via model containing < > & "
const escapeModel = {
  ...model,
  blocks: [
    {
      blockId: 'blk_paragraph_escape',
      kind: 'paragraph',
      orderKey: '0000000010',
      payload: { text: '<script>alert("xss")</script> & ampersand' },
    },
  ],
  screenTitle: '<demo & "title">',
};
const escaped = renderNotionStyleDemoSliceScreen(escapeModel);
assert.match(escaped, /<h1[^>]*>&lt;demo &amp; &quot;title&quot;&gt;<\/h1>/);
assert.match(escaped, /&lt;script&gt;alert\(&quot;xss&quot;\)&lt;\/script&gt; &amp; ampersand/);
assert.doesNotMatch(escaped, /<script>alert/);

// No raw URL / PAT / email substrings (§4 rule 9)
assert.doesNotMatch(html, /https?:\/\//);
assert.doesNotMatch(html, /ghp_/i);
assert.doesNotMatch(html, /github_pat_/i);
assert.doesNotMatch(html, /:\/\/[^/\s]*:[^/\s]*@/);
assert.doesNotMatch(html, /[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/);
assert.doesNotMatch(html, /-----BEGIN/);

// `live_external_action=false` literal substring present (§4 rule 10)
assert.match(html, /live_external_action=false/);

// Determinism (§4 rule 8)
const html2 = renderNotionStyleDemoSliceScreen(model);
assert.strictEqual(html, html2, 'expected byte-deterministic render output');

// §5 validation: closed-key envelope (NOTION_DEMO_SLICE_UNKNOWN_KEY)
assert.throws(
  () => renderNotionStyleDemoSliceScreen({ ...model, extraKey: 'x' }),
  /NOTION_DEMO_SLICE_UNKNOWN_KEY/,
);

// §5 validation: missing required key
const { auditEventId: _omit, ...withoutAudit } = model;
assert.throws(
  () => renderNotionStyleDemoSliceScreen(withoutAudit),
  /NOTION_DEMO_SLICE_REQUIRED_KEY_MISSING/,
);

// §5 validation: unsupported token (ownerScope)
assert.throws(
  () => renderNotionStyleDemoSliceScreen({ ...model, ownerScope: 'illegal_scope' }),
  /NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN/,
);

// §5 validation: unsupported token (kind) — use a token never admitted by any
// `EDUOPS-DEC-NOTION-STYLE-DEMO-SLICE-R*` cycle (R1 baseline / R2 extended text-only /
// R3 inert metadata-only are all enumerated by name in the spec; this token is not).
assert.throws(
  () =>
    renderNotionStyleDemoSliceScreen({
      ...model,
      blocks: [
        {
          blockId: 'blk_bad',
          kind: 'definitely_unsupported_kind_for_test',
          orderKey: '0000000010',
          payload: { text: 'x' },
        },
      ],
    }),
  /NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN/,
);

// §5 validation: no-live invariant violation (liveExternalAction)
assert.throws(
  () => renderNotionStyleDemoSliceScreen({ ...model, liveExternalAction: true }),
  /NOTION_DEMO_SLICE_NO_LIVE_INVARIANT_VIOLATED/,
);

// §5 validation: no-live invariant violation (networkRequestEnabled)
assert.throws(
  () => renderNotionStyleDemoSliceScreen({ ...model, networkRequestEnabled: true }),
  /NOTION_DEMO_SLICE_NO_LIVE_INVARIANT_VIOLATED/,
);

// §5 validation: runtime boundary violation
assert.throws(
  () => renderNotionStyleDemoSliceScreen({ ...model, runtimeBoundary: 'live-tauri' }),
  /NOTION_DEMO_SLICE_RUNTIME_BOUNDARY_VIOLATED/,
);

// §5 validation: unsupported schema version
assert.throws(
  () => renderNotionStyleDemoSliceScreen({ ...model, schemaVersion: '0.2.0' }),
  /NOTION_DEMO_SLICE_UNSUPPORTED_SCHEMA_VERSION/,
);

// §5 validation: redaction scan rejects PAT prefix
assert.throws(
  () => renderNotionStyleDemoSliceScreen({ ...model, screenTitle: 'ghp_abc123def456' }),
  /NOTION_DEMO_SLICE_RAW_SECRET_REJECTED/,
);

// §5 validation: redaction scan rejects URL credential form
assert.throws(
  () =>
    renderNotionStyleDemoSliceScreen({
      ...model,
      noLiveActionBannerText: 'visit https://user:token@example.com/repo',
    }),
  /NOTION_DEMO_SLICE_RAW_SECRET_REJECTED/,
);

// §5 validation: redaction scan rejects raw email
assert.throws(
  () => renderNotionStyleDemoSliceScreen({ ...model, documentId: 'someone@example.com' }),
  /NOTION_DEMO_SLICE_RAW_SECRET_REJECTED/,
);

// §5 validation: redaction scan rejects SSH PEM blob
assert.throws(
  () =>
    renderNotionStyleDemoSliceScreen({
      ...model,
      blocks: [
        {
          blockId: 'blk_paragraph_pem',
          kind: 'paragraph',
          orderKey: '0000000010',
          payload: { text: '-----BEGIN OPENSSH PRIVATE KEY-----' },
        },
      ],
    }),
  /NOTION_DEMO_SLICE_RAW_SECRET_REJECTED/,
);

// §5 validation: redaction scan rejects raw HTTPS URL
assert.throws(
  () =>
    renderNotionStyleDemoSliceScreen({
      ...model,
      blocks: [
        {
          blockId: 'blk_paragraph_url',
          kind: 'paragraph',
          orderKey: '0000000010',
          payload: { text: 'see https://github.com/example/repo' },
        },
      ],
    }),
  /NOTION_DEMO_SLICE_RAW_SECRET_REJECTED/,
);

// §5 validation: block payload mismatch with kind
assert.throws(
  () =>
    renderNotionStyleDemoSliceScreen({
      ...model,
      blocks: [
        {
          blockId: 'blk_bad_payload',
          kind: 'heading',
          orderKey: '0000000010',
          payload: { text: 'missing level' },
        },
      ],
    }),
  /NOTION_DEMO_SLICE_KIND_PAYLOAD_MISMATCH/,
);

// §5 validation: heading level range
assert.throws(
  () =>
    renderNotionStyleDemoSliceScreen({
      ...model,
      blocks: [
        {
          blockId: 'blk_heading_oor',
          kind: 'heading',
          orderKey: '0000000010',
          payload: { level: 7, text: 'too deep' },
        },
      ],
    }),
  /NOTION_DEMO_SLICE_HEADING_LEVEL_OUT_OF_RANGE/,
);

// §5 validation: unknown block key
assert.throws(
  () =>
    renderNotionStyleDemoSliceScreen({
      ...model,
      blocks: [
        {
          blockId: 'blk_bad',
          kind: 'paragraph',
          orderKey: '0000000010',
          payload: { text: 'x' },
          extraKey: 'nope',
        },
      ],
    }),
  /NOTION_DEMO_SLICE_UNKNOWN_KEY/,
);

// §5 validation: unknown payload key
assert.throws(
  () =>
    renderNotionStyleDemoSliceScreen({
      ...model,
      blocks: [
        {
          blockId: 'blk_paragraph_unknownkey',
          kind: 'paragraph',
          orderKey: '0000000010',
          payload: { text: 'ok', extraKey: 'nope' },
        },
      ],
    }),
  /NOTION_DEMO_SLICE_UNKNOWN_KEY/,
);

console.log('notion-style-demo-slice-render=ok');
