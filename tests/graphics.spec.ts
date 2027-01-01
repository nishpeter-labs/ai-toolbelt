import { expect, test } from '@playwright/test';
import { BENCHMARK_TABLES } from './facts';
import { RULES } from './rules';

/** The drawn graphics: right numbers, readable text, and useful without a mouse or scripts. */

test.describe('without scripts', () => {
  test.use({ javaScriptEnabled: false });
  test('the graphics and their words are in the page', async ({ page }) => {
    await page.goto('/');
    const scored = RULES.scored;
    const [low, high] = [scored[0], scored[scored.length - 1]];
    await expect(
      page.getByRole('img', {
        name: `Scores of ${scored.length} models, from ${low.name} at ${Math.round(low.score)} to ${high.name} at ${Math.round(high.score)}. ${high.name} scores ${Math.round(high.score)}.`,
      }),
    ).toBeVisible();
    await expect(page.locator('.shelf-apps a').first()).toContainText('Paid from $8 a month');
    for (const art of await page.locator('.tool-art').all()) await expect(art).toHaveCSS('opacity', '1');
    await page.goto('/local');
    await expect(
      page.locator('svg[role=img][aria-label^="16 GB of memory: Kept for the system 4 GB, "]'),
    ).toBeAttached();
    await page.goto('/models/gpt-6-3-astra');
    await expect(page.locator('#h-score')).toContainText(`3rd of ${RULES.scored.length} models`);
    await expect(page.locator('.model-plain')).toHaveText(
      'One of the smartest models we track, but it’s one of the most expensive.',
    );
    await expect(page.locator('.fact-rates')).toContainText('Input$8.00Output$40.00Cached input$0.40');
  });
});

test('the skyline names the model under the pointer, and its bars are in proportion', async ({ page, isMobile }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/models/claude-opus-5-5');
  await page.waitForSelector('html[data-ready]');
  const bars = page.locator('.sky-bars i');
  const opus = RULES.scored.find((m) => m.id === 'opus')!;
  await expect(bars).toHaveCount(RULES.scored.length);
  const heights = await bars.evaluateAll((all) => all.map((b) => b.getBoundingClientRect().height));
  expect([...heights].sort((a, b) => a - b)).toEqual(heights);
  // Bars start at zero: the lowest score, 24.4, is 38% of the highest, 65.
  expect(heights[0] / heights[heights.length - 1]).toBeCloseTo(24.4 / 65, 1);
  expect(await bars.evaluateAll((all) => all.findIndex((b) => b.className === 'is-lit'))).toBe(
    RULES.scored.findLastIndex((m) => m.score === opus.score),
  );
  if (isMobile) return;
  const box = (await page.locator('.sky-bars').boundingBox())!;
  await page.mouse.move(box.x + box.width - 3, box.y + 4);
  await expect(page.locator('.sky-bars i').last().locator('b')).toBeVisible();
  await expect(page.locator('.sky-bars i').last().locator('b')).toContainText('Claude Opus 5.6');
  await expect(page.locator('.sky-ends')).toBeHidden();
  await page.mouse.move(box.x, box.y - 60);
  await expect(page.locator('.sky-ends')).toContainText('GPT-6 Luna 24');
});

test('the memory stack follows the computer you pick', async ({ page }) => {
  for (const [query, installed, kept] of [
    ['pc=mac&mem=64', '64', '16'],
    ['pc=gpu&mem=24&task=coding', '24', '1'],
  ]) {
    await page.goto(`/local?${query}`);
    const label = (await page.locator('.stack svg').first().getAttribute('aria-label'))!;
    expect(label).toContain(`${installed} GB of memory: Kept for the system ${kept} GB`);
    const parts = [...label.split(': ')[1].matchAll(/([\d.]+) GB/g)].map((m) => Number(m[1]));
    expect(Math.abs(parts.reduce((a, b) => a + b, 0) - Number(installed))).toBeLessThan(0.3);
  }
});

