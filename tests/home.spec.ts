import { expect, test } from '@playwright/test';

const examples = {
  models: 'm=astra63,astra&effort=low',
  cost: 'm=astra63&in=1000&out=100&req=77',
  apps: 'job=learning&budget=0&need=fileUploads',
  local: 'pc=mac&mem=32&task=coding&ctx=32768',
};

for (const [task, query] of Object.entries(examples)) {
  test.skip(`start fresh keeps the previous ${task} task available`, async ({ page }) => {
    const key = `tb-task-v1-${task}`;
    await page.goto('/');
    await page.waitForSelector('html[data-ready]');
    await page.evaluate(
      ({ key, query }) => {
        localStorage.setItem(key, JSON.stringify({ query, time: Date.now() }));
      },
      { key, query },
    );
    await page.reload();
    await expect(page.locator('.continue-task')).toHaveCount(1);
    await page.getByRole('link', { name: /Start fresh/ }).click();
    await expect(page.locator('.task-preview')).toBeVisible();
    if (task === 'models') await expect(page.locator('.compare-heading')).toHaveCount(0);
    if (task === 'local') await expect(page.getByLabel('Forget my last setup')).toHaveCount(0);
    if (task === 'apps') await expect(page).toHaveURL(/\/find$/);
    if (task === 'cost') await page.locator('#cReq').fill('432');
    await page.reload();
    await page.getByText('Back to mine', { exact: true }).click();
    await expect
      .poll(() => Object.fromEntries(new URL(page.url()).searchParams))
      .toMatchObject(Object.fromEntries(new URLSearchParams(query)));
    expect(await page.evaluate((key) => JSON.parse(localStorage.getItem(key)!).query, key)).toBe(query);
  });
}

test('coding advice offers a choice of free chat or project tools before any questions', async ({ page }) => {
  await page.goto('/?guide=coding');
  await expect(page.locator('.answer:visible')).toContainText('edit files');
  await page.locator('.project-link:visible').press('Enter');
  await expect(page).toHaveURL(/\/tools$/);
  await page.goBack();
  await page.getByRole('link', { name: 'Compare free plans' }).filter({ visible: true }).click();
  await expect(page).toHaveURL(/\/for\/coding\?budget=0/);
  await expect(page.locator('.pick-cost strong').first()).toHaveText('$0');
});

test('default advice and professional tools are available in the initial HTML', async ({ request }) => {
  const html = await (await request.get('/')).text();
  expect(html).toContain('For a few emails a week');
  expect(html).toContain('Compare free plans');
  const tools = html.split('aria-label="Tool directory"')[1].split('</nav>')[0];
  for (const path of [
    '/compare',
    '/cost',
    '/pro',
    '/benchmarks',
    '/guide',
    '/models/specialist-models',
    '/tools',
    '/apps',
    '/local/models',
    '/local/hardware',
    '/local/setup',
    '/local/cost',
  ])
    expect(tools).toContain(`href="${path}"`);
});

test('first answer and primary action fit with and without recent work', async ({ page, isMobile }) => {
  await page.goto('/');
  await page.waitForSelector('html[data-ready]');
  for (const returning of [false, true]) {
    if (returning) {
      await page.evaluate(
        (query) => localStorage.setItem('tb-task-v1-models', JSON.stringify({ query, time: Date.now() })),
        examples.models,
      );
      await page.reload();
      await expect(page.locator('.continue-task')).toBeVisible();
    }
    await page.evaluate(() => document.fonts.ready.then(() => true));
    for (const [width, height] of isMobile
      ? [
          [320, 640],
          [390, 844],
        ]
      : [
          [768, 1024],
          [1280, 720],
          [1600, 1000],
        ]) {
      await page.setViewportSize({ width, height });
      await expect(page.locator('.answer:visible')).toBeInViewport({ ratio: 1 });
      await expect(page.locator('.feature-actions .btn:visible')).toBeInViewport({ ratio: 1 });
      const geometry = await page.evaluate(() => {
        const cta = document.querySelector('.feature-actions .btn')!.getBoundingClientRect();
        return {
          clipped: document.documentElement.scrollWidth > innerWidth,
          covered: !document.elementFromPoint(cta.left + 10, cta.bottom - 5)?.closest('.btn'),
        };
      });
      expect(geometry, String(width)).toEqual({ clipped: false, covered: false });
    }
  }
});
