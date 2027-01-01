import { expect, test } from '@playwright/test';

/** Clear for a newcomer, complete for an expert: one answer first, plain words, and every detail within reach. */
// Which app comes first, and each model's one-line summary, are rules: tested in crates/rules/src/apps.rs and models.rs.

test('the first answer is on a small phone’s first screen, under one slim bar', async ({ page, isMobile }) => {
  test.skip(!isMobile, 'phone layout');
  await page.setViewportSize({ width: 375, height: 667 });
  for (const [path, answer] of [
    ['/', '.start-app'],
    ['/', '.feature .btn:visible'],
    ['/find', '[data-recommended] h3'],
    ['/for/learning', '[data-recommended] h3'],
    ['/models/claude-opus-5-5', '.model-plain'],
    ['/models/claude-opus-5-5', '.score-card-num'],
    ['/local', '.mobile-sum-bar strong'],
    ['/apps', '.app-row a'],
    ['/apps/claude', '.model-plain'],
    ['/models', '.directory-table tbody a'],
    ['/local/models', '.local-table tbody a'],
    ['/compare?m=astra63,neon', '.compare-verdict'],
    ['/cost', '.cost-live strong'],
    ['/cost?m=astra63', '.bill strong'],
    ['/pro', '.vm-dot'],
    ['/best', '.guide-first strong'],
    ['/best/coding', '.guide-pick h2'],
    ['/coding/tools', '.tool-price strong'],
    ['/agents', '.summary-table tbody th'],
    ['/make', '.coding-winner'],
    ['/local/hardware', '.families span'],
    ['/local/hardware/rtx-5090', '.model-plain'],
    ['/local/models/qwen3-8-27b', '.model-plain'],
    ['/local/setup', '.setup-pick button'],
    ['/local/cost', '.local-cost-live strong'],
    ['/benchmarks', '.find-bar input'],
    ['/sources', '.bm-stack summary'],
    ['/changelog', '.price-steps li'],
  ]) {
    await page.goto(path);
    await page.waitForSelector('html[data-ready]');
    await page.evaluate(() => document.fonts.ready.then(() => true));
    const at = await page
      .locator(answer)
      .first()
      .evaluate((el) => ({
        bottom: el.getBoundingClientRect().bottom,
        tabs: document.querySelector('.mode-switcher')!.getBoundingClientRect().top,
        header: document.querySelector('.site-header')!.getBoundingClientRect().height,
      }));
    expect(at.header, `top bar on ${path}`).toBeLessThanOrEqual(60);
    expect(at.bottom, `${answer} on ${path}`).toBeLessThanOrEqual(at.tabs);
  }
});

test('full details open on one tap, or always for anyone who asks', async ({ page, isMobile }) => {
  await page.goto('/models/claude-opus-5-5');
  await page.waitForSelector('html[data-ready]');
  const table = page.locator('.full-details table');
  await expect(table).toBeHidden();
  // The exact rates never need a tap.
  await expect(page.locator('.fact-rates')).toContainText('$4.00');
  if (isMobile) {
    await page.getByRole('button', { name: 'More', exact: true }).click();
    await page.getByRole('switch', { name: /Always show full details/ }).check();
    await page.keyboard.press('Escape');
  } else await page.getByLabel('Always show full details').filter({ visible: true }).check();
  await expect(table).toBeVisible();
  await page.goto('/models/gemini-4-neon');
  await expect(table).toBeVisible();
  await page.locator('.full-details summary').click();
  await expect(table).toBeHidden();
});

test.describe('without scripts', () => {
  test.use({ javaScriptEnabled: false });
  test('the answer, the artwork and every detail are in the page', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('.start-app:visible')).toContainText('For writing, start with ChatGPT');
    await expect(page.locator('.launch-task .layer').first()).toBeVisible();
    await page.goto('/models/claude-opus-5-5');
    expect(await page.locator('.full-details tbody tr').count()).toBeGreaterThan(3);
    await page.locator('.full-details summary').click();
    await expect(page.locator('.full-details table')).toBeVisible();
  });
});

