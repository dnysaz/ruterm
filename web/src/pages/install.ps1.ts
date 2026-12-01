// Same as install.sh.ts: the Windows installer is served from the site, so
// `irm https://dnysaz.github.io/ruterm/install.ps1 | iex` matches the repo copy.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

// Resolved from the project root (web/), where `astro build` runs.
const SCRIPT = fileURLToPath(new URL('../install.ps1', `file://${process.cwd()}/`));

export function GET() {
  return new Response(readFileSync(SCRIPT, 'utf8'), {
    headers: { 'content-type': 'text/plain; charset=utf-8' },
  });
}
