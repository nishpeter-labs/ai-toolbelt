import { expect, test } from '@playwright/test';
import { withoutLoadingAhead } from './helpers';

/** Every control is at least 24px in both directions. Links inside a sentence are exempt, as in WCAG 2.5.8. */
const PAGES = [
  '/',
  '/find',
  '/for/coding',
  '/apps',
  '/apps/chatgpt',
  '/models',
  '/models/gpt-6-3-astra',
  '/models/specialist-models',
  '/pro',
  '/compare',
  '/compare?m=astra63,fable,neon',
  '/cost?m=astra63',
  '/coding',
  '/coding/tools',
  '/coding/builders',
  '/agents',
  '/make',
  '/best',
  '/best/coding',
  '/benchmarks?q=Vals',
  '/sources?q=nvidia',
  '/changelog',
  '/methods',
  '/local',
  '/local/models',
  '/local/models/qwen3-8-27b',
  '/local/hardware?cmp=rtx-5090',
  '/local/hardware/rtx-5090',
  '/local/setup',
  '/local/cost?choices=astra63,neon',
];

for (const path of PAGES) {
  test(`controls are easy to hit on ${path}`, async ({ page }) => {
    await page.goto(path);
    await page.waitForSelector('html[data-ready]');
    const small = await page.evaluate(() => {
      const found: string[] = [];
      for (const el of document.querySelectorAll<HTMLElement>('a, button, select, input, summary')) {
        const box = el.getBoundingClientRect();
        const style = getComputedStyle(el);
        if (!box.width || !box.height || style.visibility === 'hidden' || el.closest('.sr-only')) continue;
        if (Math.min(box.width, box.height) >= 23.5) continue;
        const label = el.matches('input') ? el.closest('label') : null;
        if (label && Math.min(label.getBoundingClientRect().width, label.getBoundingClientRect().height) >= 23.5)
          continue;
        const inSentence =
          style.display.startsWith('inline') &&
          [...el.parentElement!.childNodes].some((n) => n.nodeType === 3 && n.textContent!.trim().length > 1);
        if (el.matches('a, button') && inSentence) continue;
        found.push(
          // biome-ignore lint/performance/useDomNodeTextContent: the text a visitor sees, not hidden text
          `${el.tagName.toLowerCase()} "${(el.innerText || el.getAttribute('aria-label') || '').slice(0, 40)}" ${Math.round(box.width)}x${Math.round(box.height)}`,
        );
      }
      return [...new Set(found)].slice(0, 8);
    });
    expect(small, 'controls under 24px').toEqual([]);
  });
}

test('tabbing keeps the focused control clear of the fixed header, and using the header never moves the page', async ({
  page,
  isMobile,
}) => {
  test.skip(isMobile, 'keyboard');
  await withoutLoadingAhead(page);
  const covered = () =>
    page.evaluate(() => {
      const el = document.activeElement!;
      // A scrolling region taller than the screen can't fit below the header, so it only has to be partly visible.
      if (el.closest('.site-header, .find-bar') || el.getBoundingClientRect().height > innerHeight / 2) return false;
      const pinned = [...document.querySelectorAll('.site-header, .find-bar')]
        .map((bar) => bar.getBoundingClientRect())
        .filter((bar) => bar.top < 60);
      return el.getBoundingClientRect().top < Math.max(...pinned.map((bar) => bar.bottom));
    });
  for (const [path, start] of [
    ['/benchmarks', '.bm-stack summary'],
    ['/models', '.data-table tbody a'],
  ]) {
    await page.goto(path);
    await page.waitForSelector('html[data-ready]');
    await page.locator(start).nth(12).focus();
    for (let i = 0; i < 40; i++) {
      await page.keyboard.press('Shift+Tab');
      if (await page.evaluate(() => document.querySelector('.site-header')!.contains(document.activeElement))) break;
      expect(await covered(), path + (await page.evaluate(() => document.activeElement!.outerHTML.slice(0, 120)))).toBe(
        false,
      );
    }
  }
  await page.evaluate(() => window.scrollTo({ top: 600, behavior: 'instant' }));
  await page.locator('.site-header a').nth(2).focus();
  expect(await page.evaluate(() => window.scrollY)).toBe(600);
});
