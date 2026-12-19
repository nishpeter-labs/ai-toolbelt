import { defineConfig, devices } from '@playwright/test';
import base from './playwright.config';

export default defineConfig({
  ...base,
  grep: /keyboard inspection|reconnecting during|stale setup links|coding advice offers|directory and setup retain|estimate through compare|a featured example protects|Astra search, effort/,
  projects: [
    { name: 'webkit-phone', use: { ...devices['iPhone 13'] } },
    { name: 'firefox-desktop', use: { ...devices['Desktop Firefox'] } },
  ],
});
