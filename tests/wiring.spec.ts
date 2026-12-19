import { expect, test } from '@playwright/test';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { GLOSSARY } from './facts';

/**
 * Static wiring checks over the built site: every internal link and #anchor on every page resolves, every
 * definition a page offers exists, and every logo it shows is there.
 * These read files only, so they run once (desktop project).
 */
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const dist = path.join(root, 'dist');

function htmlFiles(dir: string, base = ''): string[] {
  const out: string[] = [];
  for (const e of readdirSync(dir, { withFileTypes: true })) {
    if (e.isDirectory() && e.name !== 'assets') out.push(...htmlFiles(path.join(dir, e.name), `${base}/${e.name}`));
    else if (e.name.endsWith('.html') && e.name !== '404.html') out.push(`${base}/${e.name}`);
  }
  return out;
}
const routeOf = (file: string) => (file === '/index.html' ? '/' : file.replace(/\.html$/, ''));
const decode = (s: string) => s.replace(/&amp;/g, '&');

test.describe('wiring', () => {
  test.skip(({ isMobile }) => isMobile, 'file checks run once');

  test('every internal link and anchor on every page resolves', () => {
    const pages = new Map<string, string>();
    for (const f of htmlFiles(dist)) pages.set(routeOf(f), readFileSync(path.join(dist, f), 'utf8'));
    const ids = (html: string) => new Set([...html.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]));
    const broken: string[] = [];
    for (const [route, html] of pages) {
      for (const m of html.matchAll(/<a\b[^>]*\shref="([^"]+)"/g)) {
        const href = decode(m[1]);
        if (/^(https?:|mailto:|tel:)/.test(href)) continue;
        const [pathAndQuery, hash] = href.split('#');
        const target = pathAndQuery === '' ? route : pathAndQuery.split('?')[0].replace(/\/$/, '') || '/';
        const targetHtml = pages.get(target);
        // Plain files the build writes (llms.txt, sitemap.xml, data/*.json) are valid targets too.
        if (!targetHtml && !hash && /\.(txt|xml|json)$/.test(target) && existsSync(path.join(dist, target))) continue;
        if (!targetHtml) {
          broken.push(`${route} → ${href} (no such page)`);
          continue;
        }
        if (hash && !ids(targetHtml).has(hash)) broken.push(`${route} → ${href} (no #${hash} on that page)`);
      }
    }
    expect([...new Set(broken)]).toEqual([]);
  });

  test('every definition a page offers exists, and opens on that page', () => {
    const known = new Set(GLOSSARY.map((t) => `term-${t.id}`));
    const problems: string[] = [];
    for (const f of htmlFiles(dist)) {
      const html = readFileSync(path.join(dist, f), 'utf8');
      for (const [, id] of html.matchAll(/popovertarget="(term-[^"]+)"/g)) {
        if (!known.has(id)) problems.push(`${routeOf(f)}: no glossary term "${id.slice(5)}"`);
        else if (!html.includes(`id="${id}"`))
          problems.push(`${routeOf(f)}: "${id.slice(5)}" has no definition on the page`);
      }
    }
    expect([...new Set(problems)]).toEqual([]);
  });

  // Every brand has a logo file, and every file is used: the build checks that (crates/generate/src/checks.rs).
  test('every logo the pages show exists', () => {
    const missing = new Set<string>();
    for (const f of htmlFiles(dist))
      for (const [, file] of readFileSync(path.join(dist, f), 'utf8').matchAll(/\/local-marks\/([^"?#)\s]+)/g)) {
        if (!existsSync(path.join(root, 'public/local-marks', file))) missing.add(file);
      }
    expect([...missing]).toEqual([]);
  });
});
