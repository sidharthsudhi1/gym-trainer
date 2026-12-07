---
version: 1
slug: "app-index-html"
primary_target: "app/index.html"
related_targets: ["app/style.css","app/src"]
---

# Surface: Gym Trainer app (all screens)

Mode: Operate. One user, iPhone home-screen PWA, in the gym: phone in hand between sets, in pocket during rest.
Job: know what to do now, log it with one thumb, trust the trainer's call, reshape the week through the coach.
Scope: phased redesign. 1 shell, tokens, Tag. 2 Today, active workout, finish. 3 Program, Progress. 4 Coach with plan-change proposals. 5 review features into reserved slots.
Unresolved: week-override engine API and structured coach proposals (engine + worker work).

## Direction contract

THESIS: The number that matters right now, printed like a start number. Refuses the category default of a uniform dark list where every row has equal weight.
OWN-WORLD: Near-black #0A0A0A ground, #161616/#222222 surfaces, one Tyvek-white #F4F4F0 Tag per screen with black ink, Hevy blue #1D83EA (fills #1670D0) for actions, progress and selection only. System sans for UI; Barlow Condensed 800 for numerals and tag labels; tabular figures. No pin-holes, no bib ornament.
STORY: The user sees today's call, starts, logs sets with targets prefilled, glances at the Tag during rest, finishes with PRs; when the week breaks, the coach proposes a reshaped week they apply in one tap.
FIRST VIEWPORT: Today: header with settings button; week strip; the Tag with session name and headline target in huge condensed numerals; exercise targets list; blue Start button in thumb reach; bottom tab bar Today, Program, Progress, Coach.
FORM: Start Number (race bibs), grounded candidate 7 of 7, seed:115814dd47f23e8e. Signature move: the Tag rolls its numerals to the next set (anime.js) on tick, becomes the rest countdown, then GO.
FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
