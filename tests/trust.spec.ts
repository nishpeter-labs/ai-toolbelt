import { expect, test } from '@playwright/test';
import { FREE_APPS } from './helpers';
// The calculator's price rules, such as Astra's long-prompt boundary, are tested in Rust: crates/rules/src/cost.rs.

for (const extra of ['', '&cache=50&batch=1', '&fast=1&cur=CAD&fx=1.3']) {
  test(`same cloud total across calculators ${extra || 'standard'}`, async ({ page }) => {
    await page.goto(`/cost?m=astra63&in=300000&out=10000&req=100${extra}`);
    const preview = page.locator('.estimate-preview');
    await expect(preview).toContainText(' a month');
    const total = await preview.locator('strong').innerText();
    if (!extra) expect(total).toBe('$540');
    await page.getByText('Compare with running it yourself').click();
    await expect(page.getByLabel('Cloud price to compare with')).toHaveValue('astra63');
    await expect(page.locator('.local-cost-kpis b').first()).toHaveText(total);
    await page.reload();
    await expect(page.locator('.local-cost-kpis b').first()).toHaveText(total);
  });
}

test('an unknown or over-limit API model cannot produce savings', async ({ page }) => {
  for (const query of [
    'gone',
    'astra63&in=2000000',
    'astra63&out=300000',
    'astra63&date=invalid',
    'astra63&fast=1&batch=1',
  ]) {
    await page.goto(`/local/cost?cloud=${query}&req=10`);
    await expect(page.locator('.local-cost-empty')).toBeVisible();
    await expect(page.locator('.local-cost-verdict')).toHaveCount(0);
  }
});

test('sample costs have no monthly projection and multiple pins require a choice', async ({ page }) => {
  await page.addInitScript(() =>
    Object.defineProperty(navigator, 'clipboard', {
      value: {
        writeText: (text: string) => {
          document.body.dataset.copied = text;
        },
      },
    }),
  );
  await page.goto('/cost?m=astra63,astra&example=1&req=1&in=100000&out=10000');
  await expect(page.locator('.bill')).toContainText('a request');
  await expect(page.locator('.bill-lines')).not.toContainText(/month|\/ ?mo/);
  await page.getByRole('button', { name: 'Markdown' }).click();
  await expect(page.locator('body')).toHaveAttribute('data-copied', /one sample request/);
  expect(await page.locator('body').getAttribute('data-copied')).not.toMatch(/req\/mo|Per month/);
  await page.getByText('Compare with running it yourself').click();
  await expect(page.locator('.local-cost-empty')).toBeVisible();
  await page.getByLabel('Cloud price to compare with').selectOption('astra63');
  await expect(page.locator('.local-cost-verdict')).toHaveCount(0);
  await page.getByLabel('Requests a month').fill('0');
  await expect(page.locator('.local-cost-kpis b').first()).toContainText('$0');
});

test('a pick gives its reason, and unconfirmed allowances name no winner', async ({ page }) => {
  await page.goto('/find?need=deepResearch&reports=2');
  await expect(page.locator('.pick-results > .pick-top p')).toContainText(/verify|confirm/);
  await expect(page.locator('[data-recommended]')).toHaveCount(0);
  await page.goto('/find?job=coding&budget=0');
  await expect(page.locator('[data-recommended]')).toHaveCount(1);
  await expect(page.locator('.pick-top p').first()).toHaveText(
    `ChatGPT has the most generous allowance of the ${FREE_APPS} free plans that fit.`,
  );
  await expect(page.locator('article.pick-item:not([data-recommended])')).toHaveCount(FREE_APPS - 1);
});

test('keyboard dialogs stay exclusive and sliders expose units', async ({ page }) => {
  await page.goto('/cost?req=77&in=300000&out=10000');
  await page.waitForSelector('html[data-ready]');
  await page.locator('#cReq').focus();
  await page.keyboard.press('Tab');
  await expect(page.getByLabel('Requests per month slider')).toHaveAttribute('aria-valuetext', /77 requests/);
  const search = page.getByRole('button', { name: 'Search models, apps, and tools' });
  await search.focus();
  await page.keyboard.press('?');
  await expect(page.getByRole('dialog')).toHaveCount(1);
  await page.keyboard.press('Control+k');
  await expect(page.getByRole('dialog')).toHaveCount(1);
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(search).toBeFocused();
  const definition = page.locator('.cost-form-card .gl-btn').first();
  await definition.click();
  await expect(page.getByLabel('Close definition').filter({ visible: true })).toBeFocused();
  await page.keyboard.press('Meta+k');
  await expect(page.getByRole('dialog')).toHaveCount(1);
  await page.keyboard.press('Escape');
  await expect(definition).toBeFocused();
  await search.click();
  await page.getByRole('dialog').getByRole('combobox').fill('Astra');
  await expect(page.locator('.cmd-cmp-btn').first()).toBeVisible();
  await expect(page.locator('[role=option] button')).toHaveCount(0);
  const compare = page.locator('.cmd-cmp-btn').first();
  await compare.focus();
  await page.keyboard.press('Enter');
  await expect(compare).toHaveAccessibleName(/Remove .* from compare/);
  await expect(page).toHaveURL(/\/cost\?/);
  await page.keyboard.press('Escape');
  await expect(page.getByRole('button', { name: 'Search models, apps, and tools' })).toBeFocused();
});
