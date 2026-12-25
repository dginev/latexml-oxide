// Report where the texts of each `{tabbing}` stand, in every browser: the left and right edge of each filled cell's text
// in px from its table's left edge, the table's width beside its place's, and how far the page runs past its window.
//
// Usage:   node measure_tabbing.js <file-url> [viewport px, comma separated; default 1280,390]
//          (Chrome; with LATEXML_FIREFOX=<firefox executable> Firefox as well)
// Output:  JSON { "<engine>": { "<viewport>": { past, tables: [{ width, place, rows: [[[text, left, right]]] }] } } }.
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
        measured[name][width] = await page.evaluate(() => ({
          past: document.documentElement.scrollWidth - innerWidth,
          tables: [...document.querySelectorAll('.ltx_tabbing')].map((table) => {
            const { left, width } = table.getBoundingClientRect();
            const px = (x) => Math.round((x - left) * 10) / 10;
            const place = Math.round(table.parentElement.getBoundingClientRect().width);
            const rows = [...table.querySelectorAll('.ltx_tr')].map((row) => [...row.children].flatMap((cell) => {
              const range = document.createRange();
              range.selectNodeContents(cell);
              const text = cell.textContent.trim().replace(/\s+/g, ' ');
              const box = range.getBoundingClientRect();
              return text ? [[text.slice(0, 24), px(box.left), px(box.right)]] : [];
            }));
            return { width: Math.round(width), place, rows };
          }),
        }));
        await page.close();
      }
    } finally {
      await browser.close();
    }
  }
  console.log(JSON.stringify(measured));
})().catch((error) => { console.error(error); process.exit(2); });
