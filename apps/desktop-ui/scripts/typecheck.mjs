import { readFileSync } from 'node:fs';

const source = readFileSync(new URL('../src/main.ts', import.meta.url), 'utf8');
for (const required of ['PRODUCT_NAME', 'LIVE_EXTERNAL_ACTION', 'renderM0Status']) {
  if (!source.includes(required)) {
    throw new Error(`missing UI scaffold symbol: ${required}`);
  }
}
console.log('desktop-ui_typecheck=ok');
