# Evidence

Everything here was made on real Virtax. Nothing was edited afterwards.

## `live/`: planted failures, sealed ones, and the self-test

From one job of the workflow [`live`](../.github/workflows/live.yml),
[run 52569053876](https://github.com/himanshu-systems/Virtax/actions/runs/52569053876), of commit `6c467e7`, on 29 December 2026.

| File | What it is |
|---|---|
| `<run>/journal.jsonl` | every event of a run, as it happened: each save with its Point, each message, each try, each gate |
| `<run>/report.html` | the page of that run. It is one file: download it and open it |
| `selftest.json`, `selftest/` | T01 to T10, what each saw, and their journals |
| `challenge.json` | the three sealed rounds |
| `tally.html`, `tally.md`, `tally.json` | all runs counted together |

The runs `split-…` and `quiet-…` also have the controls: the same right code with only the files, only the disk, and the whole Point.

## Check it

The pages and the tally are made from the journals and nothing else. Make them again and compare:

```sh
cargo run --release -p tp -- report evidence/live/split-1da550
cargo run --release -p tp -- --runs evidence/live tally
git status evidence        # nothing has changed
```

A seal is the sha-256 of the words that were told after the diagnosis:

```sh
printf '%s' 'split seed 0xb45636793915ded8 salt f20e3edb647d08f4' | sha256sum
# 728c6642e0b111c65f02df8d98398e7cc4597a6b14491bd29e37d135fd49a75d
```

The job printed its journals, packed, at the end of its log. Whoever is signed in to GitHub can download that log and compare:
`lab/records.sh unpack <log> <directory>`.
