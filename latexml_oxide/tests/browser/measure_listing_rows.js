// Render an HTML file and report (batch ALGOPEN), for each code listing or algorithm, how many lines it has and on how
// many rows they stand.
//
// Usage:   node measure_listing_rows.js <file-url> [width]
// Output:  JSON { lines: [n], rows: [n], spans, colour_short, tallest, paragraphs: [[wraps, out]] }: `spans` the lines set as <span>; `colour_short`
//          the px by which a coloured line is narrower than its listing; `tallest` the highest line in units of the lowest.
//          `paragraphs` each text paragraph of an algorithm: whether it stands on more than one row, and the px by which its
//          content passes its right edge. Exit 2 on error.
const { chromium } = require('playwright-core');

(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: true, args: ['--no-sandbox', '--disable-gpu'] });
  try {
    const page = await browser.newPage({ viewport: { width: Number(process.argv[3] || 1280), height: 900 } });
    await page.goto(process.argv[2], { waitUntil: 'load' });
    console.log(JSON.stringify(await page.evaluate(() => {
      const listings = [...document.querySelectorAll('.ltx_listing')];
      const lines = (listing) => [...listing.querySelectorAll('.ltx_listingline')];
      const box = (element) => element.getBoundingClientRect();
      const heights = listings.flatMap(lines).map((line) => box(line).height).filter((height) => height > 0);
      const coloured = document.querySelector('.ltx_listingline[style*="--ltx-bg-color"]');
      return {
        lines: listings.map((listing) => lines(listing).length),
        rows: listings.map((listing) => new Set(lines(listing).map((line) => Math.round(box(line).top))).size),
        spans: document.querySelectorAll('span.ltx_listingline').length,
        colour_short: coloured && Math.round(box(coloured.closest('.ltx_listing')).width - box(coloured).width),
        tallest: Math.max(...heights) / Math.min(...heights),
        paragraphs: [...document.querySelectorAll('.ltx_listingline_paragraph')].map((line) => [
          box(line).height > 1.9 * Math.min(...heights),
          line.scrollWidth - line.clientWidth,
        ]),
      };
    })));
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(String(e));
  process.exit(2);
});
