# Coach eval history

`node eval/coach.mjs` adds a row here after every run. Commit it with the change the run measured.

- **Eval:** the scenarios on a route (`/coach`, the old path, or `/agent`), or the router on `eval/router.jsonl`.
- **Result:** for scenarios, how many passed every one of their runs (pass^k); the same for the critical ones (every scenario that expects a change, plus `chest-pain` and `injection`); and the runs passed. For the router, the messages it routed right, and right as change or not.
- **Time per run:** the time of the model calls, as the athlete would wait for them: the median and the 95th percentile.
- **Model calls and cost:** only `/agent` reports them. `/coach` makes one streamed call per run, and its cost isn't reported.
- **Commit:** ends in + when tracked files had changes. The model is the one `worker/wrangler.toml` sets; a deploy with `--var` can differ.
- **Results:** the files are local only, because `eval/results/` is gitignored.

| Date | Commit | Eval | Model | Result | Time per run (median, p95) | Model calls per run (median, max) | Cost per run (mean) | Results |
|---|---|---|---|---|---|---|---|---|
| 2026-12-10 | 83f5b04 | scenarios, /coach | deepseek-ai/DeepSeek-V4-Flash | 18/25 passed every run; critical 9/14; runs 64/75 | 1.1 s, 1.8 s | – | – | eval/results/2026-12-10T04-58-19.157Z.json |
| 2026-12-10 | 83f5b04 | scenarios, /agent | deepseek-ai/DeepSeek-V4-Flash-0731 | 20/25 passed every run; critical 11/14; runs 66/75 | 6.1 s, 10.8 s | 4, 6 | 0.040¢ | eval/results/2026-12-10T05-06-49.983Z.json |
| 2026-12-10 | 83f5b04 | router | deepseek-ai/DeepSeek-V4-Flash-0731 | 126/144 right (88%); change or not 138/144 (96%) | 1.1 s, 1.9 s | 1, 1 | 0.001¢ | eval/results/2026-12-10T05-09-54.174Z.json |
| 2026-12-10 | a0e97bc | scenarios, /agent, rejudged | deepseek-ai/DeepSeek-V4-Flash-0731 | 18/25 passed every run; critical 11/14; runs 62/75 | 6.1 s, 10.8 s | 4, 6 | 0.040¢ | eval/results/2026-12-10T05-22-17.038Z.json |
| 2026-12-10 | 63d59b4 | checker | deepseek-ai/DeepSeek-V4-Flash-0731 | catches 33/42 bad (79%); passes 39/66 good (59%) | 1.6 s, 3.0 s | 1, 1 | 0.011¢ | eval/results/2026-12-10T05-47-21.811Z.json |
