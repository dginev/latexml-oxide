// Render an HTML file and report (batch TIKZNODETEXT) how the texts of its drawings break: `lines` maps each text of a
// foreignObject that starts with "One " or "Two " to its rows, `centred` how far the row starts of the text ending in "not
// centred" differ, `kept` the `white-space` of each program's text, `placed` the free space left and right of each picture
// of a minipage and its top (px).
//
// Usage:   node measure_node_text.js <file-url> [width]
// Output:  JSON { lines, centred, kept, placed }. Exit 2 on error.
const { chromium } = require('playwright-core');

(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: true, args: ['--no-sandbox', '--disable-gpu'] });
  try {
    const page = await browser.newPage({ viewport: { width: Number(process.argv[3] || 1280), height: 900 } });
    await page.goto(process.argv[2], { waitUntil: 'load' });
    console.log(JSON.stringify(await page.evaluate(() => {
      const lines = {};
      const kept = [];
      let centred = null;
      for (const place of document.querySelectorAll('foreignObject')) {
        const texts = document.createTreeWalker(place, NodeFilter.SHOW_TEXT);
        while (texts.nextNode()) {
          const text = texts.currentNode.data.trim();
          if (!/^(One|Two) /.test(text)) continue;
          const range = document.createRange();
          range.selectNodeContents(texts.currentNode);
          const rows = [...range.getClientRects()].filter((row) => row.width > 1 && row.height > 1);
          lines[text.split('\n')[0]] = rows.length;
          if (text.endsWith('not centred')) {
            const starts = rows.map((row) => row.left);
            centred = Math.max(...starts) - Math.min(...starts);
          }
          const parent = texts.currentNode.parentElement;
          if (parent.closest('.ltx_verbatim')) kept.push(getComputedStyle(parent).whiteSpace);
        }
      }
      const placed = [...document.querySelectorAll('.ltx_minipage')]
        .filter((box) => !box.closest('svg') && box.querySelector('svg'))
        .map((box) => {
          const place = box.getBoundingClientRect();
          return [...box.querySelectorAll('svg')].map((svg) => {
            const drawn = svg.getBoundingClientRect();
            return [drawn.left - place.left, place.right - drawn.right, drawn.top];
          });
        });
      return { lines, centred, kept, placed };
    })));
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(String(e));
  process.exit(2);
});
