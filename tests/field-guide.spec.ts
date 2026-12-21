import { test, expect } from '@playwright/test';
import { FREE_APPS, FREE_WITH_UPLOADS } from './helpers';
// How a fact on hold narrows picks and prices is tested in Rust: crates/rules/src/apps.rs and models.rs.

test('the writing guide opens on free matches, with the first answer in view', async ({ page, isMobile }) => {
  if (isMobile) await page.setViewportSize({ width: 390, height: 844 });
  await page.goto('/');
  await expect(page.locator('.answer:visible')).toBeInViewport();
  await expect(page.locator('.start-app:visible')).toContainText('start with ChatGPT');
  await page.getByRole('link', { name: 'Compare free plans' }).filter({ visible: true }).click();
  await expect(page).toHaveURL(/for\/writing\?budget=0/);
  await expect(page.locator('.pick-cost strong').first()).toHaveText('$0');
  await expect(page.locator('.pick-item').first()).toBeInViewport();
  await expect(page.locator('.pick-top p').first()).toContainText(
    `the most generous allowance of the ${FREE_APPS} free plans that fit`,
  );
});

test.skip('a same-day revision refreshes once with the original workload and recovers offline', async ({ page }) => {
  let mode = 'initial';
  let checks = 0;
  await page.route('**/revision.json', (route) => {
    checks++;
    if (mode === 'offline') return route.fulfill({ status: 503 });
    if (mode === 'updated') return route.fulfill({ json: { revision: 'fedcba9876543210' } });
    return route.continue();
  });
  await page.goto('/cost?m=astra63&in=100000&out=10000&req=77&effort=low');
  await expect.poll(() => checks).toBeGreaterThan(0);
  await expect(page.locator('#cReq')).toHaveValue('77');
  const resume = () => page.evaluate(() => window.dispatchEvent(new Event('online')));
  mode = 'updated';
  await Promise.all([page.waitForEvent('load'), resume()]);
  await expect(page.locator('.change-note')).toContainText('Reload');
  await expect(page.locator('#cReq')).toHaveValue('77');
  await expect(page).toHaveURL(/effort=low/);
  mode = 'offline';
  await resume();
  await expect(page.locator('.change-note')).toContainText('last available data');
  mode = 'initial';
  await resume();
  await expect(page.locator('.change-note')).toContainText('updated the results');
  await expect(page.locator('#cReq')).toHaveValue('77');
});

test('setup follows LM Studio and asks before substituting an unsupported runtime', async ({ page }) => {
  await page.goto('/local?pc=gpu&mem=24&task=coding&os=windows&rt=lmstudio');
  await page
    .locator('.local-fit-card')
    .first()
    .getByRole('link', { name: /Set it up/ })
    .click();
  await expect(page.getByText('Install LM Studio', { exact: true })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Windows', exact: true }).first()).toHaveAttribute(
    'aria-pressed',
    'true',
  );
  await page.reload();
  await expect(page.getByText('Install LM Studio', { exact: true })).toBeVisible();
  await page.goto('/local/setup?from=rt%3Dmlx');
  await expect(page.getByText(/Choose another setup/)).toBeVisible();
  await expect(page.getByText('Install LM Studio', { exact: true })).toHaveCount(0);
});

test('section links carry a zero budget and a specific task', async ({ page, isMobile }) => {
  await page.goto('/for/writing?budget=0&usage=regular&need=fileUploads');
  const open = async (label: string) => {
    if (isMobile) await page.getByRole('button', { name: 'Pages in Apps' }).click();
    await page
      .locator(isMobile ? '.sheet-link' : '.main-nav a')
      .filter({ hasText: label })
      .click();
  };
  await open('All plans');
  // The next page closes the menu when it arrives, so wait for it before opening the menu again.
  await expect(page).toHaveURL(/\/apps\?/);
  await expect(page.getByRole('heading', { level: 1 })).toContainText('plan');
  const params = new URL(page.url()).searchParams;
  expect(params.get('job')).toBe('writing');
  expect(params.get('budget')).toBe('0');
  expect(params.get('need')).toBe('fileUploads');
  expect(params.get('usage')).toBe('regular');
  await open('Find an app');
  await expect(page).toHaveURL(/find.*budget=0/);
});

