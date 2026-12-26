// Report, at three window widths, how far the page runs over the window and, for each outermost float, its rows of
// images and tables on the screen, how far they stand outside it, whether it scrolls, how far a panel's caption runs over
// and how far the float stands off the column's edge, or its one image off its centre; then the share of a hovered note that
// can be seen, the least of all notes, each hovered with its scroller at the far end, and the scrollers a print has (batch FIGSWITCH).
//
// Usage:   node measure_figures.js <file-url>
//          (Chrome; with LATEXML_FIREFOX=<firefox executable> Firefox as well)
// Output:  JSON { "<engine> <window width>": [whether a gallery wraps into balanced lines, page overflow, [[rows of
//          [width / float width, height / width or null for a table], outside, scrolls, caption overflow, off its place], …],
//          share of the note, scrollers on paper] }. Exit 2 on error.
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
      for (const width of [1280, 800, 390]) {
        const page = await browser.newPage({ viewport: { width, height: 900 } });
        await page.goto(process.argv[2], { waitUntil: 'load' });
        measured[`${name} ${width}`] = await page.evaluate(() => {
          const floats = '.ltx_figure, .ltx_table, .ltx_float';
          const panels = '.ltx_graphics, svg.ltx_picture, .ltx_flex_cell .ltx_tabular:not(:has(.ltx_graphics))';
          const outermost = [...document.querySelectorAll(floats)].filter((f) => !f.parentElement.closest(floats));
          const balances = CSS.supports('width: calc(1px * round(down, tan(atan2(1px, 1rem)), 1))');
          return [balances, document.documentElement.scrollWidth - innerWidth, outermost.map((float) => {
            const box = float.getBoundingClientRect();
            const rows = [];
            let outside = 0;
            for (const image of float.querySelectorAll(panels)) {
              const drawn = image.getBoundingClientRect();
              outside = Math.max(outside, drawn.right - box.right, box.left - drawn.left);
              const row = rows.at(-1);
              const panel = [drawn.width / box.width, image.matches('table') ? null : drawn.height / drawn.width];
              if (row && drawn.left >= row.right - 1) {
                row.right = drawn.right;
                row.panels.push(panel);
              } else {
                rows.push({ right: drawn.right, panels: [panel] });
              }
            }
            const scrolls = float.scrollWidth > float.clientWidth + 1 && getComputedStyle(float).overflowX === 'auto';
            const over = [...float.querySelectorAll('.ltx_flex_cell .ltx_caption')].map((c) => c.scrollWidth - c.clientWidth);
            const one = float.querySelector('.ltx_centering.ltx_graphics:only-of-type')?.getBoundingClientRect();
            let off = one ? (one.left + one.right - box.left - box.right) / 2 : 0;
            if (getComputedStyle(float).float === 'right') {
              off = float.parentElement.getBoundingClientRect().right - box.right;
            }
            return [rows.map((row) => row.panels), outside, scrolls, Math.max(0, ...over), off];
          })];
        });
        let seen = null;
        for (const mark of await page.locator('.ltx_figure .ltx_note:not(.ltx_role_footnotemark) > .ltx_note_mark').all()) {
          await mark.evaluate((e) => {
            e.scrollIntoView({ block: 'center' });
            for (let s = e; s; s = s.parentElement) if (getComputedStyle(s).overflowX === 'auto') s.scrollLeft = 1e5;
          });
          const at = await mark.boundingBox();
          for (const x of [0, 1, 0]) await page.mouse.move(at.x + at.width / 2 + x, at.y + at.height / 2);
          await page.waitForTimeout(50);
          const share = await mark.evaluate((e) => {
            const note = e.parentElement.querySelector('.ltx_note_content');
            const box = note.getBoundingClientRect();
            const points = [...Array(25).keys()].map((n) => [n % 5 + 1, Math.floor(n / 5) + 1]);
            return points.filter(([x, y]) => note.parentElement.contains(
              document.elementFromPoint(box.left + box.width * x / 6, box.top + box.height * y / 6))).length / 25;
          });
          seen = Math.min(seen ?? 1, share);
        }
        await page.emulateMedia({ media: 'print' });
        const scrollers = await page.evaluate(() => [...document.querySelectorAll('.ltx_figure, .ltx_flex_cell')]
          .filter((e) => getComputedStyle(e).overflowX === 'auto').length);
        measured[`${name} ${width}`].push(seen, scrollers);
        await page.close();
      }
    } finally {
      await browser.close();
    }
  }
  console.log(JSON.stringify(measured));
})().catch((e) => {
  console.error(String(e));
  process.exit(2);
});
