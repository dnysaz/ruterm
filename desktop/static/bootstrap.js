// Early bootstrap for RuTerm. Kept external so production CSP can stay strict
// (no 'unsafe-inline' in script-src) while still running before the app bundle.
(function () {
  // Kill the webview context menu everywhere except real text fields, where the
  // native copy/paste menu is still useful. The app draws its own menu for the
  // terminal and chrome (sidebar, tab bar, home).
  document.addEventListener(
    'contextmenu',
    function (event) {
      var target = event.target;
      if (target && target.closest && target.closest('.xterm')) {
        event.preventDefault();
        return;
      }
      if (
        target &&
        target.closest &&
        target.closest('input, textarea, select, [contenteditable="true"], .monaco-editor')
      ) {
        return;
      }
      event.preventDefault();
    },
    { capture: true }
  );

  // Apply the saved theme before the bundle loads so the window never flashes.
  try {
    var theme = localStorage.getItem('rterm.theme');
    var legacy = { dark: 'ember-black', light: 'ember-light' };
    if (legacy[theme]) theme = legacy[theme];
    if (theme === 'ember-black' || theme === 'ember-light' || theme === 'pine-black') {
      document.documentElement.dataset.theme = theme;
    }
  } catch (error) {
    // localStorage may be unavailable in a hardened webview; defaults are fine.
  }
})();
