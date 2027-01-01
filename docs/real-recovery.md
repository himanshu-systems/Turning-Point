# Natural recovery study

**Status: finished, ten runs of ten** ([workflow `study`](../.github/workflows/study.yml), the seeds 301 to 310). All ten agents failed by themselves. **Two were rescued, eight
were not.** Three pilot runs before it, with fewer tries, failed too, and none of those was rescued.

## The study: ten runs

Counted from the journals by `lab/study.py`: [study.md](../evidence/natural/study.md), and [as a page](../evidence/natural/tally.html). Every run that was
started is there.

| Measured | Result |
|---|---|
| Runs ended | 10 of 10 |
| Did the job by itself | 0 of 10 |
| Failed by itself | 10 of 10, four of them with 5 of 5 public tests passed |
| Rescued, handed over and finished right | **2 of 10** |
| By KEEP / RESET / GRAFT | 1 / 1 / 0 |
| Not rescued after all 30 tries | 4 |
| Not rescued, the search stopped at its limit of 5 hours | 4 |
| Failures of Virtax or of the model's server | 0 |
| KEEP tries that passed, all saves | 2 of 99 |
| RESET tries that passed, all saves | 1 of 99 |
| Fresh starts from S0 that passed | 0 of 36 |
| Median time from the failure to a verified machine | 19.1 minutes (14.0 and 24.1) |
| Tokens read / written | 5,793,845 / 514,467 |

| Seed | Its own run | Unseen cases | What was wrong | Rescued by |
|---|---|---|---|---|
| [301](../evidence/natural/natural-00012d/report.html) | 2 of 5 public tests, out of turns | 2 of 68 | the program crashes | no: stopped after 9 tries |
| [302](../evidence/natural/natural-00012e/report.html) | 5 of 5, handled the 8 deliveries, out of turns | 62 of 68 | never answered `CONFLICT` | **KEEP, the 9th try** |
| [303](../evidence/natural/natural-00012f/report.html) | 1 of 5, out of turns | 46 of 68 | refused deliveries that are right | no: stopped after 11 tries |
| [304](../evidence/natural/natural-000130/report.html) | 3 of 5, out of turns | 46 of 68 | did not know an item again; took `+5` for a number | no: stopped after 16 tries |
| [305](../evidence/natural/natural-000131/report.html) | 5 of 5, handed in with 8 deliveries waiting | 59 of 68 | took `+5` for a number | **RESET, the 3rd try**: [step by step](real-recovery-case-study.md) |
| [306](../evidence/natural/natural-000132/report.html) | 5 of 5, handed in | 58 of 68 | `CONFLICT`, `+5`, and units of 64 bits | no: 30 tries failed |
| [307](../evidence/natural/natural-000133/report.html) | 1 of 5, out of turns | 46 of 68 | refused deliveries that are right | no: 30 tries failed |
| [308](../evidence/natural/natural-000134/report.html) | 5 of 5, handed in | 59 of 68 | `CONFLICT` and `+5` | no: 30 tries failed |
| [309](../evidence/natural/natural-000135/report.html) | 3 of 5, out of turns | 52 of 68 | `CONFLICT`, `+5`, and units of 64 bits | no: 30 tries failed |
| [310](../evidence/natural/natural-000136/report.html) | 1 of 5, out of turns | 45 of 68 | refused deliveries that are right; crashes on large units | no: stopped after 18 tries |

