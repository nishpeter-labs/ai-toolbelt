import { test, expect, type Page } from '@playwright/test';
import { FREE_APPS, FREE_WITH_UPLOADS } from './helpers';

async function open(page: Page, path: string) {
  await page.goto(path);
  await page.waitForSelector('html[data-ready]');
}

const undo = (page: Page) => page.getByRole('button', { name: 'Undo', exact: true });
const keep = (page: Page) => page.locator('.task-preview .keep-task');
const resume = (page: Page) => page.locator('.continue-task');
const astra = (page: Page) => page.getByLabel('Compare GPT-6.3 Astra', { exact: true });
const inputs = (page: Page) =>
  page.evaluate(() =>
    Object.fromEntries(
      Object.keys(localStorage)
        .filter((k) => k.startsWith('tb-task-') || k === 'tb-compare' || k === 'aitb.local.computer')
        .map((k) => [k, localStorage.getItem(k)]),
    ),
  );

test.skip('a featured example protects a personal comparison and estimate through adoption and Undo', async ({
  page,
  browserName,
}) => {
  // This round trip crosses six views and reloads the saved estimate on mobile WebKit.
  if (browserName === 'webkit') test.setTimeout(60_000);
  await open(page, '/models');
  for (const name of ['Claude Fable 5.2', 'GPT-6.3 Astra', 'GPT-6.2 Astra', 'Gemini 4 Neon']) {
    await page.getByLabel(`Compare ${name}`, { exact: true }).check();
  }
  await page.locator('.dock-btn-primary').click();
  await page.getByLabel('Show differences only').check();
  await page.getByRole('link', { name: 'Estimate these models' }).click();
  await page.locator('#cReq').fill('10000');
  await expect(page).toHaveURL(/req=10000/);
  const saved = await inputs(page);
  await open(page, '/');
  await expect(resume(page)).toContainText('monthly estimate');
  await page.locator('.start-update a[href^="/compare"]').click();
  await expect(keep(page)).toHaveText('Use this comparison');
  await page.getByLabel('Comparison effort').selectOption('low');
  await page.getByRole('link', { name: 'Estimate these models' }).click();
  await expect(page.locator('#cReq')).toHaveValue('1');
  await page.locator('#cReq').fill('250');
  await expect(page).toHaveURL(/req=250/);
  await page.reload();
  await expect(keep(page)).toHaveText('Use this estimate');
  expect(await inputs(page)).toEqual(saved);
  await keep(page).click();
  await expect(undo(page)).toBeVisible();
  await expect(page.locator('.task-preview')).toHaveCount(0);
  expect((await inputs(page))['tb-compare']).toEqual(saved['tb-compare']);
  await undo(page).click();
  await expect(page.locator('#cReq')).toHaveValue('10000');
  expect(await inputs(page)).toEqual(saved);
  await open(page, '/');
  await resume(page).click();
  await expect(page.locator('#cReq')).toHaveValue('10000');
  await expect(page.locator('.estimate-preview .mono')).toHaveCount(4);
  await expect(keep(page)).toHaveCount(0);
});

test.skip('a personal workload follows a model swap but stays out of a shared estimate', async ({ page }) => {
  await open(page, '/cost');
  await page.locator('#cReq').fill('9876');
  await page.locator('#cIn').fill('1234');
  await page.locator('#cOut').fill('567');
  await expect(page).toHaveURL(/in=1234&out=567&req=9876/);
  await open(page, '/models');
  await astra(page).check();
  await page.locator('.dock-btn-ghost').click();
  await expect(page.locator('#cReq')).toHaveValue('9876');
  await expect(page.locator('#cOut')).toHaveValue('567');
  await page.getByRole('button', { name: 'Reset to example' }).click();
  await expect(page.locator('#cReq')).toHaveValue('1');
  await undo(page).click();
  await expect(page.locator('#cReq')).toHaveValue('9876');
  await open(page, '/cost?m=astra&req=4&in=32&out=8');
  await expect(page.locator('#cReq')).toHaveValue('4');
  await page.getByRole('button', { name: 'Reset to example' }).click();
  await undo(page).click();
  await expect(page.locator('#cReq')).toHaveValue('4');
  await page.getByText('Back to mine', { exact: true }).click();
  await expect(page.locator('#cReq')).toHaveValue('9876');
});

