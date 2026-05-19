function htmlEscape(value) {
  return String(value)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

function renderHeaderSection(model, escaped) {
  return [
    '<section data-section="header" aria-label="Desktop home header" data-no-live-action="true">',
    `  <h1 data-product-name="${escaped.productName}">${escaped.productName}</h1>`,
    `  <p data-line="ui-shell">ui_shell=${escaped.uiShell}</p>`,
    `  <p data-line="adapter-modes">adapter_modes=${escaped.adapterModes}</p>`,
    `  <p data-line="live-external-action">live_external_action=${model.liveExternalAction}</p>`,
    '</section>',
  ].join('\n');
}

function renderInstructorSection(model, escaped) {
  return [
    '<section data-section="instructor-panel" aria-label="Instructor panel">',
    '  <h2>Instructor</h2>',
    [
      '  <button type="button"',
      ' data-action="create-local-course"',
      ` aria-label="${escaped.primaryActionLabel} (fixture-local, no live action)"`,
      ' aria-disabled="true"',
      ' disabled',
      ' data-state="no-live-action"',
      `>${escaped.primaryActionLabel}</button>`,
    ].join(''),
    '  <dl aria-label="SLICE-A local evidence preview">',
    `    <dt>course_id</dt><dd>${escaped.courseId}</dd>`,
    `    <dt>audit_event_id</dt><dd>${escaped.auditEventId}</dd>`,
    `    <dt>fake_git_status</dt><dd>${escaped.fakeGitStatus}</dd>`,
    `    <dt>fake_git_checkpoint</dt><dd>${escaped.fakeGitCheckpoint}</dd>`,
    '  </dl>',
    '  <p data-non-claim="live-github-controls">Live GitHub controls are not provided by this fixture-local shell; github_mutation_made=false.</p>',
    '</section>',
  ].join('\n');
}

function renderStudentSection(model) {
  return [
    '<section data-section="student-panel" aria-label="Student local workspace status">',
    '  <h2>Student</h2>',
    `  <p data-state="read-only">Local workspace status: read-only placeholder.</p>`,
    `  <p data-line="direct-ui-filesystem-access">direct_ui_filesystem_access=${model.directUiFilesystemAccess}</p>`,
    `  <p data-line="direct-ui-git-access">direct_ui_git_access=${model.directUiGitAccess}</p>`,
    '</section>',
  ].join('\n');
}

function renderDiagnosticsSection(model, escaped) {
  return [
    '<section data-section="diagnostics-panel" aria-label="Diagnostics panel">',
    '  <h2>Diagnostics</h2>',
    '  <dl>',
    `    <dt>ipc_health</dt><dd>ipc_health=${escaped.ipcHealthStatus}</dd>`,
    `    <dt>app_version</dt><dd>app_version=${escaped.appVersion}</dd>`,
    `    <dt>runtime_boundary</dt><dd>runtime_boundary=${escaped.runtimeBoundary}</dd>`,
    `    <dt>evidence_path</dt><dd>evidence_path=${escaped.evidencePath}</dd>`,
    `    <dt>network_request_enabled</dt><dd>network_request_enabled=${model.networkRequestEnabled}</dd>`,
    '  </dl>',
    '</section>',
  ].join('\n');
}

export function renderDesktopHomeScreen(model) {
  const escaped = {
    productName: htmlEscape(model.productName),
    uiShell: htmlEscape(model.uiShell),
    adapterModes: htmlEscape(model.adapterModes.join(',')),
    primaryActionLabel: htmlEscape(model.primaryActionLabel),
    ipcHealthStatus: htmlEscape(model.ipcHealthStatus),
    appVersion: htmlEscape(model.appVersion),
    runtimeBoundary: htmlEscape(model.runtimeBoundary),
    evidencePath: htmlEscape(model.evidencePath),
    courseId: htmlEscape(model.courseId),
    auditEventId: htmlEscape(model.auditEventId),
    fakeGitStatus: htmlEscape(model.fakeGitStatus),
    fakeGitCheckpoint: htmlEscape(model.fakeGitCheckpoint),
  };

  return [
    `<main id="desktop-home" data-live-external-action="${model.liveExternalAction}" data-ui-shell="${escaped.uiShell}">`,
    renderHeaderSection(model, escaped),
    renderInstructorSection(model, escaped),
    renderStudentSection(model),
    renderDiagnosticsSection(model, escaped),
    '</main>',
  ].join('\n');
}
