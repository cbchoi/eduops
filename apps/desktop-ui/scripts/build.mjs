import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const outDir = join(root, 'dist');
const source = readFileSync(join(root, 'src', 'main.ts'), 'utf8');

for (const required of [
  'tauri2-webview2-shell',
  'LIVE_EXTERNAL_ACTION = false',
  'DIRECT_UI_FILESYSTEM_ACCESS = false',
  'DIRECT_UI_GIT_ACCESS = false',
  'NETWORK_REQUEST_ENABLED = false',
  'Create local course',
  'course_eduops-m0_2026-spring',
  'audit_course_create_req-ui-slice-a-001',
]) {
  if (!source.includes(required)) {
    throw new Error(`missing controlled UI source token: ${required}`);
  }
}

mkdirSync(outDir, { recursive: true });
writeFileSync(
  join(outDir, 'index.html'),
  `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>EduOps Desktop M1A</title>
</head>
<body>
  <main id="app" data-ui-shell="tauri2-webview2-shell" data-live-external-action="false">
    <h1>EduOps Desktop</h1>
    <p>ui_shell=tauri2-webview2-shell</p>
    <p>adapter_modes=fake,local</p>
    <p>live_external_action=false</p>
    <p>direct_ui_filesystem_access=false</p>
    <p>direct_ui_git_access=false</p>
    <p>network_request_enabled=false</p>
    <button type="button">Create local course</button>
    <section id="slice-a-evidence" aria-label="SLICE-A local evidence">
      <p>course_id=course_eduops-m0_2026-spring</p>
      <p>audit_event_id=audit_course_create_req-ui-slice-a-001</p>
      <p>evidence_path=build/evidence/slice-a/local-skeleton</p>
      <p>fake_git_status=clean</p>
      <p>fake_git_checkpoint=local_checkpoint</p>
      <p>github_mutation_made=false</p>
      <p>remote.origin.url=&lt;none&gt;</p>
    </section>
  </main>
</body>
</html>
`,
);
console.log('desktop-ui_build=ok');
