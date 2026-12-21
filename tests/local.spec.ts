import { expect, test, type Page } from '@playwright/test';
import { watchForProblems } from './helpers';

/**
 * Local AI acceptance cases from the November 2026 handoff (§7): context gating, low-memory and
 * large-memory paths, runtime and evidence gaps, and the cost view's units and break-even rules.
 * Each case is set up through URL state, the same way a shared link would open it.
 */

const fitNames = async (page: Page) => {
  // A link with picker state renders fresh over the prerendered default page; wait for that first,
  // or a "See all fits" button from the default page can vanish mid-click.
  await page.waitForLoadState('networkidle');
  const seeAll = page.getByRole('button', { name: /See all fits/ });
  if (await seeAll.count()) await seeAll.click();
  return page.locator('.local-fit-card h3').allInnerTexts();
};

test.describe('Local AI picker', () => {
  test('context is checked before memory: gpt-oss-20b never fits 256K on a 24 GB card', async ({ page }) => {
    const problems = watchForProblems(page);
    await page.goto('/local?pc=gpu&mem=24&task=chat&ctx=262144');
    expect(await fitNames(page)).not.toContain('gpt-oss-20b');
    await page.goto('/local?pc=gpu&mem=24&task=chat');
    expect(await fitNames(page)).toContain('gpt-oss-20b');
    expect(problems).toEqual([]);
  });

  test('an 8 GB computer still gets a starter model', async ({ page }) => {
    await page.goto('/local?pc=mac&mem=8&task=chat');
    expect(await fitNames(page)).toContain('Qwen3.5-4B');
  });

  test('16 GB unified memory shows usable memory and several fits', async ({ page }) => {
    await page.goto('/local?pc=mac&mem=16&task=chat');
    await expect(page.locator('#fitH')).not.toHaveText(/No good fits/);
    await expect(page.locator('.results-bar p')).toContainText('about 12 GB usable');
    expect((await fitNames(page)).length).toBeGreaterThanOrEqual(3);
  });

  test('24 GB graphics card for coding leads with a coding model', async ({ page }) => {
    await page.goto('/local?pc=gpu&mem=24&task=coding');
    await expect(page.locator('.local-fit-card h3').first()).toHaveText('Qwen3.8-27B');
  });

  test('128 GB installed is not 128 GB usable', async ({ page }) => {
    await page.goto('/local?pc=shared&mem=128&task=chat&hw=corsair-ai-workstation-300');
    await expect(page.locator('.results-bar p')).toContainText('about 96 GB usable');
    await page.goto('/local?pc=mac&mem=128&task=chat');
    await expect(page.locator('.results-bar p')).toContainText('about 96 GB usable');
  });

  test('a recipe-only run (192 GB DeepSeek) is described but never badged as a fit', async ({ page }) => {
    await page.goto('/local?pc=shared&mem=192&task=chat');
    expect(await fitNames(page)).not.toContain('DeepSeek V4.1 Flash 1017');
    await page.goto('/local/models/deepseek-v4-1-flash-1017');
    await expect(page.getByText('A specific recipe:')).toBeVisible();
  });

  test('a runtime that cannot run here gives an explained empty state', async ({ page }) => {
    await page.goto('/local?pc=gpu&mem=24&task=chat&rt=mlx');
    await expect(page.locator('#fitH')).toHaveText('No good fits');
    await expect(page.getByRole('heading', { name: 'No supported match' })).toBeVisible();
  });

  test('unknown KV cache size blocks long contexts instead of guessing', async ({ page }) => {
    await page.goto('/local?pc=mac&mem=16&task=chat');
    expect(await fitNames(page)).toContain('Qwen3.5-4B');
    await page.goto('/local?pc=mac&mem=16&task=chat&ctx=131072');
    expect(await fitNames(page)).not.toContain('Qwen3.5-4B');
  });

  test('image input needs a known vision projector', async ({ page }) => {
    await page.goto('/local?pc=mac&mem=32&task=vision');
    const names = await fitNames(page);
    expect(names).toContain('Qwen3.8-27B'); // Ollama package includes the projector
    expect(names).not.toContain('Gemma 4 31B'); // GGUF projector size not published
  });

  test('picker state survives Set it up and Back', async ({ page }) => {
    await page.goto('/local?pc=gpu&mem=24&task=coding');
    await page
      .locator('.local-fit-card')
      .first()
      .getByRole('link', { name: /Set it up/ })
      .click();
    await expect(page).toHaveURL(/\/local\/setup\?model=/);
    await expect(page.getByRole('link', { name: /Back to your results/ })).toBeVisible();
    await page.goBack();
    await expect(page).toHaveURL(/pc=gpu/);
    await expect(page).toHaveURL(/mem=24/);
    await expect(page).toHaveURL(/task=coding/);
  });

  test('split memory pools are not flattened', async ({ page }) => {
    await page.goto('/local/hardware?view=system');
    const row = page.locator('tr', { hasText: 'NVIDIA DGX Station (GB300, 748 GB)' });
    await expect(row).toContainText('252 GB VRAM + 496 GB system RAM');
    await expect(row).toContainText('Split');
  });
});