test('chart text stays readable on a phone', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 760 });
  for (const [path, fields] of [
    ['/', ['.door-models', '.shelf-apps']],
    ['/models/gpt-6-3-astra', ['.model-facts', '.curve']],
    ['/local', ['.local-picker']],
    ['/local/hardware', ['.families']],
    ['/benchmarks', ['.coverage']],
    ['/sources', ['.checks']],
    ['/changelog', ['.price-steps']],
    [
      '/methods',
      [
        '.methods-index',
        '#prices .method-figure',
        '#scores .method-figure',
        '#local-ai .method-figure',
        '#local-speed .method-figure',
      ],
    ],
    ['/local/hardware/rtx-5090', ['.stack']],
    ['/local/setup', ['.setup-screen']],
    ['/local/cost?own=new&cloud=astra63', ['.over-time']],
    ['/pro', ['.value-map']],
    ['/compare?m=astra63,neon,sonnet,haiku', ['.h2h-grid']],
    ['/cost?m=astra63,neon,haiku,ember11', ['.bill']],
    ['/apps', ['.app-row']],
    ['/apps/gemini', ['.plans-grid']],
    ['/best', ['.guide-grid']],
    ['/best/coding', ['.guide-picks']],
    [
      '/coding',
      [
        '.coding-picks',
        'section[aria-labelledby="h-agents"] .coding-board',
        'section[aria-labelledby="h-webdev"] .coding-board',
      ],
    ],
    ['/coding/tools', ['.tool-grid']],
    ['/coding/builders', ['.summary-table', '.pair-grid']],
    ['/agents', ['.summary-table', '#hosted', '#yours']],
    ['/make', ['.coding-picks', 'section[aria-labelledby="h-make-voice"] .coding-board']],
  ] as const) {
    await page.goto(path);
    await page.waitForSelector('html[data-ready]');
    for (const field of fields) {
      const result = await page.locator(field).evaluate((root) => {
        const small: string[] = [];
        const outside: string[] = [];
        const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
        while (walker.nextNode()) {
          const el = walker.currentNode.parentElement!;
          const text = walker.currentNode.textContent!.trim();
          if (!text) continue;
          const scale = el instanceof SVGTextElement ? el.getScreenCTM()!.a : 1;
          if (parseFloat(getComputedStyle(el).fontSize) * scale < 10) small.push(text);
          const box = el.getBoundingClientRect();
          if (box.left < 0 || box.right > innerWidth) outside.push(text);
        }
        return { small, outside };
      });
      expect(result, `${path} ${field}`).toEqual({ small: [], outside: [] });
    }
  }
});

test('points on both charts are big enough to tap', async ({ page }) => {
  for (const [path, point] of [
    ['/models/gpt-6-3-astra', '.curve-point'],
    ['/pro', '.vm-dot'],
  ]) {
    await page.goto(path);
    for (const box of await page
      .locator(point)
      .evaluateAll((els) => els.map((e) => e.getBoundingClientRect().toJSON()))) {
      expect(Math.min(box.width, box.height)).toBeGreaterThanOrEqual(24);
    }
  }
});

test('the map opens on the first phone screen, and its names never collide', async ({ page }) => {
  for (const [width, height] of [
    [390, 844],
    [320, 640],
    [820, 1100],
    [1440, 900],
  ]) {
    await page.setViewportSize({ width, height });
    for (const query of ['', '?sel=astra63', '?task=coding', '?zoom=1', '?axis=task']) {
      await page.goto(`/pro${query}`);
      await page.waitForSelector('html[data-ready]');
      const result = await page.locator('.value-map').evaluate((plate) => {
        const names = [...plate.querySelectorAll('.vm-name')]
          .map((t) => [t.textContent, t.getBoundingClientRect()] as const)
          .filter(([, r]) => r.width);
        return {
          top: plate.getBoundingClientRect().top,
          collisions: names.flatMap(([a, p], i) =>
            names
              .slice(i + 1)
              .filter(([, q]) => p.left < q.right && p.right > q.left && p.top + 2 < q.bottom && p.bottom - 2 > q.top)
              .map(([b]) => `${a} / ${b}`),
          ),
        };
      });
      expect(result.collisions, `${width}px ${query}`).toEqual([]);
      if (width < 700) expect(result.top, `${width}px ${query}`).toBeLessThan(height * 0.7);
    }
  }
});

test('map filters work from the phone sheet', async ({ page, isMobile }) => {
  test.skip(!isMobile, 'wide screens show the filters in place');
  await page.goto('/pro');
  await page.waitForSelector('html[data-ready]');
  const filters = page.getByRole('button', { name: 'Filters' });
  await filters.click();
  const sheet = page.getByRole('dialog', { name: 'Map filters' });
  await sheet.getByRole('button', { name: 'Per task' }).click();
  await sheet.getByRole('button', { name: 'Show the map' }).click();
  await expect(page).toHaveURL(/axis=task/);
  await expect(page.locator('.vm-axis')).toContainText('Cost per benchmark task');
  await expect(filters).toHaveText('Filters (1)');
  await expect(filters).toBeFocused();
});

