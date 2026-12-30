# Evidence

The archived journals were generated on real Virtax before the latest recovery and study changes. Run `./verify.sh` from the repository root to check them. The new live study has no published results yet.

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

The runs `split-1822b1`, `quiet-…` and `files-only-…` also have the controls: the same right code with only the files, only the disk,
and the whole Point. In `split-e531b9` the best save was taken away first. `hopeless-d53ec2` was stopped with Ctrl-C.

## `live-4-cpus/`: the same a day earlier, on a bigger computer

[Run 52569053876](https://github.com/himanshu-systems/Virtax/actions/runs/52569053876), of commit `6c467e7`, on 29 December 2026, on a
runner with 4 CPUs and 15 GiB. It has ten scenarios, and its journals do not hold the finished ledger yet. Its pages were made again
from its journals with the present program. The pictures in the README of the project are from it.

## Check it

The pages and the tally are made from the journals and nothing else. Make them again and compare:

```sh
cargo run --release -p tp -- report evidence/live/split-1822b1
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