test('Continue counts deliberate edits and keeps app previews separate', async ({ page }) => {
  await open(page, '/');
  await expect(resume(page)).toHaveCount(0);
  await open(page, '/find');
  if (await page.locator('.mobile-sum-bar').isVisible()) {
    await page.locator('.mobile-sum-bar').getByLabel('Monthly budget').selectOption('0');
  } else {
    await page.getByRole('group', { name: 'Monthly budget' }).getByText('Free', { exact: true }).click();
  }
  await page.getByRole('button', { name: `Require Uploads, ${FREE_WITH_UPLOADS} apps at $0` }).click();
  await expect(page.locator('.pick-top p').first()).toContainText(
    `${FREE_WITH_UPLOADS} of the ${FREE_APPS} free plans`,
  );
  const saved = await inputs(page);
  await open(page, '/for/images?budget=20');
  await expect(keep(page)).toBeVisible();
  await open(page, '/models');
  await page.locator('tbody tr td a').first().click();
  await expect(page).toHaveURL(/models\//);
  await open(page, '/');
  await expect(resume(page)).toContainText('app search');
  await resume(page).click();
  await expect(page.locator('article.pick-item')).toHaveCount(FREE_WITH_UPLOADS);
  expect(await inputs(page)).toEqual(saved);
});

test.skip('directory reset restores hidden columns and filters and expires after a new edit', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 850 });
  await open(page, '/models?q=astra');
  await page.getByRole('button', { name: 'Filters', exact: true }).click();
  await page.getByRole('button', { name: 'Columns' }).click();
  await page.getByRole('checkbox', { name: 'Output', exact: true }).uncheck();
  const output = page.locator('th[data-column="output"]');
  await expect(output).toHaveCount(0);
  const query = page.getByRole('searchbox', { name: 'Search models' });
  await page.getByRole('button', { name: 'Reset', exact: true }).click();
  await expect(query).toHaveValue('');
  await expect(output).toHaveCount(1);
  await undo(page).click();
  await expect(query).toHaveValue('astra');
  await expect(output).toHaveCount(0);
  await page.getByRole('button', { name: 'Filters', exact: true }).click();
  await page.getByRole('button', { name: 'Reset', exact: true }).click();
  await expect(undo(page)).toBeVisible();
  await query.fill('gemini');
  await expect(undo(page)).toHaveCount(0);
});

test.skip('a stale tab cannot undo a newer personal selection', async ({ page, context }) => {
  await open(page, '/models');
  await astra(page).check();
  await page.getByRole('button', { name: 'Clear compare list' }).click();
  await expect(undo(page)).toBeVisible();
  const other = await context.newPage();
  await open(other, '/models');
  await other.getByLabel('Compare Gemini 4 Neon', { exact: true }).check();
  await expect(other.locator('.compare-dock')).toBeVisible();
  await undo(page).click();
  await expect(page.locator('.toast')).toContainText('newer change');
  await open(page, '/compare');
  await expect(page.locator('.compare-heading')).toHaveCount(1);
  await expect(page.locator('.compare-heading')).toContainText('Gemini 4 Neon');
});

test('a missing shared model never silently shows a saved comparison', async ({ page }) => {
  await open(page, '/models');
  await astra(page).check();
  await open(page, '/compare?m=removed-model');
  await expect(page.getByText(/A model in this link/)).toBeVisible();
  await expect(page.locator('.compare-heading')).toHaveCount(0);
  await page.getByText('Back to mine', { exact: true }).click();
  await expect(page.locator('.compare-heading')).toContainText('GPT-6.3 Astra');
});

test.skip('blocked storage keeps the current visit usable', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(window, 'localStorage', {
      get() {
        throw new Error('storage disabled');
      },
    });
  });
  await open(page, '/models');
  await astra(page).check();
  await page.getByRole('button', { name: 'Clear compare list' }).click();
  await undo(page).click();
  await expect(astra(page)).toBeChecked();
  await page.locator('.mode-switcher a').first().click();
  await expect(resume(page)).toContainText('model comparison');
});

test.skip('Undo survives an automatic publication refresh without reviving an old result', async ({ page }) => {
  let revision = '';
  await page.route('**/revision.json', (r) => (revision ? r.fulfill({ json: { revision } }) : r.continue()));
  await open(page, '/models');
  await astra(page).check();
  await page.getByRole('button', { name: 'Clear compare list' }).click();
  await expect(undo(page)).toBeVisible();
  revision = 'fedcba9876543210';
  await Promise.all([page.waitForEvent('load'), page.evaluate(() => window.dispatchEvent(new Event('online')))]);
  await expect(page.locator('.change-note')).toContainText('Reload');
  await undo(page).click();
  await expect(astra(page)).toBeChecked();
  await expect(undo(page)).toHaveCount(0);
});

