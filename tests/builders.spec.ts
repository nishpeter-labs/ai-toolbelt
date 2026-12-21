import { expect, test } from '@playwright/test';
import { BUILDERS } from './facts';
import { hasSidewaysScroll, useTheme } from './helpers';

const PATH = '/coding/builders';
const money = (n: number) => `$${Number.isInteger(n) ? n : n.toFixed(2)}`;
// biome-ignore lint/suspicious/noExplicitAny: a plan as data/builders has it.
type Plan = Record<string, any>;
/** A paid plan's price over what it gives each month, as the page should put it. */
function rate(p: Plan): string | null {
  const g = p.grants.find((x: Plan) => x.every === 'month' && (x.unit === 'credits' || x.unit === 'tokens'));
  if (!g || p.monthlyUSD <= 0) return null;
  return g.unit === 'tokens'
    ? `${money((p.monthlyUSD * 1e6) / g.amount)} per million tokens`
    : `${money(p.monthlyUSD / g.amount)} a credit`;
}

for (const theme of ['light', 'dark'] as const) {
  test(`every app builder shows its plans in dollars (${theme})`, async ({ page }) => {
    await useTheme(page, theme);
    await page.goto(PATH);
    await expect(page.locator('h1')).toHaveText('App builders, compared');
    await expect(page.locator('.summary-table tbody tr')).toHaveCount(BUILDERS.length);
    await expect(page.locator('.builder-card')).toHaveCount(BUILDERS.length);
    for (const b of BUILDERS) {
      const card = page.locator(`#${b.id}`);
      await expect(card.locator('h2')).toHaveText(b.name);
      await expect(card.locator('.plan-list li')).toHaveCount(b.plans.length);
      for (const p of b.plans as Plan[]) {
        const row = card.locator('.plan-list li', { has: page.locator('strong', { hasText: p.name }) });
        await expect(row.locator('b')).toContainText(money(p.monthlyUSD));
        const r = rate(p);
        if (r) await expect(row).toContainText(r);
      }
      await expect(card.locator('.card-source a').first()).toHaveAttribute('href', /^https:\/\//);
    }
    expect(await hasSidewaysScroll(page)).toBe(false);
  });
}

test('a free grant is worth what the paid plan charges for it', async ({ page }) => {
  await page.goto(PATH);
  // Lovable gives 5 credits a day free, and Pro charges $25 for 100.
  await expect(page.locator('#lovable .plan-list li').first()).toContainText(
    '5 credits a day, worth $1.25 at Pro’s price',
  );
});

test('the summary links to each builder, and search finds them by name', async ({ page }) => {
  await page.goto(PATH);
  const first = BUILDERS[0];
  await page.locator('.summary-table').getByRole('link', { name: first.name, exact: true }).click();
  await expect(page).toHaveURL(`${PATH}#${first.id}`);

  const other = BUILDERS[2];
  await page.goto('/');
  await page.getByRole('button', { name: 'Search models, apps, and tools' }).click();
  const search = page.getByRole('combobox', { name: 'Search models, apps, and tools' });
  await search.fill(other.name.toLowerCase());
  await expect(page.locator('#cmd-opt-0')).toContainText(other.name);
  await search.press('Enter');
  await expect(page).toHaveURL(`${PATH}#${other.id}`);
});

test('coding tools and the footer lead to the builders', async ({ page }) => {
  await page.goto('/coding/tools');
  await expect(page.locator('footer').getByRole('link', { name: 'App builders' })).toHaveAttribute('href', PATH);
  await page.locator('.page-lead').getByRole('link', { name: 'compare app builders' }).click();
  await expect(page).toHaveURL(PATH);
});