test('the comparison bars are drawn to scale and light the best answer', async ({ page }) => {
  await page.goto('/compare?m=astra63,neon,haiku');
  await page.waitForSelector('html[data-ready]');
  const card = (ask: string) => page.locator('.h2h-card', { hasText: ask });
  const bar = async (ask: string, model: string) =>
    (await card(ask).locator('li', { hasText: model }).locator('i b').boundingBox())!.width;
  const score = card('How smart is it?');
  const price = card('What does it cost?');
  // Bars start at zero, so their lengths keep the same proportions as the figures beside them.
  expect(
    (await bar('How smart is it?', 'Gemini 4 Neon')) / (await bar('How smart is it?', 'GPT-6.3 Astra')),
  ).toBeCloseTo(59.1 / 61.46, 1);
  // Astra scores higher than Haiku but costs more.
  expect(await bar('How smart is it?', 'GPT-6.3 Astra')).toBeGreaterThan(
    await bar('How smart is it?', 'Claude Haiku 5.5'),
  );
  expect(await bar('What does it cost?', 'GPT-6.3 Astra')).toBeGreaterThan(
    await bar('What does it cost?', 'Claude Haiku 5.5'),
  );
  await expect(score.locator('.is-best')).toHaveText(/GPT-6\.3 Astra61/);
  await expect(price.locator('.is-best')).toHaveText(/Claude Haiku 5\.5\$[\d.]+/);
  await expect(score.locator('li')).toHaveText([/GPT-6\.3 Astra61/, /Gemini 4 Neon59/, /Claude Haiku 5\.5[\d.]+/]);
});

test('the bill follows the form, splits each cost and places it among every model', async ({ page, isMobile }) => {
  await page.goto('/cost?m=astra63&in=100000&out=10000&req=100');
  await page.waitForSelector('html[data-ready]');
  const bill = page.locator('.bill');
  await expect(bill.getByRole('heading', { level: 2 })).toHaveText('100 requests a month');
  await expect(bill.locator('.mono')).toHaveText('$120 a month, $1.20 a request');
  await expect(bill.locator('.bill-split span')).toHaveText(['Reading $80.00', 'Writing $40.00']);
  await page.locator('#cReq').fill('200');
  await expect(bill.locator('.mono')).toHaveText('$240 a month, $1.20 a request');
  await expect(bill.locator('.bill-split span')).toHaveText(['Reading $160', 'Writing $80.00']);
  const [read, write] = await bill
    .locator('.bill-bar i')
    .evaluateAll((parts) => parts.map((part) => part.getBoundingClientRect().width));
  expect(read / write).toBeCloseTo(2, 1);

  // The count in words comes from the same prices the list below uses.
  const costs = Object.values(RULES.sampleCost);
  const mine = RULES.sampleCost.astra63;
  await expect(bill.locator('.bill-near')).toContainText(
    `${costs.filter((c) => c < mine).length} of ${costs.length - 1} other models cost less`,
  );
  await expect(bill.locator('.cost-scale span')).toHaveCount(costs.length - 1);
  if (isMobile) return;
  // The left end of the scale is the cheapest model.
  const track = (await bill.locator('.cost-scale').boundingBox())!;
  await page.mouse.move(track.x + 1, track.y + 4);
  const cheapest = (await bill.locator('.scale-ends span').first().innerText()).split('\n');
  await expect(bill.locator('.bill-near')).toHaveText(`${cheapest[0]} would be ${cheapest[1]} a month.`);
});

test('the cost over time chart agrees with the break-even sentence', async ({ page }) => {
  await page.goto('/local/cost?own=new&cloud=astra63&in=150000&out=12000&req=100');
  const sentence = await page.locator('.local-cost-breakeven').innerText();
  const months = Number(/in about ([\d,]+) months/.exec(sentence)![1].replace(',', ''));
  await expect(page.locator('.over-time [role=img]')).toHaveAttribute(
    'aria-label',
    new RegExp(`The totals meet after about ${months} months\\.$`),
  );
  // Nothing to cross when the computer is already paid for.
  await page.getByRole('button', { name: 'I already own it' }).click();
  await expect(page.locator('.over-time [role=img]')).not.toHaveAttribute('aria-label', /totals meet/);
});

