import { expect, test } from '@playwright/test';
import { FREE_APPS } from './helpers';
// How research quotas, budgets and evidence decide the lowest match is tested in Rust: crates/rules/src/apps.rs.

test('legacy links keep a zero budget and a strict minimum stays unverified', async ({ page, isMobile }) => {
  await page.goto('/?job=coding&budget=0');
  await expect(page.locator('.pick-results h2')).toContainText('coding');
  await expect(page.locator('.pick-cost strong').first()).toHaveText('$0');
  await expect(page.locator('.pick-top p').first()).toContainText(`the ${FREE_APPS} free plans that fit`);
  if (isMobile) await page.locator('.mobile-sum-bar button').click();
  await page.getByLabel('Deep research', { exact: true }).check();
  await page.getByPlaceholder('Optional minimum').fill('6');
  if (isMobile) await page.locator('.rail-mobile-apply button').click();
  await expect(page.locator('.pick-results h2')).toContainText('No confirmed match');
  await page.getByRole('button', { name: 'Remove minimum' }).click();
  await expect(page.locator('.pick-cost strong').first()).toHaveText('$0');
  await page.locator('article.pick-item').first().getByText('See what’s included').click();
  await expect(page.getByText(/Lowest fit/)).toContainText('Free');
  await page.getByText('Edit needs', { exact: true }).first().click();
  await expect(page).toHaveURL(/budget=0.*need=deepResearch/);
});

test('usage changes the recommended tier and survives matrix, detail and Back', async ({ page }) => {
  await page.goto('/find?job=images&budget=20&usage=regular');
  const result = page.locator('article.pick-item').filter({ hasText: 'ChatGPT' });
  await expect(result.locator('.pick-row')).toContainText('Go');
  await page.getByRole('link', { name: 'Compare plans side by side' }).click();
  await expect(page).toHaveURL(/apps\?job=images&budget=20&usage=regular/);
  await page.locator('table a[href^="/apps/chatgpt"]').first().click();
  await expect(page.getByText(/Lowest fit/)).toContainText('Go');
  await page.goBack();
  await page.goBack();
  await expect(result).toBeVisible();
});

test('open a filtered map, return to the directory and compare Astra versions', async ({ page }) => {
  await page.goto('/models?q=astra&labs=OpenAI&effort=low');
  await page.getByRole('link', { name: 'Open map', exact: true }).click();
  await expect(page).toHaveURL(/pro\?.*labs=OpenAI/);
  await page.locator('.map-note a').filter({ hasText: 'directory' }).click();
  await expect(page).toHaveURL(/models\?.*q=astra/);
  await page.getByLabel('Compare GPT-6.3 Astra', { exact: true }).check();
  await page.getByLabel('Compare GPT-6.2 Astra', { exact: true }).check();
  await page.locator('.dock-btn-primary').click();
  await expect(page.locator('.compare-table th .compare-heading')).toHaveCount(2);
  await expect(page.locator('.compare-table')).toContainText('$1.20');
  await expect(page.getByLabel('Comparison effort')).toHaveValue('low');
  await expect(page.locator('.h2h-grid')).toContainText('38.6');
  await expect(page.getByText(/hasn’t rescored GPT-6\.2 Astra/)).toBeVisible();
  await page.getByRole('link', { name: 'Estimate these models' }).click();
  await expect(page).toHaveURL(/cost\?m=astra63(?:%2C|,)astra/);
  await expect(page).toHaveURL(/in=100000&out=10000/);
  await expect(page.locator('.cost-row-card').filter({ hasText: 'GPT-6.3 Astra' }).first()).toContainText(
    /\$1\.20\s*per request/,
  );
  await expect(page.locator('#cReq')).toHaveValue('1');
  await expect(page.locator('.compare-dock')).toHaveCount(0);
  await expect(page.locator('.estimate-preview')).toBeInViewport();
  await expect(page.locator('.estimate-preview .mono')).toHaveText(['$1.20 a request', '$1.20 a request']);
  await page.reload();
  await expect(page).toHaveURL(/effort=low/);
  await page.goto('/compare?m=opus,opus,fable,astra,astra63');
  await expect(page.locator('.compare-heading')).toHaveCount(4);
  await expect(page.locator('.compare-heading').first()).toContainText('Claude Opus');
  await expect(page.getByLabel('Add a model to compare')).toHaveCount(0); // four is the limit
});

