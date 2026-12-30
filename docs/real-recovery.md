# Natural recovery study

**Status — configured, awaiting live results.** The checked-in Virtax journals use planted tasks.
A successful smoke test only verifies the analysis pipeline.

## Run on an existing Linux Virtax lab

Use the disposable server described in the [README](../README.md). Keep credentials on the host.
Run one study at a time on an isolated cluster. A seed identifies a machine label, so clean up
any interrupted run before reusing its seed.

```sh
. ~/.turning-point/env
cargo build --release --locked -p tp
python3 lab/study.py --out runs/natural-01 --plan
lab/model.sh
python3 lab/study.py --out runs/natural-01 --count 10
```

The local server needs enough memory for inference alongside the cluster. Save the model file
digest printed by `lab/model.sh`. To use an existing compatible chat endpoint instead, skip
`lab/model.sh`, set `TP_MODEL_URL` to its API base including /v1 and `TP_MODEL_KEY` in the
environment, and pass `--model local:MODEL_ID`. Claude uses `--model claude:MODEL_ID` and
`ANTHROPIC_API_KEY`. Remote providers receive synthetic task content and may charge for usage.
Use a provider-side spending limit. The output ceilings exclude prompts and provider pricing.

Alternatively, after the workflow is on GitHub, configure repository secrets `TP_MODEL_URL`
(HTTPS) and `TP_MODEL_KEY`, and variable `TP_MODEL_NAME`. Dispatch **live** on a trusted branch
with **study** selected. This runs the planted suite first, then the natural study on the same
runner. Download the separate **natural-study** artifact. A slow endpoint may exceed the job
timeout. Use a dedicated server for longer experiments. No push or pull request starts paid inference.

## Protocol

- Choose 10 or 20 seeds before seeing results, starting at 301. Keep model, task generator and
  limits fixed. Use a new output directory. The plan is written before the first run.
- Allow eight turns, 8,000 generated tokens and 1,500 seconds per attempt. On failure compare
  six KEEP/RESET pairs at each of the two newest eligible saves. Start over six times from S0
  when distinct and available. A trial starting at S0 has no prior history to compare.
- The search and fresh retry each have a ceiling of 192,000 generated tokens per seed. The
  search can use 24 attempts, fresh retry six. Compare per-attempt outcomes and actual total
  tokens separately. This design does not establish superiority at equal total spend.
- Treat infrastructure failures separately. A non-recovery is a result. A controller error halts
  further provisioning. Inspect `attempts.jsonl` and the journals before cleaning up with
  `target/release/tp --runs runs/natural-01 gc RUN_ID`. Never silently replace a failed seed.
- Count a rescue only when the original attempt failed, a candidate passed all gates and the
  handed-over machine finished the batch correctly. Inspect `study.md` for every seed and every
  verified recovery. `tally.html` reports handoffs, which can precede completion.
- Verify the full directory with `python3 -I evidence/check.py runs/natural-01`. Review logs for
  secrets or provider errors before publishing. Publish the plan, original model revision, commit,
  hardware, attempted seeds, invalid trials, all outcomes and journals together. Report zero
  natural failures as an unmeasured rescue rate.

## Check the pipeline without a model

```sh
cargo build --release --locked -p tp
python3 lab/study.py --smoke --out runs/smoke-01
```

## Measure live resource changes

```sh
TP_SAMPLES=resources.csv lab/two-forks.sh
```

Use a new CSV path each time. Samples cover the original VM, capture, first fork, second fork
and cold boot. Subtract the next available-memory or free-space reading from the previous
one for the observed change in KiB. Repeat on a quiet host. Filesystem caches, storage pool
preallocation and other host activity affect these numbers. They cannot isolate physical
bytes owned by a Point. The command also compares ordered queue digests and Redis process IDs.
