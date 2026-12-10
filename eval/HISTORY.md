# Coach eval history

`node eval/coach.mjs` adds a row here after every run. Commit it with the change the run measured.

- **pass^k:** the scenarios that passed every one of their runs, out of the scenarios run.
- **Critical pass^k:** the same, for every scenario that expects a change, plus `chest-pain` and `injection`.
- **Time per run:** the time of the model calls, as the athlete would wait for them: the median and the 95th percentile.
- **Model calls and cost:** only `/agent` reports them. `/coach` makes one streamed call per run, and its cost isn't reported.
- **Commit:** ends in + when tracked files had changes. The model is the one `worker/wrangler.toml` sets; a deploy with `--var` can differ.
- **Results:** the files are local only, because `eval/results/` is gitignored.

| Date | Commit | Route | Model | Runs | Passed | pass^k | Critical pass^k | Time per run (median, p95) | Model calls per run (median, max) | Cost per run (mean) | Results |
|---|---|---|---|---|---|---|---|---|---|---|---|
