import { readFileSync } from 'node:fs';
import type { Page } from '@playwright/test';
import { RULES } from './rules';

/** Every public page, read from the built sitemap so new pages are tested automatically. */
export function sitemapPaths(): string[] {
  const xml = readFileSync(new URL('../dist/sitemap.xml', import.meta.url), 'utf8');
  return [...xml.matchAll(/<loc>https?:\/\/[^/]+(\/[^<]*)<\/loc>/g)].map((m) => m[1]);
}

/**
 * Collects anything that should never happen on a page: uncaught errors, console errors
 * (a tool that fails to load reports here), and Content-Security-Policy violations.
 */
export function watchForProblems(page: Page): string[] {
  const problems: string[] = [];
  page.on('pageerror', (e) => problems.push(`pageerror: ${e.message}`));
  page.on('console', (m) => {
    if (m.type() === 'error') problems.push(`console: ${m.text()}`);
  });
  return problems;
}

/** Set the theme the way a returning visitor would have it (saved choice, no URL param). */
export async function useTheme(page: Page, theme: 'light' | 'dark') {
  await page.addInitScript((t) => {
    try {
      localStorage.setItem('tb-theme', t);
    } catch {}
  }, theme);
}

/**
 * WCAG AA text contrast for every visible text node, blending each colour over its real
 * background (including translucent layers and inherited opacity). Returns failures.
 */
export async function contrastFailures(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    type C = { r: number; g: number; b: number; a: number };
    const parse = (c: string): C | null => {
      const m = c.match(/rgba?\(([^)]+)\)/);
      if (!m) return null;
      const p = m[1]
        .split(/[ ,/]+/)
        .filter(Boolean)
        .map(Number);
      return { r: p[0], g: p[1], b: p[2], a: p.length > 3 ? p[3] : 1 };
    };
    const lum = ({ r, g, b }: C) => {
      const f = (v: number) => {
        v /= 255;
        return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
      };
      return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b);
    };
    const blend = (fg: C, bg: C): C => ({
      r: fg.r * fg.a + bg.r * (1 - fg.a),
      g: fg.g * fg.a + bg.g * (1 - fg.a),
      b: fg.b * fg.a + bg.b * (1 - fg.a),
      a: 1,
    });
    const bgOf = (el: Element | null): C | null => {
      const stack: C[] = [];
      for (let e = el; e; e = e.parentElement) {
        const cs = getComputedStyle(e);
        // Skip text over images/gradients other than the dot-grid mastheads: can't be measured.
        if (cs.backgroundImage !== 'none' && !/radial-gradient\(rgba?\([^)]*\) 1px/.test(cs.backgroundImage))
          return null;
        const c = parse(cs.backgroundColor);
        if (c && c.a > 0) stack.push(c);
        if (c && c.a >= 1) break;
      }
      let base = parse(getComputedStyle(document.body).backgroundColor)!;
      for (let i = stack.length - 1; i >= 0; i--) base = blend(stack[i], base);
      return base;
    };
    const out: string[] = [];
    const seen = new Set<Element>();
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    while (walker.nextNode()) {
      const t = walker.currentNode;
      const el = t.parentElement;
      if (!t.textContent?.trim() || !el || seen.has(el)) continue;
      seen.add(el);
      const cs = getComputedStyle(el);
      const rect = el.getBoundingClientRect();
      if (!rect.width || !rect.height || cs.visibility === 'hidden') continue;
      let op = 1;
      for (let e: Element | null = el; e; e = e.parentElement) op *= Number(getComputedStyle(e).opacity);
      if (op < 0.05) continue;
      const bg = bgOf(el);
      const fg0 = parse(cs.color);
      if (!bg || !fg0) continue;
      const fg = blend({ ...fg0, a: fg0.a * op }, bg);
      const [hi, lo] = [lum(fg), lum(bg)].sort((a, b) => b - a);
      const ratio = (hi + 0.05) / (lo + 0.05);
      const size = parseFloat(cs.fontSize);
      const large = size >= 24 || (size >= 18.66 && Number(cs.fontWeight) >= 700);
      if (ratio < (large ? 3 : 4.5)) {
        out.push(`${ratio.toFixed(2)}:1 at ${size}px "${t.textContent.trim().slice(0, 40)}"`);
      }
    }
    return out;
  });
}

/**
 * True if the page scrolls sideways (content wider than the viewport). On phones the browser widens
 * the layout viewport to fit oversized content, so compare against the visible width as well.
 */
export async function hasSidewaysScroll(page: Page): Promise<boolean> {
  return page.evaluate(() => {
    const visible = Math.min(window.innerWidth, window.visualViewport?.width ?? window.innerWidth);
    return document.documentElement.scrollWidth > visible + 1;
  });
}

/** How many apps have a free plan, and how many of those take file uploads. Adding an app changes both. */
export const FREE_APPS = RULES.free.writing.fit.length;
export const FREE_WITH_UPLOADS = RULES.freeWithUploads.fit.length;

/** Stops pages loading ahead of a click. With it on, the test recorder takes 15 times as long on a page full of links;
 *  people's browsers don't slow down. */
export const withoutLoadingAhead = (page: Page) => page.route('**/ahead.json', (route) => route.abort());
