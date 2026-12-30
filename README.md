# Turning Point

**A coding agent failed halfway. Did it break the machine, or did it think itself into a corner?**

Turning Point finds out which, rolls back only that, and hands you the newest workspace that passes. It is written in Rust and
runs on [Virtax](https://github.com/boxd-sh/virtax).

![A run where the agent lost the queue first and found the right code later. The code of save 6 is put into the living machine of save 2.](docs/split.png)

Git can bring back files, and a chat log can bring back words. Neither brings back a program *with its memory still in it*. If
eight accepted deliveries exist only in the memory of a running process, a restart loses them for good, and no rollback of files
helps. A Virtax Point holds the whole running machine, so the same living machine can be woken twice at the same instant: once
with the agent's old conversation, once with a clean one. Whatever differs afterwards comes from the conversation.

## What it does

After every action of the agent, the machine and the conversation are saved together. When the run fails:

1. **Dead saves are rejected first**, from facts, before a token is spent.
2. **Right code is carried to living memory.** If the agent lost the queue at step 3 and wrote the right code at step 6, no single
   save has both. The code of one goes into the living machine of the other. No model is asked.
3. **Otherwise the newest living machine is woken in pairs**, with the old conversation and with a clean one, a fixed number of times.
4. **Five gates**, each in a copy of its own, decide whether anything is handed back.
5. **It says what broke:** the machine, the thinking, both, or neither. If the counts do not separate them, it says that instead.

The failed run stays as it was. [How it works](docs/how-it-works.md) has the details, [what else is there](docs/rivals.md) compares it
with other projects, and [the fieldbook, page by page](docs/fieldbook-check.md) holds this repository against the plan it was built from.

## What was measured

Everything here ran on real Virtax 0.1.26, on a cluster of one node: a free GitHub runner with 4 CPUs and 15 GiB of memory, made by
[`lab/up.sh`](lab/up.sh). The journals, the pages and the way to check them are in [`evidence/`](evidence/README.md).

| | Result |
|---|---|
| T01 to T10: faults put into machines, answers and models | 10 of 10 pass |
| Ten planted failures | 10 of 10 diagnosed as planted, 9 to 22 s each |
| Three sealed ones, drawn at random | 3 of 3 |
| The batch finished in the handed-over machine | every row right, wherever something was handed over |

In these runs a script plays the agent and the model that tries again, so that the right answer is known. They show that the
mechanism works. They do not show how often agents fail like this.

**The same right code with less than a Point**, in the run of the picture above:

| Brought back | Result |
|---|---|
| only the files | fails: all 12 deliveries are gone |
| the disk too | fails: the 8 deliveries in memory are gone |
| the whole Point | passes: 12 deliveries, 5,500 units, 2 duplicates found |

**What Virtax took for it**, over 14 runs (`python3 evidence/check.py --times` works it out again):

| | Middle value | Slowest |
|---|---|---|
| A save after an action, until it is kept for good (43) | 60 ms | 90 ms |
| The first save of a machine, which has all of its memory in it (14) | 3.1 s | 3.2 s |
| A living copy, until it answers as itself (122) | 255 ms | 282 ms |
| A machine from the image, until it answers (30) | 1.2 s | 1.3 s |

How long a Point holds the program still was measured from outside, with a program that speaks every millisecond. It fell
silent for 32 ms in one run and for 47 ms in another.

**Not measured yet: how well this recovers the failures of a real model on real Virtax.** Open models have so far run only in the
simulator, a few runs each, to choose one for that study. `gemma-4-12b` did the task by itself in 3 of 3 runs and `gpt-oss-20b`
in 3 of 4. `gemma-4-e2b` failed 3 of 3, and none of its 36 further tries passed, with either conversation.

## Run it

### On your own Linux server

You need x86-64, Ubuntu, `/dev/kvm`, a kernel of 6.17 or later, 8 GiB of memory, 46 GiB free on the disk, `sudo` without a
password, and Secure Boot off. Use a server you can spare: the script installs Virtax and changes network settings. No Virtax
license and no API key are needed.

```sh
uname -r; ls -l /dev/kvm; df -h /var/lib             # is this computer fit for it?
curl -fsSL https://sh.rustup.rs | sh && . ~/.cargo/env   # Rust, if it is not there

git clone https://github.com/himanshu-systems/Virtax turning-point && cd turning-point
lab/up.sh                                            # about 4 minutes: this computer becomes a one-node cluster
. ~/.turning-point/env

cargo run --release -p tp -- selftest                # T01 to T10, about 4 minutes
cargo run --release -p tp -- demo split --controls --finish
```

Each run ends with the path of a page, `runs/<run>/report.html`. It is one file and needs no network.

`lab/up.sh` does what Virtax's own guide does (`install-vx.sh`, then `virtax-install up` with a file for one host) and adds the
guest image and the guest service of this project. If the server is not fit, it says why before it changes anything.

### Without a server

Fork this repository, keep the fork public, open *Actions*, choose **live** and press *Run workflow*. The runner of a public
repository has KVM, a new enough kernel, 4 CPUs and enough disk. It becomes a cluster and runs everything below on real Virtax.
That is how the evidence here was made. A private repository gets a smaller runner, 2 CPUs and 7 GiB. The workflow makes room on it
first; it works there too, and uses the minutes of the account.

### Without virtual machines at all

```sh
cargo run --release -p tp -- demo split --backend sim --controls --finish
```

This needs only Rust. Directories stand in for machines, and everything it prints and writes says **SIMULATED**. It shows the
logic and proves nothing about Virtax.

## For judges: break it yourself

**A sealed challenge.** The program breaks things at random and prints a sha-256 of what it broke *before* anything runs. The
seal is opened only after the diagnosis, and you can check it with `sha256sum`.

```sh
cargo run --release -p tp -- challenge --rounds 3
```

**Be the agent.** You get the same six tools as the agent. Write wrong code, restart the queue, process deliveries with a bad build,
in any order. Then `submit`, and see whether it understands what you did.

```sh
cargo run --release -p tp -- break --model script
```

**A real model.** This fetches an open model and serves it on the same computer. Nothing is planted; the agent fails by itself or
does not.

```sh
lab/model.sh && cargo run --release -p tp -- run --all --tries 5
```

Any server with OpenAI's chat interface works too (`TP_MODEL_URL`, `TP_MODEL_KEY`), and so does Claude
(`--model claude:<model>` with `ANTHROPIC_API_KEY`).

**Take a save away.** `--without S2,S3` hides the best saves before the search. It has to find another way, or say that there is none.

```sh
cargo run --release -p tp -- demo split --without S2 --finish
```

**Do not trust our program.** The claim with nothing but Virtax's own command line, and the journals checked by a Python script that
shares no code with us. It also falsifies them in 17 ways, to show that it notices.

```sh
lab/two-forks.sh
python3 evidence/check.py && python3 evidence/check.py --tamper
```

### The failures it can plant

| `tp demo …` | What the agent does | Right answer |
|---|---|---|
| `split` | loses the queue first, finds the right code later | the machine; code of one save on the memory of another |
| `lost-queue` | repairs the code, then restarts the queue | the machine |
| `wrong-theory` | talks itself into a wrong rule | the thinking |
| `both` | wrong rule, and a restart | both |
| `wrong-rows` | handles deliveries with a wrong build | both |
| `history-helps` | leaves behind a compiler error that a fresh agent runs into again | keep the conversation |
| `another-try` | stops halfway, nothing wrong | another try |
| `too-late` | lost the queue before the first save | nothing can be handed back, and it says so |
| `hopeless` | no try works | nothing is handed back, and it says so |
| `quiet` | a wrong rule while the queue is empty | the thinking. **A disk snapshot does just as well here; you do not need this** |
| `files-only` | a wrong rule before anything was handled | the thinking. **Git does just as well here; you do not need this** |

## What this does not show

- **One kind of task.** A small Rust program and a queue with its data in memory. Another task may give other counts.
- **The diagnosis is about one run.** It compares two conversations on one machine. It says which one does better from there, and
  not what went on in a model.
- **Right means right for the cases that were tried**: 68 unseen ones to choose, 68 others to confirm, and the batch itself.
- **One node.** Nothing was tried with several workers, and nothing was moved between them.
- **The outside world does not roll back.** An email that was sent stays sent. Here a machine has no network at all, so there is
  nothing of the kind.
- **It can cost more than starting over.** The page of every run says what was spent. Where nothing lives in memory, use Git.
- If the computer under the cluster restarts, begin a new run ([Virtax issue 2966](https://github.com/boxd-sh/virtax/issues/2966)).

## What was built during the event

Everything in this repository, from the first commit on 29 December 2026: the guest service, the controller, the checks, the
report, the scripts that turn a computer into a cluster, and the workflows. It stands on Virtax 0.1.26 and its Rust SDK, Redis, and
the crates in `Cargo.toml`. The typeface of the report is Overpass (its license is beside it).

Work that was there before and is close to this:

- **Interleave** forks a machine and its conversation *together* and restarts an agent from each step. **Forkline** rejects a
  branch whose service lost its memory. Neither tests the conversation apart from the living machine. [More, with the commits
  we read](docs/rivals.md).
- The *Executable Prefix Values* paper studies which prefix of a run is worth going on from.
- The projects lumuti118/virtax-probe and agadape/virtax-hackathon wrote down what goes wrong when Virtax is brought up on a
  small computer. That saved us hours.

MIT license.
