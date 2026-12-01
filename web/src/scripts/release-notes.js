// RuTerm landing page — "What's New" release notes.
// Fetches the news index + bodies from the repository's news/ folder and
// renders them into #news-list. When a new entry lands in news/ (and the index
// is regenerated), it shows up here automatically on the next load.

const REPO = 'dnysaz/ruterm';
const NEWS_BASE = `https://raw.githubusercontent.com/${REPO}/main/news`;

const MAX_INDEX_ENTRIES = 100;
const MAX_FILE_BYTES = 256 * 1024;

function escapeHtml(s) {
  return String(s == null ? '' : s)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;');
}

function inline(text) {
  let t = escapeHtml(text);
  t = t.replace(/`([^`]+)`/g, (_m, c) => `<code>${c}</code>`);
  t = t.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
  t = t.replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, '<a href="$2" rel="noopener">$1</a>');
  return t;
}

function mdToHtml(md) {
  const lines = String(md == null ? '' : md).split('\n');
  const blocks = [];
  let i = 0;
  while (i < lines.length) {
    const line = lines[i];
    if (line.trimStart().startsWith('```')) {
      const buf = [];
      i++;
      while (i < lines.length && !lines[i].trimStart().startsWith('```')) {
        buf.push(lines[i]);
        i++;
      }
      i++;
      blocks.push({ type: 'code', text: buf.join('\n') });
      continue;
    }
    const h = line.match(/^(#{1,6})\s+(.*)$/);
    if (h) {
      blocks.push({ type: 'h' + Math.min(6, h[1].length), text: h[2] });
      i++;
      continue;
    }
    if (/^\s*(-{3,}|\*{3,}|_{3,})\s*$/.test(line)) {
      blocks.push({ type: 'hr' });
      i++;
      continue;
    }
    if (/^\s*>\s?/.test(line)) {
      const buf = [];
      while (i < lines.length && /^\s*>\s?/.test(lines[i])) {
        buf.push(lines[i].replace(/^\s*>\s?/, ''));
        i++;
      }
      blocks.push({ type: 'quote', text: buf.join(' ') });
      continue;
    }
    if (/^\s*[-*+]\s+/.test(line)) {
      const items = [];
      while (i < lines.length && /^\s*[-*+]\s+/.test(lines[i])) {
        items.push(lines[i].replace(/^\s*[-*+]\s+/, ''));
        i++;
      }
      blocks.push({ type: 'ul', items });
      continue;
    }
    if (/^\s*\d+\.\s+/.test(line)) {
      const items = [];
      while (i < lines.length && /^\s*\d+\.\s+/.test(lines[i])) {
        items.push(lines[i].replace(/^\s*\d+\.\s+/, ''));
        i++;
      }
      blocks.push({ type: 'ol', items });
      continue;
    }
    if (line.trim() === '') {
      i++;
      continue;
    }
    const buf = [];
    while (
      i < lines.length &&
      lines[i].trim() !== '' &&
      !/^(#{1,6}\s|```|\s*[-*+]\s|\s*\d+\.\s|\s*>|\s*(-{3,}|\*{3,}))/.test(lines[i])
    ) {
      buf.push(lines[i]);
      i++;
    }
    if (buf.length) blocks.push({ type: 'p', text: buf.join(' ') });
  }

  const out = [];
  for (const b of blocks) {
    if (b.type === 'code') {
      out.push(`<pre class="code"><code>${escapeHtml(b.text)}</code></pre>`);
    } else if (b.type === 'hr') {
      out.push('<hr>');
    } else if (b.type === 'quote') {
      out.push(`<blockquote>${inline(b.text)}</blockquote>`);
    } else if (b.type === 'ul') {
      out.push(
        `<ul>${b.items.map((it) => `<li>${inline(it)}</li>`).join('')}</ul>`,
      );
    } else if (b.type === 'ol') {
      out.push(
        `<ol>${b.items.map((it) => `<li>${inline(it)}</li>`).join('')}</ol>`,
      );
    } else if (b.type.startsWith('h')) {
      const level = Number(b.type.slice(1));
      out.push(`<h${level}>${inline(b.text)}</h${level}>`);
    } else {
      out.push(`<p>${b.text.split('\n').map(inline).join('<br>')}</p>`);
    }
  }
  return out.join('\n');
}

async function fetchJson(url) {
  const res = await fetch(url, { cache: 'no-cache' });
  if (!res.ok) throw new Error(`news: HTTP ${res.status} for ${url}`);
  const text = await res.text();
  if (new TextEncoder().encode(text).length > MAX_FILE_BYTES) throw new Error('news: index too large');
  return JSON.parse(text);
}

async function fetchText(url) {
  const res = await fetch(url, { cache: 'no-cache' });
  if (!res.ok) throw new Error(`news: HTTP ${res.status} for ${url}`);
  const text = await res.text();
  if (new TextEncoder().encode(text).length > MAX_FILE_BYTES) throw new Error('news: body too large');
  return text;
}

async function sha256Hex(text) {
  const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(text));
  return Array.from(new Uint8Array(digest)).map((b) => b.toString(16).padStart(2, '0')).join('');
}

function sortEntries(entries) {
  return [...entries].sort((a, b) => (a.date < b.date ? 1 : a.date > b.date ? -1 : a.file.localeCompare(b.file)));
}

async function loadNews() {
  const index = await fetchJson(`${NEWS_BASE}/index.json`);
  const raw = Array.isArray(index.entries) ? index.entries : [];
  const entries = [];
  for (const e of raw) {
    const body = await fetchText(`${NEWS_BASE}/${e.file}`);
    const digest = await sha256Hex(body);
    if (digest !== String(e.sha256 || '').toLowerCase()) throw new Error(`news: hash mismatch for ${e.file}`);
    entries.push({ ...e, markdown: body });
  }
  return sortEntries(entries);
}

function renderNews(entries) {
  const el = document.getElementById('news-list');
  el.innerHTML = '';
  el.classList.add('timeline');
  if (!entries || !entries.length) {
    el.innerHTML = '<p class="muted">No release notes yet.</p>';
    return;
  }
  for (const e of entries) {
    const article = document.createElement('article');
    article.className = 'news-item timeline-item';
    // Strip the leading "# Title" line from the body — it's already shown above.
    const bodyMd = String(e.markdown || '').replace(/^#[^\n]*\n+/, '');
    const body = bodyMd ? `<div class="news-body">${mdToHtml(bodyMd)}</div>` : '';
    article.innerHTML = `
      <h3>${escapeHtml(e.title)}</h3>
      <p class="news-date">${escapeHtml(e.date)}</p>
      ${body}
    `;
    el.appendChild(article);
  }
}


async function init() {
  const newsEl = document.getElementById('news-list');
  if (newsEl) {
    try {
      const entries = await loadNews();
      renderNews(entries);
    } catch (err) {
      newsEl.innerHTML = `<p class="muted">Could not load release notes right now.</p>`;
      console.error('RuTerm landing news error:', err);
    }
  }
}

if (document.readyState === 'loading') {
  document.addEventListener('DOMContentLoaded', () => void init());
} else {
  void init();
}
