import assert from 'node:assert/strict';
import {
  NOTION_STYLE_DEMO_SCENARIO_FIXTURE_NAMES,
  buildNotionStyleDemoScenarioPreview,
  loadNotionStyleDemoScenarioModel,
} from '../scripts/render-notion-style-demo-scenario.mjs';

const EDITABLE_KINDS = new Set(['heading', 'paragraph']);

function escapeRegExp(value) {
  return String(value).replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

function htmlEscape(value) {
  return String(value)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

function sectionRangeFor(html, kind, blockId, orderKey) {
  // Some inert kinds (image/asset/experiment) carry an additional data-inert="true"
  // attribute after data-order-key; accept any trailing attributes up to the closing `>`.
  const openPrefix = `<section data-block-kind="${htmlEscape(kind)}" data-block-id="${htmlEscape(blockId)}" data-order-key="${htmlEscape(orderKey)}"`;
  const prefixIdx = html.indexOf(openPrefix);
  assert.notStrictEqual(prefixIdx, -1, `${kind} ${blockId}: section open marker not found`);
  const closeIdx = html.indexOf('</section>', prefixIdx);
  assert.notStrictEqual(closeIdx, -1, `${kind} ${blockId}: section close marker not found`);
  return html.slice(prefixIdx, closeIdx + '</section>'.length);
}

let totalEditableBlocks = 0;
let totalNonEditableBlocks = 0;

for (const fixtureName of NOTION_STYLE_DEMO_SCENARIO_FIXTURE_NAMES) {
  const model = loadNotionStyleDemoScenarioModel(fixtureName);
  const preview = buildNotionStyleDemoScenarioPreview(model, {
    sourceFixture: fixtureName,
    editorMode: 'fixture-local-inline-block',
  });

  // Editor-mode marker, status panel, script, and header line are present for every fixture.
  // Anchor the editor-mode marker to the <main> element (the CSS style block contains the
  // same literal text as a selector, so a bare substring check would be too lax).
  assert.ok(
    preview.includes('<main id="notion-style-demo-slice" data-editor-mode="fixture-local-inline-block"'),
    `${fixtureName}: expected editor-mode attribute on the root <main> element`,
  );
  assert.ok(
    preview.includes('<section data-section="fixture-local-editor-status"'),
    `${fixtureName}: expected fixture-local editor status panel`,
  );
  assert.match(preview, /editor_dirty=false/,
    `${fixtureName}: expected initial editor_dirty=false line`);
  assert.match(preview, /fixture_local_edit_preview=true/,
    `${fixtureName}: expected fixture-local edit preview boundary line`);
  assert.match(preview, /<script data-script="fixture-local-inline-block-editor">/,
    `${fixtureName}: expected fixture-local inline-block editor script tag`);
  assert.match(preview, /window\.__eduopsNotionStyleEditableState/,
    `${fixtureName}: expected window.__eduopsNotionStyleEditableState exposure`);
  assert.match(preview, /<textarea[^>]+data-editor-json-output/,
    `${fixtureName}: expected JSON operation preview textarea`);

  // MVP preview header strip surfaces the selected fixture and the editor-mode line.
  assert.ok(
    preview.includes(`<p data-line="mvp-preview-source">source_fixture=${fixtureName}.json</p>`),
    `${fixtureName}: expected header line to surface the selected fixture`,
  );
  assert.match(preview, /<p data-line="mvp-preview-editor-mode">preview_editor_mode=fixture-local-inline-block<\/p>/,
    `${fixtureName}: expected header line to record the preview editor mode`);

  // Per-block invariants: editable kinds get contenteditable+toolbar, other kinds do not.
  for (const block of model.blocks) {
    const sectionHtml = sectionRangeFor(preview, block.kind, block.blockId, block.orderKey);
    const editableIdNeedle = `data-editable-block-id="${htmlEscape(block.blockId)}"`;
    const toolbarIdNeedle = `data-editor-block-id="${htmlEscape(block.blockId)}"`;

    if (EDITABLE_KINDS.has(block.kind)) {
      assert.ok(
        sectionHtml.includes('contenteditable="true"'),
        `${fixtureName}: ${block.kind} block ${block.blockId} must expose a contenteditable text field`,
      );
      assert.ok(
        sectionHtml.includes(editableIdNeedle),
        `${fixtureName}: ${block.kind} block ${block.blockId} must carry data-editable-block-id`,
      );
      assert.ok(
        sectionHtml.includes(toolbarIdNeedle),
        `${fixtureName}: ${block.kind} block ${block.blockId} must carry a fixture-local editor toolbar`,
      );
      assert.ok(
        sectionHtml.includes('data-editor-action="insert-paragraph-after"')
          && sectionHtml.includes('data-editor-action="delete-block"'),
        `${fixtureName}: ${block.kind} block ${block.blockId} must expose insert/delete toolbar actions`,
      );
      totalEditableBlocks += 1;
    } else {
      assert.ok(
        !sectionHtml.includes('contenteditable="true"'),
        `${fixtureName}: ${block.kind} block ${block.blockId} must NOT be contenteditable`,
      );
      assert.ok(
        !sectionHtml.includes(editableIdNeedle),
        `${fixtureName}: ${block.kind} block ${block.blockId} must NOT carry data-editable-block-id`,
      );
      assert.ok(
        !sectionHtml.includes(toolbarIdNeedle),
        `${fixtureName}: ${block.kind} block ${block.blockId} must NOT carry a fixture-local editor toolbar`,
      );
      totalNonEditableBlocks += 1;
    }
  }

  // No raw URL / PAT / URL-credential / email / PEM tokens introduced by the combinator path.
  assert.doesNotMatch(preview, /https?:\/\//, `${fixtureName}: no raw http(s) URL allowed`);
  assert.doesNotMatch(preview, /ghp_/i, `${fixtureName}: no raw GitHub PAT prefix allowed`);
  assert.doesNotMatch(preview, /github_pat_/i, `${fixtureName}: no raw GitHub PAT prefix allowed`);
  assert.doesNotMatch(preview, /:\/\/[^/\s]*:[^/\s]*@/, `${fixtureName}: no URL credential form allowed`);
  assert.doesNotMatch(preview, /[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/,
    `${fixtureName}: no raw email-shaped substring allowed`);
  assert.doesNotMatch(preview, /-----BEGIN/, `${fixtureName}: no PEM-shaped substring allowed`);

  // No-live invariants survive across every named fixture under editable mode.
  assert.match(preview, /data-runtime-boundary="fixture-local"/,
    `${fixtureName}: expected fixture-local runtime boundary marker`);
  assert.match(preview, /data-live-external-action="false"/,
    `${fixtureName}: expected live_external_action=false marker on root main`);

  // Byte-determinism per fixture under editable mode.
  const previewAgain = buildNotionStyleDemoScenarioPreview(model, {
    sourceFixture: fixtureName,
    editorMode: 'fixture-local-inline-block',
  });
  assert.strictEqual(preview, previewAgain,
    `${fixtureName}: editable preview output must be byte-deterministic`);

  // Sanity-check that ordinary (non-editable) preview lacks the editable markers
  // on the <main> element and lacks the runtime fixture-local editor status section.
  // (The CSS style block always contains the editor-mode selector regardless of mode,
  // so the body-level <main>/<section> presence is the meaningful distinction.)
  const nonEditablePreview = buildNotionStyleDemoScenarioPreview(model, { sourceFixture: fixtureName });
  assert.ok(
    !nonEditablePreview.includes('<main id="notion-style-demo-slice" data-editor-mode="fixture-local-inline-block"'),
    `${fixtureName}: non-editable preview must omit the editor-mode attribute on <main>`,
  );
  assert.ok(
    !nonEditablePreview.includes('<section data-section="fixture-local-editor-status"'),
    `${fixtureName}: non-editable preview must omit the runtime fixture-local editor status panel`,
  );
  assert.ok(
    !nonEditablePreview.includes('<script data-script="fixture-local-inline-block-editor">'),
    `${fixtureName}: non-editable preview must omit the fixture-local editor script`,
  );
}

// At least one editable block (baseline heading+paragraph) and at least one
// non-editable block (e.g. baseline checklist/code/table or non-baseline kinds)
// must be exercised across the matrix so the assertions above are meaningful.
assert.ok(totalEditableBlocks > 0, 'expected the combinator matrix to exercise at least one editable block');
assert.ok(totalNonEditableBlocks > 0, 'expected the combinator matrix to exercise at least one non-editable block');

console.log(
  `notion-style-demo-scenario-editable-preview-fixture-combinator=ok fixtures=${NOTION_STYLE_DEMO_SCENARIO_FIXTURE_NAMES.length}`
    + ` editable_blocks=${totalEditableBlocks} non_editable_blocks=${totalNonEditableBlocks}`,
);
