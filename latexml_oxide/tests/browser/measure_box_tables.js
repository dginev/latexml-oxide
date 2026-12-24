// Render an HTML file and report how the tables in boxes stand (batch SPANTABLE): the number of real tables; for each
// probe text the top of its first line, its weight and alignment; how far the table of a float in a minipage is off its
// centre; the space between the words `Above it.` and the table under them.
//
// Usage:   node measure_box_tables.js <file-url> [width]
// Output:  JSON { tables, "texts": { "<text>": { top, weight, align } }, float_off_centre, space_above } in px. Exit 2 on error.
const { chromium } = require('playwright-core');

const TEXTS = ['Answer A', 'Okay,', 'LCModel', '0.27', 'Proof', 'We use', 'Above it.'];

(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: true, args: ['--no-sandbox', '--disable-gpu'] });
  try {
    const page = await browser.newPage({ viewport: { width: Number(process.argv[3] || 1280), height: 900 } });
    await page.goto(process.argv[2], { waitUntil: 'load' });
    console.log(JSON.stringify(await page.evaluate((wanted) => {
      const texts = {};
      let above = null;
      const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
      for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        const text = wanted.find((one) => node.data.trim().startsWith(one) && !(one in texts));
        if (!text) continue;
        const range = document.createRange();
        range.selectNodeContents(node);
        const style = getComputedStyle(node.parentElement);
        if (text === 'Above it.') {
          const table = node.parentElement.closest('.ltx_minipage').querySelector('.ltx_tabular');
          above = table.getBoundingClientRect().top - range.getBoundingClientRect().bottom;
        }
        texts[text] = {
          top: range.getClientRects()[0].top,
          weight: style.fontWeight,
          align: getComputedStyle(node.parentElement.closest('.ltx_td, .ltx_p, .ltx_title')).textAlign,
        };
      }
      const middle = (element) => {
        const box = element.getBoundingClientRect();
        return (box.left + box.right) / 2;
      };
      const float = document.querySelector('.ltx_minipage .ltx_table');
      return {
        tables: document.querySelectorAll('table.ltx_tabular').length,
        texts,
        float_off_centre: middle(float.querySelector('.ltx_tabular')) - middle(float.closest('.ltx_minipage')),
        space_above: above,
      };
    }, TEXTS)));
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(String(e));
  process.exit(2);
});
