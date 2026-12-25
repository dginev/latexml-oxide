// Render an HTML file and report (batch DRAWTEXT) how far each picture label's words start from their foreignObject's left
// edge, and each drawn rule's foot from its picture's.
//
// Usage:   node measure_picture_labels.js <file-url> [width]
// Output:  JSON { indents: [px], feet: [px] }. Exit 2 on error.
const { chromium } = require('playwright-core');

(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: true, args: ['--no-sandbox', '--disable-gpu'] });
  try {
    const page = await browser.newPage({ viewport: { width: Number(process.argv[3] || 1280), height: 900 } });
    await page.goto(process.argv[2], { waitUntil: 'load' });
    console.log(JSON.stringify(await page.evaluate(() => {
      const box = (element) => element.getBoundingClientRect();
      const labels = [...document.querySelectorAll('svg foreignObject')];
      const rules = [...document.querySelectorAll('svg rect')];
      return {
        indents: labels.map((label) => box(label.querySelector('math, .ltx_rule')).left - box(label).left),
        feet: rules.map((rule) => box(rule).bottom - box(rule.ownerSVGElement).bottom),
      };
    })));
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(String(e));
  process.exit(2);
});
