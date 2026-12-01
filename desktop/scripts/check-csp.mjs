import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const config = JSON.parse(readFileSync(path.join(root, 'src-tauri/tauri.conf.json'), 'utf8'));
const appHtml = readFileSync(path.join(root, 'src/app.html'), 'utf8');
const security = config.app?.security ?? {};

for (const key of ['csp', 'devCsp']) {
  const value = security[key] ?? '';
  if (!value.includes("script-src 'self'")) {
    throw new Error(`${key}: expected script-src 'self'`);
  }
  if (/script-src[^;]*unsafe-inline/.test(value)) {
    throw new Error(`${key}: unsafe-inline is not allowed in script-src`);
  }
}

const inlineScripts = [...appHtml.matchAll(/<script(?![^>]*\bsrc=)[^>]*>/g)];
if (inlineScripts.length > 0) {
  throw new Error(`app.html: ${inlineScripts.length} inline <script> tag(s) found; use static/bootstrap.js`);
}

console.log('CSP check: strict script-src, no inline scripts');
