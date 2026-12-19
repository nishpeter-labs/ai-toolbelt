import { expect, test } from '@playwright/test';
import { sitemapPaths } from './helpers';

/**
 * The runtime does not report a mismatch between the prerendered HTML and the first client render,
 * so compare them: attaching to the page must not replace it, or change what it says.
 */
const paths = [
  ...sitemapPaths().filter((p) => p.split('/').length <= 2),
  '/models/gpt-6-3-astra',
  '/models/gemini-4-argon',
  '/models/specialist-models',
  '/apps/chatgpt',
  '/guide/coding',
  '/for/coding',
  '/local/models',
  '/local/models/qwen3-8-27b',
  '/local/hardware',
  '/local/hardware/mac-mini-m5-pro-64',
  '/local/setup',
  '/local/cost',
];

for (const path of paths) {
  test(`${path} attaches to its prerendered HTML`, async ({ page, isMobile }) => {
    test.skip(isMobile, 'The HTML is the same at every width.');
    await page.addInitScript(() => {
      // The setup page switches to the visitor's own system, and its HTML is built for a Mac.
      const mac = {
        platform: 'MacIntel',
        userAgentData: { platform: 'macOS' },
        userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)',
      };
      for (const [key, value] of Object.entries(mac)) Object.defineProperty(navigator, key, { value });
      document.addEventListener('DOMContentLoaded', () => {
        const main = document.querySelector('main')!;
        Object.assign(window, { __main: main, __text: main.textContent, __tags: main.querySelectorAll('*').length });
      });
    });
    await page.goto(path);
    await expect(page.locator('html[data-ready]')).toBeAttached();
    const result = await page.evaluate(() => {
      const w = window as unknown as { __main: Element; __text: string; __tags: number };
      const main = document.querySelector('main')!;
      return {
        kept: w.__main === main,
        before: w.__text,
        after: main.textContent,
        tags: [w.__tags, main.querySelectorAll('*').length],
      };
    });
    expect(result.kept, 'kept the prerendered elements').toBe(true);
    expect(result.after).toBe(result.before);
    expect(result.tags[1]).toBe(result.tags[0]);
  });
}
