const SCHEMA_VERSION = '0.1.0';

const OWNER_SCOPE_TOKENS = new Set([
  'assignment',
  'workspace',
  'knowledge',
  'report_templates',
]);

const BLOCK_KIND_TOKENS = new Set([
  'heading',
  'paragraph',
  'checklist',
  'code',
  'table',
  'mermaid',
  'decision',
  'reflection',
  'report-placeholder',
  'reference',
  'image',
  'asset',
  'experiment',
]);

const DECISION_STATUS_TOKENS = new Set([
  'proposed',
  'accepted',
  'rejected',
  'superseded',
]);

const MEDIA_STATUS_TOKENS = new Set([
  'placeholder',
  'pending-asset-authority',
  'redacted',
]);

const ASSET_MEDIA_KIND_TOKENS = new Set([
  'pdf',
  'document',
  'spreadsheet',
  'archive',
  'other',
]);

const EXPERIMENT_STATUS_TOKENS = new Set([
  'planned',
  'running',
  'completed',
  'abandoned',
]);

const INERT_KIND_TOKENS = new Set(['image', 'asset', 'experiment']);

const MODEL_REQUIRED_KEYS = [
  'auditEventId',
  'blocks',
  'documentId',
  'liveExternalAction',
  'networkRequestEnabled',
  'noLiveActionBannerText',
  'ownerScope',
  'productName',
  'runtimeBoundary',
  'schemaVersion',
  'screenTitle',
];
const MODEL_KEY_SET = new Set(MODEL_REQUIRED_KEYS);

const BLOCK_REQUIRED_KEYS = ['blockId', 'kind', 'orderKey', 'payload'];
const BLOCK_KEY_SET = new Set(BLOCK_REQUIRED_KEYS);

const PAYLOAD_KEYS_BY_KIND = {
  heading: ['level', 'text'],
  paragraph: ['text'],
  checklist: ['items'],
  code: ['language', 'lines'],
  table: ['header', 'rows'],
  mermaid: ['source'],
  decision: ['title', 'status', 'summary'],
  reflection: ['prompt', 'body'],
  'report-placeholder': ['label', 'placeholder'],
  reference: ['label', 'target'],
  image: ['assetId', 'alt', 'caption', 'status'],
  asset: ['assetId', 'label', 'mediaKind', 'status'],
  experiment: ['experimentId', 'title', 'status', 'summary'],
};

const CHECKLIST_ITEM_KEYS = new Set(['checked', 'text']);

