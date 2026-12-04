import { defineConfig, devices } from '@playwright/test';

// Chromium on an Android phone and WebKit (Safari's engine) on an iPhone.
// Run `npm run build` first: it builds app/dist and a copy for a /gym-trainer/ subpath.
export default defineConfig({
  testDir: './tests',
  timeout: 60_000,
  expect: { timeout: 10_000 },
  fullyParallel: true,
  workers: 4,
  reporter: [['list']],
  use: { baseURL: 'http://127.0.0.1:4173/', trace: 'retain-on-failure' },
  projects: [
    { name: 'android-chromium', use: { ...devices['Pixel 7'] } },
    { name: 'iphone-webkit', use: { ...devices['iPhone 13'] } },
  ],
  webServer: [
    // stderr: 'ignore' keeps the per-request server logs out of test output.
    { command: 'python3 -m http.server 4173 --bind 127.0.0.1 --directory ../app/dist', url: 'http://127.0.0.1:4173/', stderr: 'ignore' },
    { command: 'python3 -m http.server 4174 --bind 127.0.0.1 --directory .subpath', url: 'http://127.0.0.1:4174/gym-trainer/', stderr: 'ignore' },
    // One throwaway site per engine for the update test, which rewrites the files.
    { command: 'mkdir -p .update-site-chromium && python3 -m http.server 4175 --bind 127.0.0.1 --directory .update-site-chromium', url: 'http://127.0.0.1:4175/', stderr: 'ignore' },
    { command: 'mkdir -p .update-site-webkit && python3 -m http.server 4176 --bind 127.0.0.1 --directory .update-site-webkit', url: 'http://127.0.0.1:4176/', stderr: 'ignore' },
  ],
});
