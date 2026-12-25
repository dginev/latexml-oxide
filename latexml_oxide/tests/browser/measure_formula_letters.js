// Report the drawn size (px) of every letter of every formula, by letter.
//
// Usage:   node measure_formula_letters.js <file-url>
//          (Chrome; with LATEXML_FIREFOX=<firefox executable> Firefox as well)
// Output:  JSON { "<engine>": { "<letter>": px } }. Exit 2 on error.
const pw = require('playwright-core');

(async () => {
  const url = process.argv[2];
  if (!url) {
    console.error('usage: node measure_formula_letters.js <file-url>');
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
      const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
      await page.goto(url, { waitUntil: 'load' });
      out[name] = await page.evaluate(() => Object.fromEntries(
        Array.from(document.querySelectorAll('math mi'), (letter) => [
          letter.textContent.normalize('NFKC'), parseFloat(getComputedStyle(letter).fontSize)])));
    } finally {
      await browser.close();
    }
  }
  console.log(JSON.stringify(out));
})().catch((e) => { console.error(e); process.exit(2); });
