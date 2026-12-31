import { expect, test } from '@playwright/test';
import { MODELS_BY_ID } from './facts';
import { RULES } from './rules';
import { sitemapPaths, watchForProblems } from './helpers';

test.describe('hosting', () => {
  test('unknown URLs return a real 404 page', async ({ page }) => {
    for (const path of ['/does-not-exist', '/models/not-a-model']) {
      const res = await page.goto(path);
      expect(res?.status(), path).toBe(404);
      await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    }
    expect(await page.locator('meta[name="robots"]').getAttribute('content')).toBe('noindex');
  });

  test('crawl files are real files', async ({ request }) => {
    const robots = await request.get('/robots.txt');
    expect(robots.headers()['content-type']).toContain('text/plain');
    expect(await robots.text()).toContain('Sitemap:');
    const sitemap = await request.get('/sitemap.xml');
    expect(sitemap.headers()['content-type']).toContain('xml');
    const manifest = await request.get('/manifest.webmanifest');
    expect(manifest.ok()).toBe(true);
    for (const f of ['/og.png', '/apple-touch-icon.png', '/favicon.svg']) {
      expect((await request.get(f)).ok(), f).toBe(true);
    }
  });

  test('old and trailing-slash URLs redirect', async ({ request }) => {
    const map = await request.get('/map', { maxRedirects: 0 });
    expect(map.status()).toBe(308);
    expect(map.headers().location).toContain('/pro');
    const shortlist = await request.get('/guide/coding', { maxRedirects: 0 });
    expect(shortlist.status()).toBe(308);
    expect(shortlist.headers().location).toMatch(/\/best\/coding$/);
    const tools = await request.get('/tools', { maxRedirects: 0 });
    expect(tools.status()).toBe(308);
    expect(tools.headers().location).toMatch(/\/coding\/tools$/);
    const slash = await request.get('/models/', { maxRedirects: 0 });
    expect(slash.headers().location).toMatch(/\/models$/);
  });

  test('security headers are sent', async ({ request }) => {
    const h = (await request.get('/')).headers();
    expect(h['content-security-policy']).toContain("default-src 'self'");
    expect(h['content-security-policy']).toContain("require-trusted-types-for 'script'");
    expect(h['strict-transport-security']).toContain('includeSubDomains');
    expect(h['x-content-type-options']).toBe('nosniff');
    expect(h['permissions-policy']).toContain('camera=()');
  });

  test('every page has its own title, description and canonical', async ({ request }) => {
    const titles = new Set<string>();
    for (const path of sitemapPaths()) {
      const html = await (await request.get(path)).text();
      const title = html.match(/<title>([^<]*)<\/title>/)?.[1] ?? '';
      expect(title, path).not.toBe('');
      expect(titles.has(title), `duplicate title "${title}" on ${path}`).toBe(false);
      titles.add(title);
      expect(html, path).toMatch(/<meta name="description" content="[^"]{50,}"/);
      expect(html, path).toMatch(
        new RegExp(
          `<link rel="canonical" href="https://aitoolbelt\\.site/${path === '/' ? '' : path.slice(1).replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}" ?/?>`,
        ),
      );
    }
  });
});

test.describe('hydration', () => {
  // Hydration keeps the prerendered nodes (fast: the largest element is never re-painted);
  // a fresh render replaces them. Tag the server-rendered <h1> before any script runs.
  const tagH1 = () => {
    document.addEventListener('readystatechange', () => {
      const h1 = document.querySelector('h1');
      if (document.readyState === 'interactive' && h1) h1.setAttribute('data-from-server', '');
    });
  };
  test.skip('tracking parameters still hydrate the prerendered page', async ({ page }) => {
    const problems = watchForProblems(page);
    await page.addInitScript(tagH1);
    await page.goto('/models?utm_source=newsletter&ref=x');
    await page.waitForLoadState('networkidle');
    await expect(page.locator('h1[data-from-server]')).toHaveCount(1);
    expect(problems).toEqual([]);
  });
  test('page-state parameters render fresh with the right content', async ({ page }) => {
    const problems = watchForProblems(page);
    await page.addInitScript(tagH1);
    await page.goto('/?job=coding&budget=20');
    await expect(page).toHaveURL(/job=coding/);
    await expect(page.getByText(/for coding/i).first()).toBeVisible();
    expect(problems).toEqual([]);
  });
});

