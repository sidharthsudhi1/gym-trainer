import { test, expect, open, tab, settings, makePlan, stored, startSession, logSet, data, planned } from './helpers.js';

test('two open copies of the app do not overwrite each other', async ({ context }) => {
  // e.g. the installed app plus a browser tab on Android, which share storage.
  const a = await context.newPage();
  const b = await context.newPage();
  await open(a);
  await makePlan(a);
  await open(b);
  await startSession(a, 'Upper A');
  await logSet(a, 0, { kg: 60, reps: 8 });
  await a.getByRole('button', { name: 'Finish workout' }).click();
  // The other copy changes something; the workout logged in the first must survive.
  await makePlan(b, { days: 5 });
  const saved = await stored(b);
  expect(saved.logs).toHaveLength(1);
  expect(saved.settings.days).toBe(5);
  await tab(b, 'Progress');
  await expect(b.getByText('1 workout logged.')).toBeVisible();
});

test('text from an imported file is shown as text and never run', async ({ page }) => {
  await open(page);
  await settings(page);
  const evil = '<img src=x onerror="window.__pwned=1">';
  const backup = data({ plan: { sessions: [{ name: evil, exercises: [planned('bench-press')] }], warnings: [evil] } });
  await page.locator('input[type=file]').setInputFiles({ name: 'b.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(backup)) });
  await page.getByRole('button', { name: 'Replace' }).click();
  await tab(page, 'Program');
  await expect(page.locator('.warn li').first()).toHaveText(evil);
  await tab(page, 'Today');
  await expect(page.locator('main h2').first()).toContainText('<img src=x');
  expect(await page.locator('main img').count()).toBe(0);
  expect(await page.evaluate(() => window.__pwned)).toBeUndefined();
});

test.describe('long sessions (Chromium)', () => {
  test.skip(({ browserName }) => browserName !== 'chromium', 'Reads wasm memory size; once is enough');

  test('logging does not grow memory; tab switching stays within budget', async ({ page }) => {
    await page.addInitScript(() => addEventListener('TrunkApplicationStarted', (e) => (window.__wasm = e.detail.wasm)));
    await open(page);
    await makePlan(page);
    await startSession(page, 'Upper A');
    await page.getByLabel('Reps', { exact: true }).first().fill('8');
    const churn = (rounds, kind) =>
      page.evaluate(async ([n, kind]) => {
        const nextTask = () => new Promise((r) => { const c = new MessageChannel(); c.port1.onmessage = r; c.port2.postMessage(0); });
        for (let i = 0; i < n; i++) {
          if (kind === 'tabs') {
            for (const t of [1, 2, 3, 0]) { document.querySelectorAll('nav.tabs button')[t].click(); await nextTask(); }
          } else {
            const kg = document.querySelector('input[aria-label="Weight in kg"]');
            kg.value = String(40 + (i % 60));
            kg.dispatchEvent(new Event('input', { bubbles: true }));
            document.querySelector('button[aria-label="Mark set done"]').click();
            await nextTask();
          }
        }
        return window.__wasm.memory.buffer.byteLength;
      }, [rounds, kind]);

    // Logging sets and the rest timer: no growth at all once warmed up.
    const logStart = await churn(50, 'log');
    const logEnd = await churn(600, 'log');
    // The tabs sit behind the workout, so switch with it minimised.
    await page.getByRole('button', { name: 'Minimise workout' }).click();
    // Each tab rebuild leaves a little behind inside the framework (measured, about
    // 0.2-1 KB per switch); budget 1.5 KB so a real regression still fails.
    const tabStart = await churn(25, 'tabs');
    const tabEnd = await churn(100, 'tabs');
    console.log(JSON.stringify({ logGrowthKB: (logEnd - logStart) / 1024, tabGrowthKB: (tabEnd - tabStart) / 1024 }));
    expect(logEnd - logStart, 'memory growth from 600 entries and ticks').toBe(0);
    expect(tabEnd - tabStart, 'memory growth from 400 tab switches').toBeLessThanOrEqual(400 * 1536);
    await page.locator('.wk-mini').click();
    await expect(page.locator('h2.page')).toHaveText('Upper A');
  });
});
