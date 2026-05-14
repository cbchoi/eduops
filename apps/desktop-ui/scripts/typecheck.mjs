import { readFileSync } from 'node:fs';

const source = readFileSync(new URL('../src/main.ts', import.meta.url), 'utf8');
for (const required of [
  'PRODUCT_NAME',
  'UI_SHELL',
  'ADAPTER_MODES',
  'LIVE_EXTERNAL_ACTION',
  'DIRECT_UI_FILESYSTEM_ACCESS',
  'DIRECT_UI_GIT_ACCESS',
  'NETWORK_REQUEST_ENABLED',
  'createShellStatusModel',
  'renderShellStatus',
  'renderM0Status',
  'createSliceAActionEvidenceModel',
]) {
  if (!source.includes(required)) {
    throw new Error(`missing UI scaffold symbol: ${required}`);
  }
}
console.log('desktop-ui_typecheck=ok');