test.describe('journeys', () => {
  test('start on home and pick a task and budget', async ({ page, isMobile }) => {
    const problems = watchForProblems(page);
    await page.goto('/');
    await page.getByRole('link', { name: 'Find an app' }).first().click();
    if (isMobile) {
      await page.getByRole('combobox', { name: 'Task' }).selectOption('coding');
      await expect(page).toHaveURL(/job=coding/);
      await page.getByRole('combobox', { name: 'Monthly budget' }).selectOption('20');
    } else {
      await page
        .getByRole('button', { name: /Coding/ })
        .first()
        .click();
      await expect(page).toHaveURL(/job=coding/);
      await page.getByRole('button', { name: '$20', exact: true }).first().click();
    }
    await expect(page).toHaveURL(/budget=20/);
    expect(problems).toEqual([]);
  });

  test('in-app navigation loads lazy pages and updates the title', async ({ page, isMobile }) => {
    test.skip(isMobile, 'desktop header navigation');
    const problems = watchForProblems(page);
    await page.goto('/');
    await page.getByRole('link', { name: 'Compare AI models', exact: true }).click();
    await expect(page.getByRole('heading', { level: 1, name: /API models/ })).toBeVisible();
    await page.getByRole('link', { name: 'Capability Map' }).first().click();
    await expect(page.getByRole('heading', { level: 1, name: 'Capability map' })).toBeVisible();
    await expect(page).toHaveTitle(/capability against cost/i);
    await page
      .getByRole('link', { name: /^Models/ })
      .first()
      .click();
    await expect(page.getByRole('heading', { level: 1, name: /API models/ })).toBeVisible();
    await expect(page).toHaveTitle(/API models/);
    expect(problems).toEqual([]);
  });

  test('theme toggle switches and is remembered', async ({ page, isMobile }) => {
    // Phones keep the theme in the More sheet.
    const more = async () => {
      if (isMobile) await page.getByRole('button', { name: 'More', exact: true }).click();
    };
    await page.emulateMedia({ colorScheme: 'light' });
    await page.goto('/models');
    const html = page.locator('html');
    await expect(html).toHaveAttribute('data-theme', 'light');
    await more();
    await page.getByRole('button', { name: /Switch to dark theme/ }).click();
    await expect(html).toHaveAttribute('data-theme', 'dark');
    await page.reload();
    await expect(html).toHaveAttribute('data-theme', 'dark');
    await page.waitForSelector('html[data-ready]');
    await more();
    await expect(page.getByRole('button', { name: /Switch to light theme/ })).toBeVisible();
  });

  test('follows the OS theme until the visitor picks one', async ({ page }) => {
    await page.emulateMedia({ colorScheme: 'dark' });
    await page.goto('/');
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
  });

  test('a linked comparison only changes the saved list on adoption', async ({ page }) => {
    const problems = watchForProblems(page);
    await page.goto('/compare?m=haiku,neon');
    await page.waitForSelector('html[data-ready]');
    await page.evaluate(() =>
      localStorage.setItem('tb-task-v1-models', JSON.stringify({ query: 'm=haiku,neon', time: Date.now() })),
    );
    await page.goto('/compare?m=opus,astra');
    await expect(page).toHaveURL(/m=opus/);
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    await expect(page.locator('.task-preview')).toBeVisible();
    expect(await page.evaluate(() => localStorage.getItem('tb-compare'))).toBeNull();
    await page.getByRole('button', { name: 'Keep this' }).click();
    await expect(page.locator('.task-preview')).toHaveCount(0);
    await page.goto('/models');
    await page.reload();
    const stored = await page.evaluate(() => localStorage.getItem('tb-compare'));
    expect(JSON.parse(stored || '[]').length).toBeGreaterThan(0);
    expect(problems).toEqual([]);
  });

  test('cost calculator responds to input', async ({ page }) => {
    const problems = watchForProblems(page);
    await page.goto('/cost');
    const first = page.locator('.cost-row-card').first();
    const before = await first.innerText();
    await page.getByRole('button', { name: 'Chat assistant' }).click();
    await expect(first).not.toHaveText(before);
    expect(problems).toEqual([]);
  });

  test('benchmarks and sources pages filter cleanly and hydrate without errors', async ({ page }) => {
    const problems = watchForProblems(page);
    await page.goto('/benchmarks');
    await expect(page.getByRole('heading', { level: 1 })).toContainText('Official AI benchmark results');
    await page.getByLabel('Search benchmark tables').fill('Amazon Ergo');
    await expect(page.locator('#amazon-ergo')).toBeVisible();
    await expect(page.locator('#amazon-ergo')).toContainText('65.4');
    await expect(page.locator('#conflicts')).toBeVisible();

    await page.goto('/sources');
    await expect(page.getByRole('heading', { level: 1 })).toContainText('Sources and citations');
    await page.getByRole('button', { name: /Local AI/ }).click();
    await expect(page.locator('tbody tr:visible').first()).toContainText('Local AI');

    await page.goto('/models/gemini-4-argon');
    await expect(page.locator('.newer-box')).toContainText('Gemini 4 Carbon');
    expect(problems).toEqual([]);
  });

  test('command palette presets, /cost?p= presets, and bidirectional /benchmarks cross-links work', async ({
    page,
  }) => {
    const problems = watchForProblems(page);

    // Command palette preset for the top three models loads all 3 models into /compare
    await page.goto('/');
    await page.getByRole('button', { name: 'Search models, apps, and tools' }).click();
    await page.getByText('Compare: the best of the top three labs').click();
    const top = RULES.comparisons.find((c) => c.id === 'top')!;
    await expect.poll(() => new URL(page.url()).searchParams.get('m')).toBe(top.ids.join(','));
    await expect(page.locator('.compare-pick strong')).toHaveText(top.ids.map((id) => MODELS_BY_ID.get(id)!.name));

    // /cost?p=chat selects the Chat assistant preset
    await page.goto('/cost?p=chat');
    await expect(page.getByRole('button', { name: 'Chat assistant' })).toHaveAttribute('aria-pressed', 'true');

    // API model page -> /benchmarks#amazon-ergo -> API model page round-trip
    await page.goto('/models/amazon-ergo');
    await page.getByRole('link', { name: /Official benchmarks/ }).click();
    await expect(page).toHaveURL(/\/benchmarks#amazon-ergo$/);
    await expect(page.locator('#amazon-ergo details')).toHaveAttribute('open', '');
    await page.locator('#amazon-ergo').getByRole('link', { name: 'API model page' }).click();
    await expect(page).toHaveURL(/\/models\/amazon-ergo$/);

    // Local AI model page -> /benchmarks#qwen-qwen4-35b-a3b
    await page.goto('/local/models/qwen4-35b-a3b');
    await page.getByText('Full details', { exact: true }).click();
    await page.getByRole('link', { name: 'View the lab’s own table' }).click();
    await expect(page).toHaveURL(/\/benchmarks#qwen-qwen4-35b-a3b$/);
    await expect(page.locator('#qwen-qwen4-35b-a3b details')).toHaveAttribute('open', '');

    expect(problems).toEqual([]);
  });

  test('audit upgrades: /pro toolbar zero-overlap, /cost share URL round-trip, a11y landmarks & smart prefetch', async ({
    page,
    request,
    isMobile,
  }) => {
    const problems = watchForProblems(page);

    // 1. Home HTML does NOT globally prefetch heavy archival chunks (benchmarks-data / sources-data)
    const homeHtml = await (await request.get('/')).text();
    expect(homeHtml).not.toMatch(/rel="prefetch"[^>]+benchmarks-data/);
    expect(homeHtml).not.toMatch(/rel="prefetch"[^>]+sources-data/);

    // 2. Skip-to-content link & zero heading-level skips across key pages
    for (const url of ['/', '/cost', '/local/setup', '/sources']) {
      await page.goto(url);
      await expect(page.locator('a.skip-link[href="#main-content"]')).toHaveCount(1);
      await expect(page.locator('main#main-content')).toHaveCount(1);
      const skips = await page.evaluate(() => {
        const hs = [...document.querySelectorAll('h1,h2,h3,h4,h5,h6')].map((h) => Number(h.tagName[1]));
        const bad: string[] = [];
        for (let i = 1; i < hs.length; i++) {
          if (hs[i] > hs[i - 1] + 1) bad.push(`H${hs[i - 1]}->H${hs[i]}`);
        }
        return bad;
      });
      expect(skips, `heading skips on ${url}`).toEqual([]);
    }

    // 3. /pro toolbar: Effort buttons visible and Top scores (45+) never overlaps Per task
    await page.goto('/pro');
    // The filters open on request, in a sheet on phones, so the chart comes first.
    await page.getByRole('button', { name: 'Filters' }).click();
    const effortBtn = page.getByRole('button', { name: 'Main score' });
    const perTaskBtn = page.getByRole('button', { name: 'Per task' });
    const zoomBtn = page.getByRole('button', { name: /Top scores/ });
    await expect(effortBtn).toBeVisible();
    const [rTask, rZoom, rEff, vpWidth] = await Promise.all([
      perTaskBtn.boundingBox(),
      zoomBtn.boundingBox(),
      effortBtn.boundingBox(),
      page.evaluate(() => window.innerWidth),
    ]);
    expect(rEff && rEff.x >= 0 && rEff.x + rEff.width <= vpWidth).toBe(true);
    const overlaps =
      rTask &&
      rZoom &&
      rTask.x < rZoom.x + rZoom.width &&
      rTask.x + rTask.width > rZoom.x &&
      rTask.y < rZoom.y + rZoom.height &&
      rTask.y + rTask.height > rZoom.y;
    expect(overlaps).toBe(false);

    // 4. /cost shareable URL encodes custom workload & reloads cleanly with zero hydration errors
    await page.goto('/cost');
    await page.getByRole('button', { name: 'Document Q&A' }).click();
    await expect(page).toHaveURL(/in=50000/);
    await expect(page).toHaveURL(/req=3000/);
    const sharedUrl = page.url();
    await page.goto(sharedUrl);
    await expect(page.locator('.cost-row-card').first()).toBeVisible();
    await expect(page.locator('#cIn')).toHaveValue('50000');

    // 5. On phones the section's pages open as a dialog and close on Escape
    if (isMobile) {
      await page.getByRole('button', { name: 'Pages in Models' }).click();
      await expect(page.getByRole('dialog', { name: 'Pages in Models' })).toBeVisible();
      await page.keyboard.press('Escape');
      await expect(page.getByRole('dialog', { name: 'Pages in Models' })).toHaveCount(0);
      await expect(page.getByRole('button', { name: 'Pages in Models' })).toBeFocused();
    }

    expect(problems).toEqual([]);
  });

  test('visual & responsive geometry guard (360px to 1440px)', async ({ page, isMobile }) => {
    test.skip(isMobile, 'runs explicit viewport sweep once in desktop project');
    const problems = watchForProblems(page);

    // Seed 3 API models in Compare so the Compare (3) badge + Compare dock are active.
    await page.goto('/models');
    for (const name of ['Claude Fable 5.2', 'GPT-6.2 Astra', 'Gemini 4 Neon']) {
      await page.getByLabel(`Compare ${name}`, { exact: true }).check();
    }
    await expect
      .poll(() => page.evaluate(() => localStorage.getItem('tb-compare')))
      .toBe(JSON.stringify(['fable', 'astra', 'neon']));

    // 1. Scoped Compare Dock: shown on Dev & API pages, hidden on Everyday Apps, Local AI, Sources
    await page.goto('/pro');
    await expect(page.locator('.compare-dock')).toBeVisible();
    for (const nonDevUrl of ['/', '/apps', '/local', '/sources']) {
      await page.goto(nonDevUrl);
      await expect(page.locator('.compare-dock'), `dock hidden on ${nonDevUrl}`).toHaveCount(0);
    }

    // 2. Desktop header zero-overlap with Compare badge across 1181px..1440px
    for (const w of [1181, 1280, 1361, 1440]) {
      await page.setViewportSize({ width: w, height: 860 });
      await page.goto('/pro');
      const gaps = await page.evaluate(() => {
        const mode = document.querySelector('.mode-switcher')!.getBoundingClientRect();
        const nav = document.querySelector('.main-nav')!.getBoundingClientRect();
        const acts = document.querySelector('.header-actions')!.getBoundingClientRect();
        return {
          modeToNav: nav.left - mode.right,
          navToActs: acts.left - nav.right,
        };
      });
      expect(gaps.modeToNav, `mode->nav gap at ${w}px`).toBeGreaterThanOrEqual(8);
      expect(gaps.navToActs, `nav->actions gap at ${w}px`).toBeGreaterThanOrEqual(8);
    }

    // 3. /pro Effort=Max: SVG text & HUD stay strictly inside bounds, missing list rendered below
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto('/pro');
    await page.getByRole('button', { name: 'Filters' }).click();
    await page.getByRole('button', { name: 'Max', exact: true }).click();
    await expect(page.locator('.map-missing-note')).toBeVisible();
    const svgOut = await page.evaluate(() => {
      const plate = document.querySelector('.value-map')!;
      const sr = plate.getBoundingClientRect();
      const texts = [...plate.querySelectorAll('.vm-name, .vm-read em, .vm-row, .vm-column, .vm-axis span')];
      const clipped = texts
        .filter((t) => {
          const r = t.getBoundingClientRect();
          return r.width > 0 && (r.left < sr.left || r.right > sr.right || r.bottom > sr.bottom);
        })
        .map((t) => t.textContent?.trim());
      const names = [...plate.querySelectorAll('.vm-name')]
        .map((t) => [t.textContent, t.getBoundingClientRect()] as const)
        .filter(([, r]) => r.width);
      const collisions = names.flatMap(([a, p], i) =>
        names
          .slice(i + 1)
          .filter(([, q]) => p.left < q.right && p.right > q.left && p.top + 2 < q.bottom && p.bottom - 2 > q.top)
          .map(([b]) => `${a} / ${b}`),
      );
      return { clipped, collisions, names: names.length };
    });
    expect(svgOut.clipped).toEqual([]);
    expect(svgOut.collisions).toEqual([]);
    expect(svgOut.names).toBeGreaterThan(5);

    // 4. Tablet footer grid has zero orphan row at 768px and 1024px
    for (const w of [768, 1024]) {
      await page.setViewportSize({ width: w, height: 1024 });
      await page.goto('/');
      const rowCounts = await page.evaluate(() => {
        const rows = new Map<number, number>();
        for (const el of document.querySelectorAll('.footer-grid > .footer-col')) {
          const top = Math.round(el.getBoundingClientRect().top / 20) * 20;
          rows.set(top, (rows.get(top) || 0) + 1);
        }
        return [...rows.values()];
      });
      expect(rowCounts[rowCounts.length - 1], `footer last row cols at ${w}px`).toBeGreaterThanOrEqual(2);
    }

    // 5. 360px compact phone: zero horizontal overflow across key routes including /benchmarks
    await page.setViewportSize({ width: 360, height: 780 });
    for (const url of ['/', '/apps', '/pro', '/models', '/benchmarks', '/sources', '/local']) {
      await page.goto(url);
      const sw = await page.evaluate(() => document.documentElement.scrollWidth);
      expect(sw, `360px scrollWidth on ${url}`).toBeLessThanOrEqual(361);
    }

    // 6. 390px phone: sticky .mobile-sum-bar clears .site-header, and the header names the section
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto('/find');
    const sticky = await page.evaluate(() => {
      const h = document.querySelector('.site-header')!.getBoundingClientRect().height;
      const top = parseFloat(getComputedStyle(document.querySelector('.mobile-sum-bar')!).top);
      return { h, top };
    });
    expect(sticky.top).toBeGreaterThanOrEqual(sticky.h);

    for (const [url, section] of [
      ['/cost', 'Models'],
      ['/benchmarks', 'Models'],
      ['/local/setup', 'Local AI'],
    ]) {
      await page.goto(url);
      await page.waitForSelector('html[data-ready]');
      await page.getByRole('button', { name: `Pages in ${section}` }).click();
      // The link keeps the page's settings. Setup adds ?os= for Windows and Linux visitors, so compare the path.
      const current = page.locator('.sheet-link.active:visible');
      await expect(current, `one current page on ${url}`).toHaveCount(1);
      expect(new URL((await current.getAttribute('href'))!, page.url()).pathname, 'current page').toBe(url);
      await expect(current, `current page marked on ${url}`).toBeInViewport({ ratio: 0.99 });
    }

    expect(problems).toEqual([]);
  });

  test('v2.5.0 QoL: scored ⌘K + recent + inline compare, G-chords, URL state sync, row benchmark filter & SVG a11y', async ({
    page,
  }) => {
    const problems = watchForProblems(page);

    // 1. ⌘K smart ranking + inline +Compare button + Recent history
    await page.goto('/');
    await page.getByRole('button', { name: 'Search models, apps, and tools' }).click();
    const cmdInput = page.getByRole('combobox', { name: 'Search models, apps, and tools' });
    await cmdInput.fill('opus 5.5');
    const firstRow = page.locator('.cmd-row').first();
    await expect(firstRow).toContainText('Claude Opus 5.5');
    // Inline +Compare adds Opus without navigating away
    await firstRow.getByRole('button', { name: /Add Claude Opus 5.5 to compare/ }).click();
    await expect(firstRow.getByRole('button', { name: /Remove Claude Opus 5.5 from compare/ })).toBeVisible();
    // Clicking the main row navigates to Opus dossier and records it in Recent
    await firstRow.locator('.cmd-item').click();
    await expect(page).toHaveURL(/\/models\/claude-opus-5-5$/);

    // Effort Dial SVG dots are keyboard-accessible buttons
    await expect(page.locator('.curve-point').nth(1)).toBeVisible();
    const maxDot = page.getByRole('radio', { name: 'Max effort' });
    await maxDot.focus();
    await page.keyboard.press('Space');
    await expect(maxDot).toBeChecked();

    // Reopen ⌘K and confirm Recent section shows Claude Opus 5.5
    await page.getByRole('button', { name: 'Search models, apps, and tools' }).click();
    await expect(page.locator('.cmd-section-head', { hasText: 'Recent' })).toBeVisible();
    await expect(page.locator('.cmd-modal')).toContainText('Claude Opus 5.5');
    await page.keyboard.press('Escape');

    // 2. Two-key G-chord navigation (g then b -> /benchmarks; g then l -> /local)
    await page.keyboard.press('g');
    await page.keyboard.press('b');
    await expect(page).toHaveURL(/\/benchmarks$/);
    // The second key has to follow within 1.5 seconds. On a page as long as Benchmarks, the test recorder can take longer
    // than that between two keys, so the next shortcut starts from a short one.
    await page.goto('/changelog');
    await page.waitForSelector('html[data-ready]');
    await page.keyboard.press('g');
    await page.keyboard.press('l');
    await expect(page).toHaveURL(/\/local$/);

    // 3. /pro URL state sync (?effort=max&zoom=1) + double-click lab isolation
    await page.goto('/pro?effort=max&zoom=1');
    await page.getByRole('button', { name: 'Filters' }).click();
    await expect(page.getByRole('button', { name: 'Max', exact: true })).toHaveAttribute('aria-pressed', 'true');
    await expect(page.getByRole('button', { name: /Top scores/ })).toHaveAttribute('aria-pressed', 'true');
    const anthChip = page.getByRole('group', { name: 'Made by' }).getByRole('button', { name: 'Anthropic' });
    await anthChip.dblclick();
    await expect(page).toHaveURL(/labs=Anthropic/);
    await anthChip.dblclick();
    await expect(page).not.toHaveURL(/labs=/);

    // 4. /models URL state sync (?new=1&frontier=1) + aria-sort header toggle
    await page.goto('/models?new=1');
    await expect(page.getByRole('button', { name: /New only/ })).toHaveAttribute('aria-pressed', 'true');
    await page.goto('/models');
    const indexTh = page.locator('th[aria-sort]').first();
    await expect(indexTh).toHaveAttribute('aria-sort', 'descending');
    await indexTh.getByRole('button').click();
    await expect(indexTh).toHaveAttribute('aria-sort', 'ascending');
    await expect(page).toHaveURL(/dir=asc/);

    // 5. /benchmarks URL filter + row-level highlight + Matching rows only + #conflicts filter
    await page.goto('/benchmarks?q=Terminal-Bench');
    await expect(page.locator('.bm-row-match').first()).toBeVisible();
    await page.getByRole('button', { name: 'Matching rows only' }).click();
    await expect(page).toHaveURL(/match=1/);
    await page.getByLabel('Filter benchmark conflicts').fill('Terminal-Bench');
    await expect(page.locator('#conflicts tbody tr:visible').first()).toContainText('Terminal-Bench');

    expect(problems).toEqual([]);
  });
});

test('chart points can be reached by keyboard after moving between pages', async ({ page }) => {
  await page.goto('/models');
  await page.waitForSelector('html[data-ready]');
  for (const [link, points] of [
    ['a[href^="/pro"]', '.vm-field[role=listbox]'],
    ['a[href^="/models/"]', 'input[name=effort]'],
  ]) {
    await page.locator(`main ${link}`).first().click();
    const point = page.locator(points).first();
    await point.focus();
    await expect(point).toBeFocused();
    await page.goto('/models');
    await page.waitForSelector('html[data-ready]');
  }
});

test('the arrow keys move along the map and Enter picks the model', async ({ page }) => {
  await page.goto('/pro');
  await page.waitForSelector('html[data-ready]');
  const map = page.locator('.vm-field[role=listbox]');
  await map.focus();
  await page.keyboard.press('End');
  const last = await map.getAttribute('aria-activedescendant');
  await page.keyboard.press('Home');
  const first = await map.getAttribute('aria-activedescendant');
  expect(first).not.toEqual(last);
  await page.keyboard.press('ArrowRight');
  const picked = await map.getAttribute('aria-activedescendant');
  await page.keyboard.press('Enter');
  await expect(page.locator(`#${picked}`)).toHaveAttribute('aria-selected', 'true');
  await expect(map).toBeFocused();
});

test.skip('going Back while a page is loading never leaves a blank page', async ({ page }) => {
  let release = () => {};
  const gate = new Promise<void>((done) => {
    release = done;
  });
  await page.route(/ToolsPage-.*\.js$/, async (route) => {
    await gate;
    await route.continue();
  });
  await page.goto('/');
  await page.waitForSelector('html[data-ready]');
  await page.locator('.tool-index a[href="/coding"]').click();
  await expect(page).toHaveURL('/coding');
  await expect(page.locator('h1')).toHaveText(/What can AI/);
  await page.goBack();
  release();
  await expect(page).toHaveURL('/');
  await page.waitForTimeout(300);
  await expect(page.locator('h1')).toHaveText(/What can AI/);
});

test('a coding tool is found by the name it used to have', async ({ page }) => {
  for (const [old, now, id] of [
    ['windsurf', 'Devin Desktop', 'devin-desktop'],
    ['cursor', 'Grok Build', 'grok-build'],
  ]) {
    await page.goto('/');
    await page.getByRole('button', { name: 'Search models, apps, and tools' }).click();
    const search = page.getByRole('combobox', { name: 'Search models, apps, and tools' });
    await search.fill(old);
    await expect(page.locator('#cmd-opt-0')).toContainText(now);
    await search.press('Enter');
    await expect(page).toHaveURL(`/coding/tools#${id}`);
  }
});
