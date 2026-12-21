import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';
import { useTheme } from './helpers';

/**
 * Axe, on one page of each kind, in both themes: names for controls, headings, landmarks, tables and ARIA. It finds
 * what a program can find. Trying a page with a keyboard and a screen reader still matters. Contrast on every page,
 * which Axe can't judge over gradients, is checked in pages.spec.ts.
 */
const PAGES = [
  '/',
  '/for/writing',
  '/find',
  '/apps',
  '/apps/claude',
  '/agents',
  '/models',
  '/models/claude-opus-5-5',
  '/models/specialist-models',
  '/compare?m=sol,terra',
  '/cost',
  '/pro',
  '/coding',
  '/coding/tools',
  '/coding/builders',
  '/best',
  '/best/coding',
  '/benchmarks',
  '/sources',
  '/changelog',
  '/methods',
  '/local?pc=mac&mem=36',
  '/local/models',
  '/local/models/gpt-oss-20b',
  '/local/hardware',
  '/local/hardware/rtx-5090',
  '/local/setup',
  '/local/cost',
  '/no-such-page',
];

for (const path of PAGES) {
  for (const theme of ['light', 'dark'] as const) {
    test(`${path} has no accessibility faults (${theme})`, async ({ page }) => {
      await useTheme(page, theme);
      await page.goto(path);
      await page.waitForSelector('html[data-ready]');
      // Long lists skip drawing what's off screen. Draw it all, so Axe measures every row where it really is.
      await page.addStyleTag({ content: '* { content-visibility: visible !important }' });
      const { violations } = await new AxeBuilder({ page })
        .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'])
        .disableRules(['color-contrast'])
        .analyze();
      // Models with the same score and price share a spot on the map. WCAG allows that when another control does the
      // same job, so every dot must have its button in the list below.
      const dots = await page.locator('.vm-dot').evaluateAll((all) => all.map((d) => d.getAttribute('data-set')));
      for (const set of dots) if (set) await expect(page.locator(`.map-inspect[data-set="${set}"]`)).toHaveCount(1);
      const faults = violations.flatMap((v) =>
        v.nodes
          .filter((n) => !(v.id === 'target-size' && n.html.includes('vm-dot')))
          .map((n) => `${v.id}: ${n.target.join(' ')} (${v.help})`),
      );
      expect(faults).toEqual([]);
    });
  }
}
