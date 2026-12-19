import { expect, test, type Page } from '@playwright/test';

async function open(page: Page, url: string) {
  await page.goto(url);
  await page.waitForSelector('html[data-ready]');
}
const local = (page: Page) => page.getByText('Compare with running it yourself');
const back = (page: Page) => page.getByText('Compare every API model');
const rows = (page: Page) => page.locator('.cloud-options button');
const current = (page: Page) => Object.fromEntries(new URL(page.url()).searchParams);

for (const models of ['astra63,astra', 'astra63,astra,neon,retired']) {
  test(`cloud rows retain workload and preview through reload ${models}`, async ({ page, browserName }) => {
    const query = {
      m: models,
      in: '100000',
      out: '10000',
      req: '77',
      cache: '50',
      cur: 'CAD',
      fx: '1.3',
      effort: 'low',
    };
    await open(page, `/cost?${new URLSearchParams(query)}`);
    await local(page).click();
    await expect(rows(page)).toHaveCount(models.split(',').length);
    await expect(rows(page).first()).toContainText('CAD / month');
    if (models.includes('retired')) {
      await expect(rows(page).last()).toBeDisabled();
      await expect(rows(page).last()).toContainText('no longer available');
    }
    await rows(page).first().focus();
    // Mobile WebKit tabs between form fields and skips native buttons.
    await page.keyboard.press(browserName === 'webkit' ? 'ArrowDown' : 'Tab');
    await expect(rows(page).nth(1)).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(rows(page).nth(1)).toHaveAttribute('aria-pressed', 'true');
    const amount = await rows(page).nth(1).locator('strong').innerText();
    await expect(page.locator('.local-cost-kpis b').first()).toHaveText(amount.split(' /')[0]);
    await page.reload();
    await expect(rows(page).nth(1)).toHaveAttribute('aria-pressed', 'true');
    await back(page).click();
    await expect(page.locator('#cReq')).toHaveValue('77');
    expect(current(page)).toMatchObject({ ...query, m: query.m.replace(',retired', '') });
    await page.goBack();
    await expect(rows(page).nth(1)).toHaveAttribute('aria-pressed', 'true');
  });
}

test('four working cloud models keep zero volume and keyboard search context with storage blocked', async ({
  page,
}) => {
  await page.addInitScript(() => {
    Object.defineProperty(window, 'localStorage', {
      get() {
        throw Error('blocked');
      },
    });
  });
  await open(page, '/cost?m=astra63,astra,neon,opus&in=4000&out=100&req=0&effort=low');
  await local(page).click();
  await expect(rows(page)).toHaveCount(4);
  await expect(rows(page).locator('strong')).toHaveText(Array(4).fill('$0.00 / month'));
  await back(page).click();
  await expect(page.locator('.estimate-preview .mono')).toHaveCount(4);
  await page.keyboard.press('Control+k');
  const search = page.getByRole('dialog').getByRole('combobox');
  await search.fill('GPT-6.3 Astra');
  await search.press('Enter');
  await page.getByRole('link', { name: 'Estimate cost', exact: true }).click();
  await expect(page.locator('#cReq')).toHaveValue('0');
  expect(current(page)).toMatchObject({ m: 'astra63', in: '4000', out: '100', effort: 'low' });
});

test('directory and setup retain Mac coding context over a different saved computer', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('aitb.local.computer', JSON.stringify({ device: 'gpu', gb: 8 })));
  const pc = { pc: 'mac', mem: '32', task: 'coding', ctx: '32768', rt: 'ollama', os: 'mac' };
  await open(page, `/local?${new URLSearchParams(pc)}`);
  await page
    .getByRole('link', { name: /Browse models/ })
    .last()
    .click();
  await expect(page).toHaveURL(/local\/models\?/);
  expect(current(page)).toMatchObject(pc);
  // The filters are already open, because the task and app came along.
  await page.getByRole('button', { name: 'Fits my computer' }).click();
  await page.locator('.directory-name a').first().click();
  await expect(page.locator('.local-mine')).toContainText('32 GB');
  await page.locator('.local-mine').getByText('Set it up').click();
  await expect(page.locator('.local-back')).toBeVisible();
  expect(Object.fromEntries(new URLSearchParams(current(page).from))).toMatchObject(pc);
  await page.reload();
  await page.locator('.local-back').click();
  await expect(page).toHaveURL(/\/local\?/);
  expect(current(page)).toMatchObject(pc);
  expect(await page.evaluate(() => JSON.parse(localStorage.getItem('aitb.local.computer')!).gb)).toBe(8);
});

