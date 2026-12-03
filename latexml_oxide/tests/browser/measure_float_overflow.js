// Render an HTML file at 375 and 1280 px and report, per float (`.ltx_figure`, `.ltx_table`), where its children
// sit against the page's scroll origin, for the issue #1135 guard: a child wider than its float must stay in scroll
// reach (its left edge at x >= 0; nothing scrolls to a negative x), and a narrow child must stay centred.
//
// Usage:   node measure_float_overflow.js <file-url>
//          LATEXML_BROWSER_ENGINE=firefox LATEXML_FIREFOX_PATH=<playwright firefox> renders in Firefox.
// Output:  JSON [{ vw, docScrollWidth, floats: [{ key, left, width, centre, minDescendantLeft,
//          kids: [{ tag, cls, left, right, centre }] }] }], one entry per width; `key` is the float's caption
//          text, or the start of its text without one; `left`/`width`/`centre` of a float are its content box's;
//          x values are relative to the scroll origin.
//          Exit 2 on error.
const { chromium, firefox } = require('playwright-core');

(async () => {
  const url = process.argv[2];
  if (!url) {
    console.error('usage: node measure_float_overflow.js <file-url>');
    process.exit(2);
  }
  const browser =
    process.env.LATEXML_BROWSER_ENGINE === 'firefox'
      ? await firefox.launch({ executablePath: process.env.LATEXML_FIREFOX_PATH, headless: true })
      : await chromium.launch({
          channel: 'chrome',
          headless: true,
          args: ['--no-sandbox', '--disable-gpu'],
        });
  try {
    const out = [];
    for (const width of [375, 1280]) {
      const page = await browser.newPage({ viewport: { width, height: 800 } });
      await page.goto(url, { waitUntil: 'networkidle' });
      out.push(
        await page.evaluate(() => {
          const x = (r) => r.left + window.scrollX;
          const floats = Array.from(document.querySelectorAll('.ltx_figure, .ltx_table')).map((f) => {
            const cap = f.querySelector(':scope > .ltx_caption');
            const key = (cap ? cap.textContent : f.textContent).trim().replace(/\s+/g, ' ').slice(0, 40);
            const fr = f.getBoundingClientRect();
            const cs = getComputedStyle(f);
            const inner = x(fr) + parseFloat(cs.borderLeftWidth) + parseFloat(cs.paddingLeft);
            const innerW =
              fr.width -
              parseFloat(cs.borderLeftWidth) -
              parseFloat(cs.paddingLeft) -
              parseFloat(cs.paddingRight) -
              parseFloat(cs.borderRightWidth);
            // Every laid-out descendant: a part off the left edge is out of reach however deep it sits.
            const sized = Array.from(f.querySelectorAll('*'))
              .map((e) => e.getBoundingClientRect())
              .filter((r) => r.width > 0 && r.height > 0);
            return {
              key,
              left: inner,
              width: innerW,
              centre: inner + innerW / 2,
              minDescendantLeft: Math.min(...sized.map(x)),
              kids: Array.from(f.children)
                .filter((c) => c !== cap)
                .map((c) => {
                  const r = c.getBoundingClientRect();
                  return {
                    tag: c.tagName.toLowerCase(),
                    cls: c.className,
                    left: x(r),
                    right: x(r) + r.width,
                    centre: x(r) + r.width / 2,
                  };
                }),
            };
          });
          return { vw: window.innerWidth, docScrollWidth: document.documentElement.scrollWidth, floats };
        }),
      );
      await page.close();
    }
    console.log(JSON.stringify(out));
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(String(e));
  process.exit(2);
});
