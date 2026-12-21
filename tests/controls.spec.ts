import { expect, test, type Page } from '@playwright/test';

/**
 * Controls that looked fine and did nothing. Each one is worked the way a visitor would, with a real click or typing,
 * because a click sent by a script runs in a different order and hid the first of these faults.
 */
const open = async (page: Page, path: string) => {
  await page.goto(path);
  await page.waitForSelector('html[data-ready]');
};
const toast = (page: Page) => page.locator('.toast');

for (const [path, name, inside] of [
  ['/cost', 'Discounts, dates and currency', 'Prices as of'],
  ['/local/cost', 'Speed, power and electricity', 'Power while working'],
]) {
  test(`“${name}” opens on the first click and stays the way it was left`, async ({ page }) => {
    await open(page, path);
    const fold = page.locator('summary', { hasText: name }),
      setting = page.getByLabel(inside),
      requests = page.getByRole('spinbutton', { name: 'Requests a month' });
    await fold.click();
    await expect(setting).toBeVisible();
    await requests.fill('700');
    await expect(page).toHaveURL(/req=700/);
    await expect(setting).toBeVisible();
    await fold.click();
    await expect(setting).toBeHidden();
    await requests.fill('800');
    await expect(page).toHaveURL(/req=800/);
    await expect(setting).toBeHidden();
  });
}

test('the exchange rate takes an ordinary rate', async ({ page }) => {
  await open(page, '/cost');
  await page.locator('summary', { hasText: 'Discounts, dates and currency' }).click();
  await page.getByLabel('Currency').fill('CAD');
  await page.getByLabel('Rate / US$1').fill('1.37');
  await expect(page).toHaveURL(/cur=CAD&fx=1\.37/);
});

test('the local cost calculator takes everyday numbers', async ({ page }) => {
  await open(page, '/local/cost?own=new');
  await page.locator('summary', { hasText: 'Speed, power and electricity' }).click();
  for (const [label, typed, key] of [
    ['Purchase price, US$', '2199', 'price'],
    ['Speed, tokens per second', '45', 'tps'],
    ['Electricity', '17.3', 'kwh'],
  ]) {
    await page.getByLabel(label).fill(typed);
    await expect(page).toHaveURL(new RegExp(`${key}=${typed.replace('.', '\\.')}(&|$)`));
  }
});

test('a number that can’t be used is explained, and the box goes back to the one in use', async ({ page }) => {
  await open(page, '/local/cost');
  await page.locator('summary', { hasText: 'Speed, power and electricity' }).click();
  const hours = page.getByLabel('Hours it can run a day');
  await hours.fill('45');
  await hours.press('Tab');
  await expect(toast(page)).toHaveText('Use a number from 1 to 24.');
  await expect(hours).toHaveValue('8');

  await open(page, '/apps');
  const budget = page.getByLabel('Custom monthly budget in USD');
  await budget.fill('12.5');
  await budget.press('Tab');
  await expect(toast(page)).toHaveText('Use a whole number from 1 to 1,000.');
});

test('a visitor’s own computer isn’t called shared after a reload, and later choices are still kept', async ({
  page,
}) => {
  await open(page, '/local');
  await page.getByRole('button', { name: /^Mac/ }).first().click();
  await page.getByRole('button', { name: '32', exact: true }).first().click();
  await expect(page).toHaveURL(/mem=32/);
  await page.reload();
  await page.waitForSelector('html[data-ready]');
  await expect(page.getByText('Shared with you')).toHaveCount(0);
  await page.getByRole('button', { name: '64', exact: true }).first().click();
  await expect(page).toHaveURL(/mem=64/);
  await open(page, '/local');
  await expect(page).toHaveURL(/mem=64/);
  // Someone else's computer still is.
  await open(page, '/local?pc=gpu&mem=24');
  await expect(page.getByText('Shared with you')).toBeVisible();
});

