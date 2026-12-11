import AxeBuilder from '@axe-core/playwright';
import { test, expect, open, tab, makePlan, startSession, logSet, stored, seed, DAY } from './helpers.js';
import { sse, fakeCoach, saveCode, ask } from './fake-server.js';

// Playwright cannot route requests that pass through a service worker.
test.use({ serviceWorkers: 'block' });
// These tests use the older /coach path: the fake answers /agent with 404, as
// a Worker from before /agent does, and the browser logs that.
test.use({ allowedErrors: [/status of 404/] });

const card = (page) => page.locator('section.card.proposal').last();
const sessionNames = (page) => card(page).locator('ul.proposal-sessions strong');
const proposal = (text, change) => ({ body: sse(`${text}\n`, `<change>${JSON.stringify(change)}</change>`) });
const planIds = (saved) => saved.plan.sessions.flatMap((s) => s.exercises.map((e) => e.exercise_id));

test('the coach changes the rest of this week, and the usual plan comes back on request', async ({ page }) => {
  await fakeCoach(page, () => proposal('Two full-body sessions still cover every muscle.', { change: 'week', days: 2 }));
  await open(page);
  await makePlan(page);
  await saveCode(page);
  await ask(page, 'I can only train twice this week.');

  // The change line itself never shows.
  await expect(page.locator('.bubble.coach')).toHaveText('Two full-body sessions still cover every muscle.');
  await expect(card(page).locator('h3')).toHaveText('Change this week');
  await expect(card(page)).toContainText(
    'For the rest of this week: 2 sessions instead of 4. Your usual plan comes back next week.',
  );
  await expect(card(page).getByRole('button', { name: 'After' })).toHaveAttribute('aria-pressed', 'true');
  await expect(sessionNames(page)).toHaveText(['Full Body A', 'Full Body B']);
  await card(page).getByRole('button', { name: 'Before' }).click();
  await expect(sessionNames(page)).toHaveText(['Upper A', 'Lower A', 'Upper B', 'Lower B']);
  await expect(card(page).locator('ul.sets-change li').first()).toBeVisible();
  // Nothing changes before Apply.
  expect((await stored(page)).week_plan).toBeUndefined();

  await card(page).getByRole('button', { name: 'Apply' }).click();
  await expect(card(page).locator('.applied')).toHaveText('Applied. See Today.');
  let saved = await stored(page);
  expect(saved.week_plan.sessions.map((s) => s.name)).toEqual(['Full Body A', 'Full Body B']);
  expect(saved.coach.applied).toHaveLength(1);
  // The usual plan and settings stay as they were.
  expect(saved.plan.sessions).toHaveLength(4);
  expect(saved.settings.days).toBe(4);

  await card(page).getByRole('button', { name: 'Open Today' }).click();
  await expect(page.locator('nav.tabs button.active')).toHaveText('Today');
  await expect(page.locator('section.next h2')).toHaveText('Full Body A');
  await expect(page.locator('section.week')).toContainText('0 of 2 sessions done');
  await expect(page.locator('.week-changed')).toContainText('The coach changed the rest of this week.');
  await tab(page, 'Program');
  await expect(page.locator('section.block')).toContainText('Today shows those sessions.');

  // A finished session is crossed off the week; the plan's rotation waits.
  await startSession(page, 'Full Body A');
  await logSet(page, 0, { kg: 60, reps: 8 });
  await page.getByRole('button', { name: 'Finish workout' }).click();
  await page.getByRole('button', { name: 'Done' }).click();
  await expect(page.locator('section.next h2')).toHaveText('Full Body B');
  await expect(page.locator('section.week')).toContainText('1 of 2 sessions done');
  saved = await stored(page);
  expect(saved.week_plan.sessions.map((s) => s.name)).toEqual(['Full Body B']);
  expect(saved.next_session).toBe(0);

  await page.getByRole('button', { name: 'Use my usual plan' }).click();
  await expect(page.locator('section.next h2')).toHaveText('Upper A');
  await expect(page.locator('.week-changed')).toHaveCount(0);
  expect((await stored(page)).week_plan).toBeUndefined();
});

