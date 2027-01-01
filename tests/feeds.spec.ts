import { expect, test } from '@playwright/test';
import { ANCHOR, CHANGELOG } from './facts';

const happened = CHANGELOG.filter((c) => c.date <= ANCHOR);

test('the feeds list every change that has happened, newest first, each linked to its place on What’s new', async ({
  page,
  request,
}) => {
  const json = await (await request.get('/feed.json')).json();
  expect(json.version).toBe('https://jsonfeed.org/version/1.1');
  expect(json.items).toHaveLength(happened.length);
  const days = json.items.map((i: { date_published: string }) => i.date_published);
  expect(days).toEqual([...days].sort().reverse());

  const atom = await (await request.get('/feed.xml')).text();
  expect(atom.match(/<entry>/g)).toHaveLength(happened.length);

  const first = new URL(json.items[0].url);
  await page.goto(first.pathname + first.hash);
  await expect(page.locator(`[id="${first.hash.slice(1)}"]`)).toBeAttached();
});

test('What’s new and the home page point feed readers to the feeds', async ({ page }) => {
  for (const path of ['/', '/changelog']) {
    await page.goto(path);
    await expect(page.locator('link[rel="alternate"][href="/feed.xml"]')).toBeAttached();
    await expect(page.locator('link[rel="alternate"][href="/feed.json"]')).toBeAttached();
  }
  await expect(page.locator('main a[href="/feed.xml"]')).toHaveText('Atom feed');
});

test('a change with a source names it in both feeds', async ({ request }) => {
  const json = await (await request.get('/feed.json')).json();
  const sourced = json.items.filter((i: { external_url?: string }) => i.external_url);
  expect(sourced.length).toBeGreaterThan(0);
  for (const i of sourced) expect(i.external_url).toMatch(/^https:\/\//);
  const atom = await (await request.get('/feed.xml')).text();
  expect(atom.match(/<link rel="related"/g)).toHaveLength(sourced.length);
});

test('a model page lists its changes, newest first, and each opens its entry on What’s new', async ({ page }) => {
  await page.goto('/models/gemini-4-carbon');
  const items = page.locator('.model-changes li');
  const expected = CHANGELOG.filter((c) => c.models.includes('carbon'));
  await expect(items).toHaveCount(Math.min(expected.length, 5));
  const days = await items.locator('time').evaluateAll((t) => t.map((x) => x.getAttribute('datetime') ?? ''));
  expect(days).toEqual([...days].sort().reverse());
  const href = (await items.nth(1).locator('a').getAttribute('href'))!;
  await page.goto(href);
  await expect(page.locator(`[id="${href.slice(href.indexOf('#') + 1)}"]`)).toBeAttached();
});