test.skip('a shared estimate stays isolated from personal edits in another tab and a publication refresh', async ({
  page,
  context,
}) => {
  let revision = '';
  await page.route('**/revision.json', (r) => (revision ? r.fulfill({ json: { revision } }) : r.continue()));
  const other = await context.newPage();
  await open(other, '/cost');
  await other.locator('#cReq').fill('411');
  await expect(other).toHaveURL(/req=411/);
  await open(page, '/cost?m=astra63,astra&in=300000&out=10000&req=77&cache=50&batch=1');
  await local(page).click();
  await rows(page).first().click();
  await expect(page).toHaveURL(/cloud=astra63/);
  await page.getByText('Speed, power and electricity').click();
  await page.getByLabel('Power while working').fill('91');
  await expect(page).toHaveURL(/w=91/);
  await other.locator('#cReq').fill('999');
  await expect(other).toHaveURL(/req=999/);
  revision = 'ba9876543210fedc';
  await Promise.all([page.waitForEvent('load'), page.evaluate(() => window.dispatchEvent(new Event('online')))]);
  await expect(rows(page).first()).toHaveAttribute('aria-pressed', 'true');
  await back(page).click();
  await expect(page.locator('#cReq')).toHaveValue('77');
  expect(current(page)).toMatchObject({ cache: '50', batch: '1', m: 'astra63,astra' });
  await local(page).click();
  await expect(page.getByLabel('Power while working')).toHaveValue('91');
  await expect(rows(page).first()).toHaveAttribute('aria-pressed', 'true');
  await back(page).click();
  await page.getByText('Back to mine', { exact: true }).click();
  await expect(page.locator('#cReq')).toHaveValue('999');
  await other.close();
});

test('estimate through compare, directory and map keeps the current price settings', async ({ page }) => {
  await open(page, '/cost?m=astra63,astra&in=3000&out=800&req=77&effort=low&cur=CAD&fx=1.42&cache=25');
  const chord = async (key: string) => {
    await page.locator('.search-trigger').focus();
    await page.keyboard.press('g');
    await page.keyboard.press(key);
  };
  await chord('x');
  await expect(page.locator('.compare-heading')).toHaveCount(2);
  await page.getByRole('link', { name: 'Estimate these models' }).click();
  await expect(page.locator('#cReq')).toHaveValue('77');
  const date = await page.locator('#cDate option').nth(1).getAttribute('value');
  await page.locator('#cDate').evaluate((el) => {
    el.closest('details')!.open = true;
  });
  await page.locator('#cDate').selectOption(date!);
  await expect.poll(() => current(page).date).toBe(date);
  await chord('m');
  await page.getByRole('link', { name: 'Open map', exact: true }).click();
  await expect(page).toHaveURL(/\/pro\?/);
  expect(current(page).date).toBe(date);
  await page.getByRole('link', { name: 'Estimate cost', exact: true }).click();
  await expect(page.locator('#cReq')).toHaveValue('77');
  expect(current(page)).toMatchObject({
    in: '3000',
    out: '800',
    date,
    effort: 'low',
    cur: 'CAD',
    fx: '1.42',
    cache: '25',
  });
});

test('app task, usage, zero budget and report minimum follow keyboard search', async ({ page }) => {
  const settings = { job: 'search', usage: 'heavy', budget: '0', need: 'deepResearch', reports: '3' };
  await open(page, `/find?${new URLSearchParams(settings)}`);
  await page.keyboard.press('Control+k');
  const search = page.getByRole('dialog').getByRole('combobox');
  await search.fill('ChatGPT');
  await page.locator('.cmd-item').filter({ hasText: 'ChatGPT' }).first().click();
  await expect(page).toHaveURL(/apps\/chatgpt/);
  expect(current(page)).toMatchObject(settings);
  await page.getByText('Edit needs').click();
  await expect(page.locator('.pick-results')).toBeVisible();
  expect(current(page)).toMatchObject(settings);
});
