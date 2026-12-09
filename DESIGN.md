---
name: Next Set
description: A solo digital trainer for the gym floor. Near-black ground, one white start-number Tag per screen, Hevy blue for what you can act on.
colors:
  ground: "#0a0a0a"
  surface: "#161616"
  surface-raised: "#222222"
  line: "#2a2a2a"
  text: "#fafafa"
  muted: "#9c9c9c"
  hevy-blue: "#1d83ea"
  hevy-blue-fill: "#1670d0"
  hevy-blue-ink: "#4da3f5"
  hevy-blue-soft: "rgb(29 131 234 / 0.16)"
  on-blue: "#ffffff"
  done-green: "#22c55e"
  done-green-ink: "#4ade80"
  done-green-soft: "rgb(34 197 94 / 0.14)"
  on-done: "#04210f"
  tag-white: "#f4f4f0"
  tag-ink: "#0a0a0a"
  tag-muted: "#52524e"
  warn-text: "#fcd34d"
  warn-soft: "rgb(245 179 0 / 0.12)"
  danger: "#f87171"
typography:
  numeral-display:
    fontFamily: "Barlow Condensed, system-ui, sans-serif"
    fontSize: "60px"
    fontWeight: 800
    lineHeight: 0.95
    fontFeature: "tnum"
  numeral-headline:
    fontFamily: "Barlow Condensed, system-ui, sans-serif"
    fontSize: "32px"
    fontWeight: 800
    lineHeight: 1.05
    fontFeature: "tnum"
  numeral-title:
    fontFamily: "Barlow Condensed, system-ui, sans-serif"
    fontSize: "24px"
    fontWeight: 800
    lineHeight: 1.1
    fontFeature: "tnum"
  numeral-inline:
    fontFamily: "Barlow Condensed, system-ui, sans-serif"
    fontSize: "19px"
    fontWeight: 800
    lineHeight: 1
    fontFeature: "tnum"
  tag-label:
    fontFamily: "Barlow Condensed, system-ui, sans-serif"
    fontSize: "16px"
    fontWeight: 800
    lineHeight: 1.1
    letterSpacing: "0.06em"
  wordmark:
    fontFamily: "Barlow Condensed, system-ui, sans-serif"
    fontSize: "22px"
    fontWeight: 800
    lineHeight: 1
    letterSpacing: "0.04em"
  headline:
    fontFamily: "system-ui, -apple-system, Segoe UI, Roboto, sans-serif"
    fontSize: "20px"
    fontWeight: 700
  title:
    fontFamily: "system-ui, -apple-system, Segoe UI, Roboto, sans-serif"
    fontSize: "17px"
    fontWeight: 700
  body:
    fontFamily: "system-ui, -apple-system, Segoe UI, Roboto, sans-serif"
    fontSize: "16px"
    fontWeight: 400
    lineHeight: 1.45
  body-small:
    fontFamily: "system-ui, -apple-system, Segoe UI, Roboto, sans-serif"
    fontSize: "14px"
    fontWeight: 400
  label:
    fontFamily: "system-ui, -apple-system, Segoe UI, Roboto, sans-serif"
    fontSize: "13px"
    fontWeight: 600
  stat-key:
    fontFamily: "system-ui, -apple-system, Segoe UI, Roboto, sans-serif"
    fontSize: "12px"
    fontWeight: 700
    letterSpacing: "0.05em"
rounded:
  day: "8px"
  tag: "10px"
  field: "10px"
  button: "12px"
  card: "14px"
  bubble: "16px"
  sheet: "18px"
  pill: "999px"
spacing:
  xxs: "4px"
  xs: "6px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "24px"
