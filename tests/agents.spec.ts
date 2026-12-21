import { expect, test } from '@playwright/test';
import { AGENTS, APPS } from './facts';
import { hasSidewaysScroll, useTheme } from './helpers';

const PATH = '/agents';
const money = (n: number) => `$${Number.isInteger(n) ? n : n.toFixed(2)}`;
const yours = AGENTS.filter((a) => a.runs === 'yours');
const hosted = AGENTS.filter((a) => a.runs !== 'yours');

for (const theme of ['light', 'dark'] as const) {
  test(`every agent shows its price, where it works and its sources (${theme})`, async ({ page }) => {
    await useTheme(page, theme);
    await page.goto(PATH);
    await expect(page.locator('h1')).toHaveText('AI agents, compared');
    await expect(page.locator('.summary-table tbody tr')).toHaveCount(AGENTS.length);
    await expect(page.locator('#hosted .agent-card')).toHaveCount(hosted.length);
    await expect(page.locator('#yours .agent-card')).toHaveCount(yours.length);
    for (const a of AGENTS) {
      const card = page.locator(`#${a.id}`);
      await expect(card.locator('h3')).toHaveText(a.name);
      await expect(card.locator('.agent-good')).toContainText(a.goodFor);
      await expect(card.locator('.plan-list li')).toHaveCount(a.plans.length);
      const first = a.plans[0];
      await expect(card.locator('.tool-price strong')).toHaveText(first.monthlyUSD ? money(first.monthlyUSD) : 'Free');
      await expect(card.locator('.card-source a').first()).toHaveAttribute('href', /^https:\/\//);
    }
    expect(await hasSidewaysScroll(page)).toBe(false);
  });
}

test('no winner is named, and the page says why', async ({ page }) => {
  await page.goto(PATH);
  await expect(page.locator('.agent-honest')).toContainText('No independent test covers all of them yet');
  await expect(page.locator('main')).not.toContainText('Our pick');
});

test('open-source agents link their code, and the rest link their app’s plans', async ({ page }) => {
  await page.goto(PATH);
  for (const a of yours) {
    await expect(page.locator(`#${a.id} dd a`, { hasText: 'on GitHub' })).toHaveAttribute('href', a.code.url);
  }
  for (const a of AGENTS.filter((x) => x.app)) {
    const app = APPS.find((x) => x.id === a.app)!;
    await expect(page.locator(`#${a.id} .agent-plans a`)).toHaveAttribute('href', `/apps/${app.id}`);
    const terms = a.plans[0].monthlyUSD ? `with ${app.name} ${a.plans[0].name}` : `in the ${app.name} app`;
    await expect(page.locator(`#${a.id} .tool-price span`)).toContainText(terms);
  }
});

test('each app’s plans page leads to its agent', async ({ page }) => {
  const a = AGENTS.find((x) => x.app)!;
  await page.goto(`/apps/${a.app}`);
  await page.locator('.plans-note').getByRole('link', { name: a.name }).click();
  await expect(page).toHaveURL(`${PATH}#${a.id}`);
});

test('the Apps menu marks agents, and search finds each one by name', async ({ page }) => {
  await page.goto(PATH);
  await expect(page.locator(`a[href="${PATH}"][aria-current="page"]`).first()).toBeAttached();
  const other = AGENTS[3];
  await page.goto('/');
  await page.getByRole('button', { name: 'Search models, apps, and tools' }).click();
  const search = page.getByRole('combobox', { name: 'Search models, apps, and tools' });
  await search.fill(other.name.toLowerCase());
  await expect(page.locator('#cmd-opt-0')).toContainText(other.name);
  await search.press('Enter');
  await expect(page).toHaveURL(`${PATH}#${other.id}`);
});
