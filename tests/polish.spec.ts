import { expect, test, type Page } from '@playwright/test';

/** Layout faults found in the December 2026 audit. Each was invisible to the other tests, so each keeps its own. */

const ready = (page: Page) => page.waitForSelector('html[data-ready]');
const isPhone = (page: Page) => (page.viewportSize()?.width ?? 0) < 761;

test('on a phone, each app on Home reads as one row: logo, name, price', async ({ page }) => {
  test.skip(!isPhone(page), 'Phones show the apps as a list.');
  await page.goto('/');
  const rows = await page.locator('.shelf-apps a').evaluateAll((links) =>
    links.map((a) => {
      const box = (s: string) => a.querySelector(s)!.getBoundingClientRect();
      const [logo, name, note] = [box('.brand-tile'), box('strong'), box('span:not(.brand-tile)')];
      return { beside: name.left >= logo.right && note.left === name.left, height: a.getBoundingClientRect().height };
    }),
  );
  expect(rows.length).toBeGreaterThan(3);
  for (const row of rows) {
    expect(row.beside).toBe(true);
    expect(row.height).toBeLessThan(90);
  }
});

test('the task tiles on Home stay put when the answer beside them grows', async ({ page }) => {
  await page.goto('/');
  await ready(page);
  const tile = page.locator('.launch-task').first();
  const before = (await tile.boundingBox())!.y;
  await page.locator('.feature-actions summary:visible').click();
  await expect(page.locator('.feature-actions .evidence:visible')).toBeVisible();
  expect((await tile.boundingBox())!.y).toBe(before);
});

test('ticking a model doesn’t move the columns', async ({ page }) => {
  await page.goto('/models');
  await ready(page);
  const name = page.locator('.directory-table tbody .directory-name a').first();
  const before = (await name.boundingBox())!.x;
  await page.locator('.directory-table tbody input[type=checkbox]').first().check();
  await expect(page.locator('.compare-dock')).toBeVisible();
  expect((await name.boundingBox())!.x).toBe(before);
});

test('every page title starts at the same height', async ({ page }) => {
  const tops = new Map<string, number>();
  for (const path of [
    '/find',
    '/apps',
    '/pro',
    '/models',
    '/compare',
    '/cost',
    '/coding',
    '/coding/tools',
    '/coding/builders',
    '/agents',
    '/make',
    '/best',
    '/changelog',
    '/methods',
    '/sources',
    '/local',
    '/local/models',
    '/local/hardware',
    '/local/setup',
    '/local/cost',
    '/nothing-here',
  ]) {
    await page.goto(path);
    tops.set(path, Math.round((await page.locator('h1').boundingBox())!.y));
  }
  expect([...new Set(tops.values())], JSON.stringify([...tops])).toHaveLength(1);
});

test('a short page still reaches the bottom of the window', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 1600 });
  await page.goto('/nothing-here');
  await ready(page);
  const footer = (await page.locator('.site-footer').boundingBox())!;
  expect(Math.round(footer.y + footer.height)).toBe(1600);
  await page.locator('main').getByRole('button', { name: 'Search' }).click();
  await expect(page.getByRole('dialog')).toBeVisible();
});

test('maker logos fill their tiles in the local lists', async ({ page }) => {
  for (const [path, logo] of [
    ['/local/models', '.directory-name .local-mark:not(.is-wide) .local-mark-img'],
    ['/local/setup', '.local-recipe-marks .local-mark:not(.is-wide) .local-mark-img'],
  ]) {
    await page.goto(path);
    expect((await page.locator(logo).first().boundingBox())!.width, path).toBeGreaterThanOrEqual(19);
  }
});

test('rows that open are tall enough to tap', async ({ page }) => {
  for (const [path, row] of [
    ['/local', '.local-faq summary'],
    ['/local', '.local-tech summary'],
    ['/methods', '.method-text summary'],
    ['/coding/tools', '.tool-card summary'],
    ['/apps/claude', '.plan-card summary'],
    ['/benchmarks', '.bm-stack summary'],
  ]) {
    await page.goto(path);
    expect((await page.locator(row).first().boundingBox())!.height, `${path} ${row}`).toBeGreaterThanOrEqual(44);
  }
});

test('long numbers show their thousands, and turn plain while you edit', async ({ page }) => {
  for (const [path, label] of [
    ['/cost', 'Each request reads'],
    ['/local/cost', 'Requests a month'],
  ]) {
    await page.goto(path);
    await ready(page);
    const field = page.getByLabel(label, { exact: false }).first();
    await field.fill('250000');
    const shown = page.locator('.field-shown', { hasText: '250,000' });
    await expect(shown).toBeHidden();
    await field.blur();
    await expect(shown).toBeVisible();
    await expect(field).toHaveValue('250000');
  }
});

test('a wide screen shows every plan in full, level with the others', async ({ page }) => {
  await page.goto('/apps/claude');
  await ready(page);
  const open = page.locator('.plan-card details[open]');
  if (isPhone(page)) return expect(open).toHaveCount(1);
  await expect(open).toHaveCount(await page.locator('.plan-card').count());
  const tops = await page
    .locator('.plan-card summary')
    .evaluateAll((all) => all.slice(0, 3).map((s) => Math.round(s.getBoundingClientRect().top)));
  expect(new Set(tops).size).toBe(1);
});

test('bars on the calculator share one straight scale', async ({ page }) => {
  test.skip(isPhone(page), 'Phones leave the bars out.');
  await page.goto('/cost');
  await ready(page);
  const rows = await page.locator('.cost-row-card:not(.na)').evaluateAll((cards) =>
    cards.map((c) => ({
      price: Number(c.querySelector('.cost-row-sum strong')!.textContent!.replace(/[^\d.]/g, '')),
      bar: [...c.querySelectorAll('.cost-stack-track > div')].reduce(
        (sum, d) => sum + d.getBoundingClientRect().width,
        0,
      ),
    })),
  );
  const top = rows.reduce((a, b) => (b.price > a.price ? b : a));
  for (const row of rows.filter((r) => r.price > top.price * 0.05)) {
    expect(Math.abs(row.bar / top.bar - row.price / top.price)).toBeLessThan(0.02);
  }
});

test('nothing on Home but the model panel is carbon', async ({ page }) => {
  await page.goto('/');
  const dark = await page
    .locator('main :is(section,aside,article)')
    .evaluateAll((all) => all.filter((el) => /radial-gradient/.test(getComputedStyle(el).backgroundImage)).length);
  expect(dark).toBe(1);
});
