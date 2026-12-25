// Report the drawn size of each image and how far it stands outside the scaled or turned box that holds it (batch
// BOXEDIMG).
//
// Usage:   node measure_images.js <file-url>
//          (Chrome; with LATEXML_FIREFOX=<firefox executable> Firefox as well)
// Output:  JSON { "<engine>": [[width, height, outside], …] } in px, `outside` null outside any box. Exit 2 on error.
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
      const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
      await page.goto(process.argv[2], { waitUntil: 'load' });
      measured[name] = await page.evaluate(() => [...document.querySelectorAll('.ltx_graphics')].map((image) => {
        const drawn = image.getBoundingClientRect();
        let outer = image.closest('.ltx_transformed_outer');
        while (outer?.parentElement.closest('.ltx_transformed_outer')) {
          outer = outer.parentElement.closest('.ltx_transformed_outer');
        }
        const box = outer?.getBoundingClientRect();
        return [drawn.width, drawn.height,
          box ? Math.max(box.left - drawn.left, drawn.right - box.right, box.top - drawn.top, drawn.bottom - box.bottom) : null];
      }));
    } finally {
      await browser.close();
    }
  }
  console.log(JSON.stringify(measured));
})().catch((e) => {
  console.error(String(e));
  process.exit(2);
});