test('an old link preserves explicit inputs, explains missing data and recalculates', async ({ page }) => {
  await page.goto('/cost?p=chat&m=removed,astra63&date=2020-01-01&in=100000&out=10000&req=0&effort=low');
  const row = page.locator('.cost-row-card').filter({ hasText: 'GPT-6.3 Astra' }).first();
  await expect(page.getByText(/A model in this link/)).toContainText('price date is unavailable');
  await expect(page.locator('#cReq')).toHaveValue('0');
  await expect(row).toContainText('$1.20/req');
  await page.locator('#cIn').fill('50000');
  await expect(row).toContainText('$0.80/req');
  await page.reload();
  await expect(page.locator('#cReq')).toHaveValue('0');
  await expect(row).toContainText('$0.80/req');
  await row.getByRole('link', { name: 'GPT-6.3 Astra', exact: true }).first().click();
  await expect(page).toHaveURL(/effort=low/);
});

test.skip('data saver skips speculative navigation and unchanged builds stay quiet', async ({ page }) => {
  await page.addInitScript(() => Object.defineProperty(navigator, 'connection', { value: { saveData: true } }));
  const requests: string[] = [];
  page.on('request', (req) => requests.push(req.url()));
  await page.goto('/');
  await expect(page.locator('html[data-ready]')).toHaveCount(1);
  await page.getByRole('link', { name: 'I have a PC, or I’m not sure' }).focus();
  await page.waitForTimeout(350);
  expect(requests.filter((url) => url.includes('/revision.json'))).toHaveLength(1);
  expect(requests.some((url) => /LocalHomePage|BenchmarksPage|data\/models/.test(url))).toBe(false);
});

test.skip('the static directory cannot accept selections before the code is ready', async ({ page }) => {
  let resume!: () => void;
  const gate = new Promise<void>((resolve) => {
    resume = resolve;
  });
  await page.route('**/assets/ModelsPage-*.js', async (route) => {
    await gate;
    await route.continue();
  });
  const load = page.goto('/models?q=astra&effort=low');
  const first = page.getByLabel('Compare GPT-6.3 Astra', { exact: true });
  try {
    await expect(first).toBeDisabled();
  } finally {
    resume();
  }
  await load;
  await first.check();
  await page.getByLabel('Compare GPT-6.2 Astra', { exact: true }).check();
  await expect(page.locator('.dock-btn-primary')).toHaveAttribute('href', '/compare?m=astra63,astra&effort=low');
});

test('alternate app links preserve needs, including a default or zero budget', async ({ page }) => {
  await page.goto('/apps?job=images&usage=regular');
  await page.locator('th a[href^="/apps/chatgpt"]').click();
  await expect(page.getByText(/Lowest fit/)).toContainText('Go');
  await page.goto('/apps/chatgpt?job=images&budget=0&usage=regular&need=fileUploads');
  await page.locator('nav[aria-label="Switch app"] a[href^="/apps/claude"]').click();
  await expect(page.locator('h1')).toHaveText('Claude');
  await page.getByRole('link', { name: 'Edit needs' }).click();
  await expect(page).toHaveURL(/\/find\?/);
  expect(Object.fromEntries(new URL(page.url()).searchParams)).toEqual({
    job: 'images',
    budget: '0',
    usage: 'regular',
    need: 'fileUploads',
  });
});

