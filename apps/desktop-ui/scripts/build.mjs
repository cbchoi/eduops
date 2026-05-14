import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const outDir = join(root, 'dist');
mkdirSync(outDir, { recursive: true });
writeFileSync(
  join(outDir, 'index.html'),
  '<!doctype html><title>EduOps Desktop M0</title><div id="app">EduOps Desktop scaffold</div>\n',
);
console.log('desktop-ui_build=ok');
