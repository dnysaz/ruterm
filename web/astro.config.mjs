import { defineConfig } from 'astro/config';

// GitHub Pages project site: https://dnysaz.github.io/ruterm/
// Serving from a custom domain instead? Point `site` at it and set `base: '/'`;
// `src/lib/url.ts` follows the configured base either way.
export default defineConfig({
  site: 'https://dnysaz.github.io',
  base: '/ruterm',
});
