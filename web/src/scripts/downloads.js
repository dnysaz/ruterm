// RuTerm landing page — direct download links.
// Reads the newest GitHub Release and points each button straight at the
// matching asset file, so a click downloads the installer instead of opening
// GitHub. When a new release is published, the page picks it up on load.

const REPO = 'dnysaz/ruterm';
const API = `https://api.github.com/repos/${REPO}/releases/latest`;

// [element id, asset filename matcher]
const TARGETS = [
  ['dl-mac-arm', (name) => name.includes('aarch64.dmg')],
  ['dl-mac-x64', (name) => name.includes('x64.dmg')],
  ['dl-win-exe', (name) => name.includes('x64-setup.exe')],
  ['dl-win-msi', (name) => name.includes('x64_en-US.msi')],
  ['dl-linux-deb', (name) => name.endsWith('.deb')],
  ['dl-linux-appimage', (name) => name.endsWith('.AppImage')],
  ['dl-linux-rpm', (name) => name.endsWith('.rpm')],
];

function setVersion(version) {
  for (const el of document.querySelectorAll('[data-dl-version]')) {
    el.textContent = version;
  }
}

function setHref(id, asset) {
  const el = document.getElementById(id);
  if (!el) return;
  if (!asset) {
    // No asset for this platform in the current release: hide the button
    // instead of leaving a dead link behind.
    el.hidden = true;
    return;
  }
  el.href = asset.browser_download_url;
  el.title = `${asset.name} · ${(asset.size / 1024 / 1024).toFixed(1)} MB`;
  el.hidden = false;
}

async function loadDownloads() {
  try {
    const res = await fetch(API, {
      cache: 'no-store',
      headers: { Accept: 'application/vnd.github+json' },
    });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const release = await res.json();
    const assets = Array.isArray(release.assets) ? release.assets : [];

    setVersion(release.tag_name || 'latest');
    for (const [id, matches] of TARGETS) {
      setHref(id, assets.find((asset) => matches(asset.name)));
    }
  } catch (err) {
    // The buttons keep their GitHub Releases fallback hrefs.
    console.error('RuTerm download links:', err);
  }
}

void loadDownloads();