test('quick search, model details, map and keyboard comparison agree at Low', async ({ page }) => {
  await page.goto('/models?q=astra&effort=low');
  await page.getByLabel('Compare GPT-6.3 Astra', { exact: true }).check();
  await page.getByLabel('Compare GPT-6.2 Astra', { exact: true }).check();
  await page.keyboard.press('Control+k');
  const search = page.getByRole('combobox', { name: 'Search models, apps, and tools' });
  await search.fill('GPT-6.3 Astra');
  await expect(page.locator('#cmd-opt-0')).toContainText('38.6');
  await search.press('Enter');
  // The model page opens at Low: its headline score stays the model's best, and the effort panel shows Low.
  await expect(page.getByRole('radio', { name: 'Low effort' })).toBeChecked();
  await expect(page.locator('.effort-panel .effort-at:visible .kpi-tile').first()).toContainText('38.6');
  await page.getByRole('link', { name: 'See it on the map' }).click();
  await expect(page.locator('.map-inspector h2')).toHaveText('GPT-6.3 Astra');
  await expect(page.locator('.map-inspector')).toContainText('38.6');
  await page.keyboard.press('g');
  await page.keyboard.press('x');
  await expect(page.getByLabel('Comparison effort')).toHaveValue('low');
  const diff = page.getByLabel('Show differences only');
  await diff.check();
  await expect(page).toHaveURL(/diff=1/);
  await page.reload();
  await expect(diff).toBeChecked();
  await expect(page.locator('.compare-heading')).toHaveCount(2);
  await diff.uncheck();
  await expect(page).not.toHaveURL(/diff=1/);
});

test('switching to an alternate local model immediately changes the steps and keeps the PC', async ({ page }) => {
  const context = encodeURIComponent('pc=gpu&mem=24&task=coding&os=windows');
  await page.goto(`/local/setup?model=kimi-k3-1-pro&path=cli&os=windows&from=${context}`);
  await expect(page.locator('h1')).toContainText('Kimi');
  await page.getByRole('link', { name: 'Qwen3.5-4B', exact: true }).click();
  await expect(page.locator('h1')).toHaveText('Set up Qwen3.5-4B');
  await expect(page.locator('.local-steps')).toContainText('ollama run qwen3.5:4b');
  await expect(page.getByRole('button', { name: 'Windows', exact: true }).first()).toHaveAttribute(
    'aria-pressed',
    'true',
  );
  await page.goBack();
  await expect(page.locator('h1')).toContainText('Kimi');
  await page.goForward();
  await expect(page.locator('h1')).toHaveText('Set up Qwen3.5-4B');
  await page.locator('.local-back').click();
  await expect(page).toHaveURL(/pc=gpu&mem=24&task=coding&os=windows/);
});

test('payment advice opens in place with the keyboard and respects reduced motion', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/');
  await page.evaluate(() => document.fonts.ready.then(() => true));
  await expect(page.locator('.facets').first()).toHaveCSS('animation-name', 'none');
  const summary = page.locator('.feature-actions summary:visible');
  const note = page.locator('.evidence:visible');
  await summary.focus();
  const before = await summary.boundingBox();
  await summary.press('Enter');
  await expect(note).toBeVisible();
  await expect(note).toHaveCSS('animation-name', 'none');
  await expect(summary).toBeFocused();
  expect(await summary.boundingBox()).toEqual(before);
  const row = await page.locator('.feature-actions:visible').boundingBox();
  const panel = await note.boundingBox();
  expect(panel!.x).toBeCloseTo(row!.x, 0);
  expect(panel!.width).toBeCloseTo(row!.width, 0);
  await summary.press('Space');
  await expect(note).toBeHidden();
});

test('the section name opens its pages after narrowing the window, with the current one marked', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 844 });
  await page.goto('/cost');
  await expect(page.locator('html[data-ready]')).toBeAttached();
  await page.setViewportSize({ width: 360, height: 740 });
  await page.getByRole('button', { name: 'Pages in Models' }).click();
  const active = page.locator('.sheet-link.active:visible');
  await expect(active).toContainText('Calculator');
  await expect(active).toHaveAttribute('aria-current', 'page');
  await expect(active).toBeInViewport({ ratio: 0.99 });
});

