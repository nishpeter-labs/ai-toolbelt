import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { sitemapPaths } from './helpers';
import { BENCHMARK_CONFLICTS, BENCHMARK_TABLES, LOCAL_MODELS, MODELS, READING_LIST, SCORE_VERSION } from './facts';

/**
 * Search, answer-engine and AI-assistant checks over the built pages: head tags, structured data
 * that parses and matches the visible text, and the crawl files. They read the built HTML, so they
 * run once (desktop project).
 */
const SITE = 'https://aitoolbelt.site';
const fileOf = (p: string) => new URL(`../dist${p === '/' ? '/index' : p}.html`, import.meta.url);
const html = (p: string) => readFileSync(fileOf(p), 'utf8');
const attr = (h: string, sel: RegExp) => h.match(sel)?.[1] ?? null;
const decode = (s: string) =>
  s
    .replace(/&quot;/g, '"')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&#x27;|&#39;/g, "'")
    .replace(/&amp;/g, '&');
/** Visible text of the page body, roughly as a crawler sees it. */
const bodyText = (h: string) =>
  decode(
    h
      .split(/<div[^>]* id="root"/)[1]
      .replace(/<script[\s\S]*?<\/script>/g, '')
      .replace(/<!--[\s\S]*?-->/g, '')
      .replace(/<[^>]+>/g, ''),
  ).replace(/\s+/g, ' ');

// biome-ignore lint/suspicious/noExplicitAny: structured data as the page publishes it, read field by field.
type Node = Record<string, any>;
const graphOf = (h: string): Node[] => {
  const blocks = [...h.matchAll(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g)].map((m) =>
    JSON.parse(m[1]),
  );
  return blocks.flatMap((b) => (b['@graph'] ? b['@graph'] : [b]));
};

