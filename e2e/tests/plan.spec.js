import { test, expect, open, tab, settings, makePlan, stored, startSession } from './helpers.js';

const BODYWEIGHT = [
  'split-squat', 'single-leg-rdl', 'glute-bridge', 'slider-leg-curl', 'push-up',
  'pike-push-up', 'doorway-row', 'diamond-push-up', 'single-leg-calf-raise', 'crunch',
];

test('first run shows the setup and empty states', async ({ page }) => {
  await open(page);
  await expect(page.getByRole('heading', { name: 'Your setup' })).toBeVisible();
  await expect(page.locator('nav.tabs button.active')).toHaveText('Program');
  await tab(page, 'Today');
  await expect(page.getByText('No plan yet. Make one in the Program tab.')).toBeVisible();
  await tab(page, 'Progress');
  await expect(page.getByText('Finish a workout to see history here.')).toBeVisible();
  await settings(page);
  await expect(page.getByText('No backup yet.')).toBeVisible();
  const saved = await stored(page);
  expect(saved.version).toBe(1);
  expect(saved.plan).toBeNull();
});

test('default plan meets every target', async ({ page }) => {
  await open(page);
  await makePlan(page);
  const names = (await stored(page)).plan.sessions.map((s) => s.name);
  expect(names).toEqual(['Upper A', 'Lower A', 'Upper B', 'Lower B']);
  await expect(page.locator('.warn')).toHaveCount(0);
  const marks = page.locator('table.vol tbody td:last-child');
  await expect(marks).toHaveCount(10);
  await expect(marks.filter({ hasText: '✓' })).toHaveCount(10);
});

test('split follows days per week', async ({ page }) => {
  const expected = {
    2: ['Full Body A', 'Full Body B'],
    3: ['Full Body A', 'Full Body B', 'Full Body C'],
    4: ['Upper A', 'Lower A', 'Upper B', 'Lower B'],
    5: ['Upper', 'Lower', 'Push', 'Pull', 'Legs'],
    6: ['Push A', 'Pull A', 'Legs A', 'Push B', 'Pull B', 'Legs B'],
  };
  await open(page);
  for (const [days, names] of Object.entries(expected)) {
    await makePlan(page, { days });
    expect((await stored(page)).plan.sessions.map((s) => s.name)).toEqual(names);
    for (const name of names) {
      await expect(page.locator('main h3', { hasText: name }).first()).toBeVisible();
    }
  }
});

test('strength goal prescribes heavy main lifts', async ({ page }) => {
  await open(page);
  await makePlan(page, { goal: 'strength' });
  const bench = page.locator('ul.ex li', { hasText: 'Bench Press' });
  await expect(bench).toContainText('3 × 3–6 · RIR 1–3 · rest 3:00');
  const squat = page.locator('ul.ex li', { hasText: 'Back Squat' });
  await expect(squat).toContainText('3 × 3–6 · RIR 1–3 · rest 3:00');
});

test('short sessions say which muscles miss their targets', async ({ page }) => {
  await open(page);
  await makePlan(page, { days: 2, minutes: 45 });
  const warnings = page.locator('.warn li');
  expect(await warnings.count()).toBeGreaterThan(0);
  // Every flagged row in the table has a matching warning, and vice versa.
  const flagged = await page.locator('table.vol tbody tr:has(td.bad) td:first-child').allTextContents();
  const warned = [...new Set((await warnings.allTextContents()).map((w) => w.split(':')[0]))];
  expect(warned.sort()).toEqual(flagged.sort());
  for (const s of (await stored(page)).plan.sessions) {
    const seconds = s.exercises.reduce((t, e) => t + e.sets * (45 + e.rest_s), 0);
    expect(seconds).toBeLessThanOrEqual(45 * 60);
  }
});

test('bodyweight-only plan uses no equipment', async ({ page }) => {
  await open(page);
  await makePlan(page, { equipment: [] });
  const ids = (await stored(page)).plan.sessions.flatMap((s) => s.exercises.map((e) => e.exercise_id));
  expect(ids.length).toBeGreaterThan(0);
  for (const id of ids) expect(BODYWEIGHT).toContain(id);
});

test('weekly target slider sets the target', async ({ page }) => {
  await open(page);
  await makePlan(page, { sets: 20, minutes: 90, days: 6 });
  await expect(page.locator('.setup-meta')).toHaveText('Build muscle · 6 days · 90 min · 20 sets per muscle');
  const saved = await stored(page);
  expect(saved.settings.weekly_sets).toBe(20);
  const sets = await page.locator('table.vol tbody td:nth-child(2)').allTextContents();
  const marks = await page.locator('table.vol tbody td:last-child').allTextContents();
  sets.forEach((s, i) => expect(Number(s) >= 20).toBe(marks[i] === '✓'));
});

test('settings survive a reload', async ({ page }) => {
  await open(page);
  await makePlan(page, { goal: 'strength', days: 5, minutes: 75, sets: 15, equipment: ['Barbell', 'Bench'] });
  await page.reload();
  await tab(page, 'Program');
  await expect(page.getByLabel('Goal')).toHaveValue('strength');
  await expect(page.getByLabel('Days per week')).toHaveValue('5');
  await expect(page.getByLabel('Session length')).toHaveValue('75');
  await expect(page.getByLabel(/Weekly hard sets/)).toHaveValue('15');
  await expect(page.getByLabel('Barbell', { exact: true })).toBeChecked();
  await expect(page.getByLabel('Dumbbells', { exact: true })).not.toBeChecked();
  await expect(page.getByRole('heading', { name: 'Weekly volume' })).toBeVisible();
});

test('a new plan resets the rotation but keeps the workout in progress', async ({ page }) => {
  await open(page);
  await makePlan(page);
  await startSession(page, 'Lower A');
  await makePlan(page, { days: 3 });
  const saved = await stored(page);
  expect(saved.next_session).toBe(0);
  expect(saved.active.session_name).toBe('Lower A');
  await tab(page, 'Today');
  await page.getByRole('button', { name: 'Resume workout' }).click();
  await expect(page.locator('h2.page')).toHaveText('Lower A');
});

test('the setup folds away once there is a plan, and opens again to edit', async ({ page }) => {
  await open(page);
  await expect(page.locator('#setup-form')).toBeVisible();
  await expect(page.locator('.setup-head button')).toHaveCount(0);
  await makePlan(page);
  await expect(page.locator('#setup-form')).toBeHidden();
  await expect(page.locator('.good')).toHaveText('Every muscle gets 10 or more hard sets, at least twice a week.');
  const edit = page.getByRole('button', { name: 'Edit' });
  await expect(edit).toHaveAttribute('aria-expanded', 'false');
  await edit.click();
  await expect(page.locator('#setup-form')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Hide' })).toHaveAttribute('aria-expanded', 'true');
});

test('with no plan, the Today tab offers a way to make one', async ({ page }) => {
  await open(page);
  await tab(page, 'Today');
  await page.getByRole('button', { name: 'Make a plan' }).click();
  await expect(page.locator('nav.tabs button.active')).toHaveText('Program');
  await expect(page.locator('nav.tabs button.active')).toHaveAttribute('aria-current', 'page');
});
