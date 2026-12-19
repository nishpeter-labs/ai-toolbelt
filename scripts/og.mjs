// Generates the social share images (public/og.png, public/og-local.png for the Local AI pages,
// and public/og-benchmarks.png for /benchmarks & /sources, all 1200x630) and the home-screen
// icon (public/apple-touch-icon.png, 180x180) from the site's own emblem, palette and fonts.
// The graphics come from the site's own data and artwork. Run after a
// brand change or when catalog counts change: `npm run build && npm run og`. The PNGs are committed.
import { chromium } from '@playwright/test';
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const font = async (pkg, file) =>
  (await readFile(path.join(root, 'node_modules/@fontsource-variable', pkg, 'files', file))).toString('base64');

const display = await font('bricolage-grotesque', 'bricolage-grotesque-latin-wght-normal.woff2');
const sans = await font('inter', 'inter-latin-wght-normal.woff2');

const emblem = (size, ink, cut) => `
  <svg width="${size}" height="${size}" viewBox="0 0 24 24" fill="none">
    <rect x="2.5" y="6" width="19" height="9" rx="2.2" fill="${ink}"/>
    <rect x="5.2" y="8.3" width="3.2" height="4.4" rx="0.9" fill="${cut}"/>
    <rect x="10.4" y="8.3" width="3.2" height="4.4" rx="0.9" fill="${cut}"/>
    <rect x="15.6" y="8.3" width="3.2" height="4.4" rx="0.9" fill="${cut}"/>
    <path d="M6 18H18" stroke="${ink}" stroke-width="2" stroke-linecap="round"/>
  </svg>`;

const fonts = `
  @font-face { font-family: D; src: url(data:font/woff2;base64,${display}); font-weight: 100 900; }
  @font-face { font-family: S; src: url(data:font/woff2;base64,${sans}); font-weight: 100 900; }
  * { margin: 0; box-sizing: border-box; }
  body { -webkit-font-smoothing: antialiased; }`;

// Counts straight from data/.
const data = async (file) => JSON.parse(await readFile(path.join(root, 'data', file), 'utf8'));
const folder = async (dir) => Promise.all((await data(`${dir}/_order.json`)).map((f) => data(`${dir}/${f}.json`)));
const BENCHMARK_SOURCES = await folder('benchmarks/tables');
const READING_LIST = await data('benchmarks/reading-list.json');
const LOCAL_MODELS = await folder('local/models');
const HARDWARE = await folder('local/hardware');

/** The shared card: stone, with the site's own type and one drawn object per section. */
const card = ({ title, text, graphic, css }) => `<!doctype html><style>${fonts}
  body { position: relative; width: 1200px; height: 630px; overflow: hidden; background: linear-gradient(150deg, #fbfaf7, #ebe8e1 60%, #dcd8ce); color: #161615; font-family: S; }
  .copy { position: absolute; left: 76px; top: 70px; bottom: 70px; width: 560px; display: flex; flex-direction: column; }
  .brand { display: flex; align-items: center; gap: 15px; font-family: D; font-weight: 650; font-size: 32px; letter-spacing: -.025em; }
  .tile { width: 58px; height: 58px; border-radius: 16px; background: linear-gradient(150deg, #3b3c39, #151614 60%); display: grid; place-items: center; box-shadow: 0 12px 20px -10px #0009; }
  h1 { margin-top: auto; font-family: D; font-weight: 680; font-size: 80px; line-height: 1; letter-spacing: -.05em; text-wrap: balance; }
  p { margin-top: 22px; font-size: 27px; line-height: 1.4; color: #55524a; text-wrap: pretty; }
  .art { position: absolute; }
  ${css}
</style>
<div class="copy"><div class="brand"><div class="tile">${emblem(40, '#f5f4f0', '#1b1b1a')}</div>AI Toolbelt</div><h1>${title}</h1><p>${text}</p></div>${graphic}`;

const built = (file) =>
  readFile(path.join(root, 'dist', file), 'utf8').catch(() => {
    throw new Error('og: build the site first (npm run build)');
  });

// Home: the logo as an object, with two of the task objects from the page itself.
const layers = (tones, top) =>
  `<span class="facets">${tones.map((tone, i) => `<span class="layer ${tone}">${i === 2 ? top : ''}</span>`).join('')}</span>`;
const home = await built('index.html');
const task = (id) =>
  home.match(
    new RegExp(`name="guide" value="${id}"[^>]*>[\\s\\S]*?(<span class="facets">[\\s\\S]*?</svg></span></span>)`),
  )?.[1] ??
  (() => {
    throw new Error(`og: no task object for ${id}`);
  })();