test('plan changes, swaps and a deload are applied the same way', async ({ page }) => {
  const replies = [
    proposal('Three full-body days fit your new job.', { change: 'plan', days: 3, minutes: 75 }),
    proposal('Leg Press spares your knee the balance work.', { change: 'swap', from: 'Back Squat', to: 'Leg Press' }),
    proposal('A lighter week helps you recover.', { change: 'deload' }),
  ];
  await fakeCoach(page, (n) => replies[n - 1]);
  await open(page);
  await makePlan(page);
  await saveCode(page);

  await ask(page, 'I can only train three days a week from now on.');
  await expect(card(page).locator('h3')).toHaveText('Change your plan');
  await expect(card(page)).toContainText('From now on: 3 days a week instead of 4; 75-minute sessions instead of 60.');
  await card(page).getByRole('button', { name: 'Apply' }).click();
  await expect(card(page).locator('.applied')).toHaveText('Applied. See Program.');
  let saved = await stored(page);
  expect(saved.settings.days).toBe(3);
  expect(saved.settings.session_minutes).toBe(75);
  expect(saved.plan.sessions.map((s) => s.name)).toEqual(['Full Body A', 'Full Body B', 'Full Body C']);
  // The training block carries on.
  expect(saved.plan.start_week).toBeGreaterThan(2900);

  await ask(page, 'Squats hurt my knee. Can I swap them?');
  await expect(card(page).locator('h3')).toHaveText('Swap an exercise');
  await expect(card(page)).toContainText('Leg Press instead of Back Squat in every session, and in plans made later.');
  await card(page).getByRole('button', { name: 'Apply' }).click();
  saved = await stored(page);
  expect(planIds(saved)).not.toContain('back-squat');
  expect(saved.settings.swaps).toEqual({ 'back-squat': 'leg-press' });

  await ask(page, 'I feel run down.');
  await expect(card(page).locator('h3')).toHaveText('Deload this week');
  await card(page).getByRole('button', { name: 'Apply' }).click();
  await card(page).getByRole('button', { name: 'Open Today' }).click();
  await expect(page.locator('section.week')).toContainText('· Deload week');

  // Earlier proposals now show they were applied, not a second Apply.
  await tab(page, 'Coach');
  await expect(page.locator('section.card.proposal .applied')).toHaveCount(3);
  await expect(page.locator('section.card.proposal').getByRole('button', { name: 'Apply' })).toHaveCount(0);
});

test('a change the app cannot make is explained, and an old week change has lapsed', async ({ page }) => {
  await fakeCoach(page, () => proposal('Use the hotel kettlebells.', { change: 'week', equipment: ['Kettlebell'] }));
  await open(page);
  await makePlan(page);
  // A week change proposed two weeks ago. Seeded before the access code, so
  // the reload never cuts off a backup in flight.
  const saved = await stored(page);
  const then = Date.now() - 14 * DAY;
  saved.coach.chat = [
    { id: 'q', at_ms: then, from: 'athlete', text: 'Only two days this week.' },
    { id: 'a', at_ms: then + 1, from: 'coach', text: 'Two it is.\n<change>{"change":"week","days":2}</change>' },
  ];
  await seed(page, saved);
  await saveCode(page);
  await expect(card(page)).toContainText('This was for an earlier week.');
  await expect(card(page).getByRole('button', { name: 'Apply' })).toHaveCount(0);

  await ask(page, 'Hotel gym this week.');
  await expect(page.locator('section.card.proposal')).toHaveCount(2);
  await expect(card(page)).toHaveText(
    'The coach suggested a change the app can\'t make: it names an unknown equipment, "Kettlebell".',
  );
  await expect(card(page).getByRole('button', { name: 'Apply' })).toHaveCount(0);
});

test('"Why these weights?" asks about the next session', async ({ page }) => {
  const calls = await fakeCoach(page);
  await open(page);
  await saveCode(page);
  // No plan, no weights to explain.
  await expect(page.getByRole('button', { name: 'Why these weights?' })).toBeDisabled();
  await makePlan(page);
  await tab(page, 'Coach');
  await page.getByRole('button', { name: 'Why these weights?' }).click();
  await expect(page.locator('.bubble.user')).toHaveText('Why these weights for my next session?');
  expect(calls[0].body.mode).toBe('chat');
  expect(calls[0].body.context).toContain('## This week (since Monday)');
  expect(calls[0].body.context).toContain('## Swap options');
});

test.describe('accessibility (Chromium)', () => {
  test.skip(({ browserName }) => browserName !== 'chromium', 'axe scan runs once, in Chromium');

  test('a proposed change passes axe', async ({ page }) => {
    await fakeCoach(page, () => proposal('Two sessions it is.', { change: 'week', days: 2 }));
    await open(page);
    await makePlan(page);
    await saveCode(page);
    await ask(page, 'Two days this week.');
    await expect(card(page).locator('h3')).toBeVisible();
    const scan = async () =>
      (await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa']).analyze()).violations.map(
        (v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).slice(0, 3).join(' | ')}`,
      );
    expect(await scan(), 'proposal').toEqual([]);
    await card(page).getByRole('button', { name: 'Apply' }).click();
    expect(await scan(), 'applied').toEqual([]);
    await tab(page, 'Today');
    expect(await scan(), 'changed week').toEqual([]);
  });
});