test('homepage topics keep the right advice and links through refresh and Back', async ({ page }) => {
  await page.goto('/');
  // Home's tasks are a set of radio buttons; the chosen one is kept in the address.
  const topic = (name: string) => page.locator('.launch-task', { hasText: name });
  const chosen = (id: string) => page.locator(`input[name=guide][value=${id}]`);
  await topic('Studying').click();
  // Several free plans tie for studying, so the answer offers to compare them.
  await expect(page.locator('.feature .btn:visible')).toHaveAttribute(
    'href',
    /^\/for\/learning\?budget=0$|^\/apps\/[a-z-]+\?job=learning&budget=any$/,
  );
  await topic('Research').click();
  await page.waitForURL(/guide=search/);
  await page.reload();
  await expect(chosen('search')).toBeChecked();
  await page
    .locator('.feature')
    .getByRole('link', { name: /^Compare (free plans|them)/ })
    .filter({ visible: true })
    .click();
  await expect(page).toHaveURL(/for\/search\?budget=0/);
  await expect(page.locator('.pick-results')).toContainText('Web search');
  await page.goBack();
  await expect(chosen('search')).toBeChecked();
  await topic('Coding').click();
  await expect(page.locator('.project-link:visible')).toHaveAttribute('href', '/coding');
  await page.goto('/?guide=unknown');
  await expect(chosen('writing')).toBeChecked();
});

test('tied free plans narrow to the displayed count and can be restored', async ({ page }) => {
  await page.goto('/for/writing?budget=0');
  const results = page.locator('article.pick-item');
  await expect(results).toHaveCount(FREE_APPS);
  await expect(page.locator('.pick-results h2')).toContainText(`${FREE_APPS} apps fit`);
  await expect(page.locator('[data-recommended]')).toHaveCount(1);
  await expect(results.first()).toHaveAttribute('data-recommended', 'true');
  await page.getByRole('button', { name: `Require Uploads, ${FREE_WITH_UPLOADS} apps at $0` }).click();
  await expect(results).toHaveCount(FREE_WITH_UPLOADS);
  await expect(page).toHaveURL(/budget=0&need=fileUploads/);
  await page.reload();
  await page.getByRole('button', { name: 'Remove Uploads' }).click();
  await expect(results).toHaveCount(FREE_APPS);
  await expect(page).not.toHaveURL(/need=/);
});

test('over-budget suggestions change the cap only on request and preserve usage', async ({ page, isMobile }) => {
  await page.goto('/for/images?budget=1&usage=regular');
  await expect(page.locator('.pick-recovery')).toContainText('$3.99 above');
  await expect(page).toHaveURL(/budget=1&usage=regular/);
  await page.getByRole('button', { name: 'Show plans up to $5' }).click();
  await expect(page).toHaveURL(/budget=5&usage=regular/);
  await expect(page.locator('.pick-cost strong').first()).toHaveText('$4.99');
  if (isMobile) await page.locator('.mobile-sum-bar button').click();
  await expect(page.getByLabel('Custom monthly budget in USD')).toHaveValue('5');
});

test('comparison explains score reversals and never ranks absent measurements', async ({ page }) => {
  await page.goto('/compare?m=opus,sol');
  const notes = page.locator('.compare-verdict');
  await expect(notes).toContainText('Claude Opus 5.5 scores 1.3 points higher');
  await expect(notes).toContainText('GPT-6.2 Sol costs $0.30 less per sample request');
  await expect(notes).toContainText('GPT-6.2 Sol costs $11.08 less per benchmark task');
  await page.getByLabel('Comparison effort').selectOption('low');
  await expect(notes).toContainText('GPT-6.2 Sol scores 4.1 points higher');
  await page.goto('/compare?m=astra63,astra');
  await page.getByLabel('Comparison effort').selectOption({ label: 'None effort' });
  await expect(page).toHaveURL(/effort=non-reasoning/);
  await expect(page.getByText(/No score without reasoning/)).toBeVisible();
  // The older Astra's last score is from an earlier index, so it isn't set beside the new one.
  await expect(page.getByText(/hasn’t rescored GPT-6\.2 Astra on v/)).toBeVisible();
  await expect(notes).toHaveText('Both cost $1.20 per sample request.');
});

