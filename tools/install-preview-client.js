const fs = require('node:fs');

function customize(theme, messages) {
  const labels = new Map([
    ['Connection Closed', messages['Installation stopped']],
    ['Reconnecting...', messages['Connecting…']],
    ['Reconnected', messages['Connected']],
  ]);
  const update = () => {
    for (const node of document.querySelectorAll('.xterm > div')) {
      if (node.textContent === 'Press ⏎ to Reconnect') {
        node.remove();
        continue;
      }
      if (!labels.has(node.textContent)) continue;
      node.textContent = labels.get(node.textContent);
      Object.assign(node.style, {
        fontFamily: theme.installer.preview_font_family,
        fontSize: `${Math.round(theme.font.size * theme.installer.preview_font_scale)}px`,
        color: theme.color.dark.text,
        backgroundColor: theme.color.dark.surface,
        transition: 'none',
      });
    }
  };
  new MutationObserver(update).observe(document.body, { childList: true, subtree: true, characterData: true });
  update();
}

const [template, themeFile, catalog, output, fontFile] = process.argv.slice(2);
const encode = (file) => JSON.stringify(JSON.parse(fs.readFileSync(file, 'utf8'))).replace(/</g, '\\u003c');
const family = JSON.parse(fs.readFileSync(themeFile, 'utf8')).installer.preview_font_family;
const font = `<style>@font-face{font-family:${JSON.stringify(family)};src:url(data:font/ttf;base64,${fs.readFileSync(fontFile).toString('base64')}) format('truetype');font-display:block}</style>`;
const script = `<script>(${customize.toString()})(${encode(themeFile)},${encode(catalog)})</script>`;
fs.writeFileSync(output, fs.readFileSync(template, 'utf8').replace('</head>', `${font}</head>`).replace('</body>', `${script}</body>`));
