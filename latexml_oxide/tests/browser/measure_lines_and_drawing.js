// Render an HTML file and report (batch SPANTABLE) how many formulas a line is to run under or through, how many of them
// have none painted, and how far a centred drawing alone in its paragraph is off the paragraph's middle.
//
// Usage:   node measure_lines_and_drawing.js <file-url> [width]
// Output:  JSON { lined, unpainted, drawing_off_centre } (px). Exit 2 on error.
const { chromium } = require('playwright-core');

(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: true, args: ['--no-sandbox', '--disable-gpu'] });
  try {
    const page = await browser.newPage({ viewport: { width: Number(process.argv[3] || 1280), height: 900 } });
    await page.goto(process.argv[2], { waitUntil: 'load' });
    console.log(JSON.stringify(await page.evaluate(() => {
      const formulas = [...document.querySelectorAll(':is(.ltx_underline, .ltx_ulem_uline, .ltx_ulem_sout) > math')];
      const painted = (math) => parseFloat(getComputedStyle(math.parentElement).borderBottomWidth) > 0
        || getComputedStyle(math).backgroundImage !== 'none';
      const middle = (element) => {
        const box = element.getBoundingClientRect();
        return (box.left + box.right) / 2;
      };
      const drawing = document.querySelector('svg.ltx_picture');
      return {
        lined: formulas.length,
        unpainted: formulas.filter((math) => !painted(math)).length,
        drawing_off_centre: middle(drawing) - middle(drawing.closest('.ltx_para')),
      };
    })));
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(String(e));
  process.exit(2);
});
