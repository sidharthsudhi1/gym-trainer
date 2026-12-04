import { test, expect, open, tab, makePlan, startSession, logSet } from './helpers.js';

// The page clock is faked, so minutes of rest run in milliseconds.
test.beforeEach(async ({ page }) => {
  await page.clock.install({ time: new Date('2026-12-01T10:00:00') });
  await open(page);
  await makePlan(page);
  await startSession(page, 'Upper A');
});

const restText = (page) => page.locator('.rest-time');

test('counts down from the exercise rest, with +30 s and End rest', async ({ page }) => {
  await logSet(page, 0, { kg: 60, reps: 8 });
  await expect(restText(page)).toHaveText('Rest 2:00');
  await page.clock.fastForward(30_000);
  await expect(restText(page)).toHaveText('Rest 1:30');
  await page.getByRole('button', { name: '+30 s' }).click();
  await expect(restText(page)).toHaveText('Rest 2:00');
  await page.clock.fastForward(121_000);
  await expect(restText(page)).toHaveText('Rest over. Next set!');
  await expect(page.locator('.rest')).toHaveClass(/over/);
  await page.getByRole('button', { name: 'End rest' }).click();
  await expect(page.locator('.rest')).toHaveCount(0);
});

test('isolation exercises rest 90 s', async ({ page }) => {
  const lateral = page.locator('main section.card', { hasText: 'Dumbbell Lateral Raise' });
  await lateral.getByLabel('Reps', { exact: true }).first().fill('12');
  await lateral.getByRole('button', { name: 'Mark set done' }).first().click();
  await expect(restText(page)).toHaveText('Rest 1:30');
});

test('a new set restarts the countdown', async ({ page }) => {
  await logSet(page, 0, { kg: 60, reps: 8 });
  await page.clock.fastForward(100_000);
  await logSet(page, 1, { kg: 60, reps: 8 });
  await expect(restText(page)).toHaveText('Rest 2:00');
});

test('keeps time across tabs and while the phone sleeps', async ({ page }) => {
  await logSet(page, 0, { kg: 60, reps: 8 });
  await tab(page, 'Progress');
  await expect(restText(page)).toHaveText('Rest 2:00');
  // A sleeping phone pauses timers; the countdown is based on the clock, not ticks.
  await page.clock.pauseAt(new Date('2026-12-01T10:01:30'));
  await page.clock.resume();
  await page.clock.fastForward(1_000);
  await expect(restText(page)).toHaveText(/Rest 0:(2[0-9]|30)/);
});

test('finishing the workout stops the timer', async ({ page }) => {
  await logSet(page, 0, { kg: 60, reps: 8 });
  await page.getByRole('button', { name: 'Finish workout' }).click();
  await expect(page.locator('.rest')).toHaveCount(0);
});

test.describe('vibration', () => {
  test('buzzes once when rest ends where vibration exists', async ({ page }) => {
    await page.evaluate(() => {
      window.__buzz = [];
      navigator.vibrate = (ms) => (window.__buzz.push(ms), true);
    });
    await logSet(page, 0, { kg: 60, reps: 8 });
    await page.clock.fastForward(125_000);
    await expect(restText(page)).toHaveText('Rest over. Next set!');
    await page.clock.fastForward(10_000);
    expect(await page.evaluate(() => window.__buzz)).toEqual([400]);
  });

  test('keeps working where vibration does not exist (iPhone)', async ({ page }) => {
    await page.evaluate(() => {
      delete Navigator.prototype.vibrate;
      delete navigator.vibrate;
    });
    expect(await page.evaluate(() => typeof navigator.vibrate)).toBe('undefined');
    await logSet(page, 0, { kg: 60, reps: 8 });
    await page.clock.fastForward(125_000);
    await expect(restText(page)).toHaveText('Rest over. Next set!');
    // The app must still respond normally afterwards.
    await logSet(page, 1, { kg: 60, reps: 7 });
    await expect(restText(page)).toHaveText('Rest 2:00');
    await page.getByLabel('Weight in kg').nth(2).fill('57.5');
    await expect(page.getByLabel('Weight in kg').nth(2)).toHaveValue('57.5');
    await page.getByRole('button', { name: 'Finish workout' }).click();
    await expect(page.locator('section.card.next h2')).toContainText('Lower A');
  });
});

test('the ring shows the share of the rest that is left', async ({ page }) => {
  await logSet(page, 0, { kg: 60, reps: 8 });
  const fill = page.locator('.rest .ring-fill');
  const share = () => fill.evaluate((el) => parseFloat(el.style.strokeDasharray) / (2 * Math.PI * 45));
  await expect.poll(share).toBeCloseTo(1, 1);
  await page.clock.fastForward(60_000);
  await expect.poll(share).toBeCloseTo(0.5, 1);
});
