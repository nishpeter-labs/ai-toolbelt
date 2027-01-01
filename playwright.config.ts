import { defineConfig, devices } from '@playwright/test';

/**
 * Tests run against the real production build (dist/) served by `npm run preview` (crates/tasks), which
 * mirrors Vercel's routing and headers, so CSP, clean URLs and 404s are tested too.
 * Build with `TEST_PRICE_CHANGE=2099-01-01 npm run build` first, so a price change is always still to come;
 * `npm run check` does that, the budgets and the tests in one go.
 */
const PORT = 4174;

export default defineConfig({
  testDir: 'tests',
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 1 : 0,
  // GitHub's runners have two cores and are several times slower than a laptop. Use both, and give
  // the longest journeys time to finish.
  workers: process.env.CI ? 2 : undefined,
  timeout: process.env.CI ? 60_000 : 30_000,
  reporter: process.env.CI ? [['github'], ['list']] : 'list',
  use: {
    baseURL: `http://127.0.0.1:${PORT}`,
    trace: 'retain-on-failure',
  },
  projects: [
    { name: 'phone', use: { ...devices['Pixel 7'] } },
    { name: 'desktop', use: { viewport: { width: 1280, height: 860 } } },
  ],
  webServer: {
    // GitHub's browser jobs download a site another job built, so they don't need Rust (.github/actions/browsers).
    command: process.env.PREBUILT ? 'target/debug/tasks serve' : 'cargo run --quiet -p tasks -- serve',
    timeout: 180_000,
    url: `http://127.0.0.1:${PORT}/`,
    reuseExistingServer: !process.env.CI,
    env: { PORT: String(PORT) },
  },
});