test('the target PC takes precedence over this browser in details and setup', async ({ page, isMobile }) => {
  await page.goto('/local');
  await page.getByRole('button', { name: 'PC with a graphics card' }).click();
  await page.getByRole('button', { name: '24', exact: true }).click();
  if (isMobile) await page.getByRole('button', { name: 'Change' }).click();
  await page.locator('.local-rail').getByRole('button', { name: 'Coding', exact: true }).click();
  if (isMobile) await page.locator('.rail-mobile-apply button').click();
  await expect(page).toHaveURL(/pc=gpu&mem=24&task=coding&os=windows/);
  await page.evaluate(() => localStorage.setItem('aitb.local.computer', JSON.stringify({ device: 'mac', gb: 8 })));
  await page.locator('.local-fit-card h3 a').first().click();
  await expect(page.locator('.local-mine')).toContainText('24 GB');
  await expect(page.locator('.local-mine')).toContainText('Coding');
  const build = new URL(page.url()).searchParams.get('build');
  expect(build).toBeTruthy();
  await page.locator('.local-mine').getByText('Set it up').click();
  const windows = page.getByRole('button', { name: 'Windows', exact: true }).first();
  await expect(windows).toHaveAttribute('aria-pressed', 'true');
  expect(new URL(page.url()).searchParams.get('build')).toBe(build);
  await page.reload();
  await expect(windows).toHaveAttribute('aria-pressed', 'true');
  await page.locator('.local-back').click();
  await expect(page).toHaveURL(/pc=gpu&mem=24&task=coding&os=windows/);
  expect(await page.evaluate(() => JSON.parse(localStorage.getItem('aitb.local.computer')!).gb)).toBe(8);
});

test('changing only the task preserves an example through sharing', async ({ page, isMobile }) => {
  await page.goto('/local');
  if (isMobile) await page.getByRole('button', { name: 'Change' }).click();
  await page.locator('.local-rail').getByRole('button', { name: 'Coding', exact: true }).click();
  await expect(page).toHaveURL(/example=1/);
  await page.reload();
  await expect(page.locator('.results-bar p')).toContainText('example');
  expect(await page.evaluate(() => localStorage.getItem('aitb.local.computer'))).toBeNull();
});

test.skip('a runtime change requires confirmation and keeps advanced controls', async ({ page, isMobile }) => {
  await page.goto('/local?pc=mac&mem=32&task=coding&rt=mlx&ctx=32768&res=4');
  if (isMobile) await page.getByRole('button', { name: 'Change' }).click();
  const gpu = page
    .locator(isMobile ? '.local-rail' : '.local-open')
    .getByRole('button', { name: 'PC with a graphics card' });
  page.once('dialog', (dialog) => dialog.dismiss());
  await gpu.click();
  await expect(page).toHaveURL(/pc=mac.*rt=mlx/);
  page.once('dialog', (dialog) => dialog.accept());
  await gpu.click();
  await expect(page).toHaveURL(/pc=gpu&mem=32&task=coding&os=windows&ctx=32768&res=4/);
});