test.describe('Local vs cloud cost', () => {
  test('units: 25.92M output tokens at $0.70/M, and 150 W for 120 h at 11.2¢', async ({ page }) => {
    await page.goto(
      '/local/cost?in=0&out=25920&req=1000&cloud=custom&cin=0&cout=0.7&own=new&hw=corsair-ai-workstation-300&price=4760&w=150&idle=0&hrs=24&tps=60&kwh=11.2',
    );
    const maths = page.locator('.local-maths');
    await expect(maths).toContainText('$18.14');
    await expect(maths).toContainText('$2.02');
    await expect(page.locator('.local-cost-breakeven')).toContainText('296 months');
  });

  test('no break-even when local costs more', async ({ page }) => {
    await page.goto(
      '/local/cost?in=3000&out=800&req=100&cloud=or-gpt-oss-120b&own=new&hw=framework-desktop-128&w=150&idle=10&on=1&kwh=18',
    );
    await expect(page.locator('.local-cost-breakeven')).toHaveText('No break-even at these inputs.');
  });

  test('a missing cloud price asks for one', async ({ page }) => {
    await page.goto('/local/cost?cloud=custom');
    await expect(page.getByText('Add a cloud price to compare.')).toBeVisible();
  });

  test('capacity limits are flagged', async ({ page }) => {
    await page.goto('/local/cost?in=1000&out=10000&req=100000&cloud=or-qwen3-8-27b&own=have&tps=10&hrs=8');
    await expect(page.locator('.local-cost-warn')).toContainText('Capacity-limited');
  });
});

