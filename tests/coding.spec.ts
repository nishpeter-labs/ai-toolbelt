import { expect, test } from '@playwright/test';
import { BOARDS, PICKS } from './facts';
import { hasSidewaysScroll, useTheme } from './helpers';

const PATH = '/coding';
const JOBS = ['coding-agent', 'coding-free', 'app-builder', 'frontend'];
const pick = (job: string) => PICKS.find((p) => p.job === job)!;
const board = (id: string) => BOARDS.find((b) => b.board === id)!;

for (const theme of ['light', 'dark'] as const) {
  test(`every coding pick names its runner-up and its evidence (${theme})`, async ({ page }) => {
    await useTheme(page, theme);
    await page.goto(PATH);
    await expect(page.locator('h1')).toHaveText('Coding with AI');
    const jump = page.locator('.coding-jump');
    for (const job of JOBS) {
      const p = pick(job);
      const card = page.locator(`#${job}`);
      await expect(card.locator('.coding-job')).toHaveText(p.label);
      await expect(card.locator('.coding-why')).toHaveText(p.why);
      await expect(card.locator('.coding-runner')).toContainText('Runner-up');
      await expect(card.locator('.coding-source a')).toHaveAttribute('href', /^https:\/\//);
      await expect(jump.getByRole('link', { name: p.label })).toHaveAttribute('href', `#${job}`);
    }
    expect(await hasSidewaysScroll(page)).toBe(false);
  });
}

test('each pick links to the thing it picks', async ({ page }) => {
  await page.goto(PATH);
  const tool = pick('coding-agent').pick.split('/')[0];
  await page.locator('#coding-agent .coding-winner a').click();
  await expect(page).toHaveURL(`/coding/tools#${tool}`);
  await page.goto(PATH);
  await page.locator('#app-builder .coding-winner a').click();
  await expect(page).toHaveURL(`/coding/builders#${pick('app-builder').pick}`);
});

test('the leaderboards show their leaders, with our picks lit', async ({ page }) => {
  await page.goto(PATH);
  const shown = [
    { id: 'aa-coding-agents', job: 'coding-agent', heading: 'h-agents' },
    { id: 'arena-webdev', job: 'frontend', heading: 'h-webdev' },
  ];
  for (const { id, job, heading } of shown) {
    const figure = page.locator(`section[aria-labelledby="${heading}"] .coding-board`);
    const [first, score] = Object.entries(board(id).scores)[0] as [string, number];
    expect(first, `${id} is led by our pick`).toBe(pick(job).pick);
    await expect(figure.locator('li').first()).toHaveClass(/is-lit/);
    await expect(figure.locator('li').first()).toContainText(score.toLocaleString('en-US'));
    await expect(figure.locator('figcaption')).toContainText('read');
  }
});

test('the Models menu leads to coding, and each coding page marks it', async ({ page }) => {
  for (const path of [PATH, '/coding/tools', '/coding/builders']) {
    await page.goto(path);
    await expect(page.locator(`a[href="${PATH}"][aria-current="page"]`).first()).toBeAttached();
  }
});

test('the old tools address keeps its filters', async ({ page }) => {
  await page.goto('/tools?budget=0');
  await expect(page).toHaveURL('/coding/tools?budget=0');
  await expect(page.locator('h1')).toHaveText('Coding tools, compared');
});