const RAW_PAT_PREFIX = /(^|\b)(ghp_|github_pat_)[A-Za-z0-9_]+/;
const URL_CREDENTIAL_FORM = /:\/\/[^/\s]*:[^@\s]+@/;
const RAW_URL_FORM = /https?:\/\/[A-Za-z0-9._~-]/;
const RAW_SSH_URL_FORM = /(^|\s)ssh:\/\//;
const EMAIL_LIKE = /[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/;
const SSH_PEM_BLOB = /-----BEGIN[ A-Z]+PRIVATE KEY-----/;

function fail(code) {
  throw new Error(code);
}

function htmlEscape(value) {
  return String(value)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

function scanForRawSecret(value) {
  if (typeof value !== 'string') return;
  if (RAW_PAT_PREFIX.test(value)) fail('NOTION_DEMO_SLICE_RAW_SECRET_REJECTED');
  if (URL_CREDENTIAL_FORM.test(value)) fail('NOTION_DEMO_SLICE_RAW_SECRET_REJECTED');
  if (RAW_URL_FORM.test(value)) fail('NOTION_DEMO_SLICE_RAW_SECRET_REJECTED');
  if (RAW_SSH_URL_FORM.test(value)) fail('NOTION_DEMO_SLICE_RAW_SECRET_REJECTED');
  if (EMAIL_LIKE.test(value)) fail('NOTION_DEMO_SLICE_RAW_SECRET_REJECTED');
  if (SSH_PEM_BLOB.test(value)) fail('NOTION_DEMO_SLICE_RAW_SECRET_REJECTED');
}

function assertClosedKeys(obj, allowedSet) {
  for (const k of Object.keys(obj)) {
    if (!allowedSet.has(k)) fail('NOTION_DEMO_SLICE_UNKNOWN_KEY');
  }
}

function assertRequiredKeys(obj, requiredKeys) {
  for (const k of requiredKeys) {
    if (!Object.prototype.hasOwnProperty.call(obj, k)) {
      fail('NOTION_DEMO_SLICE_REQUIRED_KEY_MISSING');
    }
  }
}

function assertString(value) {
  if (typeof value !== 'string') fail('NOTION_DEMO_SLICE_KIND_PAYLOAD_MISMATCH');
}

function assertBoolean(value) {
  if (typeof value !== 'boolean') fail('NOTION_DEMO_SLICE_KIND_PAYLOAD_MISMATCH');
}

function validatePayload(block) {
  const { kind, payload } = block;
  if (payload === null || typeof payload !== 'object' || Array.isArray(payload)) {
    fail('NOTION_DEMO_SLICE_KIND_PAYLOAD_MISMATCH');
  }
  const required = PAYLOAD_KEYS_BY_KIND[kind];
  const allowedSet = new Set(required);
  assertClosedKeys(payload, allowedSet);
  for (const k of required) {
    if (!Object.prototype.hasOwnProperty.call(payload, k)) {
      fail('NOTION_DEMO_SLICE_KIND_PAYLOAD_MISMATCH');
    }
  }

  switch (kind) {
    case 'heading': {
      if (!Number.isInteger(payload.level)) fail('NOTION_DEMO_SLICE_KIND_PAYLOAD_MISMATCH');
      if (payload.level < 1 || payload.level > 6) {
        fail('NOTION_DEMO_SLICE_HEADING_LEVEL_OUT_OF_RANGE');
      }
      assertString(payload.text);
      scanForRawSecret(payload.text);
      break;
    }
    case 'paragraph': {
      assertString(payload.text);
      scanForRawSecret(payload.text);
      break;
    }
    case 'checklist': {
      if (!Array.isArray(payload.items)) fail('NOTION_DEMO_SLICE_KIND_PAYLOAD_MISMATCH');
      for (const item of payload.items) {
        if (item === null || typeof item !== 'object' || Array.isArray(item)) {
          fail('NOTION_DEMO_SLICE_KIND_PAYLOAD_MISMATCH');
        }
        assertClosedKeys(item, CHECKLIST_ITEM_KEYS);
        assertRequiredKeys(item, ['checked', 'text']);
        assertBoolean(item.checked);
        assertString(item.text);
        scanForRawSecret(item.text);
      }
      break;
    }
    case 'code': {
      assertString(payload.language);
      scanForRawSecret(payload.language);
      if (!Array.isArray(payload.lines)) fail('NOTION_DEMO_SLICE_KIND_PAYLOAD_MISMATCH');
      for (const line of payload.lines) {
        assertString(line);
        scanForRawSecret(line);
      }
      break;
    }
    case 'table': {
      if (!Array.isArray(payload.header)) fail('NOTION_DEMO_SLICE_KIND_PAYLOAD_MISMATCH');
      for (const cell of payload.header) {
        assertString(cell);
        scanForRawSecret(cell);
      }
      if (!Array.isArray(payload.rows)) fail('NOTION_DEMO_SLICE_KIND_PAYLOAD_MISMATCH');
      for (const row of payload.rows) {
        if (!Array.isArray(row)) fail('NOTION_DEMO_SLICE_KIND_PAYLOAD_MISMATCH');
        for (const cell of row) {
          assertString(cell);
          scanForRawSecret(cell);
        }
      }
      break;
    }
    case 'mermaid': {
      assertString(payload.source);
      scanForRawSecret(payload.source);
      break;
    }
    case 'decision': {
      assertString(payload.title);
      scanForRawSecret(payload.title);
      assertString(payload.status);
      if (!DECISION_STATUS_TOKENS.has(payload.status)) {
        fail('NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN');
      }
      assertString(payload.summary);
      scanForRawSecret(payload.summary);
      break;
    }
    case 'reflection': {
      assertString(payload.prompt);
      scanForRawSecret(payload.prompt);
      assertString(payload.body);
      scanForRawSecret(payload.body);
      break;
    }
    case 'report-placeholder': {
      assertString(payload.label);
      scanForRawSecret(payload.label);
      assertString(payload.placeholder);
      scanForRawSecret(payload.placeholder);
      break;
    }
    case 'reference': {
      assertString(payload.label);
      scanForRawSecret(payload.label);
      assertString(payload.target);
      scanForRawSecret(payload.target);
      break;
    }
    case 'image': {
      assertString(payload.assetId);
      scanForRawSecret(payload.assetId);
      assertString(payload.alt);
      scanForRawSecret(payload.alt);
      assertString(payload.caption);
      scanForRawSecret(payload.caption);
      assertString(payload.status);
      if (!MEDIA_STATUS_TOKENS.has(payload.status)) {
        fail('NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN');
      }
      break;
    }
    case 'asset': {
      assertString(payload.assetId);
      scanForRawSecret(payload.assetId);
      assertString(payload.label);
      scanForRawSecret(payload.label);
      assertString(payload.mediaKind);
      if (!ASSET_MEDIA_KIND_TOKENS.has(payload.mediaKind)) {
        fail('NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN');
      }
      assertString(payload.status);
      if (!MEDIA_STATUS_TOKENS.has(payload.status)) {
        fail('NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN');
      }
      break;
    }
    case 'experiment': {
      assertString(payload.experimentId);
      scanForRawSecret(payload.experimentId);
      assertString(payload.title);
      scanForRawSecret(payload.title);
      assertString(payload.status);
      if (!EXPERIMENT_STATUS_TOKENS.has(payload.status)) {
        fail('NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN');
      }
      assertString(payload.summary);
      scanForRawSecret(payload.summary);
      break;
    }
    default:
      fail('NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN');
  }
}

function validateBlock(block) {
  if (block === null || typeof block !== 'object' || Array.isArray(block)) {
    fail('NOTION_DEMO_SLICE_KIND_PAYLOAD_MISMATCH');
  }
  assertClosedKeys(block, BLOCK_KEY_SET);
  assertRequiredKeys(block, BLOCK_REQUIRED_KEYS);
  assertString(block.blockId);
  scanForRawSecret(block.blockId);
  assertString(block.orderKey);
  scanForRawSecret(block.orderKey);
  if (typeof block.kind !== 'string' || !BLOCK_KIND_TOKENS.has(block.kind)) {
    fail('NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN');
  }
  validatePayload(block);
}

function validateModel(model) {
  if (model === null || typeof model !== 'object' || Array.isArray(model)) {
    fail('NOTION_DEMO_SLICE_REQUIRED_KEY_MISSING');
  }
  assertClosedKeys(model, MODEL_KEY_SET);
  assertRequiredKeys(model, MODEL_REQUIRED_KEYS);

  assertString(model.auditEventId);
  scanForRawSecret(model.auditEventId);
  assertString(model.documentId);
  scanForRawSecret(model.documentId);
  assertString(model.noLiveActionBannerText);
  scanForRawSecret(model.noLiveActionBannerText);
  assertString(model.productName);
  scanForRawSecret(model.productName);
  assertString(model.screenTitle);
  scanForRawSecret(model.screenTitle);

  if (typeof model.ownerScope !== 'string' || !OWNER_SCOPE_TOKENS.has(model.ownerScope)) {
    fail('NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN');
  }

  if (model.liveExternalAction !== false || model.networkRequestEnabled !== false) {
    fail('NOTION_DEMO_SLICE_NO_LIVE_INVARIANT_VIOLATED');
  }

  if (model.runtimeBoundary !== 'fixture-local') {
    fail('NOTION_DEMO_SLICE_RUNTIME_BOUNDARY_VIOLATED');
  }

  if (model.schemaVersion !== SCHEMA_VERSION) {
    fail('NOTION_DEMO_SLICE_UNSUPPORTED_SCHEMA_VERSION');
  }

  if (!Array.isArray(model.blocks)) {
    fail('NOTION_DEMO_SLICE_KIND_PAYLOAD_MISMATCH');
  }
  for (const block of model.blocks) {
    validateBlock(block);
  }
}

function renderHeaderSection(model, escaped) {
  return [
    '<section data-section="header" aria-label="Notion-style demo slice header">',
    `  <h1>${escaped.screenTitle}</h1>`,
    `  <p data-line="product-name">product_name=${escaped.productName}</p>`,
    `  <p data-line="schema-version">schema_version=${escaped.schemaVersion}</p>`,
    '</section>',
  ].join('\n');
}

function renderNoLiveActionSection(model, escaped) {
  return [
    '<section data-section="no-live-action" role="status" aria-label="No live action notice" data-no-live-action="true">',
    `  <p data-line="banner">${escaped.noLiveActionBannerText}</p>`,
    `  <p data-line="live-external-action">live_external_action=false</p>`,
    `  <p data-line="runtime-boundary">runtime_boundary=fixture-local</p>`,
    `  <p data-line="network-request-enabled">network_request_enabled=false</p>`,
    '</section>',
  ].join('\n');
}

function renderHeadingBlock(block) {
  const level = block.payload.level;
  return [
    `<section data-block-kind="heading" data-block-id="${htmlEscape(block.blockId)}" data-order-key="${htmlEscape(block.orderKey)}">`,
    `  <h${level}>${htmlEscape(block.payload.text)}</h${level}>`,
    '</section>',
  ].join('\n');
}

function renderParagraphBlock(block) {
  return [
    `<section data-block-kind="paragraph" data-block-id="${htmlEscape(block.blockId)}" data-order-key="${htmlEscape(block.orderKey)}">`,
    `  <p data-block-text>${htmlEscape(block.payload.text)}</p>`,
    '</section>',
  ].join('\n');
}

function renderChecklistBlock(block) {
  const items = block.payload.items
    .map((item) => {
      const glyph = item.checked ? '[x]' : '[ ]';
      const checkedAttr = item.checked ? 'true' : 'false';
      return `    <li data-checklist-item aria-checked="${checkedAttr}">${glyph} ${htmlEscape(item.text)}</li>`;
    })
    .join('\n');
  return [
    `<section data-block-kind="checklist" data-block-id="${htmlEscape(block.blockId)}" data-order-key="${htmlEscape(block.orderKey)}">`,
    `  <ul data-block-kind="checklist" aria-label="Checklist block">`,
    items,
    '  </ul>',
    '</section>',
  ].join('\n');
}

function renderCodeBlock(block) {
  const lang = htmlEscape(block.payload.language);
  const lines = block.payload.lines
    .map((line) => `    <span data-line>${htmlEscape(line)}</span>`)
    .join('\n');
  return [
    `<section data-block-kind="code" data-block-id="${htmlEscape(block.blockId)}" data-order-key="${htmlEscape(block.orderKey)}">`,
    `  <pre data-block-kind="code" data-language="${lang}">`,
    '    <code>',
    lines,
    '    </code>',
    '  </pre>',
    '</section>',
  ].join('\n');
}

function renderTableBlock(block) {
  const header = block.payload.header
    .map((cell) => `      <th>${htmlEscape(cell)}</th>`)
    .join('\n');
  const rows = block.payload.rows
    .map((row) => {
      const cells = row.map((cell) => `      <td>${htmlEscape(cell)}</td>`).join('\n');
      return `    <tr>\n${cells}\n    </tr>`;
    })
    .join('\n');
  return [
    `<section data-block-kind="table" data-block-id="${htmlEscape(block.blockId)}" data-order-key="${htmlEscape(block.orderKey)}">`,
    `  <table data-block-kind="table" aria-label="Table block">`,
    '    <thead>',
    '    <tr>',
    header,
    '    </tr>',
    '    </thead>',
    '    <tbody>',
    rows,
    '    </tbody>',
    '  </table>',
    '</section>',
  ].join('\n');
}

function renderMermaidBlock(block) {
  return [
    `<section data-block-kind="mermaid" data-block-id="${htmlEscape(block.blockId)}" data-order-key="${htmlEscape(block.orderKey)}">`,
    '  <pre data-block-kind="mermaid" data-inert="true">',
    `    <code>${htmlEscape(block.payload.source)}</code>`,
    '  </pre>',
    '</section>',
  ].join('\n');
}

function renderDecisionBlock(block) {
  const { title, status, summary } = block.payload;
  return [
    `<section data-block-kind="decision" data-block-id="${htmlEscape(block.blockId)}" data-order-key="${htmlEscape(block.orderKey)}">`,
    `  <h2 data-decision-title>${htmlEscape(title)}</h2>`,
    `  <p data-decision-status>decision_status=${htmlEscape(status)}</p>`,
    `  <p data-decision-summary>${htmlEscape(summary)}</p>`,
    '</section>',
  ].join('\n');
}

function renderReflectionBlock(block) {
  const { prompt, body } = block.payload;
  return [
    `<section data-block-kind="reflection" data-block-id="${htmlEscape(block.blockId)}" data-order-key="${htmlEscape(block.orderKey)}">`,
    `  <p data-reflection-prompt>${htmlEscape(prompt)}</p>`,
    `  <p data-reflection-body>${htmlEscape(body)}</p>`,
    '</section>',
  ].join('\n');
}

function renderReportPlaceholderBlock(block) {
  const { label, placeholder } = block.payload;
  return [
    `<section data-block-kind="report-placeholder" data-block-id="${htmlEscape(block.blockId)}" data-order-key="${htmlEscape(block.orderKey)}">`,
    `  <p data-report-placeholder-label>${htmlEscape(label)}</p>`,
    `  <p data-report-placeholder-text>${htmlEscape(placeholder)}</p>`,
    '</section>',
  ].join('\n');
}

function renderReferenceBlock(block) {
  const { label, target } = block.payload;
  return [
    `<section data-block-kind="reference" data-block-id="${htmlEscape(block.blockId)}" data-order-key="${htmlEscape(block.orderKey)}">`,
    `  <p data-reference-label>${htmlEscape(label)}</p>`,
    `  <p data-reference-target>reference_target=${htmlEscape(target)}</p>`,
    '</section>',
  ].join('\n');
}

function renderImageBlock(block) {
  const { assetId, alt, caption, status } = block.payload;
  return [
    `<section data-block-kind="image" data-block-id="${htmlEscape(block.blockId)}" data-order-key="${htmlEscape(block.orderKey)}" data-inert="true">`,
    `  <p data-image-asset-id>image_asset_id=${htmlEscape(assetId)}</p>`,
    `  <p data-image-alt>${htmlEscape(alt)}</p>`,
    `  <p data-image-caption>${htmlEscape(caption)}</p>`,
    `  <p data-image-status>image_status=${htmlEscape(status)}</p>`,
    '</section>',
  ].join('\n');
}

function renderAssetBlock(block) {
  const { assetId, label, mediaKind, status } = block.payload;
  return [
    `<section data-block-kind="asset" data-block-id="${htmlEscape(block.blockId)}" data-order-key="${htmlEscape(block.orderKey)}" data-inert="true">`,
    `  <p data-asset-id>asset_id=${htmlEscape(assetId)}</p>`,
    `  <p data-asset-label>${htmlEscape(label)}</p>`,
    `  <p data-asset-media-kind>asset_media_kind=${htmlEscape(mediaKind)}</p>`,
    `  <p data-asset-status>asset_status=${htmlEscape(status)}</p>`,
    '</section>',
  ].join('\n');
}

function renderExperimentBlock(block) {
  const { experimentId, title, status, summary } = block.payload;
  return [
    `<section data-block-kind="experiment" data-block-id="${htmlEscape(block.blockId)}" data-order-key="${htmlEscape(block.orderKey)}" data-inert="true">`,
    `  <h2 data-experiment-title>${htmlEscape(title)}</h2>`,
    `  <p data-experiment-id>experiment_id=${htmlEscape(experimentId)}</p>`,
    `  <p data-experiment-status>experiment_status=${htmlEscape(status)}</p>`,
    `  <p data-experiment-summary>${htmlEscape(summary)}</p>`,
    '</section>',
  ].join('\n');
}

function renderBlock(block) {
  switch (block.kind) {
    case 'heading':
      return renderHeadingBlock(block);
    case 'paragraph':
      return renderParagraphBlock(block);
    case 'checklist':
      return renderChecklistBlock(block);
    case 'code':
      return renderCodeBlock(block);
    case 'table':
      return renderTableBlock(block);
    case 'mermaid':
      return renderMermaidBlock(block);
    case 'decision':
      return renderDecisionBlock(block);
    case 'reflection':
      return renderReflectionBlock(block);
    case 'report-placeholder':
      return renderReportPlaceholderBlock(block);
    case 'reference':
      return renderReferenceBlock(block);
    case 'image':
      return renderImageBlock(block);
    case 'asset':
      return renderAssetBlock(block);
    case 'experiment':
      return renderExperimentBlock(block);
    default:
      return fail('NOTION_DEMO_SLICE_UNSUPPORTED_TOKEN');
  }
}

function renderBlockStreamSection(model) {
  const blocks = model.blocks.map(renderBlock).join('\n');
  return [
    '<section data-section="block-stream" aria-label="Notion-style demo slice block stream">',
    blocks,
    '</section>',
  ].join('\n');
}

function renderDiagnosticsSection(model, escaped) {
  return [
    '<section data-section="diagnostics-panel" aria-label="Demo slice diagnostics panel">',
    '  <dl>',
    `    <dt>document_id</dt><dd>document_id=${escaped.documentId}</dd>`,
    `    <dt>owner_scope</dt><dd>owner_scope=${escaped.ownerScope}</dd>`,
    `    <dt>audit_event_id</dt><dd>audit_event_id=${escaped.auditEventId}</dd>`,
    `    <dt>block_count</dt><dd>block_count=${model.blocks.length}</dd>`,
    `    <dt>runtime_boundary</dt><dd>runtime_boundary=fixture-local</dd>`,
    '  </dl>',
    '</section>',
  ].join('\n');
}

export function renderNotionStyleDemoSliceScreen(model) {
  validateModel(model);

  const escaped = {
    auditEventId: htmlEscape(model.auditEventId),
    documentId: htmlEscape(model.documentId),
    noLiveActionBannerText: htmlEscape(model.noLiveActionBannerText),
    ownerScope: htmlEscape(model.ownerScope),
    productName: htmlEscape(model.productName),
    schemaVersion: htmlEscape(model.schemaVersion),
    screenTitle: htmlEscape(model.screenTitle),
  };

  return [
    `<main id="notion-style-demo-slice" data-live-external-action="false" data-runtime-boundary="fixture-local" data-owner-scope="${escaped.ownerScope}">`,
    renderHeaderSection(model, escaped),
    renderNoLiveActionSection(model, escaped),
    renderBlockStreamSection(model),
    renderDiagnosticsSection(model, escaped),
    '</main>',
  ].join('\n');
}