test.describe('Local AI helpers', () => {
  test('speed: a known device gives a plain speed label; no device asks for one', async ({ page }) => {
    await page.goto('/local?pc=gpu&mem=32&task=coding&hw=rtx-5090');
    await expect(page.locator('.local-fit-card').first().locator('.local-speed')).toHaveText('Fast');
    await page.goto('/local?pc=mac&mem=16&task=chat&chip=m1');
    await expect(page.locator('.local-fit-card').first().locator('.local-speed')).toHaveCount(1);
    await page.goto('/local?pc=mac&mem=16&task=chat');
    await expect(page.locator('.local-fit-card').first()).toContainText('Add your chip or device');
  });

  test('more memory: names what the next size unlocks and links to hardware for it', async ({ page }) => {
    await page.goto('/local?pc=mac&mem=16&task=coding');
    const unlock = page.locator('.local-unlock');
    await expect(unlock).toContainText(/With \d+ GB/);
    await unlock.getByRole('link', { name: /Hardware that runs/ }).click();
    await expect(page).toHaveURL(/\/local\/hardware\?.*model=/);
  });

  test('model page lists hardware that runs it, cheapest first', async ({ page }) => {
    await page.goto('/local/models/qwen3-8-27b');
    const prices = await page.locator('.local-hw-picks ul').first().locator('.offer-cell b').allInnerTexts();
    expect(prices.length).toBeGreaterThan(0);
    const n = prices.map((p) => Number(p.replace(/[$,]/g, '')));
    expect([...n].sort((a, b) => a - b)).toEqual(n);
  });

  test('hardware filters: must-run model and budget', async ({ page }) => {
    await page.goto('/local/hardware?view=gpu&model=gpt-oss-120b');
    await expect(page.locator('.local-count')).toContainText('run gpt-oss-120b');
    await expect(page.locator('tbody tr', { hasText: 'RTX 5090' })).toHaveCount(0);
    await page.goto('/local/hardware?kind=laptop');
    await expect(page.locator('.families [aria-pressed=true]')).toContainText('Laptops');
    await expect(page.locator('.local-count')).toContainText(/^\d+ laptops/);
    await expect(page.locator('tbody tr', { hasText: 'Mac Studio' })).toHaveCount(0);
    await page.goto('/local/hardware?max=4000');
    const prices = await page.locator('tbody .offer-cell b').allInnerTexts();
    for (const p of prices) expect(Number(p.replace(/[$,]/g, ''))).toBeLessThanOrEqual(4000);
  });

  test('FAQ is on the page and in structured data', async ({ page, request }) => {
    await page.goto('/local');
    await expect(page.getByRole('heading', { name: 'Common questions' })).toBeVisible();
    const html = await (await request.get('/local')).text();
    expect(html).toContain('"@type":"FAQPage"');
  });

  test('setup page hydrates cleanly and offers troubleshooting', async ({ page }) => {
    const problems = watchForProblems(page);
    await page.goto('/local/setup');
    await expect(page.getByRole('heading', { name: 'Something’s not right?' })).toBeVisible();
    await page.waitForLoadState('networkidle');
    expect(problems).toEqual([]);
  });

  test('cost view opens pre-filled from a picker result', async ({ page }) => {
    await page.goto('/local?pc=gpu&mem=32&task=coding&hw=rtx-5090');
    await page.locator('.local-fit-card').first().getByRole('link', { name: 'Cost vs cloud' }).click();
    await expect(page).toHaveURL(/\/local\/cost\?.*cloud=or-qwen3-8-27b/);
    await expect(page).toHaveURL(/tps=\d+/);
    await expect(page).toHaveURL(/w=575/);
  });
});

