# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

An installable PWA used from the iPhone home screen (Safari). Mobile web, not native, but it should follow iOS habits where the web allows.

## Users

One user: the owner, training alone at the gym. Nobody else uses the app; there are no accounts, sharing or social features.

They use it two ways in the same session: phone in hand between sets (logging with one thumb), and phone in a pocket during rest (the rest alert and the next set must be readable at a glance).

## Product Purpose

A digital personal trainer. The app decides the training so the user only has to show up, lift and log:

- builds the weekly plan and picks the exercises from research rules (goal, days, session length, equipment);
- sets each session's weights and reps through auto progression;
- adjusts on bad days: readiness, deloads, swaps when something hurts or equipment is taken;
- explains every decision in plain words, with sources.

Success: the user trusts the app's call for today's session and stops planning training in their head.

## Positioning

Unlike logging apps such as Hevy, the plan and the numbers come from a rules engine built on cited research (ACSM 2026, Pelland et al., Refalo 2023, Singer 2024), and an AI coach that sees the user's plan and history explains them. The coach must also be able to change the plan through chat: when the week goes off plan, the user tells the coach and the coach reshapes the week or individual sessions. The rules engine still sets the weights and reps.

## Operating Context

- In the gym, often one-handed, sometimes with sweaty hands, in bright or dim light.
- The screen may lock during rest; on iPhone there is no vibration API, so rest alerts need sound and a screen that stays on.
- Weeks don't always go as planned: missed days, travel, short sessions. Rescheduling a week or a session through the coach is a normal workflow, not an edge case.
- Weekly coach check-in and post-workout review.

## Capabilities and Constraints

- Stack: Rust. `engine/` holds all training rules (tested natively); `app/` is a Leptos 0.8 CSR app compiled to WASM with Trunk; `worker/` is a Cloudflare Worker relaying coach requests to DeepInfra (DeepSeek V4 Flash).
- Offline-first: data lives on the phone (localStorage), with JSON backup and import. The coach Worker also keeps one encrypted backup in Workers KV, encrypted on the phone with a key made from the access code, and merged with the phone's data on each sync. No other server. Free to host (GitHub Pages under the `/gym-trainer/` subpath).
- The rules engine owns weights, reps, sets and volume. The coach explains and proposes changes; it does not invent numbers.
- Current features: plan generator with training blocks and deload weeks, focus muscles, joints to spare and lasting swaps; full-screen workout with the Tag as rest timer, rest alerts that work on iPhone (wake lock, beep), prefilled target reps, previous values, set types, notes, swaps, form cues and a readiness check; auto progression and records; progress in three parts (overview with calendar, muscle volume over 1, 4 or 12 weeks and editable past workouts; a page per lift with best weights at 1, 3, 5 and 10 reps; bodyweight and measurements); coach chat with workout review, weekly check-in and "Why these weights?"; coach-proposed changes from chat (the rest of this week, the plan for good, a swap, a deload or a new block) shown before and after with an Apply button; coach memory; encrypted cloud backup; backup files; a reset that deletes everything, with or without the cloud copy.
- Planned features: none committed. The design system is recorded in DESIGN.md.
- Test suite: Playwright in Chromium (Android) and WebKit (iPhone), covering accessibility (axe, WCAG 2.1 AA), reduced motion, small screens, offline use and long histories.

## Brand Commitments

User-stated, binding for the redesign:
- Use Hevy's colour scheme as the reference (hevyapp.com: blue `#1D83EA` / `#1780EA` on near-black `#010101` / `#0A0A0A`).
- Use anime.js for animation.
- Use Magic UI (magicui.design) patterns. Magic UI is React-only, so its components are ported to Leptos and CSS, as `app/src/fx.rs` already does.
- Thaw UI was considered and rejected.
- The app should look like a modern personal-trainer app.

Name: "Next Set".

## Evidence on Hand

- Research citations behind the rules are listed in README.md and on the Plan screen.
- Every exercise and warm-up move has written form cues (`engine/src/cues.rs`, `engine/src/warmup.rs`) and one demo video embedded from YouTube (`engine/src/demos.rs`; easy cardio has none), chosen by hand from real coaches' channels and checked to exist. Do not invent images or videos of exercises; a new exercise needs a real video chosen and checked the same way.

## Product Principles

1. The trainer decides; the user lifts. Every screen answers "what do I do now?" before anything else.
2. Every decision is explained and traceable to a rule or a source.
3. The plan bends to real life: changing the week through the coach is a first-class flow.
4. Glanceable in the gym: readable in two seconds, usable with one thumb.
5. Private and phone-first: the phone holds the main copy and works offline; the cloud copy is encrypted before it leaves, so only the access code opens it.

## Accessibility & Inclusion

WCAG 2.1 AA (enforced by axe in the e2e suite), respects reduced motion, works on small screens.
