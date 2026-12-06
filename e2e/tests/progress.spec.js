import { test, expect, open, tab, seed, data, workout, DAY } from './helpers.js';

const now = (page) => page.evaluate(() => Date.now());
const row = (page, muscle) => page.locator('ul.bars li', { hasText: muscle });
const liftButton = (page, name) => page.locator('button.lift', { hasText: name });
async function lifts(page) {
  await tab(page, 'Progress');
  await page.getByRole('button', { name: 'Lifts', exact: true }).click();
}
async function openLift(page, name) {
  await lifts(page);
  await liftButton(page, name).click();
  await expect(page.locator('.lift-page h2')).toHaveText(name);
}

test('counts the last 7 days only, helpers at half', async ({ page }) => {
  await open(page);
  const t = await now(page);
  await seed(page, data({
    logs: [
      workout(t - 8 * DAY, [['bench-press', [[60, 8, 2], [60, 8, 2], [60, 8, 2]]]]),
      workout(t - DAY, [['bench-press', [[60, 8, 2], [60, 8, 2]]]]),
    ],
  }));
  await tab(page, 'Progress');
  await expect(row(page, 'Chest').locator('.num')).toHaveText('2 / 10');
  await expect(row(page, 'Triceps').locator('.num')).toHaveText('1 / 10');
  await expect(row(page, 'Shoulders').locator('.num')).toHaveText('1 / 10');
  await expect(row(page, 'Back').locator('.num')).toHaveText('0 / 10');
  await expect(page.getByText('2 workouts logged.')).toBeVisible();
});

test('bars fill to the target, cap at 100% and turn green when met', async ({ page }) => {
  await open(page);
  const t = await now(page);
  const sets = (n) => Array.from({ length: n }, () => [50, 10, 1]);
  await seed(page, data({
    logs: [workout(t - DAY, [['bench-press', sets(25)], ['lat-pulldown', sets(4)]])],
  }));
  await tab(page, 'Progress');
  const chest = row(page, 'Chest').locator('.fill');
  await expect(chest).toHaveClass(/met/);
  await expect(chest).toHaveAttribute('style', /width: 100%/);
  const back = row(page, 'Back').locator('.fill');
  await expect(back).not.toHaveClass(/met/);
  await expect(back).toHaveAttribute('style', /width: 40%/);
  await expect(page.getByText('1 workout logged.')).toBeVisible();
});

test('history shows newest first with best set and estimated max', async ({ page }) => {
  await open(page);
  const t = await now(page);
  await seed(page, data({
    logs: [
      workout(t - 3 * DAY, [['bench-press', [[60, 10, 2], [60, 9, 1]]]]),
      workout(t - DAY, [['bench-press', [[80, 5, 0], [75, 6, 0]]]]),
    ],
  }));
  await lifts(page);
  // 80 kg x 5 at RIR 0: 80 * (1 + 5/30) = 93.3
  await expect(liftButton(page, 'Bench Press')).toContainText('est. max 93 kg · 2 workouts');
  await liftButton(page, 'Bench Press').click();
  const rows = page.locator('ul.hist li');
  await expect(rows).toHaveCount(2);
  await expect(rows.nth(0)).toContainText('80 kg × 5 @ RIR 0');
  // 60 kg x 10 at RIR 2: 60 * (1 + 12/30) = 84
  await expect(rows.nth(1)).toContainText('60 kg × 10 @ RIR 2');
  await expect(rows.nth(1)).toContainText('est. max 84 kg');
});

test('bodyweight history shows reps without a max', async ({ page }) => {
  await open(page);
  const t = await now(page);
  await seed(page, data({ logs: [workout(t - DAY, [['push-up', [[0, 12, null], [0, 15, null]]]])] }));
  await openLift(page, 'Push-Up');
  await expect(page.locator('ul.hist li').first()).toContainText('15 reps');
  await expect(page.locator('main')).not.toContainText('est. max');
  // No weight, so no best weights.
  await expect(page.locator('ul.records')).toHaveCount(0);
});

test('exercises unknown to this version do not break the page', async ({ page }) => {
  await open(page);
  const t = await now(page);
  await seed(page, data({ logs: [workout(t - DAY, [['retired-exercise', [[40, 10, 2]]]])] }));
  await tab(page, 'Progress');
  await expect(row(page, 'Chest').locator('.num')).toHaveText('0 / 10');
  await lifts(page);
  await expect(page.locator('button.lift')).toContainText('Unknown exercise');
});

for (const [zone, day] of [['Australia/Melbourne', '2 Dec 2026'], ['America/Los_Angeles', '1 Dec 2026']]) {
  test.describe(`dates in ${zone}`, () => {
    test.use({ timezoneId: zone });
    test(`shows ${day}`, async ({ page }) => {
      await open(page);
      // 1 Dec 2026 14:30 UTC is 2 Dec in Melbourne and 1 Dec in Los Angeles.
      await seed(page, data({ logs: [workout(Date.UTC(2026, 11, 1, 14, 30), [['bench-press', [[60, 8, 2]]]])] }));
      await openLift(page, 'Bench Press');
      await expect(page.locator('ul.hist li').first()).toContainText(day);
    });
  });
}

test.describe('headline numbers and charts', () => {
  test.use({ timezoneId: 'UTC' });

  test('stats, weeks in a row, the weekly chart and the lift trend', async ({ page }) => {
    // Thursday 3 Dec 2026. Workouts this week, the two weeks before, then a gap.
    await page.clock.install({ time: Date.UTC(2026, 11, 3, 12) });
    await open(page);
    const day = (d, m = 11) => Date.UTC(2026, m, d, 9);
    const bench = (kg) => [['bench-press', [[kg, 8, 2]]]];
    await seed(page, data({
      logs: [
        workout(day(3, 10), bench(60)),
        workout(day(17, 10), bench(62.5)),
        workout(day(24, 10), bench(65)),
        workout(day(1), bench(67.5)),
        workout(day(2), bench(70)),
      ],
    }));
    await tab(page, 'Progress');
    const stat = (label) => page.locator('.stat', { hasText: label }).locator('.v');
    await expect(stat('This week')).toHaveText('2');
    await expect(stat('Week streak')).toHaveText('3');
    await expect(stat('Workouts')).toHaveText('5');
    await expect(stat('Kg, last 7 days')).toHaveText('1,100');
    await expect(page.locator('.weeks')).toHaveAttribute(
      'aria-label',
      'Workouts per week over the last 12 weeks, oldest first: 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 1, 2.',
    );
    await openLift(page, 'Bench Press');
    await expect(page.locator('svg.trend')).toHaveAttribute('aria-label', 'Estimated max went from 80 to 93 kg over 5 workouts.');
  });

  test('no stats or chart before the first workout', async ({ page }) => {
    await open(page);
    await tab(page, 'Progress');
    await expect(page.getByText('Finish a workout to see history here.')).toBeVisible();
    await expect(page.locator('.stats, .weeks')).toHaveCount(0);
  });
});
