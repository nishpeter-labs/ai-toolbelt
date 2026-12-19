import { test, expect } from '@playwright/test';
// The rules themselves (advice completeness, holds on quotas, speeds and downloads) are tested in Rust:
// crates/facts/checks.rs, crates/rules/src/apps.rs and crates/rules/src/local.rs.

test('stale setup links explain the problem before offering a different build', async ({ page }) => {
  for (const query of ['model=retired', 'model=qwen3-8-27b&build=removed']) {
    await page.goto(`/local/setup?${query}`);
    await expect(page.locator('.setup-unavailable')).toBeVisible();
    await expect(page.locator('main pre')).toHaveCount(0);
    await page.reload();
    await expect(page.locator('.setup-unavailable')).toBeVisible();
  }
});

test('free coding advice distinguishes chat from separately billed tools', async ({ page }) => {
  await page.goto('/find?job=coding&budget=0');
  await expect(page.locator('.pick-results')).toContainText('project files');
  await page.getByRole('link', { name: 'Compare coding tools' }).click();
  await expect(page.locator('.page-hero')).toContainText('free chat plan');
  await expect(page.locator('.tool-billing').first()).toBeVisible();
});

test('exports revalidate alongside the revision', async ({ request }) => {
  for (const path of [
    '/revision.json',
    '/data/models.json',
    '/data/sources.json',
    '/data/benchmarks.json',
    '/llms.txt',
    '/llms-full.txt',
  ]) {
    const response = await request.get(path);
    expect(response.status()).toBe(200);
    expect(response.headers()['cache-control'], path).toContain('max-age=0');
  }
});

test.skip('reconnecting during a stalled check retries once without losing the task', async ({ page }) => {
  let release!: () => void;
  const blocked = new Promise<void>((resolve) => {
    release = resolve;
  });
  let calls = 0;
  await page.route('**/revision.json', async (route) => {
    if (++calls === 1) {
      await blocked;
      return route.fulfill({ status: 503, body: '' });
    }
    return route.continue();
  });
  await page.goto('/find?job=coding&budget=0');
  await expect.poll(() => calls).toBe(1);
  await page.evaluate(() => {
    window.dispatchEvent(new Event('online'));
    window.dispatchEvent(new Event('online'));
  });
  release();
  await expect.poll(() => calls).toBe(2);
  await expect(page.getByText(/Couldn’t check for updates/)).toHaveCount(0);
  expect(new URL(page.url()).searchParams.get('budget')).toBe('0');
});

test('keyboard inspection follows the map and search returns focus at narrow widths', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 640 });
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/pro');
  await page.waitForSelector('html[data-ready]');
  const search = page.getByRole('button', { name: 'Search models, apps, and tools' });
  await search.focus();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('combobox')).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(search).toBeFocused();
  await page.getByText('Every scored model, in a list').click();
  const inspect = page.getByRole('button', { name: 'Inspect GPT-6.3 Astra', exact: true });
  await inspect.focus({ timeout: 3000 });
  await page.keyboard.press('Enter');
  await expect(inspect).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('.map-inspector')).toContainText('GPT-6.3 Astra');
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
});

test('coding names a tool and a model, and links to both', async ({ page }) => {
  await page.goto('/for/coding');
  const pick = page.locator('.tool-pick');
  await expect(pick.getByRole('heading')).toHaveText('Antigravity with Gemini 4 Neon');
  await pick.getByRole('link', { name: 'See the model' }).click();
  await expect(page.locator('h1')).toHaveText('Gemini 4 Neon');
  await page.goBack();
  await page.waitForSelector('html[data-ready]');
  await pick.getByRole('link', { name: 'See the tool' }).click();
  await expect(page.locator('#antigravity')).toBeInViewport();
  // Other tasks keep their plain line of advice.
  await page.goto('/for/writing');
  await expect(page.locator('.tool-pick')).toHaveCount(0);
  await expect(page.locator('.task-limit')).toBeVisible();
});
