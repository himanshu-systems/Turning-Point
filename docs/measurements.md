# Measurements

The times and sizes behind the README, all on real Virtax 0.1.26, on a cluster of one node that [`lab/up.sh`](../lab/up.sh) made of a GitHub runner. The journals they come from are in
[`evidence/`](../evidence/README.md).

## What Virtax took for it

Three jobs, on 29 and 30 December 2026, as middle value / slowest (how often). `python3 evidence/check.py --times <directory>` works it
out again from the journals. Two of the jobs had the same kind of runner, and still differ a lot:

| | 2 CPUs, 7 GiB, [present code](../evidence/live-main/tally.md) | 2 CPUs, 7 GiB, [earlier that day](../evidence/live/tally.md) | 4 CPUs, 15 GiB, [a day earlier](../evidence/live-4-cpus/tally.md) |
|---|---|---|---|
| A save after an action, until it is kept for good | 111 / 161 ms (56) | 89 / 124 ms (56) | 60 / 90 ms (43) |
| The first save of a machine, which has all of its memory in it | 2.9 / 3.4 s (17) | 7.8 / 8.1 s (17) | 3.1 / 3.2 s (14) |
| A living copy, until it answers as itself | 642 / 969 ms (169) | 376 / 443 ms (145) | 255 / 282 ms (122) |
| A machine from the image, until it answers | 1.5 / 1.7 s (36) | 1.3 / 1.4 s (36) | 1.2 / 1.3 s (30) |

## What a living copy takes

About 7 MiB of memory each, right after it woke. Booting the same disk cold took 135 MiB. Middle values of
ten rounds with 2 CPUs, on a computer that did nothing else; a copy that works for a while takes more. [All ten rounds, and what the
numbers do not say](../evidence/resources/summary.md).

## How long a Point holds the program still

Measured with a program in the machine that speaks every millisecond. It fell
silent for 37 ms and, in another job, 149 ms with 2 CPUs; for 32 and 47 ms with 4.

## Other models, in the simulator

Without virtual machines, `gemma-4-12b` did the task by itself in 3 of 3 runs, `gpt-oss-20b` in 3 of 4, and `gemma-4-e2b` failed 3 of 3, with
none of its 36 further tries passing. On real Virtax, `Qwen3.5-4B` was studied: [ten runs](real-recovery.md), and three trial runs before them, of which
[none was rescued](real-recovery.md#what-three-runs-showed).
