// Render an HTML file at the given viewport widths, under a site stylesheet setting a line-height in several places,
// and report, per list-item label (`li.ltx_item > .ltx_tag`, `dt.ltx_item > .ltx_tag`), how far its baseline sits from
// its body's first baseline (issue 1209): each baseline is the bottom of a zero-size inline-block put just before the
// first glyph, formula or inline box of the label and of the body (a dt's body is its dd).
//
// Usage:   node measure_item_tags.js <file-url> [width,...]
//          (Chrome; with LATEXML_FIREFOX=<firefox executable> Firefox as well)
// Output:  JSON { "<engine>/<width>/<site>": [{ id, kind, label, diff, body }] }, `site` the added stylesheet ('none'
//          for none); kind the item's element (li, dt);
//          diff = label baseline - body baseline in px (negative: the label rides high), null for an item with no body;
//          body the start of the body's first text (or the tag name of its first formula or box). Exit 2 on error.
const pw = require('playwright-core');

const SITES = {
  none: '',
  'p-1.5em': '.ltx_p{line-height:1.5em}',
  'p-2em': '.ltx_p{line-height:2em}',
  'para-1.8em': '.ltx_para{line-height:1.8em}',
  'page-1.5em': 'div.ltx_page_main{line-height:1.5em}',
  'rtl-p-2em': 'html{direction:rtl} .ltx_p{line-height:2em}',
};

(async () => {
  const url = process.argv[2];
  const widths = (process.argv[3] || '1280,375').split(',').map(Number);
  if (!url) {
    console.error('usage: node measure_item_tags.js <file-url> [widths]');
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
      for (const w of widths) {
        for (const [site, css] of Object.entries(SITES)) {
          const page = await browser.newPage({ viewport: { width: w, height: 900 } });
          await page.goto(url, { waitUntil: 'load' });
          if (css) await page.addStyleTag({ content: css });
          out[`${name}/${w}/${site}`] = await page.evaluate(() => {
            // the first glyph (outside math), formula or inline box under root in document order, past `skip`
            const leaf = (root, skip) => {
              const walker = document.createTreeWalker(root, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT, {
                acceptNode: (x) => {
                  if (skip && skip.contains(x)) return NodeFilter.FILTER_REJECT;
                  if (x.nodeType === 3) {
                    return /\S/.test(x.data) && !x.parentElement.closest('math')
                      ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_SKIP;
                  }
                  return /^(math|img|svg)$/i.test(x.tagName) || x.classList.contains('ltx_rule')
                    ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_SKIP;
                },
              });
              return walker.nextNode();
            };
            // the baseline of the line a node sits on: a zero-size inline-block's bottom is its baseline
            const base = (x) => {
              if (!x) return null;
              const s = document.createElement('span');
              s.style.cssText = 'display:inline-block;width:0;height:0;margin:0;padding:0;border:0';
              x.parentNode.insertBefore(s, x);
              const y = s.getBoundingClientRect().bottom;
              s.remove();
              return y;
            };
            return Array.from(document.querySelectorAll('li.ltx_item > .ltx_tag, dt.ltx_item > .ltx_tag')).map((t) => {
              const it = t.parentElement;
              const dd = it.tagName === 'DT' && it.nextElementSibling && it.nextElementSibling.tagName === 'DD'
                ? it.nextElementSibling : null;
              const body = it.tagName === 'DT' ? dd && leaf(dd, null) : leaf(it, t);
              const tb = base(leaf(t, null));
              const bb = base(body);
              return {
                id: it.id,
                kind: it.tagName.toLowerCase(),
                label: t.textContent.trim(),
                diff: tb === null || bb === null ? null : +(tb - bb).toFixed(2),
                body: body ? (body.nodeType === 3 ? body.data.trim() : body.tagName.toLowerCase()).slice(0, 24) : null,
              };
            });
          });
          await page.close();
        }
      }
    } finally {
      await browser.close();
    }
  }
  console.log(JSON.stringify(out));
})().catch((e) => {
  console.error(String(e));
  process.exit(2);
});
