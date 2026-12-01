// Copy-to-clipboard for the install commands. The command text lives in
// data-copy, so the button keeps working even if the line wraps.

async function copy(text) {
  if (navigator.clipboard?.writeText) {
    await navigator.clipboard.writeText(text);
    return;
  }
  // Fallback for non-secure contexts (plain http:// on a LAN address).
  const area = document.createElement('textarea');
  area.value = text;
  area.setAttribute('readonly', '');
  area.style.position = 'fixed';
  area.style.opacity = '0';
  document.body.appendChild(area);
  area.select();
  document.execCommand('copy');
  area.remove();
}

for (const button of document.querySelectorAll('[data-copy]')) {
  button.addEventListener('click', async () => {
    const label = button.querySelector('span');
    try {
      await copy(button.dataset.copy);
      button.classList.add('done');
      if (label) label.textContent = 'Copied';
    } catch {
      if (label) label.textContent = 'Press ⌘C';
    }
    setTimeout(() => {
      button.classList.remove('done');
      if (label) label.textContent = 'Copy';
    }, 1600);
  });
}
