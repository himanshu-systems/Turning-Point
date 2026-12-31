# What a Point and two living copies take of the computer

Ten rounds of [`lab/two-forks.sh`](../../lab/two-forks.sh), one after the other, on real Virtax 0.1.26. All ten ended as they must:
the queue was the same in both living copies, and what happened in one was not seen in the others.

| Operation | Memory, middle | Memory, least to most | Disk, middle | Disk, least to most | Rounds |
|---|---:|---:|---:|---:|---:|
| Taking a Point | 1 MiB | -19 to 8 MiB | 0 MiB | 0 to 138 MiB | 10 |
| First living copy | 6 MiB | -4 to 22 MiB | 0 MiB | 0 to 0 MiB | 10 |
| Second living copy | 8 MiB | 1 to 20 MiB | 0 MiB | 0 to 0 MiB | 10 |
| The same disk, booted cold | 135 MiB | 131 to 144 MiB | 1 MiB | 0 to 1 MiB | 10 |

Memory is `MemAvailable` of the whole computer, disk is the free space of `/var/lib`. Every number is the reading before a step minus
the reading after it, so a number below zero means that the computer had more left afterwards. The machine has the size that Virtax
gives when none is asked for, and runs the intake with eight waiting deliveries.

**The computer.** A GitHub runner of the workflow [`resources`](../../.github/workflows/resources.yml): 2 CPUs (AMD EPYC 9V45), 7.7 GiB
of memory, kernel 7.0.0-1024-azure, a cluster of one node. Nothing else ran on it, no model either.
[Run 52903824231](https://github.com/himanshu-systems/Virtax/actions/runs/52903824231), of commit `756edc0`, on 31 December 2026.

**What these numbers do not say.**

- They were taken right after a machine answered. A copy that works for a while writes to memory of its own, and takes more.
- Linux counts its file cache as available. Memory that a copy shares with its Point may be in there, and then it does not show.
- Virtax keeps its disks in one file, `pool.img`, whose size is fixed. What a Point or a copy writes inside it does not show here.
  After the Point, 138 MiB of `/var/lib` were gone in round 1, 62 in round 4, 1 in round 6, and nothing in the other seven.
- It is the whole computer that was read, with all that Virtax does in the background. A few MiB either way are noise.

**Again:** `python3 lab/resources.py evidence/resources` works the table out from the ten files. The job printed the same files in its
log, on the lines that begin with `CSV|`.
