// Render an HTML file and report (batch PICCSS) how far the widest picture of a figure panel reaches over its panel, the
// least width of a scaled one as a part of its own, how far an image that is a whole TikZ node stands from the node's
// place, and how far a text beside an image starts from the image's right bottom corner.
//
// Usage:   node measure_pictures_in_place.js <file-url> [width]
// Output:  JSON { panels, over_panel, scaled, scaled_part, image_off, text_dx, text_dy } (px). Exit 2 on error.
const { chromium } = require('playwright-core');

(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: true, args: ['--no-sandbox', '--disable-gpu'] });
  try {
    const page = await browser.newPage({ viewport: { width: Number(process.argv[3] || 1280), height: 900 } });
    await page.goto(process.argv[2], { waitUntil: 'load' });
    console.log(JSON.stringify(await page.evaluate(() => {
      const box = (element) => element.getBoundingClientRect();
      const pictures = [...document.querySelectorAll('.ltx_flex_cell svg.ltx_picture')];
      const scaled = pictures.filter((svg) => svg.closest('.ltx_transformed_inner'));
      const panels = pictures.filter((svg) => !scaled.includes(svg));
      const cell = (svg) => box(svg.closest('.ltx_flex_cell'));
      const [image, beside] = [...document.querySelectorAll('foreignObject img')].map(box);
      // the frame drawn on the node's edge (its line is 0.4pt thick)
      const frame = box([...document.querySelectorAll('svg.ltx_picture path')].pop());
      const text = document.createRange();
      text.selectNodeContents([...document.querySelectorAll('foreignObject img')][1].nextSibling);
      const word = text.getBoundingClientRect();
      return {
        panels: panels.length,
        over_panel: Math.max(...panels.map((svg) => box(svg).width - cell(svg).width)),
        scaled: scaled.length,
        scaled_part: Math.min(...scaled.map((svg) => box(svg).width / svg.viewBox.baseVal.width)),
        image_off: (image.top + image.bottom - frame.top - frame.bottom) / 2,
        text_dx: word.left - beside.right,
        text_dy: word.bottom - beside.bottom,
      };
    })));
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(String(e));
  process.exit(2);
});