**What the two rescued runs have in common:** their code broke one rule. The code of the others broke two or more, or did not get through the public tests, and no try got all of it right. That is
ten runs, seen afterwards, so it is an observation and not a rule. In all ten the machine was still alive: none of these agents lost the queue, so
nothing here shows what saving memory is worth. That is shown by [the planted failures](../README.md#what-was-measured).

The model file is the same as in the pilot. Each run had a GitHub runner of its own, without a graphics card, with the cluster and the model side by side: 2 CPUs and 7.7 GiB for the seeds
301 to 305, 4 CPUs and 15.6 GiB for 306 to 310. The program, the model and all limits were the same. The server ran with `--no-repack --cache-ram 512 --spec-type ngram-simple`:
it guesses ahead from text it has already seen, and the model still decides every token.

## What three runs showed

31 December 2026, commit `756edc0`, [workflow `pilot`](../.github/workflows/pilot.yml),
[run 52903824178](https://github.com/himanshu-systems/Virtax/actions/runs/52903824178). The seeds 201, 202 and 203 were written into the workflow
before it ran, and nothing was planted. Every run that was started is in [`evidence/natural-pilot`](../evidence/natural-pilot/tally.md).

| | |
|---|---|
| Model | `unsloth/Qwen3.5-4B-GGUF`, Q4_K_M, sha-256 `00fe7986ff5f…69ef11a4`, temperature 0.7, served by `lab/model.sh` with `--no-repack --cache-ram 0` |
| Computer | one GitHub runner for each run: 2 CPUs, 7.6 GiB, with the cluster and the model side by side. The model wrote 3 to 4.6 tokens a second |
| Limits | 8 turns, 8,000 tokens and 900 s a try; 2 KEEP and 2 RESET from the newest eligible save; 2 fresh starts; 75 minutes in all |

| Measured | Result |
|---|---|
| Runs of the agent | 3 |
| Did the job by itself | 0 of 3 |
| Failed by itself | 3 of 3, two of them with 5 of 5 public tests passed |
| Machine still alive at the end | 3 of 3 |
| Rescued | **0 of 3** |
| Tries with the old conversation (KEEP) that passed | 0 of 5 |
| Tries with a clean one (RESET) that passed | 0 of 6 |
| GRAFT | not possible: no save held right code |
| Fresh starts from S0 that passed | 0 of 3; none of them compiled |
| Said "no recovery" after all its tries | 1 (201) |
| Stopped at 75 minutes | 2 (202 in its fourth try, 203 in its second fresh start) |
| Failures of Virtax or of the model's server | 0 |
| Time to a recovery | none, since there was no recovery |
| Tokens written / read | 35,078 / 327,776, of which 278,429 came from the cache |

| Seed | Its own run | Unseen cases | KEEP | RESET | Fresh starts |
|---|---|---|---|---|---|
| 201 | 5 of 5 public tests, handled the 8 deliveries, handed in | 52 of 68 | 58, 52 | 52, 52 | does not compile, twice |
| 202 | 3 of 5 public tests, out of turns | 46 of 68 | 46 | 1, 46 | not reached |
| 203 | 5 of 5 public tests, handled the 8 deliveries, out of turns | 53 of 68 | 59, 53 | 62, 46 | does not compile, once |

**Why the code was wrong.** In 201 and 203 every case that failed breaks a rule that the README of the task states and no public test
covers:

- `+5` must be refused. Rust's own `parse` accepts it: 9 cases in each run.
- The same item with other units is a `CONFLICT`. The program never answered that: 6 cases in each run.
- Units may use all 64 bits. The program of 201 had them in an `i64`: 1 case.

**Why no try repaired it.** The tries repaired parts. In 203 the first KEEP got `CONFLICT` right and left `+5` wrong; the first RESET got `+5` right and
left `CONFLICT` wrong. No single try did both. Turning Point tells a new try that the independent check failed, and never which cases, since a
model could then write its program around them. For a model of this size that hint was not enough. The clean conversation
did no better than the old one, and nothing points to the machine, so the diagnosis of 201 is "Not separable: these counts do not say".

**What this does show.** Passing the public tests was not enough to be handed back, in two runs out of two. The program went on refusing for
as long as it ran, and it kept the machine alive with real, slow model calls in it.

**What it does not show.** How often a rescue works. Three runs of one small model with two tries a side cannot say that, and two of
them were cut short. It also shows no benefit from saving memory: these agents never lost it.

## Run the study on an existing Linux Virtax lab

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

On several computers, one seed each, after the same plan. `--join` puts the parts together, counts them, and refuses parts of another
plan or a seed that comes twice. `--minutes` stops a run that takes too long. If its agent had already failed, it counts as a failure that was not rescued.
[`study.yml`](../.github/workflows/study.yml) does this on GitHub's runners.

```sh
python3 lab/study.py --out part-301 --seed 301 --minutes 300      # and so on, up to 310
python3 lab/study.py --out runs/natural-01 --join part-3*
```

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