test.describe('seo', () => {
  test.skip(({ isMobile }) => isMobile, 'file checks run once');

  test('every page has complete, unique head tags', () => {
    const titles = new Map<string, string>();
    const descs = new Map<string, string>();
    const problems: string[] = [];
    for (const p of sitemapPaths()) {
      const h = html(p);
      const title = decode(attr(h, /<title>([^<]*)<\/title>/) ?? '');
      const desc = decode(attr(h, /<meta name="description" content="([^"]*)"/) ?? '');
      const url = SITE + (p === '/' ? '/' : p);
      if (titles.has(title)) problems.push(`${p}: title also on ${titles.get(title)}`);
      titles.set(title, p);
      if (descs.has(desc)) problems.push(`${p}: description also on ${descs.get(desc)}`);
      descs.set(desc, p);
      if (desc.length < 50 || desc.length > 160) problems.push(`${p}: description is ${desc.length} characters`);
      if (/…$/.test(desc)) problems.push(`${p}: description is cut off`);
      if (/\b[a-z][A-Z]{2,}-/.test(desc)) problems.push(`${p}: description has a broken acronym: ${desc}`);
      if (attr(h, /<link rel="canonical" href="([^"]*)"/) !== url) problems.push(`${p}: canonical is not ${url}`);
      if (attr(h, /<meta property="og:url" content="([^"]*)"/) !== url) problems.push(`${p}: og:url is not ${url}`);
      const image = attr(h, /<meta property="og:image" content="([^"]*)"/);
      const want =
        p === '/local' || p.startsWith('/local/')
          ? `${SITE}/og-local.png`
          : p === '/benchmarks' || p === '/sources'
            ? `${SITE}/og-benchmarks.png`
            : `${SITE}/og.png`;
      if (image !== want) problems.push(`${p}: og:image is ${image}, expected ${want}`);
      for (const tag of ['og:image:alt', 'og:title', 'og:description'])
        if (!h.includes(`<meta property="${tag}" content="`)) problems.push(`${p}: no ${tag}`);
      for (const tag of ['twitter:card', 'twitter:title', 'twitter:description', 'twitter:image'])
        if (!h.includes(`<meta name="${tag}" content="`)) problems.push(`${p}: no ${tag}`);
      if (!/<meta name="robots" content="index, follow, max-snippet:-1, max-image-preview:large" ?\/?>/.test(h))
        problems.push(`${p}: no robots snippet directive`);
    }
    expect(problems).toEqual([]);
  });

  test('every page has a valid structured-data graph that matches the page', () => {
    const problems: string[] = [];
    for (const p of sitemapPaths()) {
      const h = html(p);
      let graph: Node[];
      try {
        graph = graphOf(h);
      } catch (e) {
        problems.push(`${p}: JSON-LD does not parse (${(e as Error).message})`);
        continue;
      }
      const url = SITE + (p === '/' ? '/' : p);
      const types = graph.map((n) => n['@type']);
      for (const t of ['Organization', 'WebSite']) if (!types.includes(t)) problems.push(`${p}: no ${t}`);
      const page = graph.find((n) => n['@id'] === `${url}#webpage`);
      if (!page) problems.push(`${p}: no page node`);
      else {
        if (!/^\d{4}-\d{2}-\d{2}$/.test(page.dateModified ?? '')) problems.push(`${p}: page has no dateModified`);
        if (page.url !== url) problems.push(`${p}: page url is ${page.url}`);
      }
      const ids = new Set(graph.map((n) => n['@id']).filter(Boolean));
      const refs = JSON.stringify(graph).match(/\{"@id":"[^"]+"\}/g) ?? [];
      for (const r of refs) {
        const id = JSON.parse(r)['@id'];
        if (!ids.has(id)) problems.push(`${p}: reference to missing node ${id}`);
      }
      const text = bodyText(h);
      for (const n of graph) {
        switch (n['@type']) {
          case 'FAQPage':
            if (!n.mainEntity?.length) problems.push(`${p}: empty FAQPage`);
            for (const q of n.mainEntity ?? []) {
              if (!text.includes(q.name)) problems.push(`${p}: FAQ question not on the page: ${q.name}`);
              if (!text.includes(q.acceptedAnswer.text))
                problems.push(`${p}: FAQ answer not on the page: ${q.acceptedAnswer.text.slice(0, 80)}`);
            }
            break;
          case 'ItemList':
            if (!n.itemListElement?.length) problems.push(`${p}: empty ItemList`);
            n.itemListElement?.forEach((x: Node, i: number) => {
              if (x.position !== i + 1 || !x.name || !String(x.url).startsWith(SITE))
                problems.push(`${p}: bad ItemList entry ${i + 1}`);
            });
            break;
          case 'HowTo':
            if (!(n.step?.length >= 3)) problems.push(`${p}: HowTo needs steps`);
            for (const s of n.step ?? []) {
              const anchor = String(s.url).split('#')[1];
              if (anchor && !h.includes(`id="${anchor}"`))
                problems.push(`${p}: HowTo step points at missing #${anchor}`);
            }
            break;
          case 'Product':
            if (!(n.offers?.price > 0) || n.offers?.priceCurrency !== 'USD')
              problems.push(`${p}: Product needs a US$ price`);
            break;
          case 'SoftwareApplication':
            if (!n.name || !(n.offers || n.license || n.creator))
              problems.push(`${p}: SoftwareApplication is missing fields`);
            break;
        }
        // Quick answers in structured data must be what the page shows.
        if (
          n['@type'] === 'SoftwareApplication' &&
          String(n['@id']).endsWith('#model') &&
          p.startsWith('/local/') &&
          !text.includes(n.description)
        )
          problems.push(`${p}: model summary differs from the page`);
        if (String(n['@id']).endsWith('#machine') && !text.includes(n.description))
          problems.push(`${p}: machine summary differs from the page`);
      }
    }
    expect(problems).toEqual([]);
  });

  test('local pages carry their quick answers and FAQs', () => {
    for (const p of [
      '/local',
      '/local/models/qwen3-8-27b',
      '/local/hardware/rtx-5090',
      '/local/setup',
      '/local/cost',
    ]) {
      const types = graphOf(html(p)).map((n) => n['@type']);
      expect(html(p), p).toContain('class="local-answer"');
      if (p !== '/local/cost' && p !== '/local/hardware/rtx-5090') expect(types, p).toContain('FAQPage');
    }
    expect(graphOf(html('/local/setup')).map((n) => n['@type'])).toContain('HowTo');
  });
});