test('a tool that can’t load says so, at once and when something is pressed', async ({ page }) => {
  await page.route('**/*.wasm', (r) => r.abort());
  await page.goto('/cost');
  const message = 'This tool didn’t load. Check your connection, then reload the page.';
  await expect(toast(page)).toHaveText(message);
  await expect(toast(page)).toHaveCount(0);
  await page.getByRole('button', { name: 'Chat assistant' }).click();
  await expect(toast(page)).toHaveText(message);
});

test('search forgives a slip, a missing space and everyday words', async ({ page }) => {
  await open(page, '/');
  await page.keyboard.press('/');
  const box = page.locator('#search-box'),
    found = page.locator('#cmd-listbox');
  for (const [typed, title] of [
    ['gemni', 'Gemini'],
    ['clause', 'Claude'],
    ['chatgtp', 'ChatGPT'],
    ['gpt6.2 sol', 'GPT-6.2 Sol'],
    ['student', 'Best AI for learning & studying'],
    ['what runs on 16gb', 'What AI can I run on my computer?'],
  ]) {
    await box.fill(typed);
    await expect(found.locator('.cmd-item strong').first(), typed).toHaveText(title);
  }
  await box.fill('gemni');
  await expect(found).toContainText('Showing results for “gemini”');
  await box.fill('zzzzz');
  await expect(found).toContainText('No matches for “zzzzz”');
});

test('every model on the map has its own name, and the name picks it', async ({ page, isMobile }) => {
  test.skip(isMobile, 'a phone names only the models on the line');
  await open(page, '/pro');
  await page
    .locator('.vm-dot')
    .first()
    .evaluate((d) => d.offsetParent!.scrollIntoView({ block: 'center', behavior: 'instant' }));
  const faults = await page.evaluate(() => {
    const dots = [...document.querySelectorAll<HTMLElement>('.vm-dot')],
      box = (d: HTMLElement) => d.querySelector('.vm-name')?.getBoundingClientRect(),
      name = (d: HTMLElement) => d.getAttribute('aria-label')!.split(':')[0],
      out: string[] = [];
    for (const [i, d] of dots.entries()) {
      const a = box(d);
      if (!a?.width) {
        out.push(`${name(d)} has no name on the chart`);
        continue;
      }
      for (const o of dots.slice(i + 1)) {
        const b = box(o);
        if (b && a.left < b.right && a.right > b.left && a.top + 2 < b.bottom - 2 && a.bottom - 2 > b.top + 2)
          out.push(`${name(d)} covers ${name(o)}`);
      }
      const at = document.elementFromPoint(a.x + a.width / 2, a.y + a.height / 2);
      if (!d.contains(at)) out.push(`${name(d)}: something covers its name`);
    }
    return out;
  });
  expect(faults).toEqual([]);
});

test('pointing at a link loads its page, so the click needs nothing from the server', async ({ page, isMobile }) => {
  test.skip(isMobile, 'a finger has nothing to point with');
  const how = () =>
    page.evaluate(
      () =>
        (performance.getEntriesByType('navigation')[0] as PerformanceNavigationTiming & { deliveryType: string })
          .deliveryType,
    );
  await open(page, '/models');
  // A link, and a section's tab.
  for (const link of [
    page.locator('main a[href="/models/claude-opus-5-5"]').first(),
    page.getByRole('link', { name: 'Local AI', exact: true }).first(),
  ]) {
    const here = page.url();
    await link.hover();
    await expect(link).toHaveClass(/\bahead\b/);
    await page.waitForTimeout(400); // Nothing on the page says when Chrome has finished loading ahead.
    await link.click();
    await expect(page).not.toHaveURL(here);
    expect(await how()).toBe('navigational-prefetch');
  }
  // A link to part of a page still leads there, in a new tab too.
  await open(page, '/for/coding');
  const part = page.getByRole('link', { name: 'See the tool' });
  await part.hover();
  await expect(part).toHaveClass(/\bahead\b/);
  await expect(part).toHaveAttribute('href', /^\/coding\/tools.*#antigravity$/);
});