components:
  button-primary:
    backgroundColor: "{colors.hevy-blue-fill}"
    textColor: "{colors.on-blue}"
    rounded: "{rounded.button}"
    padding: "8px 16px"
    height: "44px"
  button-secondary:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    rounded: "{rounded.button}"
    padding: "8px 16px"
    height: "44px"
  button-small:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    rounded: "{rounded.button}"
    padding: "4px 12px"
    height: "36px"
  button-icon:
    backgroundColor: "transparent"
    textColor: "{colors.muted}"
    rounded: "{rounded.pill}"
    size: "44px"
  button-icon-hover:
    backgroundColor: "{colors.surface-raised}"
    textColor: "{colors.text}"
  tag:
    backgroundColor: "{colors.tag-white}"
    textColor: "{colors.tag-ink}"
    rounded: "{rounded.tag}"
    padding: "14px 16px 16px"
  tag-button:
    backgroundColor: "transparent"
    textColor: "{colors.tag-ink}"
    rounded: "{rounded.button}"
    padding: "8px 4px"
  card:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    rounded: "{rounded.card}"
    padding: "16px"
  chip:
    backgroundColor: "{colors.surface-raised}"
    textColor: "{colors.muted}"
    typography: "{typography.label}"
    rounded: "{rounded.pill}"
    padding: "3px 10px"
  chip-muscle:
    backgroundColor: "{colors.hevy-blue-soft}"
    textColor: "{colors.hevy-blue-ink}"
    typography: "{typography.label}"
    rounded: "{rounded.pill}"
    padding: "3px 10px"
  input:
    backgroundColor: "{colors.ground}"
    textColor: "{colors.text}"
    rounded: "{rounded.field}"
    padding: "8px"
    height: "44px"
  set-input-done:
    backgroundColor: "{colors.done-green-soft}"
    textColor: "{colors.text}"
    rounded: "{rounded.field}"
  set-tick-done:
    backgroundColor: "{colors.done-green}"
    textColor: "{colors.on-done}"
    rounded: "{rounded.button}"
  target-note:
    backgroundColor: "{colors.hevy-blue-soft}"
    textColor: "{colors.hevy-blue-ink}"
    typography: "{typography.body-small}"
    rounded: "{rounded.field}"
    padding: "6px 10px"
  week-day:
    backgroundColor: "{colors.surface-raised}"
    textColor: "{colors.muted}"
    rounded: "{rounded.day}"
    height: "32px"
  week-day-done:
    backgroundColor: "{colors.hevy-blue-fill}"
    textColor: "{colors.on-blue}"
  tab-bar-item-active:
    textColor: "{colors.hevy-blue-ink}"
    height: "64px"
  bubble-user:
    backgroundColor: "{colors.hevy-blue-fill}"
    textColor: "{colors.on-blue}"
    rounded: "{rounded.bubble}"
    padding: "10px 14px"
  bubble-coach:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    rounded: "{rounded.bubble}"
    padding: "10px 14px"
  sheet:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    rounded: "{rounded.sheet}"
    padding: "4px 16px 24px"
  rest-bar:
    backgroundColor: "{colors.hevy-blue-fill}"
    textColor: "{colors.on-blue}"
    height: "56px"
    padding: "8px 12px"
---

# Design System: Next Set

## Overview

**Creative North Star: "The Start Number"**

Every screen prints the one number that matters right now on a white Tag, the way a race bib carries a runner's number: large, condensed, black on Tyvek white, readable from arm's length. Everything else sits on a near-black ground in a calm, system-sans list, so the Tag is the only light object and the eye lands on it first. The app refuses the category default of a uniform dark list where every row has equal weight.

The system is dark only (a gym, quick glances, bright or dim light) and phone-first: one column at most 640px wide, 44px touch targets, the main action in thumb reach, and a bottom tab bar. Density is moderate: lists are ruled with hairlines rather than boxed, and cards are flat. Colour is spent sparingly. Hevy blue marks only what you can act on, what is selected, and progress. Green marks only work that is done.

Motion has one signature: during a workout the Tag's numerals roll to the next set when a set is ticked, become the rest countdown, then read GO. Sheets slide up on a light spring. Everything else is quiet, and reduced motion removes the loops and the confetti.

