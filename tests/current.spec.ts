import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { APPS, CHANGELOG, CHECKED, MODELS, MODELS_BY_ID, SPEC_PATH, dateLabel, modelPath } from './facts';
import { RULES } from './rules';

/** The site follows the catalogue: what it suggests, and when it asks for a review. */
// The rules behind it (comparisons, the newest upgrade, the review list, the build's data checks) are tested in Rust:
// crates/rules/src/models.rs, crates/rules/src/fresh.rs and crates/facts/checks.rs.

test('models only approved partners can use say so in the download file', ({ isMobile }) => {
  test.skip(isMobile, 'no page involved');
  const closed = MODELS.filter((m) => m.restricted);
  const feed = JSON.parse(readFileSync(new URL('../dist/data/models.json', import.meta.url), 'utf8')).api_models;
  expect(closed.length).toBeGreaterThan(0);
  for (const m of closed)
    expect(
      feed.find((x: { id: string }) => x.id === m.id),
      m.name,
    ).toMatchObject({ approved_partners_only: true, access: m.access });
});

test('specialist models say what they cost and who can use them, and the old address still works', async ({ page }) => {
  await page.goto('/models/microsoft-specialist-models');
  await expect(page).toHaveURL(SPEC_PATH);
  for (const m of MODELS.filter((x) => x.kind === 'Specialist')) {
    const card = page.locator(modelPath(m).replace(SPEC_PATH, ''));
    await expect(card, m.name).toContainText(m.cost!);
    await expect(card, m.name).toContainText(m.access);
  }
  // A closed general model, such as one in a closed beta, lists with the general models.
  for (const [path, kind] of [
    ['/models?kind=Specialist', true],
    ['/models', false],
  ] as const) {
    await page.goto(path);
    for (const m of MODELS.filter((x) => x.restricted && (x.kind === 'Specialist') === kind))
      await expect(page.locator('tr', { hasText: m.name }), m.name).toContainText('Approved partners only');
  }
  const closed = MODELS.find((x) => x.restricted)!;
  await page.goto(`/compare?m=${closed.id},${RULES.mapStart}`);
  await expect(page.locator('main')).toContainText(`Only approved partners can use ${closed.name}`);
});

test('every page says when the site was last updated, and What’s new folds earlier months', async ({ page }) => {
  const day = `Updated ${dateLabel(CHECKED, { day: 'numeric', month: 'long', year: 'numeric' })}`;
  for (const path of ['/', '/apps/claude', '/local/models', '/nowhere']) {
    await page.goto(path);
    await expect(page.locator('.site-footer').getByRole('link', { name: day }), path).toBeVisible();
  }
  await page.goto('/');
  await expect(page.locator('.start-note')).toContainText(day);
  await page.locator('.site-footer').getByRole('link', { name: day }).click();
  await expect(page).toHaveURL('/changelog');
  const old = CHANGELOG.filter((c) => c.date.slice(0, 7) < CHECKED.slice(0, 7));
  const entry = page.getByRole('heading', { name: old[0].title, exact: true });
  await expect(entry).toBeHidden();
  await page.locator('.is-older summary').first().click();
  await expect(entry).toBeVisible();
});

test('Home and Compare show the suggestions from the data', async ({ page }) => {
  await page.goto('/compare');
  await page.waitForSelector('html[data-ready]');
  const starts = page.locator('.compare-quick button');
  await expect(starts).toHaveText(RULES.comparisons.map((c) => c.label + c.names));
  await starts.first().click();
  await expect.poll(() => new URL(page.url()).searchParams.get('m')).toBe(RULES.comparisons[0].ids.join(','));
  if (!RULES.upgrade) return;
  await page.goto('/');
  // Home names the newest upgrade when What's new has its announcement.
  const upgrade = page.locator(`.start-update a[href="/compare?m=${RULES.upgrade.join(',')}"]`);
  if (!(await upgrade.count())) return;
  await upgrade.click();
  await expect(page.locator('.compare-pick strong')).toHaveText(RULES.upgrade.map((id) => MODELS_BY_ID.get(id)!.name));
});

test('every app fits the plan table, and research starts with the app that has the most web search', async ({
  page,
  isMobile,
}) => {
  await page.goto('/apps');
  await expect(page.locator('.app-row a')).toHaveCount(APPS.length);
  if (!isMobile) {
    const over = await page.locator('.plans-table').evaluate((el) => el.scrollWidth - el.clientWidth);
    expect(over, 'the table scrolls sideways').toBeLessThanOrEqual(0);
  }
  await page.goto('/?guide=search');
  const best = APPS.find((a) => a.id === RULES.free.search.start!.app)!;
  await expect(page.locator('.start-app:visible')).toContainText(best.name);
  expect(best.id).not.toBe(RULES.free.writing.start!.app);
});

test('someone looking for Cursor finds Grok Build', async ({ page }) => {
  await page.goto('/');
  await page
    .getByRole('button', { name: /^Search models/ })
    .first()
    .click();
  await page.getByRole('combobox').fill('cursor');
  await expect(page.locator('#cmd-opt-0')).toContainText('Grok Build');
});
