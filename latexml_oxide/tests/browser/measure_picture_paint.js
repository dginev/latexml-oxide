// Render an HTML file and report, per outermost `svg` (a picture), whether the browser paints it and where it puts
// the text around it: `ink` is the number of page pixels that change when that svg alone is hidden
// (`visibility:hidden`, which keeps its layout), so 0 means nothing of the picture is drawn; `gap` is the x distance
// from the last glyph before the svg to the first glyph after it (the picture's layout advance) and `dy` the
// second glyph's baseline shift against the first, both null for a picture outside a text line; `x` is the drawing's
// left edge, `svgx` the svg box's, `mid` and `left` its containing block's content-box middle and left edge (the
// enclosing figure or paragraph); `y` is the drawing's vertical middle, `origin` the svg box's bottom edge (the
// picture's origin, where the y-flip puts it). `paras` gives each paragraph's text and height, `panels` each panel
// rule's (a `\rule` set as a figure panel) left edge, width, top and vertical middle (`vmid`), and its figure's middle.
//
// Usage:   node measure_picture_paint.js <file-url>
//          (Chrome; with LATEXML_FIREFOX=<firefox executable> Firefox as well)
// Output:  JSON { "<engine>": { svgs: [{ width, height, style, ink, before, after, gap, dy, x, svgx, y, origin, mid,
//                                       left }],
//                               paras: [{ text, height }], panels: [{ x, width, top, vmid, mid, left }] } }.
//          Exit 2 on error.
const pw = require('playwright-core');

// Pixels differing between two PNG screenshots of the same size, decoded by the browser itself.
async function differing(page, a, b) {
  return page.evaluate(
    async ([a, b]) => {
      const pixels = async (b64) => {
        const bytes = Uint8Array.from(atob(b64), (c) => c.charCodeAt(0));
        const bmp = await createImageBitmap(new Blob([bytes], { type: 'image/png' }));
        const c = new OffscreenCanvas(bmp.width, bmp.height);
        const g = c.getContext('2d');
        g.drawImage(bmp, 0, 0);
        return g.getImageData(0, 0, bmp.width, bmp.height).data;
      };
      const [p, q] = [await pixels(a), await pixels(b)];
      if (p.length !== q.length) return -1;
      let n = 0;
      for (let i = 0; i < p.length; i += 4) {
        if (p[i] !== q[i] || p[i + 1] !== q[i + 1] || p[i + 2] !== q[i + 2]) n++;
      }
      return n;
    },
    [a.toString('base64'), b.toString('base64')],
  );
}

(async () => {
  const url = process.argv[2];
  if (!url) {
    console.error('usage: node measure_picture_paint.js <file-url>');
    process.exit(2);
  }
  const engines = [['chrome', () => pw.chromium.launch({
    channel: 'chrome', headless: true, args: ['--no-sandbox', '--disable-gpu'] })]];
  if (process.env.LATEXML_FIREFOX) {
    engines.push(['firefox', () => pw.firefox.launch({
      executablePath: process.env.LATEXML_FIREFOX, headless: true })]);
  }
  const out = {};
  for (const [name, launch] of engines) {
    const browser = await launch();
    try {
      const page = await browser.newPage({ viewport: { width: 800, height: 600 } });
      await page.goto(url, { waitUntil: 'load' });
      const run = await page.evaluate(() => {
        const svgs = Array.from(document.querySelectorAll('svg')).filter((s) => !s.parentElement.closest('svg'));
        // The glyph box of the text character next to `node` in document order, inside its paragraph.
        const glyph = (node, forward) => {
          const root = node.closest('.ltx_p');
          if (!root) return null;
          const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
          const texts = [];
          for (let t = walk.nextNode(); t; t = walk.nextNode()) {
            if (!node.contains(t) && t.data.trim()) texts.push(t);
          }
          const side = forward
            ? texts.find((t) => node.compareDocumentPosition(t) & Node.DOCUMENT_POSITION_FOLLOWING)
            : texts.filter((t) => node.compareDocumentPosition(t) & Node.DOCUMENT_POSITION_PRECEDING).pop();
          if (!side) return null;
          const data = side.data.replace(/\s+$/, '');
          const at = forward ? side.data.search(/\S/) : data.length - 1;
          const r = document.createRange();
          r.setStart(side, at);
          r.setEnd(side, at + 1);
          const box = r.getBoundingClientRect();
          return { ch: side.data[at], left: box.left, right: box.right, bottom: box.bottom };
        };
        // The content box of the figure or paragraph the svg sits in.
        const content = (node) => {
          const box = node.closest('figure, .ltx_para');
          const r = box.getBoundingClientRect();
          const cs = getComputedStyle(box);
          const left = r.left + parseFloat(cs.borderLeftWidth) + parseFloat(cs.paddingLeft);
          const right = r.right - parseFloat(cs.borderRightWidth) - parseFloat(cs.paddingRight);
          return { left: +left.toFixed(2), mid: +((left + right) / 2).toFixed(2) };
        };
        window.__svgs = svgs;
        return {
          svgs: svgs.map((s) => {
            const [b, a] = [glyph(s, false), glyph(s, true)];
            const g = s.querySelector('g').getBoundingClientRect();
            return {
              width: s.getAttribute('width'),
              height: s.getAttribute('height'),
              style: s.getAttribute('style'),
              before: b && b.ch,
              after: a && a.ch,
              gap: b && a ? +(a.left - b.right).toFixed(2) : null,
              dy: b && a ? +(a.bottom - b.bottom).toFixed(2) : null,
              x: +g.left.toFixed(2),
              svgx: +s.getBoundingClientRect().left.toFixed(2),
              y: +((g.top + g.bottom) / 2).toFixed(2),
              origin: +s.getBoundingClientRect().bottom.toFixed(2),
              ...content(s),
            };
          }),
          paras: Array.from(document.querySelectorAll('.ltx_p')).map((p) => ({
            text: p.textContent.replace(/\s+/g, ' ').trim(),
            height: +p.getBoundingClientRect().height.toFixed(2),
          })),
          panels: Array.from(document.querySelectorAll('.ltx_rule.ltx_figure_panel')).map((r) => {
            const box = r.getBoundingClientRect();
            return {
              x: +box.left.toFixed(2),
              width: +box.width.toFixed(2),
              top: +box.top.toFixed(2),
              vmid: +((box.top + box.bottom) / 2).toFixed(2),
              ...content(r),
            };
          }),
        };
      });
      const shown = await page.screenshot({ fullPage: true });
      for (let i = 0; i < run.svgs.length; i++) {
        await page.evaluate((i) => { window.__svgs[i].style.visibility = 'hidden'; }, i);
        const hidden = await page.screenshot({ fullPage: true });
        await page.evaluate((i) => { window.__svgs[i].style.visibility = ''; }, i);
        run.svgs[i].ink = await differing(page, shown, hidden);
      }
      out[name] = run;
    } finally {
      await browser.close();
    }
  }
  console.log(JSON.stringify(out));
})().catch((e) => {
  console.error(e);
  process.exit(2);
});