test('the coverage grid filters the tables, and related tables share a row', async ({ page }) => {
  const all = BENCHMARK_TABLES.length;
  const openai = BENCHMARK_TABLES.filter((t) => t.lab === 'OpenAI').length;
  await page.goto('/benchmarks');
  await page.waitForSelector('html[data-ready]');
  await expect(page.locator('.find-count')).toContainText(`Showing ${all} of ${all}`);
  const lab = page.locator('.coverage').getByRole('button', { name: new RegExp(`^OpenAI: ${openai} tables, `) });
  await lab.click();
  await expect(lab).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('.find-count')).toContainText(`Showing ${openai} of ${all}`);
  await expect(page).toHaveURL(/lab=OpenAI/);
  await page.reload();
  await expect(lab).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('.find-count')).toContainText(`Showing ${openai} of ${all}`);
  await lab.click();
  await expect(page.locator('.find-count')).toContainText(`Showing ${all} of ${all}`);

  const group = page.locator('.bm-group', { hasText: 'GigaChat 4 37B-A4B' });
  await expect(group.locator('.bm-card').first()).toBeHidden();
  await group.locator('> summary').click();
  await expect(group.locator('.bm-card').first()).toBeVisible();
  await group.locator('.bm-card summary').first().click();
  await expect(group.locator('.bm-card table').first()).toBeVisible();
  await group.locator('> summary').click();
  await expect(group.locator('.bm-card').first()).toBeHidden();
});

test('sources open by website and each address can be copied', async ({ page }) => {
  await page.addInitScript(() =>
    Object.defineProperty(navigator, 'clipboard', {
      value: {
        writeText: (text: string) => {
          document.body.dataset.copied = text;
        },
      },
    }),
  );
  await page.goto('/sources');
  await page.waitForSelector('html[data-ready]');
  const site = page.locator('.bm-group', { hasText: 'nvidia.com' }).first();
  await site.locator('summary').click();
  const first = site.locator('tbody tr').first();
  await first.getByRole('button', { name: /^Copy URL for/ }).click();
  await expect(page.locator('body')).toHaveAttribute('data-copied', (await first.locator('a').getAttribute('href'))!);
  // A search opens whatever it finds.
  await page.getByLabel('Search sources').fill('ollama');
  await expect(page.locator('tbody tr:visible').first()).toBeVisible();
});

test('the price timeline shows past and coming changes from the catalogue', async ({ page }) => {
  await page.goto('/changelog');
  await page.waitForSelector('html[data-ready]');
  const rows = page.locator('.price-steps li');
  // Past changes stay for 60 days; every change still to come is listed.
  const gone = new Date(Date.parse(`${RULES.today}T00:00:00Z`) - 60 * 864e5).toISOString().slice(0, 10);
  const shown = RULES.priceSteps.filter((s) => s.from > gone);
  await expect(rows).toHaveCount(shown.length);
  expect(shown.some((s) => s.from > RULES.today)).toBe(true);
  for (const [i, s] of shown.entries()) {
    const row = rows.nth(i);
    await expect(row).toContainText(s.name);
    if (s.from > RULES.today) await expect(row).toHaveClass(/is-ahead/);
    else await expect(row).not.toHaveClass(/is-ahead/);
  }
  // The test build's change doubles the price, and the timeline says so.
  const last = shown.at(-1)!;
  await expect(rows.last()).toContainText('Doubles on');
  await expect(rows.last()).toContainText(last.name);
});

test('each numbered pick keeps its own name beside it, even where picks coincide', async ({ page }) => {
  for (const path of ['/best/coding', '/best/everyday', '/best/agents']) {
    await page.goto(path);
    await page.waitForSelector('html[data-ready]');
    const wrong = await page.evaluate(() => {
      const picks = [...document.querySelectorAll('.value-map .has-rank')].flatMap((dot) => {
        const name = [...dot.querySelectorAll('.vm-name')].find((n) => n.getBoundingClientRect().width);
        const box = dot.querySelector('b')!.getBoundingClientRect();
        return [
          {
            rank: dot.querySelector('b')!.textContent!,
            x: box.x + box.width / 2,
            y: box.y + box.height / 2,
            name: name?.getBoundingClientRect(),
            text: name?.textContent,
          },
        ];
      });
      // How far a name's nearest edge is from a number.
      const gap = (p: { x: number; y: number }, n: DOMRect) =>
        Math.hypot(Math.max(n.left - p.x, 0, p.x - n.right), n.y + n.height / 2 - p.y);
      return picks
        .filter((p) => p.name && picks.some((o) => o !== p && gap(o, p.name!) < gap(p, p.name!)))
        .map((p) => `${p.rank} ${p.text}`);
    });
    expect(wrong, `names nearer another number on ${path}`).toEqual([]);
  }
});
