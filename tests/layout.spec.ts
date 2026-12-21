import { expect, test, type Locator, type Page } from '@playwright/test';
import { withoutLoadingAhead } from './helpers';
import { RULES } from './rules';

/**
 * Layout that went wrong once, on phones and desktops. Each page loads only the stylesheets it names, so a page
 * that forgot one drew its pictures, bars or charts broken (the build now refuses that: crates/generate/src/styles.rs).
 * These tests look at the result the way a visitor would.
 */

const ready = (page: Page) => page.waitForSelector('html[data-ready]');
const top = async (l: Locator) => Math.round((await l.boundingBox())!.y);

test('3D icons keep their shape on every page that draws them', async ({ page }) => {
  for (const path of ['/', '/best', '/apps', '/apps/claude']) {
    await page.goto(path);
    const art = page.locator('.tool-art').first();
    await expect(art, path).toHaveCSS('display', 'grid');
    expect((await art.locator('.layer').first().boundingBox())!.height, path).toBeGreaterThan(10);
  }
});

test('action buttons stay in their rows', async ({ page, isMobile }) => {
  // An empty place the finder may fill used to take a slot and push Share onto a line of its own.
  await page.goto('/apps/claude');
  await ready(page);
  const actions = page.locator('.model-actions').first();
  expect(await top(actions.getByRole('button', { name: 'Share' }))).toBe(
    await top(actions.getByRole('link', { name: 'Compare every app' })),
  );

  // On phones the first action spans the row; the wrapper around it used to squeeze it into half.
  await page.goto('/local/models/gpt-oss-20b');
  await ready(page);
  const row = page.locator('.model-actions').first();
  const check = await row.getByRole('link', { name: 'Check my computer' }).boundingBox();
  if (isMobile) expect(check!.width).toBeGreaterThan((await row.boundingBox())!.width - 2);
  expect(await top(row.getByRole('button', { name: 'Share' }))).toBe(
    await top(row.getByRole('link', { name: 'Set it up' })),
  );
});

test('drawn computers in lists keep their size', async ({ page }) => {
  await page.goto('/local/models/gpt-oss-20b');
  const mark = page.locator('.device-mark').first();
  await mark.scrollIntoViewIfNeeded();
  expect((await mark.boundingBox())!.height).toBeLessThan(100);
});

test('the open models list shows its memory bars', async ({ page }) => {
  await page.goto('/local/models');
  const bar = page.locator('.mem-track').first();
  await expect(bar).toHaveCSS('height', '5px');
  expect((await bar.locator('i').boundingBox())!.width).toBeGreaterThan(0);
});

test('local against cloud draws its lines over time', async ({ page }) => {
  await page.goto('/local/cost');
  await ready(page);
  const field = page.locator('.over-field').first();
  expect((await field.boundingBox())!.height).toBeGreaterThan(150);
  await expect(field.locator('svg')).toHaveCSS('position', 'absolute');
  await expect(field.locator('path').first()).toHaveCSS('fill', 'none');
});

test('the hardware menus sit side by side', async ({ page }) => {
  await page.goto('/local/hardware');
  const menus = page.locator('.hw-controls select');
  expect(await top(menus.nth(1))).toBe(await top(menus.nth(0)));
});

/** Adds up how far things moved by themselves while a page loads. Call before opening it. */
const watchMoves = async (page: Page) => {
  await page.addInitScript(() => {
    (globalThis as unknown as { moved: number }).moved = 0;
    new PerformanceObserver((list) => {
      for (const e of list.getEntries() as (PerformanceEntry & { value: number; hadRecentInput: boolean })[]) {
        if (!e.hadRecentInput) (globalThis as unknown as { moved: number }).moved += e.value;
      }
    }).observe({ type: 'layout-shift', buffered: true });
  });
  return () => page.evaluate(() => (globalThis as unknown as { moved: number }).moved);
};

test('a comparison opened from a link draws without moving the page', async ({ page }) => {
  // The footer used to show under the empty page, then jump away once the comparison drew.
  const moved = await watchMoves(page);
  await page.goto(`/compare?m=${RULES.comparisons[0].ids.join(',')}`);
  await ready(page);
  await page.waitForTimeout(300);
  expect(await moved()).toBeLessThan(0.01);
});

test('text keeps its lines when the web font arrives late', async ({ page }) => {
  // Boxes sized by a letter's width used to change with the font, so their text wrapped again and moved the page.
  const moved = await watchMoves(page);
  await page.route('**/*.woff2', async (r) => {
    await new Promise((done) => setTimeout(done, 600));
    await r.continue();
  });
  for (const path of ['/benchmarks', '/models', '/local/models', '/local/setup']) {
    await page.goto(path);
    await ready(page);
    await page.evaluate(() => document.fonts.ready);
    await page.waitForTimeout(150);
    expect(await moved(), path).toBeLessThan(0.05);
  }
});

test('pages draw with the small fonts alone', async ({ page }) => {
  // The full ones stand behind them for letters they leave out. A page that asks for one sends twice the fonts.
  await withoutLoadingAhead(page);
  const full = new Set<string>();
  page.on('request', (r) => {
    if (/-latin-.*\.woff2/.test(r.url()))
      full.add(`${new URL(page.url()).pathname} asks for ${r.url().split('/').pop()}`);
  });
  for (const path of [
    '/',
    '/apps',
    '/models',
    '/models/claude-opus-5-5',
    '/pro',
    '/best/coding',
    '/benchmarks',
    '/local',
  ]) {
    await page.goto(path);
    await ready(page);
    await page.evaluate(() => {
      for (const fold of document.querySelectorAll<HTMLDetailsElement>('main details')) fold.open = true;
      return document.fonts.ready.then(() => {});
    });
  }
  expect([...full]).toEqual([]);
});

test('the setup guide opens on the visitor’s own system without jumping', async ({ browser, isMobile }) => {
  test.skip(isMobile, 'phones read the Mac steps');
  const context = await browser.newContext({
    viewport: { width: 1350, height: 940 },
    userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/147.0.0.0',
  });
  const page = await context.newPage();
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'platform', { get: () => 'Win32' });
    Object.defineProperty(navigator, 'userAgentData', { get: () => ({ platform: 'Windows' }) });
  });
  const moved = await watchMoves(page);
  await page.route('**/*.wasm', async (r) => {
    await new Promise((done) => setTimeout(done, 600));
    await r.continue();
  });
  await page.goto('/local/setup');
  await ready(page);
  await page.waitForTimeout(200);
  await expect(page.getByRole('button', { name: 'Windows' })).toHaveAttribute('aria-pressed', 'true');
  expect(await moved()).toBeLessThan(0.02);
  await context.close();
});

test('an app’s plans don’t jump open on a slow connection', async ({ page }) => {
  // Their lists used to open only once the script arrived, pushing the page down. Here it comes late.
  const moved = await watchMoves(page);
  await page.route('**/assets/boot-*.js', async (r) => {
    await new Promise((done) => setTimeout(done, 700));
    await r.continue();
  });
  for (const app of ['copilot', 'chatgpt']) {
    await page.goto(`/apps/${app}`);
    await ready(page);
    await page.waitForTimeout(200);
    expect(await moved(), app).toBeLessThan(0.02);
  }
});
