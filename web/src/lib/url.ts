// Internal links and assets must carry Astro's `base` when the site is served
// from a subpath (GitHub Pages project site: /ruterm/). With `base: '/'` the
// helper returns plain absolute paths, so custom-domain hosting still works.
const base = import.meta.env.BASE_URL.replace(/\/+$/, '');

export function url(path = '/'): string {
  const p = path.startsWith('/') ? path : `/${path}`;
  return `${base}${p}`;
}
