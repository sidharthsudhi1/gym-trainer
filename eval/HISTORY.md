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