test('shared settings exclude personal currency, campaign tags and local preferences', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'clipboard', {
      value: {
        writeText: async (s: string) => {
          document.body.dataset.copied = s;
        },
      },
    });
  });
  await open(page, '/cost');
  await page.locator('#cCur').evaluate((el) => {
    el.closest('details')!.open = true;
  });
  await page.locator('#cCur').fill('CAD');
  await expect(page).toHaveURL(/cur=CAD/);
  await open(page, '/compare?m=astra63,astra');
  await page.getByRole('link', { name: 'Estimate these models' }).click();
  await expect(page.locator('#cCur')).toHaveValue('USD');
  await open(page, '/cost?m=astra63&req=27&in=101&out=14&theme=dark&utm_campaign=example');
  await page.getByRole('button', { name: 'Share estimate' }).click();
  const copied = await page.locator('body').getAttribute('data-copied');
  expect(Object.fromEntries(new URL(copied!).searchParams)).toEqual({ m: 'astra63', req: '27', in: '101', out: '14' });
  await page.getByText('Back to mine').click();
  await expect(page.locator('#cCur')).toHaveValue('CAD');
});

test.skip('a confirmed computer resumes with its task and Undo restores the previous setup', async ({
  page,
  isMobile,
}) => {
  await open(page, '/local');
  const show = async () => {
    if (isMobile) await page.getByRole('button', { name: 'Change' }).click();
  };
  const apply = async () => {
    if (isMobile) await page.locator('.rail-mobile-apply button').click();
  };
  await show();
  await page.getByRole('button', { name: '32', exact: true }).click();
  await page.getByRole('button', { name: 'Coding', exact: true }).first().click();
  await apply();
  await expect(page).toHaveURL(/mem=32&task=coding/);
  await open(page, '/');
  await resume(page).click();
  await expect(page).toHaveURL(/mem=32&task=coding/);
  await show();
  await page.getByRole('button', { name: '64', exact: true }).first().click();
  await apply();
  await expect(page).toHaveURL(/mem=64/);
  await undo(page).click();
  await expect(page).toHaveURL(/mem=32&task=coding/);
  expect(JSON.parse((await inputs(page))['aitb.local.computer']!).gb).toBe(32);
});

test('malformed records are ignored and legacy comparisons stay available', async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.setItem('tb-task-v1-local', '{');
    localStorage.setItem('tb-task-v1-cost', JSON.stringify({ query: 'in=hello&out=9&req=10', time: 18 }));
    localStorage.setItem('tb-compare', JSON.stringify(['bad', 'astra', 'astra']));
  });
  await open(page, '/');
  await expect(resume(page)).toHaveCount(0);
  await open(page, '/compare');
  await expect(page.locator('.compare-heading')).toHaveCount(1);
  await expect(page.locator('.compare-heading')).toContainText('GPT-6.2 Astra');
});

test('an edited plan comparison resumes with its own budget after trying a shared one', async ({ page }) => {
  await open(page, '/apps');
  await page.getByRole('button', { name: '$15', exact: true }).click();
  await expect(page).toHaveURL(/budget=15/);
  await open(page, '/apps?job=writing&budget=20');
  await page.getByRole('button', { name: 'Free', exact: true }).click();
  await expect(page).toHaveURL(/budget=0/);
  await expect(keep(page)).toBeVisible();
  await open(page, '/');
  await resume(page).click();
  await expect(page).toHaveURL(/apps\?job=writing&budget=15/);
  await expect(page.getByRole('button', { name: '$15', exact: true })).toHaveAttribute('aria-pressed', 'true');
});

test.skip('a delayed revision check preserves focus after loading the calculator', async ({ page }) => {
  await open(page, '/cost');
  await page.locator('#cReq').fill('9876');
  await expect(page).toHaveURL(/req=9876/);
  const initialCheck = page.waitForResponse('**/revision.json');
  await open(page, '/models');
  await (await initialCheck).finished();
  await astra(page).check();
  // Keep the route bundle cached while delaying the background check until after focus.
  await page.evaluate(() => {
    const request = window.fetch;
    const gate = new Promise((resolve) => window.addEventListener('finish-check', resolve, { once: true }));
    window.fetch = async (...args) => {
      if (!String(args[0]).includes('/revision.json')) return request(...args);
      await gate;
      throw new Error('Offline');
    };
  });
  await page.locator('.dock-btn-ghost').click();
  const field = page.locator('#cReq');
  await field.focus();
  await page.evaluate(() => window.dispatchEvent(new Event('finish-check')));
  await expect(page.getByText(/Couldn’t check for updates/)).toBeVisible();
  await expect(field).toBeFocused();
  await expect(field).toHaveValue('9876');
});
