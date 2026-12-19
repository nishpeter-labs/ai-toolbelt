import { expect, test } from '@playwright/test';
import { contrastFailures, hasSidewaysScroll, sitemapPaths, useTheme, watchForProblems } from './helpers';

/**
 * Every page in the sitemap, in both themes, at phone and desktop size (see playwright.config.ts):
 * prerendered content is present before JavaScript, the page hydrates with no errors or CSP
 * violations, nothing scrolls sideways, and all text meets WCAG AA contrast.
 */
// Page states that aren't separate URLs in the sitemap but change the layout a lot.
const STATES = [
  '/local?pc=mac&mem=36&task=coding&chip=m4-pro',
  '/local?pc=gpu&mem=24&task=chat&rt=mlx',
  '/local?pc=gpu&mem=24&task=agents',
  '/local/models?q=zzzz',
  '/local/hardware?view=gpu&model=gpt-oss-20b&cmp=rtx-5090,rtx-4090,rtx-3090',
  '/local/setup?model=qwen3-8-27b&path=server&os=linux',
  '/local/setup?model=qwen3-8-27b&path=cli&os=windows',
  '/local/cost?own=new&hw=framework-desktop-128&cloud=or-gpt-oss-120b',
];

// The machine pages share one template, so the browser runs a representative set: a graphics card,
// a card with no price, a Mac, a shared-memory PC and the split-memory station. tests/seo.spec.ts and
// tests/wiring.spec.ts still check every one of them from the built files.
const MACHINES = new Set([
  'rtx-5090',
  'rtx-4090',
  'mac-studio-m5-max-128',
  'framework-desktop-128',
  'nvidia-dgx-station',
]);
const machinePage = /^\/local\/hardware\/([^/]+)$/;
const pages = sitemapPaths().filter((p) => !machinePage.test(p) || MACHINES.has(p.match(machinePage)![1]));

test('the representative machine pages exist', () => {
  for (const id of MACHINES) expect(sitemapPaths()).toContain(`/local/hardware/${id}`);
});

for (const path of [...pages, ...STATES]) {
  for (const theme of ['light', 'dark'] as const) {
    test(`${path} (${theme})`, async ({ page }) => {
      const problems = watchForProblems(page);
      await useTheme(page, theme);

      const res = await page.goto(path);
      expect(res?.status()).toBe(200);

      // Content and metadata come from the prerendered HTML.
      const html = await res!.text();
      expect(html).toMatch(/<h1[\s>]/);
      expect(html).toContain('<link rel="canonical"');

      // Wait for the matched lazy route to mount, fonts to settle, the next paint and any entrance animation.
      await expect(page.locator('html')).toHaveAttribute('data-ready', '');
      await page.evaluate(async () => {
        await document.fonts.ready;
        await new Promise<void>((done) => requestAnimationFrame(() => requestAnimationFrame(() => done())));
        // Measure colours once entrance fades have finished, not part-way through.
        const ending = document.getAnimations().filter((a) => Number(a.effect?.getComputedTiming().endTime) < Infinity);
        await Promise.all(ending.map((a) => a.finished.catch(() => {})));
      });
      await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
      await expect(page.locator('h1').first()).toBeVisible();
      await expect(page).toHaveTitle(/AI Toolbelt/);

      expect(await hasSidewaysScroll(page), 'page scrolls sideways').toBe(false);
      expect(await contrastFailures(page), 'text below WCAG AA contrast').toEqual([]);
      expect(problems, 'errors, hydration mismatches or CSP violations').toEqual([]);
    });
  }
}