test('menu, keyboard and Back keep all three tasks reachable', async ({ page, isMobile }) => {
  await page.goto('/');
  if (isMobile) {
    const tabs = page.getByRole('navigation', { name: 'Main sections' });
    for (const url of ['/find', '/models', '/local']) await expect(tabs.locator(`a[href="${url}"]`)).toBeInViewport();
    const menu = page.getByRole('button', { name: 'More', exact: true });
    await menu.click();
    const sheet = page.getByRole('dialog', { name: 'More pages' });
    for (const url of ['/cost', '/changelog', '/methods', '/sources'])
      await expect(sheet.locator(`a[href="${url}"]`)).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(sheet).toHaveCount(0);
    await expect(menu).toBeFocused();
  }
  const task = page.getByRole('link', { name: 'Find an app' }).first();
  await task.focus();
  await page.keyboard.press('Enter');
  await expect(page.locator('.pick-results')).toBeVisible();
  await page.goBack();
  await expect(task).toBeVisible();
  await page.goForward();
  await expect(page.locator('.pick-results')).toBeVisible();
});

test.skip('keyboard navigation recovers after an interrupted prefetch', async ({ page }) => {
  let attempts = 0;
  await page.route('**/PickerPage-*.js', (route) => (++attempts === 1 ? route.abort('failed') : route.continue()));
  await page.goto('/');
  await page.locator('html[data-ready]').waitFor({ state: 'attached' });
  const failed = page.waitForEvent('requestfailed', (request) => request.url().includes('PickerPage-'));
  await page.getByRole('link', { name: 'Find an app' }).focus();
  await failed;
  await page.keyboard.press('Enter');
  await expect(page.locator('.pick-results')).toBeVisible();
  expect(attempts).toBeGreaterThan(1);
});

test('data saver leaves tools unloaded until activation', async ({ page }) => {
  await page.addInitScript(() => Object.defineProperty(navigator, 'connection', { value: { saveData: true } }));
  const fetched: string[] = [];
  page.on('request', (req) => fetched.push(req.url()));
  await page.goto('/');
  await page.locator('html[data-ready]').waitFor({ state: 'attached' });
  const task = page.getByRole('link', { name: 'Compare AI models' });
  await task.focus();
  await page.waitForLoadState('networkidle');
  expect(fetched.join(' ')).not.toContain('ModelsPage-');
  await page.keyboard.press('Enter');
  await expect(page.locator('.directory-table')).toBeVisible();
});

test('home tasks and advice fit small screens and tablets', async ({ page, isMobile }) => {
  await page.goto('/');
  await page.waitForSelector('html[data-ready]');
  await page.evaluate(() => document.fonts.ready.then(() => true));
  for (const width of isMobile ? [320, 390] : [768, 1024, 1366]) {
    await page.setViewportSize({ width, height: 844 });
    const layout = await page.evaluate(() => {
      const heading = document.querySelector('.launch h1')!;
      const tasks = [...document.querySelectorAll('.launch-task')];
      const bounds = (selector: string) => document.querySelector(selector)!.getBoundingClientRect();
      return {
        lines: Math.round(bounds('.launch h1').height / parseFloat(getComputedStyle(heading).lineHeight)),
        clipped: tasks.some((el) => el.scrollWidth > el.clientWidth + 1),
        cards: Math.abs(bounds('.feature').bottom - bounds('.launch-tasks').bottom),
        answer: bounds('.answer').top,
      };
    });
    expect(layout.lines).toBe(2);
    expect(layout.clipped).toBe(false);
    expect(layout.answer).toBeLessThan(844);
    if (width > 1000) expect(layout.cards).toBeLessThan(1);
  }
});

test('the memory indicator shows the upper estimate against usable memory', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/local');
  const meter = page.getByRole('meter', { name: 'Upper memory estimate' }).first();
  await expect(meter).toBeVisible();
  const { amount, capacity, fill } = await meter.evaluate((el) => ({
    amount: Number(el.getAttribute('aria-valuenow')),
    capacity: Number(el.getAttribute('aria-valuemax')),
    fill: el.firstElementChild!.getBoundingClientRect().width / el.getBoundingClientRect().width,
  }));
  expect(amount).toBeGreaterThan(0);
  expect(amount).toBeLessThanOrEqual(capacity);
  expect(fill).toBeCloseTo(amount / capacity, 2);
  await expect(meter).toHaveAttribute('aria-valuetext', /GB usable/);
});