test('main sections remember the selected tool, search and scroll position', async ({ page }) => {
  await page.goto('/models?effort=low');
  await page.waitForSelector('html[data-ready]');
  const sections = page.getByRole('navigation', { name: 'Main sections' });
  const tab = (name: string) => sections.getByRole('link', { name, exact: true });
  await page.evaluate(() => window.scrollTo({ top: 800, behavior: 'instant' }));
  await expect.poll(() => page.evaluate(() => window.scrollY)).toBe(800);
  await tab('Apps').click();
  await expect(page.locator('.pick-results')).toBeVisible();
  await tab('Models').click();
  await expect(page).toHaveURL(/models\?effort=low/);
  await expect.poll(() => page.evaluate(() => window.scrollY)).toBe(800);
  await page.getByRole('searchbox', { name: 'Search models' }).fill('astra');
  await expect(page).toHaveURL(/q=astra/);
  await page.getByRole('link', { name: 'GPT-6.3 Astra', exact: true }).first().click();
  const back = page.getByRole('link', { name: 'Back to results' });
  await expect(back).toBeVisible();
  await tab('Local AI').click();
  await expect(page.getByRole('group', { name: 'Your computer' })).toBeVisible();
  await tab('Models').click();
  await expect(back).toBeVisible();
  await page.reload();
  await back.click();
  await expect(page.getByRole('searchbox', { name: 'Search models' })).toHaveValue('astra');
  await expect(page).toHaveURL(/effort=low/);
});

test('compact model results fit a small screen and keep the comparison above navigation', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 740 });
  await page.goto('/models');
  await page.waitForSelector('html[data-ready]');
  const table = page.locator('.directory-table');
  await expect(table.getByRole('columnheader')).toHaveCount(3);
  const shell = page.getByRole('region', { name: 'Model directory' });
  expect(await shell.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(true);
  expect(
    await table
      .locator('td')
      .first()
      .evaluate((el) => el.clientWidth),
  ).toBeGreaterThan(110);
  await page.getByRole('button', { name: 'Filters', exact: true }).click();
  await expect(page.getByRole('group', { name: 'Model type' })).toBeVisible();
  await page.getByRole('button', { name: 'Full table' }).click();
  await expect(table.getByRole('columnheader', { name: /Output/i })).toBeVisible();
  await page.getByRole('button', { name: 'Compact', exact: true }).click();
  await expect(table.getByRole('columnheader')).toHaveCount(3);
  await page.getByLabel('Compare GPT-6.3 Astra', { exact: true }).check();
  await expect(page.locator('.compare-dock')).toBeVisible();
  await expect
    .poll(() =>
      page.evaluate(
        () =>
          document.querySelector('.compare-dock')!.getBoundingClientRect().bottom <=
          document.querySelector('.mode-switcher')!.getBoundingClientRect().top,
      ),
    )
    .toBe(true);
});

test('phone controls update the picker directly and both sheets lead back to results', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/find');
  await page.waitForSelector('html[data-ready]');
  const controls = page.locator('.mobile-sum-bar');
  await controls.getByLabel('Task').selectOption('coding');
  await controls.getByLabel('Monthly budget').selectOption('20');
  await expect(page).toHaveURL(/job=coding&budget=20/);
  for (const target of ['.pick-top h2', '#fitH']) {
    if (target === '#fitH') await page.locator('.mode-switcher').getByText('Local AI').click();
    await expect(page.locator(target)).toBeVisible();
    await controls.getByRole('button').click();
    await page.locator('.rail-mobile-apply button').click();
    await expect(page.locator(target)).toBeFocused();
    // Local AI says how many fit in the pinned bar, so there the first result is what has to be in view.
    const shown = page.locator(target === '#fitH' ? '.local-fit-card h3' : target).first();
    await expect(shown).toBeInViewport();
    expect(
      await shown.evaluate(
        (el) =>
          el.getBoundingClientRect().top >= document.querySelector('.mobile-sum-bar')!.getBoundingClientRect().bottom,
      ),
    ).toBe(true);
  }
  await expect(controls).toContainText('7 good fits');
  await controls.getByRole('button', { name: 'Change' }).click();
  const sheet = page.getByRole('dialog', { name: 'Your computer' });
  await expect(sheet.getByRole('button', { name: /^Mac/ })).toBeInViewport();
  await sheet.getByRole('button', { name: 'Advanced settings' }).click();
  await expect(sheet.getByLabel('App or engine')).toBeVisible();
  await page.locator('.rail-mobile-head button').click();
  await page.locator('.mode-switcher').getByText('Apps').click();
  await expect(controls.getByLabel('Task')).toHaveValue('coding');
  await expect(controls.getByLabel('Monthly budget')).toHaveValue('20');
});
