// Report how the steps of each algorithm stand in their listing, in every browser: in px from the listing's left edge,
// where a step's ink starts and ends, where its later rows start, its number's edges, and how its bars' height differs.
//
// Usage:   node measure_algorithm_steps.js <file-url> [viewport px, comma separated; default 1280,390]
//          (Chrome; with LATEXML_FIREFOX=<firefox executable> Firefox as well)
// Output:  JSON { "<engine>": { "<viewport>": [{ width, text, start, end, later, number, beside, bars }] } }; `later` and
//          `number` are null for a step of one row or without a number, `beside` tells whether the number is on row one.
const pw = require('playwright-core');

(async () => {
  const engines = [['chrome', () => pw.chromium.launch({
    channel: 'chrome', headless: true, args: ['--no-sandbox', '--disable-gpu'] })]];
  if (process.env.LATEXML_FIREFOX) {
    engines.push(['firefox', () => pw.firefox.launch({
      executablePath: process.env.LATEXML_FIREFOX, headless: true })]);
  }
  const measured = {};
  for (const [name, launch] of engines) {
    const browser = await launch();
    try {
      measured[name] = {};
      for (const width of (process.argv[3] ?? '1280,390').split(',')) {
        const page = await browser.newPage({ viewport: { width: +width, height: 900 } });
        await page.goto(process.argv[2], { waitUntil: 'load' });
        measured[name][width] = await page.evaluate(() => {
          const ink = /[^\s\u2000-\u200a]/;
          const rects = (node, start) => {
            const range = document.createRange();
            range.setStart(node, start);
            range.setEnd(node, node.data.length);
            return [...range.getClientRects()].filter((r) => r.width > 0.5);
          };
          return [...document.querySelectorAll('.ltx_listing .ltx_listingline')].flatMap((line) => {
            const box = line.closest('.ltx_listing').getBoundingClientRect();
            const px = (x) => Math.round((x - box.left) * 10) / 10;
            const own = [], number = [];
            const walk = document.createTreeWalker(line, NodeFilter.SHOW_TEXT);
            for (let node = walk.nextNode(); node; node = walk.nextNode()) {
              if (!ink.test(node.data) || node.parentElement.closest('annotation')) continue;
              (node.parentElement.closest('.ltx_tag') ? number : own).push(...rects(node, node.data.search(ink)));
            }
            if (!own.length) return [];
            const first = own[0];
            const later = own.filter((r) => r.top > first.bottom - 2).map((r) => px(r.left));
            const n = number[0];
            const height = line.getBoundingClientRect().height;
            return [{
              width: Math.round(box.width),
              text: line.textContent.trim().replace(/\s+/g, ' ').slice(0, 24),
              start: px(first.left),
              end: Math.max(...own.map((r) => px(r.right))),
              later: later.length ? Math.min(...later) : null,
              number: n ? [px(n.left), px(n.right)] : null,
              beside: !n || (n.top < first.bottom && n.bottom > first.top),
              bars: [...line.querySelectorAll('.ltx_rule[style*="height:100%"]')]
                .map((bar) => Math.round(height - bar.getBoundingClientRect().height)),
            }];
          });
        });
        await page.close();
      }
    } finally {
      await browser.close();
    }
  }
  console.log(JSON.stringify(measured));
})().catch((error) => { console.error(error); process.exit(2); });
