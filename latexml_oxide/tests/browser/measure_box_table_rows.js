// Report how the table panels of a box's rows stand (batch XSLTPANELFIX): for each `.ltx_flex_cell` holding a table, its
// width, the top and left of its table, how much of the table is seen (the part inside its cell and its box), how much
// of it the cell scrolls away (`cut`), the width of the box whose row it is, and how far the page passes the window.
//
// Usage:   node measure_box_table_rows.js <file-url> [width]
//          (Chrome; with LATEXML_FIREFOX=<firefox executable> Firefox as well)
// Output:  JSON { "<engine>": [ { text, cell_width, top, left, table_width, seen_width, seen_height, cut, box_width,
//          page_over } ] } in px. Exit 2 on error.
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
      const page = await browser.newPage({ viewport: { width: Number(process.argv[3] || 1280), height: 900 } });
      await page.goto(process.argv[2], { waitUntil: 'load' });
      measured[name] = await page.evaluate(() =>
        [...document.querySelectorAll('[style*="--ltx-panel-cols:"] > .ltx_flex_figure > .ltx_flex_cell')]
          .filter((cell) => cell.querySelector(':scope > table.ltx_tabular'))
          .map((cell) => {
            const table = cell.querySelector(':scope > table.ltx_tabular');
            const box = table.getBoundingClientRect();
            const around = cell.getBoundingClientRect();
            return {
              text: table.rows[0].cells[0].textContent.trim(),
              cell_width: around.width,
              top: box.top,
              left: box.left,
              table_width: box.width,
              cut: Math.max(0, cell.scrollWidth - cell.clientWidth),
              box_width: cell.closest('[style*="--ltx-panel-cols:"]').getBoundingClientRect().width,
              page_over: Math.max(0, document.documentElement.scrollWidth - window.innerWidth),
              seen_width: Math.max(0, Math.min(box.right, around.right) - Math.max(box.left, around.left)),
              seen_height: Math.max(0, Math.min(box.bottom, around.bottom) - Math.max(box.top, around.top)),
            };
          }));
    } finally {
      await browser.close();
    }
  }
  console.log(JSON.stringify(measured));
})().catch((error) => { console.error(error); process.exit(2); });
