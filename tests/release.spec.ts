import { expect, test } from '@playwright/test';
import { watchForProblems } from './helpers';

const slug = '/models/gpt-6-3-astra';

test('Astra search, effort, official results and comparison stay connected', async ({ page }) => {
  const problems = watchForProblems(page);
  await page.goto('/');
  await page.getByRole('button', { name: 'Search models, apps, and tools' }).click();
  const search = page.getByRole('combobox');
  await search.fill('astra 6.3');
  await expect(page.locator('#cmd-opt-0')).toContainText('GPT-6.3 Astra');
  await search.press('Enter');
  await expect(page).toHaveURL(slug);
  await expect(page.locator('.score-card-num')).toHaveText('61.5');
  await expect(page.locator('.fact-rates')).toContainText('$0.40');
  await expect(page.getByRole('radio', { name: / effort$/ })).toHaveCount(5);
  await page.locator('label.chip[for=effort-max]').click();
  await expect(page.getByRole('radio', { name: 'Max effort' })).toBeChecked();
  await expect(page.locator('.effort-panel .effort-at:visible .kpi-tile').nth(1)).toContainText('$8.07');
  await page.getByRole('link', { name: 'Official benchmarks', exact: true }).first().click();
  const table = page.locator('#openai-gpt-6-3-astra');
  await expect(table.locator('tbody')).toBeVisible();
  await expect(table.locator('tbody tr')).toHaveCount(9);
  await expect(table.locator('tbody tr', { hasText: 'Terminal-Bench 4.1' })).toContainText('67.3%');
  await table.getByRole('link', { name: 'API model page' }).click();
  await page.getByRole('link', { name: 'Compare with GPT-6.2 Astra' }).click();
  await expect(page.locator('table')).toContainText('GPT-6.3 Astra');
  await expect(page.locator('table')).toContainText('GPT-6.2 Astra');
  await page.setViewportSize({ width: 320, height: 720 });
  const shell = page.locator('.table-shell');
  await expect.poll(() => shell.evaluate((el) => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(1);
  const glossary = shell.getByRole('button', { name: 'Intelligence Index' });
  await expect(glossary).toBeVisible();
  expect(
    await glossary.evaluate(
      (el) => el.getBoundingClientRect().right <= el.closest('td')!.getBoundingClientRect().right,
    ),
  ).toBe(true);
  await page.goto('/models/gpt-6-2-astra');
  await expect(page.locator('.newer-box a').first()).toHaveAttribute('href', slug);
  expect(problems).toEqual([]);
});

test('Astra calculator distinguishes long inputs, cache reads, batch and fast', async ({ page }) => {
  const row = page.locator('.cost-row-card').filter({ hasText: 'GPT-6.3 Astra' }).first();
  for (const [params, expected] of [
    ['in=100000', '$1.20/req'],
    ['in=100000&batch=1', '$0.60/req'],
    ['in=100000&fast=1', '$2.40/req'],
    ['in=100000&cache=100', '$0.44/req'],
    ['in=272000', '$2.58/req'],
    ['in=272001', '$4.95/req'],
    ['in=922001', 'Input above the 922,000-token limit'],
  ]) {
    await page.goto(`/cost?m=astra63&req=1&out=10000&${params}`);
    await expect(row).toContainText(expected);
  }
});

test('filtered exports contain the selected version and keep keyboard focus', async ({ page }) => {
  await page.goto('/models?q=astra+6.3');
  await expect(page.locator('.directory-table tbody tr')).toHaveCount(1);
  await page.getByRole('button', { name: 'Filters', exact: true }).click();
  const open = page.getByRole('button', { name: 'Export', exact: true });
  await open.click();
  await page.keyboard.press('Escape');
  await expect(open).toHaveAttribute('aria-expanded', 'false');
  await expect(open).toBeFocused();
  await open.click();
  const download = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Download JSON' }).click();
  const stream = await (await download).createReadStream();
  let body = '';
  for await (const chunk of stream) body += chunk;
  expect(JSON.parse(body).map((m: { id: string }) => m.id)).toEqual(['astra63']);
  await expect(open).toHaveAttribute('aria-expanded', 'false');
});

test('picker retains a task change from a landing page on reload', async ({ page, isMobile }) => {
  await page.goto('/for/writing?budget=20');
  // Each size has one set of task and budget controls: the bar on a phone, the panel on a computer.
  await expect(page.getByRole('group', { name: 'Task' })).toHaveCount(isMobile ? 0 : 1);
  await expect(page.getByRole('combobox', { name: 'Task' })).toHaveCount(isMobile ? 1 : 0);
  if (isMobile) {
    const change = page.locator('.mobile-sum-bar button');
    await change.click();
    await expect(page.getByRole('dialog', { name: 'Your needs' })).toBeVisible();
    await expect(page.getByLabel('Close filters')).toBeFocused();
    await expect(page.getByRole('group', { name: 'Task' })).toHaveCount(0);
    await expect(page.getByRole('group', { name: 'Monthly budget' })).toHaveCount(0);
    await page.keyboard.press('Escape');
    await expect(change).toBeFocused();
    await page.getByRole('combobox', { name: 'Task' }).selectOption('coding');
  } else {
    await page.locator('#app-filters').getByRole('button', { name: 'Coding' }).click();
  }
  await expect(page).toHaveURL(/\/for\/coding\?budget=20/);
  await page.reload();
  await expect(page.locator('h1')).toContainText(/coding/i);
});

test.skip('passive visits skip other routes and the command palette', async ({ page }) => {
  const fetched: string[] = [];
  page.on('request', (req) => {
    if (req.url().endsWith('.js')) fetched.push(req.url());
  });
  await page.goto('/');
  await page.evaluate(() => window.scrollBy(0, 180));
  await page.waitForLoadState('networkidle');
  expect(fetched.join(' ')).not.toMatch(
    /(CommandPalette|PickerPage|ModelsPage|BrandMark|local-models|benchmarks-data|sources-data)-/,
  );
  await page.getByRole('link', { name: 'Compare AI models' }).focus();
  await expect.poll(() => fetched.some((url) => url.includes('/ModelsPage-'))).toBe(true);
});

test('Enter opens the first result even when the list appears under a resting pointer', async ({ page, isMobile }) => {
  test.skip(isMobile, 'needs a mouse');
  await page.goto('/models');
  const search = page.getByRole('combobox', { name: 'Search models, apps, and tools' });
  await page.keyboard.press('Control+k');
  await search.fill('astra');
  const third = page.locator('#cmd-opt-2');
  const box = (await third.boundingBox())!;
  await page.mouse.move(box.x + 40, box.y + 12);
  await page.mouse.move(box.x + 44, box.y + 14);
  await expect(third).toHaveAttribute('aria-selected', 'true');

  // Close, reopen without touching the mouse: the list is drawn under it again.
  await page.keyboard.press('Escape');
  await page.keyboard.press('Control+k');
  await search.fill('GPT-6.3 Astra');
  await expect(page.locator('#cmd-opt-0')).toContainText('GPT-6.3 Astra');
  await page.waitForTimeout(250);
  await expect(page.locator('#cmd-opt-0')).toHaveAttribute('aria-selected', 'true');
  await search.press('Enter');
  await expect(page).toHaveURL(/\/models\/gpt-6-3-astra$/);
});