test('a Coding CLIs card opens its local recipe in view', async ({ page }) => {
  await page.goto('/coding/tools');
  await page.getByRole('link', { name: 'Run it with a local model' }).first().click();
  await expect(page).toHaveURL(/\/local\/setup(\?os=\w+)?#claude-code-ollama$/); // Windows and Linux visitors get ?os=
  await expect(page.locator('#claude-code-ollama')).toBeInViewport();
});

test.describe('Local AI quality of life', () => {
  test.skip('remembers the computer you set, and offers it back on a bare visit', async ({ page, isMobile }) => {
    await page.goto('/local?pc=mac&mem=16&task=chat');
    await page.waitForLoadState('networkidle');
    await expect(page.locator('.local-remember')).toHaveCount(0); // a link never offers a saved setup
    if (isMobile) await page.getByRole('button', { name: 'Change' }).click(); // the setup panel is folded away on phones
    await page.getByRole('button', { name: '64', exact: true }).first().click();
    await expect(page).toHaveURL(/mem=64/);
    expect(await page.evaluate(() => localStorage.getItem('aitb.local.computer'))).toBeNull();
    if (isMobile) await page.locator('.rail-mobile-apply button').click();
    await page.getByRole('button', { name: 'Use this setup' }).click();
    await expect(page.locator('.task-preview')).toHaveCount(0);
    await page.goto('/local');
    const bar = page.locator('.local-remember');
    await expect(bar).toContainText('64 GB Mac');
    await bar.getByRole('button', { name: 'Use it' }).click();
    await expect(page).toHaveURL(/mem=64/);
    await expect(bar).toHaveCount(0);
    await page.goto('/local');
    await page.getByRole('button', { name: 'Forget my last setup' }).click();
    await page.goto('/local');
    await expect(page.locator('.local-remember')).toHaveCount(0);
  });

  test('a model page suggests a smaller and a bigger model for the same job', async ({ page }) => {
    await page.goto('/local/models/gemma-4-31b');
    const alts = page.locator('.local-alt');
    await expect(alts).toHaveCount(2);
    await alts.first().click();
    await expect(page).toHaveURL(/\/local\/models\/(?!gemma-4-31b)/);
  });

  test('compare up to three machines, kept in the link', async ({ page }) => {
    const problems = watchForProblems(page);
    await page.goto('/local/hardware?view=gpu');
    const boxes = page.locator('.local-cmp-toggle input');
    await boxes.nth(0).check();
    await boxes.nth(1).check();
    await expect(page.locator('#h-cmp')).toHaveText('Comparing 2');
    await expect(page).toHaveURL(/cmp=[^&]+%2C/);
    await boxes.nth(2).check();
    await expect(boxes.nth(3)).toBeDisabled();
    await page.reload();
    await expect(page.locator('.local-cmp-table thead th')).toHaveCount(4);
    await page.locator('.local-cmp-head').getByRole('button', { name: 'Clear' }).click();
    await expect(page.locator('#cmp-panel')).toHaveCount(0);
    expect(problems).toEqual([]);
  });
});

test.describe('Local AI agents and automation', () => {
  test('agents are checked at 64K and leave out 4B-class models', async ({ page }) => {
    await page.goto('/local?pc=gpu&mem=24&task=agents');
    await expect(page.locator('.results-bar p')).toContainText('64K context, the minimum agent apps need');
    await expect(page.locator('.local-task-hint')).toContainText('tool calling');
    const names = await fitNames(page);
    expect(names).toContain('Qwen3.8-27B');
    expect(names).not.toContain('Qwen3.5-4B');
    expect(names).not.toContain('Nemotron 3.5 Super VL');
  });

  test('automation offers small models on an 8 GB computer', async ({ page }) => {
    await page.goto('/local?pc=mac&mem=8&task=automation');
    expect(await fitNames(page)).toContain('Qwen3.5-4B');
  });

  test('model pages show tool-calling evidence and agent scores', async ({ page }) => {
    await page.goto('/local/models/qwen3-8-27b');
    const specs = page.locator('.specs-grid');
    await expect(specs).toContainText('Agents, Automation');
    await expect(specs).toContainText('Tool calling is built into the chat template');
    await expect(specs).toContainText('48.2% on AutomationBench-AA');
    await expect(specs).toContainText('Terminal-Bench 4.0');
  });

  test('Dec 2026 refresh: Qwen4 leads on 64 GB Mac, Terminal-Bench 4.1 is tagged, oversized models avoid bogus step-up', async ({
    page,
  }) => {
    await page.goto('/local?pc=mac&mem=64&task=coding');
    await expect(page.locator('.local-fit-card h3').first()).toHaveText('Qwen4-35B-A3B');

    await page.goto('/local/models/amazon-ergo');
    await expect(page.locator('.specs-grid')).toContainText('69% on AutomationBench-AA');
    await expect(page.locator('.specs-grid')).toContainText('49% on Terminal-Bench 4.1');
    await expect(page.locator('.local-alt-label', { hasText: 'If you have more' })).toHaveCount(0);

    await page.goto('/local/models/mimo-v2-6-pro');
    await expect(page.locator('.local-alt-label', { hasText: 'If you have more' })).toHaveCount(0);
  });

  test('setup has OpenClaw and Hermes Agent recipes', async ({ page }) => {
    await page.goto('/local/setup#openclaw-ollama');
    await expect(page.locator('#openclaw-ollama')).toContainText('ollama launch openclaw');
    await expect(page.locator('#hermes-agent-ollama')).toContainText('hermes model');
  });
});

test('the cost view says when it compares with a similar model, not the same one', async ({ page }) => {
  await page.goto('/local/cost?own=have&cloud=or-qwen3-8-27b&model=gpt-oss-20b');
  await expect(page.locator('.local-via')).toContainText('gpt-oss-20b has no OpenRouter price');
  await page.goto('/local/cost?own=have&cloud=or-qwen3-8-27b&model=qwen3-8-27b');
  await expect(page.locator('.local-via')).toContainText('price for the same open model');
});

test.describe('Local AI uses the remembered computer', () => {
  test.beforeEach(async ({ page }) => {
    await page.addInitScript(() =>
      localStorage.setItem(
        'aitb.local.computer',
        JSON.stringify({ device: 'gpu', gb: 24, presetId: 'rtx-4090', chipId: null, reserveGB: null }),
      ),
    );
  });

  test('model pages say how the model runs on it', async ({ page }) => {
    const problems = watchForProblems(page);
    await page.goto('/local/models/qwen3-8-27b');
    const mine = page.locator('.local-mine');
    await expect(mine).toContainText('On your GeForce RTX 4090 (24 GB)');
    await expect(mine.getByRole('link', { name: 'Set it up' })).toBeVisible();
    await page.goto('/local/models/gpt-oss-120b');
    await expect(page.locator('.local-mine')).toContainText('you have about 23 GB usable');
    expect(problems).toEqual([]);
  });

  test('the model list can show only what fits it', async ({ page }) => {
    await page.goto('/local/models');
    await page.getByRole('button', { name: 'Filters', exact: true }).click();
    await page.getByRole('button', { name: 'Fits my computer' }).click();
    await expect(page.locator('.directory-note').first()).toContainText('that fit your GeForce RTX 4090 (24 GB)');
    await expect(page).toHaveURL(/mine=1/);
    await expect(page.locator('tbody tr', { hasText: 'gpt-oss-120b' })).toHaveCount(0);
  });
});

test('without a remembered computer, nothing personal is shown', async ({ page }) => {
  await page.goto('/local/models/qwen3-8-27b');
  await expect(page.locator('.local-mine')).toHaveCount(0);
  await page.goto('/local/models');
  await page.getByRole('button', { name: 'Filters', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Apache or MIT licence' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Fits my computer' })).toHaveCount(0);
});

