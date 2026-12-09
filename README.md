# Next Set

An offline-first workout app (PWA) written in Rust. It builds a weekly training plan from the research on muscle growth and strength, starts each workout with a warm-up, logs your sets with a rest timer, shows how to do every exercise, and tracks weekly volume per muscle. No account and no running cost: your data stays on your phone, with an optional encrypted backup through your own coach server.

**Live:** [sidharthsudhi1.github.io/next-set](https://sidharthsudhi1.github.io/next-set/). Add it to your home screen and it works offline.

- Weights are in kilograms only.
- The AI coach is optional. Everything else works without it.
- This is a personal project, shared as is. Issues and pull requests are welcome, but there is no promise of support.
- The app gives general training guidance. It is not medical advice: check with a doctor or physio before you train with an injury or a health condition.

## What it looks like

The screenshots show a sample lifter in week 4 of a 6-week block, building muscle on 4 days a week with 60-minute sessions, after 10 weeks of training.

<table>
  <tr>
    <td align="center" width="25%"><img src=".github/screenshots/today.png" alt="Today screen: next session Upper B, first lift 30 kg for 8 reps, with session time, exercises and sets"><br><b>Today</b><br>The next session and its first lift, with the weights already worked out.</td>
    <td align="center" width="25%"><img src=".github/screenshots/warm-up.png" alt="Workout open with the warm-up first: easy cardio, arm circles, incline push-ups and arm swings, about 8 minutes"><br><b>Warm-up first</b><br>About 8 minutes, picked from the day's lifts.</td>
    <td align="center" width="25%"><img src=".github/screenshots/logging.png" alt="Logging sets: two sets ticked, a 2:00 rest timer, and last time's numbers beside each set"><br><b>Log and rest</b><br>Tick a set and the rest timer starts. Last time's numbers sit beside each set.</td>
    <td align="center" width="25%"><img src=".github/screenshots/how-to.png" alt="How to do it sheet for the incline dumbbell press: demo video area, three form cues and the muscles worked"><br><b>How to do it</b><br>Form cues and a demo video for every exercise.</td>
  </tr>
  <tr>
    <td align="center"><img src=".github/screenshots/program.png" alt="Program screen: training week 4 of 6, week 6 is the deload, and a check that every muscle gets 10 or more sets twice a week"><br><b>Program</b><br>Where you are in the block, and when the deload comes.</td>
    <td align="center"><img src=".github/screenshots/volume.png" alt="Weekly volume table: hard sets per muscle against a target of 10, each trained twice a week"><br><b>Weekly volume</b><br>Hard sets per muscle against your target.</td>
    <td align="center"><img src=".github/screenshots/progress.png" alt="Progress overview: 2 of 4 this week, a 10-week streak, 38 workouts and a workouts-per-week chart"><br><b>Progress</b><br>Workouts per week against the plan.</td>
    <td align="center"><img src=".github/screenshots/lifts.png" alt="Lifts list with estimated maxes, such as back squat 120 kg over 10 workouts"><br><b>Lifts</b><br>Estimated max for every lift you've done.</td>
  </tr>
</table>

The demo video area is blank in these screenshots. In the app it plays a short YouTube clip.

The AI coach (optional, see below):

<table>
  <tr>
    <td align="center" width="33%"><img src=".github/screenshots/coach-question.png" alt="Coach answering whether to train to failure on every set: no, stopping 0 to 3 reps short works as well, citing Refalo 2023"><br><b>Ask anything</b><br>Answers stay within the app's rules and cite the research.</td>
    <td align="center" width="33%"><img src=".github/screenshots/coach-swap-before.png" alt="Coach proposing to swap back squat for leg press after a sore knee, showing the plan before the change with back squat in Lower A"><br><b>Sore knee: before</b><br>The coach suggests a swap and shows the plan as it is now.</td>
    <td align="center" width="33%"><img src=".github/screenshots/coach-swap-after.png" alt="The same proposal showing the plan after the change, with leg press in Lower A"><br><b>Sore knee: after</b><br>The plan with the swap. Nothing changes until you tap Apply.</td>
  </tr>
</table>

## Use it

You don't need to set anything up. Open the live link on your phone and add it to your home screen:

- iPhone: open the site in Safari, tap Share, then Add to Home Screen.
- Android: open the site in Chrome and tap Install app.

Your data lives in that phone's browser storage. Phones can clear website data, so export a backup file from Settings every week or two, or set up cloud backup (part of the coach, below).

The live site's coach belongs to its author and needs their access code. To use the coach and cloud backup yourself, make your own copy and add your own coach.

## Make your own copy

Everything below happens in a web browser. You need a free [GitHub](https://github.com/signup) account. You don't need to install anything.

1. Open [this repository](https://github.com/sidharthsudhi1/next-set) and click **Fork**, then **Create fork**.
2. In your fork, open the **Actions** tab and click **I understand my workflows, go ahead and enable them**.
3. Open **Settings**, then **Pages** in the left menu. Under **Build and deployment**, set **Source** to **GitHub Actions**.
4. Open the **Actions** tab, click **Deploy to GitHub Pages** on the left, then **Run workflow**, then the green **Run workflow** button.
5. Wait for the run to show a green tick, about 5 minutes. Your app is now live at `https://<your-github-username>.github.io/next-set/`.

Your copy rebuilds itself whenever its `main` branch changes. To get later updates from this repository, open your fork on GitHub and click **Sync fork**.

## Add the AI coach (optional)

The coach also gives you encrypted cloud backup. You need three free accounts: GitHub (from above), [Cloudflare](https://dash.cloudflare.com/sign-up) and [DeepInfra](https://deepinfra.com). DeepInfra charges per answer, well under a tenth of a cent each. Do these steps in order.

**1. Get a DeepInfra key.** Sign in to DeepInfra, add a payment method if asked, and create an API key. Copy it somewhere safe for step 4.

**2. Let your site call your coach.** In your fork on GitHub, open the `worker` folder, then `wrangler.toml`. Click the pencil icon to edit it. On the `ALLOWED_ORIGINS` line, replace `sidharthsudhi1` with your GitHub username. Click **Commit changes**.

**3. Create the coach on Cloudflare.** In the Cloudflare dashboard, open **Workers & Pages**, click **Create**, and choose to import a repository. Connect your GitHub account when asked, and pick your fork. In the build settings, set **Root directory** to `worker`, then deploy. Cloudflare creates the backup storage by itself. When it finishes, copy your coach's address. It looks like `https://gym-trainer-coach.<your-name>.workers.dev`.

**4. Add your two secrets.** In Cloudflare, open your coach (**gym-trainer-coach**), then **Settings**, then **Variables and Secrets**. Add two values, each with type **Secret**:

- `DEEPINFRA_API_KEY`: the key from step 1.
- `COACH_CODE`: an access code you make up, such as a long phrase. Save it in a password manager. Without it, nobody can open your cloud backup, including you.

**5. Point your app at your coach.** In your fork on GitHub, open **Settings**, then **Secrets and variables**, then **Actions**. Open the **Variables** tab and click **New repository variable**. Set the name to `COACH_URL` and the value to your coach's address with `/coach` on the end, for example `https://gym-trainer-coach.<your-name>.workers.dev/coach`. Then run the workflow again, as in step 4 of "Make your own copy".

**6. Sign in on your phone.** Open your app, go to the Coach tab, and enter the same access code. It stays on the phone and is never part of a backup.

Cloudflare redeploys your coach whenever your fork changes, and keeps your secrets.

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

## How to do each exercise

Every exercise and warm-up move has written form cues and one short demo video, under How to do it. The videos are embedded from YouTube in privacy-enhanced mode (`youtube-nocookie.com`). They load only while How to do it is open, so YouTube sees nothing from the app until you open one. Nothing else in the app goes to a third party, apart from the coach if you set it up.

## AI coach

The Coach tab answers questions about your training, reviews a finished workout, runs a weekly check-in and explains the next session's weights. It sees your settings, plan, this session's targets, this week so far and your recent workouts, and is told to stay within the rules above. The weights and reps themselves still come from the rules engine, not the model.

When your week goes off plan, tell the coach ("only two days left this week", "hotel gym with dumbbells", "my knee hurts on squats"). It can propose one change: the rest of this week only, the plan for good, a swap, a deload or a new block. The app checks the change, makes the new sessions with the same rules, and shows them before and after with the weekly sets that change. Nothing changes until you tap Apply. A change to this week counts the sets you already did; the usual plan comes back the next Monday, and Today has a button to go back to it sooner.

Answers come from an open model (DeepSeek V4 Flash) on [DeepInfra](https://deepinfra.com), through a small Cloudflare Worker in `worker/`. The Worker keeps the API key off the phone, accepts only your site and your access code, allows 60 requests a minute per address, and caps each answer at 700 tokens. DeepInfra [says](https://docs.deepinfra.com/account/data-privacy) inference inputs are not stored. Hosting stays free; each answer costs well under a tenth of a cent in DeepInfra fees.

The coach remembers. After each answer it updates a short list of lasting notes (an injury, a schedule limit, a preference), and it reads them before every answer. You can see and forget them in Settings. The chat itself is saved too, so it survives a reload and moves with your backup. The notes are kept to 40, the chat to the last 1,000 messages.

Cloud backup uses the same Worker. The app encrypts all its data on the phone (AES-256-GCM, with a key made from your access code by PBKDF2 at 600,000 rounds) and stores it in Workers KV. The Worker can store it but cannot read it. The app backs up 15 seconds after a change and when it goes to the background. On a new phone, enter the same access code and everything comes back. If two phones were used apart, their workouts, notes and chats are merged; settings and plan come from whichever changed last. Keep the access code in a password manager: without it the backup cannot be opened.

## For developers

### Layout

```
engine/   Pure Rust: exercise catalogue, plan generator, volume, workout log, backup format
app/      Leptos UI compiled to WebAssembly with Trunk, plus manifest, service worker, icons
worker/   Cloudflare Worker that relays coach questions to DeepInfra and stores the encrypted backup
e2e/      Playwright browser tests
```

All training logic lives in `engine`, so it is tested natively with `cargo test` and no browser.

### Build and run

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

### Tests

```sh
cargo test -p engine          # rules: unit tests, every settings combination, edge cases
cd e2e && npm install && npx playwright install chromium webkit
npm run build && npm test     # app in Android Chrome and iPhone Safari engines
cd ../worker && npm test      # coach proxy: origin, access code, limits, forwarding, notes, backup storage
```

The browser suite covers planning, logging, the rest timer, workout summaries and records, progress, backup and import, coach notes and chat history, encrypted cloud backup and merging two phones, offline use, updates, a subpath deploy, accessibility (axe, WCAG 2.1 AA), reduced motion, small screens, two open copies, memory and two years of history on a slowed CPU.

### Deploy elsewhere

`app/dist` is a plain static site, so any free static host works (Cloudflare Pages, GitHub Pages, Netlify). They all serve HTTPS, which the service worker needs. If the site lives under a subpath, such as a GitHub Pages project site, build with `trunk build --release --public-url /<repo-name>/`.

This repo deploys itself to GitHub Pages. On every push to `main`, [`.github/workflows/pages.yml`](.github/workflows/pages.yml) runs the rules tests, builds with `--public-url /next-set/` and publishes `app/dist`. Pull requests run the same build without publishing.

### Coach from the terminal

Instead of the Cloudflare dashboard, you can deploy the Worker with Node.js:

```sh
cd worker && npm install && npx wrangler login
npx wrangler deploy                          # creates the backup storage on the first deploy
npx wrangler secret put DEEPINFRA_API_KEY
npx wrangler secret put COACH_CODE
gh variable set COACH_URL --body https://<your-worker>.workers.dev/coach
```

The first deploy may write the new namespace id into `wrangler.toml`. You don't need it there, so discard that change rather than commit it.

## Credits

Icons are drawn after [Lucide](https://lucide.dev/license) (ISC licence). The rest timer ring, number counters, confetti, fade-in and button shimmer are rewrites of [Magic UI](https://github.com/magicuidesign/magicui/blob/main/LICENSE.md) components (MIT licence) in Leptos and plain CSS. They all stand still when the phone asks for reduced motion.

Demo videos are embedded from YouTube, mostly from Renaissance Periodization's exercise library and otherwise from other coaches' form tutorials. They belong to their creators and are not covered by this project's licence. The app links to them and does not copy them.

Animations use [anime.js](https://animejs.com) (MIT licence, `app/vendor/anime.LICENSE.md`). Numbers and headings use [Barlow Condensed](https://fonts.google.com/specimen/Barlow+Condensed) (SIL Open Font Licence, `app/fonts/OFL.txt`).

## Licence

MIT. See [LICENSE](LICENSE).