test('artwork is visible from the first frame, before anything moves', async ({ page }) => {
  for (const path of ['/', '/local?pc=mac&mem=64', '/models/claude-opus-5-5']) {
    await page.goto(path, { waitUntil: 'commit' });
    await page.waitForSelector('main');
    const hidden = await page.evaluate(() => {
      for (const a of document.getAnimations()) {
        // One that follows scrolling, like the fade on a wide table, has no first moment to go back to.
        if (a.timeline !== document.timeline) continue;
        a.pause();
        a.currentTime = 0;
      }
      return [...document.querySelectorAll('.layer, .slab, .device-art, .sky-bars i')].filter(
        (el) => el.getClientRects().length && Number(getComputedStyle(el).opacity) < 1,
      ).length;
    });
    expect(hidden, path).toBe(0);
  }
});

test('no text on any kind of page is smaller than 12px', async ({ page }) => {
  for (const path of [
    '/',
    '/find',
    '/models/claude-opus-5-5',
    '/local',
    '/apps',
    '/apps/claude',
    '/models',
    '/pro',
    '/compare?m=astra63,neon',
    '/cost?m=astra63,neon',
    '/best',
    '/best/coding',
    '/coding',
    '/coding/tools',
    '/agents',
    '/make',
    '/local/models',
    '/local/models/qwen3-8-27b',
    '/local/hardware',
    '/local/hardware/rtx-5090',
    '/local/setup',
    '/local/cost?own=new&cloud=astra63',
    '/benchmarks',
    '/sources',
    '/changelog',
    '/methods',
    '/models/specialist-models',
  ]) {
    await page.goto(path);
    await page.waitForSelector('html[data-ready]');
    const small = await page.evaluate(() => {
      const found = new Set<string>();
      const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
      while (walk.nextNode()) {
        const el = walk.currentNode.parentElement!;
        if (
          !walk.currentNode.textContent!.trim() ||
          !el.getClientRects().length ||
          el.closest('svg, script, style, .sr-only')
        )
          continue;
        if (parseFloat(getComputedStyle(el).fontSize) < 12)
          found.add(`${el.className}: ${el.textContent!.slice(0, 30)}`);
      }
      return [...found];
    });
    expect(small, path).toEqual([]);
  }
});

test('a link straight to a folded section opens it', async ({ page }) => {
  for (const [path, id, inside] of [
    ['/methods#h-glossary', '#h-glossary', '.glossary-card'],
    ['/local/setup#claude-code-ollama', '#claude-code-ollama', 'pre'],
  ]) {
    await page.goto(path);
    await expect(page.locator(id)).toHaveAttribute('open', '');
    await expect(page.locator(id).locator(inside).first()).toBeVisible();
  }
  await page.goto('/methods');
  await page.locator('.methods-index a[href="#h-sources"]').click();
  await expect(page.locator('#h-sources')).toHaveAttribute('open', '');
});

test('long hardware lists start short, keep every machine in the page, and draw each one', async ({ page }) => {
  await page.goto('/local/hardware');
  await page.waitForSelector('html[data-ready]');
  const rows = page.locator('.local-table tbody tr');
  const total = await rows.count();
  expect(total).toBeGreaterThan(20);
  await expect(rows.nth(9)).toBeVisible();
  await expect(rows.nth(10)).toBeHidden();
  await page.getByRole('button', { name: `Show all ${total}` }).click();
  await expect(rows.last()).toBeVisible();
  // Rows load their drawings as they come into view.
  for (const name of ['NVIDIA DGX Station', 'Mac Studio M5 Ultra (512 GB)']) {
    const drawing = rows.filter({ hasText: name }).first().locator('.device-mark');
    await drawing.scrollIntoViewIfNeeded();
    await expect
      .poll(() => drawing.evaluate((img: HTMLImageElement) => img.complete && img.naturalWidth), name)
      .toBe(480);
  }
});
