// Report, per box 0pt wide (`\makebox[0pt]`, `[r]`), how far the middle of its words stands from its place along its
// line (`off`, px; 0 centred, positive towards the line's start) and how tall its words stand (`tall`, em), and the page's
// width beside the window's.
//
// Usage:   node measure_zero_width_boxes.js <file-url>
//          (Chrome; with LATEXML_FIREFOX=<firefox executable> Firefox as well)
// Output:  JSON { "<engine>": { wide, boxes: [{ text, off, left, tall }] } }. Exit 2 on error.
const pw = require('playwright-core');

(async () => {
  const url = process.argv[2];
  if (!url) {
    console.error('usage: node measure_zero_width_boxes.js <file-url>');
    process.exit(2);
  }
  const engines = [['chrome', () => pw.chromium.launch({
    channel: 'chrome', headless: true, args: ['--no-sandbox', '--disable-gpu'] })]];
  if (process.env.LATEXML_FIREFOX) {
    engines.push(['firefox', () => pw.firefox.launch({
      executablePath: process.env.LATEXML_FIREFOX, headless: true })]);
  }
  const out = {};
  for (const [name, launch] of engines) {
    const browser = await launch();
    try {
      const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
      await page.goto(url, { waitUntil: 'load' });
      out[name] = await page.evaluate(() => ({
        wide: document.documentElement.scrollWidth - window.innerWidth,
        boxes: Array.from(document.querySelectorAll('.ltx_text.ltx_inline-block[style*="--ltx-box-width:0.0pt"]'))
          .map((box) => {
            const walk = document.createTreeWalker(box, NodeFilter.SHOW_TEXT);
            const range = document.createRange();
            const ink = [Infinity, Infinity, -Infinity, -Infinity];
            for (let n = walk.nextNode(); n; n = walk.nextNode()) {
              if (!n.data.trim()) continue;
              range.selectNodeContents(n);
              for (const r of range.getClientRects()) {
                ink[0] = Math.min(ink[0], r.left);
                ink[1] = Math.min(ink[1], r.top);
                ink[2] = Math.max(ink[2], r.right);
                ink[3] = Math.max(ink[3], r.bottom);
              }
            }
            const b = box.getBoundingClientRect();
            // (a box turned by 90 degrees sets its line upwards)
            const inner = box.closest('.ltx_transformed_inner');
            const turned = inner && Math.abs(new DOMMatrix(getComputedStyle(inner).transform).a) < 0.1;
            const off = turned
              ? (ink[1] + ink[3]) / 2 - (b.top + b.bottom) / 2
              : (b.left + b.right) / 2 - (ink[0] + ink[2]) / 2;
            const tall = turned ? ink[2] - ink[0] : ink[3] - ink[1];
            return {
              text: box.textContent.replace(/\s+/g, ' ').trim(),
              off: +off.toFixed(1),
              left: +ink[0].toFixed(1),
              tall: +(tall / parseFloat(getComputedStyle(box).fontSize)).toFixed(1),
            };
          }),
      }));
    } finally {
      await browser.close();
    }
  }
  console.log(JSON.stringify(out));
})().catch((e) => {
  console.error(e);
  process.exit(2);
});
