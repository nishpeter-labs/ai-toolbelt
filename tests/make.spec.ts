import { expect, test } from '@playwright/test';
import { readdirSync } from 'node:fs';
import { BOARDS, MODELS, PICKS, slug } from './facts';
import { hasSidewaysScroll, useTheme } from './helpers';

const PATH = '/make';
const JOBS = ['make-images', 'make-video', 'make-voice', 'make-transcripts'];
const pick = (job: string) => PICKS.find((p) => p.job === job)!;
const board = (id: string) => BOARDS.find((b) => b.board === id)!;

for (const theme of ['light', 'dark'] as const) {
  test(`every pick names where to use it, its price, its runner-up and its evidence (${theme})`, async ({ page }) => {
    await useTheme(page, theme);
    await page.goto(PATH);
    await expect(page.locator('h1')).toHaveText('Make images, video and voice');
    for (const job of JOBS) {
      const p = pick(job);
      const card = page.locator(`#${job}`);
      await expect(card.locator('.coding-job')).toHaveText(p.label);
      await expect(card.locator('.coding-why')).toHaveText(p.why);
      await expect(card.locator('.make-facts dt')).toHaveText(['Use it in', 'Price']);
      await expect(card.locator('.coding-runner')).toContainText('Runner-up');
      await expect(card.locator('.coding-source a')).toHaveAttribute('href', /^https:\/\//);
    }
    expect(await hasSidewaysScroll(page)).toBe(false);
  });
}

test('each leaderboard lights our pick, and only models we cannot pick lead it', async ({ page }) => {
  await page.goto(PATH);
  // A model ahead of our pick is either too close to call, or one we don't list because its maker hasn't published
  // what we'd need to check.
  const listed = new Set([
    ...readdirSync('data/media').map((f) => f.replace(/\.json$/, '')),
    ...MODELS.map((m) => slug(m.name)),
  ]);
  for (const job of JOBS) {
    const p = pick(job);
    const b = board(p.board);
    const figure = page.locator(`section[aria-labelledby="h-${job}"] .coding-board`);
    const scores = Object.entries(b.scores) as [string, number][];
    const at = scores.findIndex(([k]) => k === p.pick);
    expect(at, `${p.board} lists our pick`).toBeGreaterThanOrEqual(0);
    const margin = b.margin ?? 20;
    for (const [k, s] of scores.slice(0, at)) {
      const gap = Math.abs(s - scores[at][1]);
      expect(gap <= margin + 1e-9 || !listed.has(k), `${k} leads ${p.pick} on ${p.board}`).toBe(true);
    }
    await expect(figure.locator('li').nth(at)).toHaveClass(/is-lit/);
    await expect(figure.locator('figcaption')).toContainText(b.lowerIsBetter ? 'Lower is better' : 'Higher is better');
  }
});

test('a board whose leaders are level says so', async ({ page }) => {
  await page.goto(PATH);
  await expect(page.locator('section[aria-labelledby="h-make-voice"] figcaption')).toContainText('too close to call');
});

test('the Models menu leads here, and marks it', async ({ page }) => {
  await page.goto('/');
  await expect(page.locator(`a[href="${PATH}"]`).first()).toBeAttached();
  await page.goto(PATH);
  await expect(page.locator(`a[href="${PATH}"][aria-current="page"]`).first()).toBeAttached();
});