**Key Characteristics:**
- One white Tag per screen, standing on the ground, never inside a card.
- Barlow Condensed 800 with tabular figures for numerals, Tag labels and countdowns; system sans for every sentence.
- Hevy blue for actions, selection and progress only; green for done; amber only for real warnings.
- Flat, tonal surfaces; no shadows; hairline rules between rows.
- No bib ornament: no pin holes, perforations or race-number decoration.

## Colors

A near-black, almost colourless world with one light object and one blue voice.

### Primary
- **Hevy Blue** (`hevy-blue`): bars, rings, progress fills, chart lines, focus outlines and the current exercise card's border. Never a text colour on dark, never behind white text.
- **Hevy Blue Fill** (`hevy-blue-fill`): the deeper blue behind white text (4.9:1): the primary button, selected segments and options, trained days in the week strip, calendar days, the user's chat bubble, the rest bar. It is also the GO numeral on the workout Tag.
- **Hevy Blue Ink** (`hevy-blue-ink`): blue text and icons on dark surfaces: links, the active tab, muscle chips, "How to do it" and "Why these numbers?", the today outline in the week strip.
- **Hevy Blue Soft** (`hevy-blue-soft`): the tinted ground behind blue ink (muscle chips, icon badges, the active tab's pill).

### Secondary
- **Done Green** (`done-green`, with `done-green-ink`, `done-green-soft`, `on-done`): a set ticked, a target met, a rest that is over. The tick fills solid green; the set's inputs take the soft green. It never means "go" or "action".

### Neutral
- **Ground** (`ground`): the page, the tab bar, the sticky workout header, and the inside of form fields.
- **Surface** (`surface`): cards, secondary buttons, sheets, coach bubbles.
- **Surface Raised** (`surface-raised`): chips, week-strip days, record tiles, notes, icon-button hover.
- **Line** (`line`): 1px borders and hairline rules between rows; also the empty track of every bar.
- **Text** (`text`) and **Muted** (`muted`): primary copy and everything secondary (meta lines, units, previous values, inactive tabs).
- **Tag White** (`tag-white`), **Tag Ink** (`tag-ink`), **Tag Muted** (`tag-muted`): the Tag only. The Tag is the single light surface in the system.

### Warning and error
- **Warn** (`warn-text` on `warn-soft`): real warnings only (plan conflicts, stale backup, failed sync, coach errors, a bad volume status) and, in a coach proposal, a muscle trained less than twice a week.
- **Danger** (`danger`): destructive buttons, swipe-to-delete, form errors.

**The One Blue Voice Rule.** Blue means "you can act on this, it is selected, or it is progress". If a blue element is none of those, it is wrong.

**The No Gold Rule.** There is no gold, amber or yellow accent. Records and celebrations use blue and white; amber appears only as a warning.

**The One Light Object Rule.** Tag White appears once per screen and nowhere else. A second white surface breaks the start number.

## Typography

**Display Font:** Barlow Condensed 800 (self-hosted latin subset, preloaded; falls back to system-ui)
**Body Font:** the platform system sans (system-ui, -apple-system, Segoe UI, Roboto)

**Character:** A race-number numeral against a quiet native sans. The condensed face is loud and short; the system face carries every sentence so the app still feels like an iPhone app.

### Hierarchy
- **Numeral display** (`numeral-display`): the Tag's headline number. The workout Tag sets it at 52px so the exercise cards keep room; units inside it drop to 0.4em, uppercase.
- **Numeral headline / title / inline** (`numeral-headline`, `numeral-title`, `numeral-inline`): Progress stats (32px), record tiles and bodyweight (28–36px), the rest bar countdown (20–24px), and "was → now" set changes (19px).
- **Tag label** (`tag-label`, uppercase): the line above the Tag's number (session name, REST, GO, block name).
- **Wordmark** (`wordmark`, uppercase): "NEXT SET" in the header, and the week strip's M–S letters at 15px.
- **Headline** (`headline`): workout title, sheet titles, the finish summary.
- **Title** (`title`): section heads above lists, exercise names, session names.
- **Body** (`body`) and **Body small** (`body-small`): copy, meta lines, notes, coach text.
- **Label** (`label`): chips, table heads, captions.
- **Stat key** (`stat-key`, uppercase, muted): the key above a Progress stat value. It labels a number directly below it; it is not a section heading.

**The Numerals Only Rule.** Barlow Condensed is for numerals, Tag labels, the wordmark and countdowns. A sentence set in it is a defect.

**The Tabular Rule.** Every number that changes or lines up (weights, reps, timers, set changes, tables, calendars) uses tabular figures.

**The Plain Section Head Rule.** A list is introduced by a plain title-size heading in sentence case ("Other sessions"). No eyebrows, kickers or small uppercase lines above headings.

## Layout

A single column, centred, at most 640px wide with 16px side padding, built for a 390px iPhone and verified at 320px. The header (wordmark left, round settings button right) sits under the safe area. The bottom tab bar (Today, Program, Progress, Coach) is fixed, 64px tall plus the home-indicator inset; while a workout is open elsewhere, a full-width blue rest bar (56px) rides directly above it. Main content reserves 160px of bottom padding so neither covers the last row.

The workout is full screen without the tab bar: its title row (with the elapsed time), the Tag and the progress bar stay sticky on the ground. Below them, the warm-up comes first and is open at the start: a row per move with its dose, each opening How to do it, and a "Warm-up done" button. After that one exercise is open with its sets; the warm-up and every other exercise fold to a single line (a check once done), and tapping a line opens it. The open exercise scrolls to just under the Tag whenever it changes.

Spacing runs on a 4px base, mostly 6, 8, 12 and 16px, with 24px above a list heading. Rows inside a list are separated by 1px hairlines rather than gaps. Pieces of the Tag's number wrap rather than overflow on a 320px screen; the set row gives the weight column the widest share so "102.5" fits. Progress stats go from two columns to four at 520px.

**The Thumb Reach Rule.** The screen's main action (Start, Apply, Finish) is a full-width primary button placed directly below the Tag or at the end of the content it acts on.

## Elevation & Depth

Flat. There are no shadows (`--shadow: none` is kept only as a hook). Depth comes from tone: ground, then surface, then surface raised, with 1px line borders. The Tag reads as the topmost object purely by being the only light surface. Sheets lift by sliding up over a 60% black backdrop; sticky headers use the ground colour and a bottom hairline.

**The Flat Ground Rule.** Separate with tone and hairlines, never with shadows or glows.

## Shapes

Softly rounded rectangles, tighter for small things: week days 8px, the Tag, fields and notes 10px, buttons 12px, cards 14px, chat bubbles 16px with one 4px tail corner, sheets 18px at the top only. Chips, counters, the icon button, the tab pill, bars and progress tracks are full pills. The Tag deliberately has a smaller radius than a card so it reads as a printed label, not a panel. No pin holes, perforations or notches.

## Components

### The Tag (signature)
The start number. A Tag White block with black ink: an uppercase Tag label, a huge condensed numeral with units at 0.4em, and one muted sub-line. It stands directly on the ground, never inside a card, and there is one per screen:
- **Today:** the next session and its first lift's target ("62.5 KG × 10"), or the workout in progress.
- **Workout:** the Now Tag, sticky at top: next set's weight × reps with one line on why (the progression reason), then the rest countdown with −15 s, +15 s and Skip rest as outlined Tag buttons, then GO with the numeral in Hevy Blue Fill. The numeral rolls (anime.js) whenever its value changes.
- **Finish:** the best new record, otherwise the session's volume in kg. The week strip and next session stay hidden until Done, so the record is the only Tag.
- **Program:** the block week ("1 of 6"); first run: "Your plan" days.
- **Progress:** a lift's estimated max on its page; bodyweight on Body.

### App icon
The Tag again, as the logo: a Tag White landscape block (about 1.37:1, small radius) on a full-bleed ground square, reading "01" in black Barlow Condensed 800. You are the only athlete, so you wear number one. Black and white only; no blue, because blue means something you can act on. The numerals are font outlines, so the SVGs need no font.
- **Files:** `app/icons/icon.svg` (iOS and "any", Tag at 75% of the width), `icon-maskable.svg` (Tag inside Android's 40% safe circle) and `favicon.svg` (Tag nearly filling a 6px-rounded square so "01" reads at 16px). The PNGs are rendered from these SVGs; change the SVG, then render the PNGs again.

### Buttons
- **Shape:** 12px radius, 44px minimum height (36px small), press scales to 0.97.
- **Primary:** Hevy Blue Fill with white bold text. Full width (`.wide`) for the screen's main action. When every set is done, the Finish button carries a one-way light sweep (Magic UI Shimmer).
- **Secondary:** surface with a line border and text colour. Quiet per-row actions are text-only blue ink with no border.
- **Icon:** round, borderless 44px, muted icon at 22px; hover fills surface raised.
- **Danger:** danger outline and text.
- **Focus:** 2px Hevy Blue outline, 2px offset, on every control.

### Chips
- **Style:** pill, surface raised, muted 13px semibold label, optional 14px icon (duration, exercises, sets).
- **Muscle chip:** blue soft ground with blue ink.

### Cards / Containers
- **Corner Style:** 14px.
- **Background:** surface with a 1px line border, no shadow, 16px padding, 12px vertical margin.
- **Inside sheets:** cards lose their box and become sections divided by top hairlines. Cards never nest, and never hold the Tag.
- **Current exercise:** border turns Hevy Blue.

### Inputs / Fields
- **Style:** ground fill inside a surface, 1px line border, 10px radius, 16px text (stops iOS zoom), 44px tall.
- **Set rows:** set number, previous value (muted, tabular), kg, reps, RIR, tick. A done set fills its inputs with soft green and its tick with solid green. Rows swipe left to reveal a red Delete.
- **Focus:** 2px Hevy Blue outline; the caret is blue.

### Navigation
- **Tab bar:** four equal columns, icon over a 12px label, muted at rest. The active tab turns blue ink and bold, with its icon in a 56×30 blue-soft pill.
- **Week strip (Today):** seven condensed letters M–S in surface-raised 8px tiles; trained days fill Hevy Blue Fill; today has a 2px inset blue-ink outline.
- **Segmented control:** equal buttons; the pressed one fills Hevy Blue Fill (Progress parts, Before/After, readiness choices).

### Bottom sheet
Surface panel, 18px top corners, max 88% of the viewport, sticky head with a 20px title and a round close button. Slides in on an anime.js spring, out in 180ms.

### Coach proposal
A card with a title, one plain sentence, a Before/After segmented control, the sessions as ruled rows, then weekly sets that change shown "was → now" in condensed tabular numerals (drops muted, under-twice-a-week flagged in warn), and a full-width Apply button.

## Do's and Don'ts

### Do:
- **Do** put exactly one Tag on each screen, standing on the ground, holding the number the user needs now.
- **Do** set numbers that change in Barlow Condensed 800 with tabular figures, and show changes as "was → now".
- **Do** reserve Hevy Blue for actions, selection and progress, using the fill behind white text and the ink for text on dark.
- **Do** keep every touch target at least 44px and the main action a full-width primary button in thumb reach.
- **Do** separate list rows with 1px hairlines and introduce lists with a plain sentence-case title.
- **Do** honour reduced motion: loops, shimmer and confetti stop; the Tag still updates.

### Don't:
- **Don't** put the Tag inside a card, or show a second Tag or other white surface on the same screen.
- **Don't** use gold, amber or yellow as an accent or for records; amber is for real warnings only.
- **Don't** set sentences, buttons or body copy in Barlow Condensed.
- **Don't** add eyebrows or kickers (small uppercase lines above headings).
- **Don't** add bib ornament: pin holes, perforations, torn edges or race-number frames.
- **Don't** use shadows or glows for depth; use tone and hairlines.
- **Don't** use green for anything but done, or blue for anything decorative.