test.describe('crawl files for AI assistants', () => {
  test.skip(({ isMobile }) => isMobile, 'run once');

  test('robots.txt welcomes AI crawlers by name', async ({ request }) => {
    const robots = await (await request.get('/robots.txt')).text();
    for (const bot of [
      'GPTBot',
      'OAI-SearchBot',
      'ClaudeBot',
      'Claude-SearchBot',
      'PerplexityBot',
      'Google-Extended',
      'Bingbot',
    ])
      expect(robots, bot).toContain(`User-agent: ${bot}\n`);
    expect(robots).not.toMatch(/Disallow: \/\s/);
    expect(robots).toContain(`Sitemap: ${SITE}/sitemap.xml`);
  });

  test('llms.txt and llms-full.txt are served and point only at real pages', async ({ request }) => {
    const pages = new Set(sitemapPaths().map((p) => SITE + (p === '/' ? '/' : p)));
    for (const f of ['/llms.txt', '/llms-full.txt']) {
      const res = await request.get(f);
      expect(res.ok(), f).toBe(true);
      expect(res.headers()['content-type'], f).toContain('text/plain');
      const body = await res.text();
      expect(body.startsWith('# AI Toolbelt\n'), f).toBe(true);
      const links = [...body.matchAll(/https:\/\/aitoolbelt\.site[^\s)]*/g)].map((m) => m[0].replace(/[.,;)]$/, ''));
      const bad = links.filter(
        (l) =>
          !pages.has(l) && !/\/llms(-full)?\.txt$/.test(l) && !/\/data\/(models|benchmarks|sources)\.json$/.test(l),
      );
      expect(bad, f).toEqual([]);
    }
    const map = await (await request.get('/llms.txt')).text();
    for (const p of sitemapPaths()) expect(map, p).toContain(`(${SITE}${p === '/' ? '/' : p})`);
  });

  test('public open-data JSON files are served and complete', async ({ request }) => {
    const modelsRes = await request.get('/data/models.json');
    expect(modelsRes.ok()).toBe(true);
    expect(modelsRes.headers()['content-type']).toContain('application/json');
    const models = await modelsRes.json();
    expect(models.api_models.length).toBe(MODELS.length);
    expect(models.local_models.length).toBe(LOCAL_MODELS.length);
    const astra63 = models.api_models.find((m: { id: string }) => m.id === 'astra63');
    expect(astra63).toMatchObject({
      slug: 'gpt-6-3-astra',
      max_input_tokens: 922000,
      price_usd_per_1m: { input: 8, output: 40, cached_input: 0.4 },
      artificial_analysis: { index: 61.46, effort: 'Max', minutes_per_task: 16.3 },
      official_benchmark_sources: ['openai-gpt-6-3-astra'],
    });
    for (const m of models.api_models)
      if (m.artificial_analysis)
        expect(m.artificial_analysis.index_version, m.id).toBe(
          MODELS.find((x) => x.id === m.id)!.scoreVersion ?? SCORE_VERSION,
        );
    const ember11 = models.api_models.find((m: { id: string }) => m.id === 'ember11');
    expect(ember11?.official_benchmark_sources).toContain('meta-muse-ember-1-1');
    expect(ember11?.official_benchmark_sources).not.toContain('meta-muse-ember');

    const bmRes = await request.get('/data/benchmarks.json');
    expect(bmRes.ok()).toBe(true);
    const bm = await bmRes.json();
    expect(bm.benchmark_sources.length).toBe(BENCHMARK_TABLES.length);
    expect(bm.conflicts.length).toBe(BENCHMARK_CONFLICTS.length);
    expect(
      bm.benchmark_sources.every((s: { release_date: string }) => /^\d{4}-\d{2}-\d{2}$/.test(s.release_date)),
    ).toBe(true);

    const srcRes = await request.get('/data/sources.json');
    expect(srcRes.ok()).toBe(true);
    const src = await srcRes.json();
    expect(src.sources.length).toBe(READING_LIST.length);

    // /benchmarks JSON-LD Dataset citations must be deduplicated
    const bmGraph = graphOf(html('/benchmarks'));
    const dataset = bmGraph.find((n) => n['@type'] === 'Dataset');
    expect(dataset?.citation?.length).toBeGreaterThan(50);
    expect(new Set(dataset?.citation).size).toBe(dataset?.citation?.length);
  });

  test('sitemap dates follow each section’s data', () => {
    const xml = readFileSync(new URL('../dist/sitemap.xml', import.meta.url), 'utf8');
    const local = xml.match(/<loc>[^<]*\/local<\/loc><lastmod>([^<]+)/)?.[1];
    const home = xml.match(/<loc>https:\/\/aitoolbelt\.site\/<\/loc><lastmod>([^<]+)/)?.[1];
    expect(local).toMatch(/^\d{4}-\d{2}-\d{2}$/);
    expect(home).toMatch(/^\d{4}-\d{2}-\d{2}$/);
    expect(xml).toContain('/local/hardware/rtx-5090</loc>');
  });
});