const object = (inner, x, y, w) =>
  `<span class="art tool-art" style="left:${x}px;top:${y}px;width:${w}px">${inner}</span>`;
const og = card({
  title: 'Which AI<br>should you use?',
  text: 'One clear pick for each task, with every price, score and source behind it.',
  css: `${await readFile(path.join(root, 'styles/art.css'), 'utf8')} .art { position: absolute !important; } .copy { width: 540px; } h1 { font-size: 72px; }`,
  graphic:
    object(layers(['stone', 'jade', 'carbon'], '<span class="stamp"><i></i></span>'), 600, 10, 600) +
    object(task('learning'), 590, 385, 230) +
    object(task('search'), 960, 390, 230),
});

// Benchmarks and sources: the coverage grid.
const nRows = BENCHMARK_SOURCES.reduce((n, s) => n + s.rows.length, 0);
const months = [...new Set(BENCHMARK_SOURCES.map((s) => s.release_date.slice(0, 7)))].sort();
const labs = [...new Set(BENCHMARK_SOURCES.map((s) => s.lab))]
  .map((lab) =>
    months.map((m) => BENCHMARK_SOURCES.filter((s) => s.lab === lab && s.release_date.startsWith(m)).length),
  )
  .sort((a, b) => b.reduce((x, y) => x + y) - a.reduce((x, y) => x + y))
  .slice(0, 10);
const tone = (n) => (n > 3 ? '#4be0ac' : n > 1 ? '#1c9d75' : n ? '#12684e' : '#ffffff12');
const ogBenchmarks = card({
  title: 'AI benchmarks, as published',
  text: `${BENCHMARK_SOURCES.length} official tables and ${nRows.toLocaleString('en-US')} rows, with ${READING_LIST.length} sources you can check.`,
  css: `.art { right: 70px; top: 58px; display: grid; gap: 8px; padding: 34px; border-radius: 44px; background: radial-gradient(90% 90% at 78% 0, #2e3431, #151614 72%); box-shadow: inset 0 1px 0 #ffffff2e, 0 34px 50px -24px #000a; }
    .art div { display: flex; gap: 8px; } .art i { width: 36px; height: 36px; border-radius: 10px; } .copy { width: 520px; } h1 { font-size: 72px; }`,
  graphic: `<div class="art">${labs.map((row) => `<div>${row.map((n) => `<i style="background:${tone(n)}"></i>`).join('')}</div>`).join('')}</div>`,
});

// Local AI: the drawn computers.
const drawn = async (shape, x, y, w) =>
  `<img class="art" style="left:${x}px;top:${y}px" width="${w}" src="data:image/svg+xml;base64,${(await readFile(path.join(root, `art/${shape}.svg`))).toString('base64')}">`;
const ogLocal = card({
  title: 'What AI can your computer run?',
  text: `${LOCAL_MODELS.length} open models checked against ${HARDWARE.length} computers and graphics cards.`,
  css: '.copy { width: 540px; } h1 { font-size: 74px; }',
  graphic: (
    await Promise.all([drawn('laptop', 640, 20, 520), drawn('desktop', 880, 300, 320), drawn('card', 590, 330, 380)])
  ).join(''),
});

const icon = `<!doctype html><style>${fonts}
  body { width: 180px; height: 180px; background: radial-gradient(120% 120% at 70% 0, #3a3f3c, #141513 70%); display: grid; place-items: center; }
</style>${emblem(126, '#f5f4f0', '#1a1b19')}`;

const browser = await chromium.launch();
const page = await browser.newPage({ deviceScaleFactor: 1 });
await page.setViewportSize({ width: 1200, height: 630 });
await page.setContent(og);
await page.evaluate(() => document.fonts.ready);
await page.screenshot({ path: path.join(root, 'public/og.png') });
await page.setContent(ogLocal);
await page.evaluate(() => document.fonts.ready);
await page.screenshot({ path: path.join(root, 'public/og-local.png') });
await page.setContent(ogBenchmarks);
await page.evaluate(() => document.fonts.ready);
await page.screenshot({ path: path.join(root, 'public/og-benchmarks.png') });
await page.setViewportSize({ width: 180, height: 180 });
await page.setContent(icon);
await page.screenshot({ path: path.join(root, 'public/apple-touch-icon.png') });
await browser.close();
console.log('og: wrote public/og.png, og-local.png, og-benchmarks.png and apple-touch-icon.png');
