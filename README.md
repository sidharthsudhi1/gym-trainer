# Next Set

An offline-first workout app (PWA) written in Rust. It builds a weekly training plan from the research on muscle growth and strength, logs your sets with a rest timer, and tracks weekly volume per muscle. No account and no running cost: your data stays on your phone, with an optional encrypted backup through your own coach server.

**Live:** [sidharthsudhi1.github.io/gym-trainer](https://sidharthsudhi1.github.io/gym-trainer/). Add it to your home screen and it works offline.

## The rules it follows

| Rule | Source |
|---|---|
| Every muscle trained at least twice a week | [ACSM 2026 position stand](https://acsm.org/resistance-training-guidelines-update-2026/) |
| 10 to 20 hard sets per muscle per week; gains flatten past roughly 12 to 20 | [Pelland et al., dose-response meta-regression](https://sportrxiv.org/index.php/server/preprint/download/460/967/908) |
| Sets end 0 to 3 reps short of failure; failure is not required | [Refalo et al. 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC9935748/) |
| Strength goal: heavy main lifts (about 80%+ of 1RM) for 3 sets | ACSM 2026 |
| Rest at least 90 s; heavy strength sets rest 3 min | [Singer et al. 2024](https://www.frontiersin.org/articles/10.3389/fspor.2024.1429789/full) |
| Auto progression: one more rep each time inside the rep range; once every set reaches the top with reps in reserve, add the smallest jump (2.5 kg, or the next dumbbell), a 2 to 10% step; about 10% lighter after missing the bottom of the range twice | [ACSM 2009](https://pubmed.ncbi.nlm.nih.gov/19204579/), [Graham and Cleather 2021](https://doi.org/10.1519/JSC.0000000000003164) |
| Rough day (two of sleep, energy and soreness answered poor): one set fewer on each exercise, same weights, since poor sleep hurts repeated hard sets more than strength itself | [Knowles et al. 2018](https://doi.org/10.1016/j.jsams.2018.01.012) |
| Every workout starts with a general warm-up of about 8 minutes: 5 minutes of easy cardio, then up to three moves through a full range for the day's lifts (leg swings, arm circles, bodyweight squats, hip hinges, incline push-ups, arm swings), with no long held stretches. It adds to the session length rather than taking time from the sets | [Fradkin et al. 2010](https://doi.org/10.1519/JSC.0b013e3181c643a0): warming up improved performance in 79% of the measures studied; [McCrary et al. 2015](https://doi.org/10.1136/bjsports-2014-094228) and [Behm and Chaouachi 2011](https://doi.org/10.1007/s00421-011-1879-2): light aerobic work, then dynamic moves; dynamic warm-ups help strength and power, long static stretching can reduce them |
| Training blocks of 4 to 8 weeks (6 by default); the last week is a deload on the usual days with half the sets, about 10% lighter and 2 more reps in reserve. Deload workouts don't steer progression | [Rogerson et al. 2024](https://doi.org/10.1186/s40798-024-00691-y): athletes deload about every 5.6 weeks for about a week, with fewer sets and reps, lighter loads and more reps in reserve |

Weekly volume uses the fractional method: a set counts fully for its main muscle and half for each helper muscle. Warm-up sets don't count toward volume, records or progression; drop sets count toward volume only. Focus muscles aim 4 weekly sets higher (never past 20) and get sets first when time runs short. Spared joints leave out the exercises that load them most (deep loaded knee bends, heavy hinges and bent-over rows, overhead and deep-stretch pressing, extensions behind the head, straight bars); this is a cautious default, not medical advice. Swaps made "every time" or from the Program screen last through new plans until forgotten. When the chosen days, session length or equipment can't meet a target, the plan says which muscle falls short and by how much.

## Layout

```
engine/   Pure Rust: exercise catalogue, plan generator, volume, workout log, backup format
app/      Leptos UI compiled to WebAssembly with Trunk, plus manifest, service worker, icons
worker/   Cloudflare Worker that relays coach questions to DeepInfra
```

All training logic lives in `engine`, so it is tested natively with `cargo test` and no browser.

## Build and run

Needs rustup with the WebAssembly target, and Trunk:

```sh
brew install rustup trunk
rustup default stable
rustup target add wasm32-unknown-unknown
```

Then:

```sh
cargo test -p engine              # the training rules
cd app && trunk serve             # dev server on http://127.0.0.1:8080
cd app && trunk build --release   # static site in app/dist
```

To try it on your phone over the same Wi-Fi, run `trunk serve --address 0.0.0.0` and open `http://<your-mac-ip>:8080`. Offline mode needs HTTPS, so it only starts working once the site is deployed.

## Tests

```sh
cargo test -p engine          # rules: unit tests, every settings combination, edge cases
cd e2e && npm install && npx playwright install chromium webkit
npm run build && npm test     # app in Android Chrome and iPhone Safari engines
cd worker && npm test         # coach proxy: origin, access code, limits, forwarding, notes, backup storage
```

The browser suite covers planning, logging, the rest timer, workout summaries and records, progress, backup and import, coach notes and chat history, encrypted cloud backup and merging two phones, offline use, updates, a subpath deploy, accessibility (axe, WCAG 2.1 AA), reduced motion, small screens, two open copies, memory and two years of history on a slowed CPU.

## Deploy for free

`app/dist` is a plain static site, so any free static host works (Cloudflare Pages, GitHub Pages, Netlify). They all serve HTTPS, which the service worker needs. If the site lives under a subpath, such as a GitHub Pages project site, build with `trunk build --release --public-url /<repo-name>/`.

This repo deploys itself to GitHub Pages. On every push to `main`, [`.github/workflows/pages.yml`](.github/workflows/pages.yml) runs the rules tests, builds with `--public-url /gym-trainer/` and publishes `app/dist`. Pull requests run the same build without publishing.

## AI coach

The Coach tab answers questions about your training, reviews a finished workout, runs a weekly check-in and explains the next session's weights. It sees your settings, plan, this session's targets, this week so far and your recent workouts, and is told to stay within the rules above. The weights and reps themselves still come from the rules engine, not the model.

When your week goes off plan, tell the coach ("only two days left this week", "hotel gym with dumbbells", "my knee hurts on squats"). It can propose one change: the rest of this week only, the plan for good, a swap, a deload or a new block. The app checks the change, makes the new sessions with the same rules, and shows them before and after with the weekly sets that change. Nothing changes until you tap Apply. A change to this week counts the sets you already did; the usual plan comes back the next Monday, and Today has a button to go back to it sooner.

Answers come from an open model (DeepSeek V4 Flash) on [DeepInfra](https://deepinfra.com), through a small Cloudflare Worker in `worker/`. The Worker keeps the API key off the phone, accepts only this site and your access code, allows 10 requests a minute per address, and caps each answer at 700 tokens. DeepInfra [says](https://docs.deepinfra.com/account/data-privacy) inference inputs are not stored. Hosting stays free; each answer costs well under a tenth of a cent in DeepInfra fees.

The coach remembers. After each answer it updates a short list of lasting notes (an injury, a schedule limit, a preference), and it reads them before every answer. You can see and forget them in Settings. The chat itself is saved too, so it survives a reload and moves with your backup. The notes are kept to 40, the chat to the last 1,000 messages.

Cloud backup uses the same Worker. The app encrypts all its data on the phone (AES-256-GCM, with a key made from your access code by PBKDF2 at 600,000 rounds) and stores it in Workers KV. The Worker can store it but cannot read it. The app backs up 15 seconds after a change and when it goes to the background. On a new phone, enter the same access code and everything comes back. If two phones were used apart, their workouts, notes and chats are merged; settings and plan come from whichever changed last. Keep the access code in a password manager: without it the backup cannot be opened.

To run your own coach:

1. `cd worker && npm install && npx wrangler login`
2. `npx wrangler deploy` and note the `workers.dev` address it prints.
3. `npx wrangler secret put DEEPINFRA_API_KEY`, then `npx wrangler secret put COACH_CODE` with a long phrase of your choice.
4. `gh variable set COACH_URL --body https://<your-worker>.workers.dev/coach`, then run the Pages workflow again.
5. For cloud backup: `npx wrangler kv namespace create BACKUPS`, paste the id it prints into the `[[kv_namespaces]]` block at the end of `worker/wrangler.toml`, uncomment it, and run `npx wrangler deploy` again.
6. On your phone, open the Coach tab and enter the same access code. It stays on the phone and is never part of a backup.

## Install on a phone

- iPhone: open the site in Safari, tap Share, then Add to Home Screen.
- Android: open the site in Chrome and tap Install app.

Data lives in that phone's browser storage, and in the encrypted cloud backup once an access code is set. Phones can clear website data, so without cloud backup, export a backup file from Settings every week or two.

## Credits

Icons are drawn after [Lucide](https://lucide.dev/license) (ISC licence). The rest timer ring, number counters, confetti, fade-in and button shimmer are rewrites of [Magic UI](https://github.com/magicuidesign/magicui/blob/main/LICENSE.md) components (MIT licence) in Leptos and plain CSS. They all stand still when the phone asks for reduced motion.

## Licence

MIT. See [LICENSE](LICENSE).
