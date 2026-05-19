import assert from 'node:assert/strict';
import { renderDesktopHomeScreen } from '../src/desktopHomeRender.mjs';

const model = {
  productName: 'EduOps Desktop',
  uiShell: 'tauri2-webview2-shell',
  adapterModes: ['fake', 'local'],
  liveExternalAction: false,
  directUiFilesystemAccess: false,
  directUiGitAccess: false,
  networkRequestEnabled: false,
  primaryActionLabel: 'Create local course',
  ipcHealthStatus: 'ok',
  appVersion: '0.1.0',
  runtimeBoundary: 'fixture-local',
  evidencePath: 'build/evidence/slice-a/local-skeleton',
  courseId: 'course_eduops-m0_2026-spring',
  auditEventId: 'audit_course_create_req-ui-slice-a-001',
  fakeGitStatus: 'clean',
  fakeGitCheckpoint: 'local_checkpoint',
};

const html = renderDesktopHomeScreen(model);

// Four sections each appear exactly once with data-section markers
for (const sectionName of ['header', 'instructor-panel', 'student-panel', 'diagnostics-panel']) {
  const matches = html.match(new RegExp(`data-section="${sectionName}"`, 'g'));
  assert.strictEqual(
    matches?.length,
    1,
    `expected exactly one data-section="${sectionName}" marker; got ${matches?.length ?? 0}`,
  );
}

// Header has accessible heading with product name
assert.match(html, /<section [^>]*data-section="header"[^>]*aria-label="[^"]+"/);
assert.match(html, /<section [^>]*data-section="header"[\s\S]*?<h1[^>]*>EduOps Desktop<\/h1>/);
assert.match(html, /<section [^>]*data-section="header"[\s\S]*?live_external_action=false/);
assert.match(html, /<section [^>]*data-section="header"[\s\S]*?adapter_modes=fake,local/);
assert.match(html, /<section [^>]*data-section="header"[\s\S]*?ui_shell=tauri2-webview2-shell/);
assert.match(html, /data-no-live-action="true"/);

// Instructor panel has disabled create-local-course button + evidence preview + non-claim for live-GitHub
assert.match(html, /<section [^>]*data-section="instructor-panel"[^>]*aria-label="Instructor panel"/);
assert.match(html, /<section [^>]*data-section="instructor-panel"[\s\S]*?<button [^>]*data-action="create-local-course"/);
assert.match(html, /data-action="create-local-course"[^>]*aria-label="[^"]+"/);
assert.match(html, /data-action="create-local-course"[^>]*aria-disabled="true"/);
assert.match(html, /data-action="create-local-course"[^>]*disabled/);
assert.match(html, /data-action="create-local-course"[^>]*data-state="no-live-action"/);
assert.match(html, /<section [^>]*data-section="instructor-panel"[\s\S]*?course_eduops-m0_2026-spring/);
assert.match(html, /<section [^>]*data-section="instructor-panel"[\s\S]*?audit_course_create_req-ui-slice-a-001/);
assert.match(html, /<section [^>]*data-section="instructor-panel"[\s\S]*?github_mutation_made=false/);
assert.match(html, /<section [^>]*data-section="instructor-panel"[\s\S]*?data-non-claim="live-github-controls"/);

// Student panel has read-only local workspace status placeholders
assert.match(html, /<section [^>]*data-section="student-panel"[^>]*aria-label="Student local workspace status"/);
assert.match(html, /<section [^>]*data-section="student-panel"[\s\S]*?data-state="read-only"/);
assert.match(html, /<section [^>]*data-section="student-panel"[\s\S]*?direct_ui_filesystem_access=false/);
assert.match(html, /<section [^>]*data-section="student-panel"[\s\S]*?direct_ui_git_access=false/);

// Diagnostics panel has IPC health, app version, runtime boundary, evidence path
assert.match(html, /<section [^>]*data-section="diagnostics-panel"[^>]*aria-label="Diagnostics panel"/);
assert.match(html, /<section [^>]*data-section="diagnostics-panel"[\s\S]*?ipc_health=ok/);
assert.match(html, /<section [^>]*data-section="diagnostics-panel"[\s\S]*?app_version=0\.1\.0/);
assert.match(html, /<section [^>]*data-section="diagnostics-panel"[\s\S]*?runtime_boundary=fixture-local/);
assert.match(html, /<section [^>]*data-section="diagnostics-panel"[\s\S]*?evidence_path=build\/evidence\/slice-a\/local-skeleton/);
assert.match(html, /<section [^>]*data-section="diagnostics-panel"[\s\S]*?network_request_enabled=false/);

// No raw URL / PAT / URL-credential / email / git@ substrings in rendered HTML
assert.doesNotMatch(html, /https?:\/\//);
assert.doesNotMatch(html, /git@/);
assert.doesNotMatch(html, /ghp_/i);
assert.doesNotMatch(html, /github_pat_/i);
assert.doesNotMatch(html, /:\/\/[^/\s]*:[^/\s]*@/);
assert.doesNotMatch(html, /[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/);

// `live_external_action=false` literal substring present
assert.match(html, /live_external_action=false/);

// Byte-deterministic across repeated calls with the same model
const html2 = renderDesktopHomeScreen(model);
assert.strictEqual(html, html2, 'expected byte-deterministic render output');

// Defensive: rendering a model with a different productName still passes structural invariants
const alt = renderDesktopHomeScreen({
  ...model,
  productName: 'EduOps Desktop',
  appVersion: '0.1.1',
});
assert.match(alt, /app_version=0\.1\.1/);
for (const sectionName of ['header', 'instructor-panel', 'student-panel', 'diagnostics-panel']) {
  const matches = alt.match(new RegExp(`data-section="${sectionName}"`, 'g'));
  assert.strictEqual(matches?.length, 1, `alt render expected exactly one ${sectionName}`);
}

console.log('desktop-home-render=ok');
