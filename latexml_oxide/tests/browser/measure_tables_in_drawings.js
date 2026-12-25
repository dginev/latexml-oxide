// Report what batch FFTABLE asks of every browser: whether the first section landed in a table, how many rows the first
// table has, the height of each `\scalerel` icon in the font size of its place, and the size of each rule in pixels.
//
// Usage:   node measure_tables_in_drawings.js <file-url>
//          (Chrome; with LATEXML_FIREFOX=<firefox executable> Firefox as well)
// Output:  JSON { "<engine>": { section_in_table, rows, icons, rules } }. Exit 2 on error.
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
      const page = await browser.newPage();
      await page.goto(process.argv[2], { waitUntil: 'load' });
      measured[name] = await page.evaluate(() => ({
        section_in_table: !!document.querySelector('section')?.closest('table'),
        rows: document.querySelector('table')?.rows.length,
        icons: [...document.querySelectorAll('.ltx_scalerel')].map((box) => {
          const height = (box.querySelector('svg, img, object') ?? box).getBoundingClientRect().height;
          const em = document.createElement('span'); // (measured in its place: a drawing scales its text on the page)
          em.style.cssText = 'display:inline-block;width:1px;height:1em';
          box.append(em);
          return height / em.getBoundingClientRect().height;
        }),
        rules: [...document.querySelectorAll('.ltx_rule')].map((rule) => {
          const { width, height } = rule.getBoundingClientRect();
          return [width, height];
        }),
      }));
    } finally {
      await browser.close();
    }
  }
  console.log(JSON.stringify(measured));
})().catch((error) => { console.error(error); process.exit(2); });