test.describe('v2.5.0 Local AI QoL', () => {
  test('/local/setup displays December checked date, tool versions & category filter', async ({ page }) => {
    const problems = watchForProblems(page);
    await page.goto('/local/setup');
    const bodyText = await page.locator('main').innerText();
    expect(bodyText).not.toContain('November research');
    await expect(page.locator('#tool-hermes-agent')).toContainText('v1.0.0');
    await page.getByText('Apps, engines and agents').click();
    await page.getByRole('button', { name: 'Agents & CLIs' }).click();
    await expect(page.locator('#tool-hermes-agent')).toBeVisible();
    await expect(page.locator('#tool-ollama')).toBeHidden();
    await page.getByLabel('Filter local AI tools').fill('v1.0.0');
    await expect(page.locator('#tool-hermes-agent')).toBeVisible();
    expect(problems).toEqual([]);
  });

  test('/local fit cards offer 1-click ollama run copy and /local/hardware highlights best specs', async ({ page }) => {
    const problems = watchForProblems(page);
    await page.goto('/local?pc=gpu&mem=24&task=coding');
    await expect(
      page
        .locator('.local-fit-card')
        .first()
        .getByRole('button', { name: /Copy ollama run/ }),
    ).toBeVisible();

    await page.goto('/local/hardware?view=gpu&cmp=rtx-5090,rtx-4090');
    await expect(page.locator('#cmp-panel')).toBeVisible();
    await expect(page.locator('#cmp-panel .compare-best').first()).toBeVisible();
    await expect(page.locator('#cmp-panel').getByRole('button', { name: 'Share' })).toBeVisible();
    expect(problems).toEqual([]);
  });
});
