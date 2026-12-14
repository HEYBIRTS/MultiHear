const { chromium } = require(process.env.PLAYWRIGHT_MODULE || 'playwright');
const [edge, source, destination, width, height] = process.argv.slice(2);
const { pathToFileURL } = require('node:url');
(async () => {
  const browser = await chromium.launch({ executablePath: edge });
  try {
    const page = await browser.newPage({ viewport: { width: +width, height: +height } });
    await page.goto(pathToFileURL(source).href);
    await page.screenshot({ path: destination, omitBackground: true });
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
