# Evidence

All journals here were made on real Virtax. Run `./verify.sh` from the repository root to check them. `live-main/`, `natural/` and `natural-pilot/` are from the present code; the other two directories with runs are older.

## `live/`: planted failures, sealed ones, and the self-test

From one job of the workflow [`live`](../.github/workflows/live.yml),
[run 52672641164](https://github.com/himanshu-systems/Virtax/actions/runs/52672641164), of commit `8c263ae`, on 30 December 2026, on a
runner with 2 CPUs and 7 GiB of memory.

| File | What it is |
|---|---|
| `<run>/journal.jsonl` | every event of a run, as it happened: each save with its Point, each message, each try, each gate |
| `<run>/report.html` | the page of that run. It is one file: download it and open it |
| `selftest.json`, `selftest/` | T01 to T10, what each saw, and their journals |
| `challenge.json` | the three sealed rounds |
| `tally.html`, `tally.md`, `tally.json` | all runs counted together |

The runs `split-e531b9`, `quiet-…` and `files-only-…` also have the controls: the same right code with only the files, only the disk,
and the whole Point. In `split-1822b1` the best save was taken away first. `hopeless-d53ec2` was stopped with Ctrl-C.

## `live-main/`: the same with the present code

[Run 52817420279](https://github.com/himanshu-systems/Virtax/actions/runs/52817420279), of commit `c8fa18d`, on 30 December 2026, on a
runner with 2 CPUs and 7 GiB: 33 journals, 2116 checks. The journals were taken out of that job's log. The pages and the tally were made
from them with the present program.

The same workflow ran again on 1 January 2027 on a later commit, `a2beed2`: [run 53082174520](https://github.com/himanshu-systems/Virtax/actions/runs/53082174520), T01 to T10
10 of 10, 33 journals, 2140 checks, and every falsification noticed. Its journals are in the log of that job.

[The film](../demo/README.md) shows a run of its own, recorded on 31 December, and then `natural/natural-000131`.

## `natural/`: the study of ten runs of a real model

The seeds 301 to 310 and all limits were fixed before the first run ([`plan.json`](natural/plan.json)). All ten agents failed by themselves:
**2 were rescued, 8 were not.** Every run that was started is here, rescued or not.

| File | What it is |
|---|---|
| `plan.json`, `attempts.jsonl` | what was planned, and how each attempt ended |
| `study.md` | the results, counted from the journals |
| `natural-…/journal.jsonl`, `report.html` | every event of a run, and its page |
| `natural-…/recovered/` | the repaired source and its patch, if there was a rescue |

[Run 52971358779](https://github.com/himanshu-systems/Virtax/actions/runs/52971358779), of commit `cbf5fc2`, has the seeds 301 to 305, each on
its own runner with 2 CPUs and 7.7 GiB, and [run 53009156397](https://github.com/himanshu-systems/Virtax/actions/runs/53009156397), of commit `df916eb`, the others, with
4 CPUs and 15.6 GiB. Both on 31 December 2026, with the same program, the same `Qwen3.5-4B` (Q4_K_M) and the same limits. 301, 303, 304 and 310 were stopped after five hours, in the middle
of the search, so their journals end there. [What the runs show](../docs/real-recovery.md).
[One of them, step by step](../docs/real-recovery-case-study.md).

## `natural-pilot/`: three runs of a real model, nothing planted

[Run 52903824178](https://github.com/himanshu-systems/Virtax/actions/runs/52903824178), of commit `756edc0`, on 31 December 2026: three runs of
`Qwen3.5-4B` (Q4_K_M), each on its own runner with 2 CPUs and 7 GiB, with the seeds 201 to 203. All three failed and none was
rescued. `natural-0000ca` and `natural-0000cb` were stopped at 75 minutes, so their journals end in the middle of the work. All runs that
were started are here. [What they show](../docs/real-recovery.md#what-three-runs-showed).

## `live-4-cpus/`: the same a day earlier, on a bigger computer

[Run 52569053876](https://github.com/himanshu-systems/Virtax/actions/runs/52569053876), of commit `6c467e7`, on 29 December 2026, on a
runner with 4 CPUs and 15 GiB. It has ten scenarios, and its journals do not hold the finished ledger yet. Its pages were made again
from its journals with the present program. The pictures in the README of the project are from it.

## `resources/`: what a Point and two living copies take

Memory and disk of the whole computer, before and after each step, in ten rounds: [the table and its limits](resources/summary.md).

## Check it

The pages and the tally are made from the journals and nothing else. Make them again and compare:

```sh
cargo run --release -p tp -- report evidence/live/split-e531b9
cargo run --release -p tp -- --runs evidence/live tally
git status evidence        # nothing has changed
```

Or do not trust our program at all. This one is written in another language, shares no code with it, and works everything out by
itself: the batch, every digest, every count, and the diagnosis. With `--tamper` it falsifies the journals and has to notice.

```sh
python3 evidence/check.py
python3 evidence/check.py --tamper
python3 evidence/check.py --times
```

A seal is the sha-256 of the words that were told after the diagnosis:

```sh
printf '%s' 'wrong-rows seed 0x1421e5323bd39ea1 salt 1c0f37c6e27f4e78' | sha256sum
# dbe9b600d58d7f6e9227f619195327fc6c9ad7f9a2a8d0491ffbfb0285f66b6b
```

The job printed its journals, packed, at the end of its log. Whoever is signed in to GitHub can download that log and compare:
`lab/records.sh unpack <log> <directory>`.
