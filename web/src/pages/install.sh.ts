// Serves the repository's install.sh from the website itself, so
// `curl -fsSL https://dnysaz.github.io/ruterm/install.sh | sh` always ships the
// same script that lives at the repo root — read at build time, no copy to
// keep in sync.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

// Resolved from the project root (web/), where `astro build` runs.
const SCRIPT = fileURLToPath(new URL('../install.sh', `file://${process.cwd()}/`));

export function GET() {
  return new Response(readFileSync(SCRIPT, 'utf8'), {
    headers: { 'content-type': 'text/plain; charset=utf-8' },
  });
}
