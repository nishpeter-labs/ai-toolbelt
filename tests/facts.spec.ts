import { expect, test } from '@playwright/test';
import { ACTIVE_MODELS, LAST_FULL_REVIEW, MODELS, dateLabel } from './facts';
import { RULES } from './rules';

/** Facts that change on a date: retirements, scheduled prices and the dates printed beside them. */
const ARGON = '/models/gemini-4-argon';

test.describe('retired models', () => {
  test('a retired model leaves the lists and counts but keeps its page', async ({ page }) => {
    await page.goto('/models');
    await expect(page.locator('h1')).toHaveText(`All ${ACTIVE_MODELS.length} API models`);
    await expect(page.locator('.directory-table')).not.toContainText('Gemini 4 Argon');

    await page.goto('/cost');
    await expect(page.locator('.cost-row-card', { hasText: 'Gemini 4 Carbon' })).toHaveCount(1);
    await expect(page.locator('.cost-row-card', { hasText: 'Gemini 4 Argon' })).toHaveCount(0);

    await page.goto('/pro?sel=argon');
    await expect(page.locator('.map-inspector h2')).toHaveText('Gemini 4 Neon');
    await expect(page.locator('.value-map')).not.toContainText('Argon');

    await page.goto(ARGON);
    await expect(page.locator('h1')).toHaveText('Gemini 4 Argon');
    await expect(page.locator('.model-meta')).toContainText('Retired');
    await expect(page.locator('.newer-box')).toContainText('Use instead: Gemini 4 Carbon');
    await expect(page.getByRole('button', { name: 'Add to compare' })).toHaveCount(0);
    await expect(page.locator('#h-where')).toHaveCount(0);
  });

  test('an old comparison link still opens and names the replacement', async ({ page }) => {
    await page.goto('/compare?m=argon,carbon');
    await expect(page.locator('.compare-heading')).toHaveCount(2);
    const note = page.getByRole('status').filter({ hasText: 'was retired on 15 Dec 2026' });
    await expect(note.getByRole('link', { name: 'Gemini 4 Carbon' })).toHaveAttribute(
      'href',
      '/models/gemini-4-carbon',
    );
    await expect(page.getByLabel('Add a model to compare').locator('option', { hasText: 'Argon' })).toHaveCount(0);
  });

  test('search finds it, marked as retired', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: 'Search models, apps, and tools' }).click();
    await page.getByRole('combobox').fill('argon');
    await expect(page.locator('#cmd-opt-0')).toContainText('Retired 15 December');
  });

  test('the public feeds say so', async ({ request }) => {
    const { api_models } = await (await request.get('/data/models.json')).json();
    const argon = api_models.find((m: { id: string }) => m.id === 'argon');
    expect(argon).toMatchObject({ retired_on: '2026-12-15', superseded_by: 'carbon' });
    expect(
      api_models.filter((m: { retired_on: string | null }) => m.retired_on).map((m: { id: string }) => m.id),
    ).toEqual(MODELS.filter((m) => m.retired).map((m) => m.id));
    expect(await (await request.get('/llms-full.txt')).text()).toMatch(
      /Gemini 4 Argon \(Google\): RETIRED on 15 Dec 2026, replaced by Gemini 4 Carbon/,
    );
  });
});

test('a scheduled price applies on its day', async ({ page }) => {
  const step = RULES.priceSteps.find((s) => s.from > RULES.today && !s.tier)!;
  const rate = page.locator('.fact-rates .stat-box').first().locator('dd');
  const eve = new Date(Date.parse(`${step.from}T12:00:00`) - 864e5);
  await page.clock.setFixedTime(eve);
  await page.goto(step.page);
  await expect(page.locator('html[data-ready]')).toBeAttached();
  await expect(rate).toHaveText(step.input[0]);
  await page.clock.setFixedTime(new Date(`${step.from}T12:00:00`));
  await page.goto(step.page);
  await expect(page.locator('html[data-ready]')).toBeAttached();
  await expect(rate).toHaveText(step.input[1]);
});

test('the directory shows when prices were reviewed, not today’s date, and warns once that is long ago', async ({
  page,
}) => {
  const reviewed = page.getByText(`all prices reviewed ${dateLabel(LAST_FULL_REVIEW)}`);
  for (const [days, old] of [
    [20, false],
    [56, true],
  ] as const) {
    const today = new Date(Date.parse(`${LAST_FULL_REVIEW}T12:00:00`) + days * 864e5);
    await page.clock.setFixedTime(today);
    await page.goto('/models');
    await expect(page.locator('html[data-ready]')).toBeAttached();
    await expect(reviewed).toBeVisible();
    await expect(page.locator('main')).not.toContainText(dateLabel(today.toISOString().slice(0, 10)));
    if (old) await expect(reviewed).toContainText('so confirm with the maker');
    else await expect(reviewed).not.toContainText('confirm');
  }
});

test('a short model ID opens the model’s own address', async ({ page }) => {
  // The server has no file for the ID, so start in the app, as an old in-app link would.
  await page.goto('/models/astra63?effort=high');
  await expect(page).toHaveURL('/models/gpt-6-3-astra?effort=high');
  await expect(page).toHaveTitle(/^GPT-6\.3 Astra/);
});

test('pages load without console warnings', async ({ page }) => {
  const seen: string[] = [];
  page.on('console', (m) => ['warning', 'error'].includes(m.type()) && seen.push(m.text()));
  for (const path of ['/', '/models', '/local']) {
    await page.goto(path);
    await expect(page.locator('html[data-ready]')).toBeAttached();
  }
  expect(seen).toEqual([]);
});

test('the homepage describes the website once', async ({ request }) => {
  const html = await (await request.get('/')).text();
  const graph = JSON.parse(html.match(/<script type="application\/ld\+json">(.*?)<\/script>/)![1])['@graph'];
  expect(graph.filter((n: { '@type': string }) => n['@type'] === 'WebSite')).toHaveLength(1);
});
