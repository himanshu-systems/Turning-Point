<div align="center">

# Turning Point

**A coding agent failed on a live machine. What broke: the machine, or the thinking?**<br>
Turning Point finds out, rolls back only that part, and hands back a running machine that passes every check.

[![Tests on real Virtax](https://github.com/himanshu-systems/Virtax/actions/workflows/live.yml/badge.svg?branch=main)](https://github.com/himanshu-systems/Virtax/actions/workflows/live.yml)
[![Tests in the simulator](https://github.com/himanshu-systems/Virtax/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/himanshu-systems/Virtax/actions/workflows/ci.yml)

[**Watch the film**](https://youtu.be/iAjloCT_qpo) · [Run it](#run-it) · [Break it yourself](#for-judges-break-it-yourself) · [Evidence](evidence/README.md) · [How it works](docs/how-it-works.md)

<a href="https://youtu.be/iAjloCT_qpo"><img src="demo/thumbnail.jpg" width="820" alt="The demo film, 3 minutes: 5 of 5 tests passed, 8 deliveries gone"></a>

*The film, 3 minutes, recorded on real Virtax. [What is recorded in it, and what is drawn.](demo/README.md)*

</div>

## The problem

Eight accepted deliveries wait in the memory of a running process, and nowhere else. An agent restarts that process, and they are gone. Then it
writes the right fix. All five public tests pass, and it hands in its work.

- **Git** brings back files. **A chat log** brings back words. Neither brings back a program *with its memory still in it*.
- **Going back to one save does not help either.** The last living machine has the wrong code, and the right code sits on a dead machine.

![A run where the agent lost the queue first and found the right code later. The code of save 6 is put into the living machine of save 2.](docs/split.png)

Turning Point wakes the living machine of S2, puts only the code of S6 into it, and proves the result on fresh copies. **No model is asked.**
This is what the memory was worth, with the same right code each time:

| Brought back | Result |
|---|---|
| only the files, as Git does | ❌ all 12 deliveries are gone |
| the disk too, as a disk snapshot does | ❌ the 8 deliveries in memory are gone |
| **the whole Virtax Point** | ✅ **12 of 12 deliveries**, 5,500 units, 2 duplicates found |

## What it does with Virtax

[Virtax](https://github.com/boxd-sh/virtax) can freeze a whole running machine, with memory, processes and disk, as a *Point*, and start many machines from it. This project
is not possible without that: the same living machine has to wake up twice at the same instant, once with the agent's old conversation and once with a clean one.

| Of Virtax | Used for | Measured |
|---|---|---|
| Points of a running machine | a save after every action, while the work goes on | kept for good after 111 ms |
| Machines from a Point | twins that differ only in the conversation, and a fresh copy for the gates | answers after 642 ms, about 7 MiB of memory |
| Hooks around a capture and a start | hold the intake still; take the lease from a copy, so two copies never both believe they are the original | a program in the machine was held for 37 and 149 ms |
| The disk of a Point | the control without memory | the 8 deliveries are missing, as expected |
| Machines with no network, and `exec` | an agent's machine reaches nobody, and nobody has to trust it | checked in the self-test |
| Labels | find a machine again when the answer to its creation was lost, and clean up after Ctrl-C | nothing left behind |

Middle values on a computer with 2 CPUs and 7 GiB. [All times, slowest values and other computers.](docs/measurements.md)

## How it works

```mermaid
flowchart TD
    A["An agent on a live machine,<br/>saved after every action"] -->|"it fails"| B(["Is a save left whose<br/>memory is whole?"])
    B -->|"yes"| C(["Did any save have<br/>the right code?"])
    B -->|"no"| N["Nothing is handed back,<br/>and it says why"]
    C -->|"yes"| G["<b>GRAFT</b><br/>its code, living memory,<br/>no model is asked"]
    C -->|"no"| T["<b>KEEP</b> and <b>RESET</b><br/>one Point, started twice:<br/>old conversation, clean one"]
    G --> V["Five gates on<br/>three fresh copies"]
    T --> V
    V -->|"pass"| H["A running, verified machine,<br/>and what broke"]
    V -->|"fail"| O["An older save, or nothing"]
    classDef good fill:#0f7a4a,stroke:#0f7a4a,color:#ffffff
    classDef bad fill:#a32626,stroke:#a32626,color:#ffffff
    class H good
    class N,O bad
```

1. **Dead saves are rejected first**, from facts, before a token is spent.
2. **Right code is carried to living memory** if some save had it.
3. **Otherwise a model tries again in pairs**, from the newest living machine: old conversation against a clean one. The number of tries is fixed before the first.
4. **Five gates decide:** only source files changed; the same process, rows and queue; a copy finishes the batch right; 68 more unseen cases pass; a last untouched copy opens.
5. **It says what broke:** the machine, the thinking, both, or neither. If the counts do not separate them, it says that instead.

The failed run stays as it was. [The reasoning in full](docs/how-it-works.md).

## What was measured

**Does the mechanism work?** Failures planted on real Virtax 0.1.26, so that the right answer is known. A script plays the agent and the model here.

| Test | Result |
|---|---|
| T01 to T10: faults put into machines, answers and models | **10 of 10** pass |
| Eleven planted failures, 15 to 30 s each | **11 of 11** diagnosed as planted |
| Sealed failures, drawn at random and opened only after the diagnosis | **3 of 3** |
| One broken by hand, one with its best save taken away | both understood and finished |
| The batch finished in the handed-over machine | every row right, wherever something was handed over |
| The claim with nothing but Virtax's own `vx`: [`lab/two-forks.sh`](lab/two-forks.sh) | 8 waiting in both living copies, 0 on the same disk without its memory |

**Does it rescue a real AI model?** Sometimes. Ten runs of a small open model (`Qwen3.5-4B`) with nothing planted, and the seeds fixed before the first run:

| Ten real runs | Result |
|---|---|
| Agents that failed by themselves | 10 of 10, four of them with 5 of 5 public tests passed |
| **Rescued**: 68 of 68 unseen cases, five gates, all 12 deliveries | **2 of 10**, after 14 and 24 minutes |
| Not rescued, and nothing handed back | 8 of 10 |
| Tries from saves / fresh starts that passed | 3 of 198 / 0 of 36 |

Three trial runs before the study, with fewer tries, were not rescued either. Every run that was started is published, good or bad: [the study](docs/real-recovery.md), and
[one rescue, step by step](docs/real-recovery-case-study.md). Ten runs of one small model do not say how often this rescues agents in general.

## Run it

| You have | Do this | It shows |
|---|---|---|
| only Python 3 | `./verify.sh`, a few seconds | checks every published journal again, and falsifies them in 17 ways to show that it notices |
| Rust | `cargo run --release -p tp -- demo split --backend sim --controls --finish` | the logic, with directories in place of machines. Everything says **SIMULATED**; it proves nothing about Virtax |
| a GitHub account | fork it, keep the fork public, open *Actions* → **live** → *Run workflow* | everything on **real Virtax**, on a free runner. The evidence here was made this way |
| a Linux server | the steps below | everything on **real Virtax**, on your own computer |

### On your own Linux server

You need x86-64, Ubuntu, `/dev/kvm`, a kernel of 6.17 or later, 8 GiB of memory, 46 GiB free on the disk, `sudo` without a
password, and Secure Boot off. Ubuntu 26.04 has such a kernel, and is what all of this was tried on. On 24.04,
`sudo apt install linux-generic-hwe-24.04` and a restart should bring one. No Virtax license and no API key are needed.

> [!WARNING]
> **Use a server you can wipe afterwards.** The script installs Virtax, Docker and a kernel module and changes network settings, and
> there is no way back but a new install. **Close every port but SSH to the outside**: the script starts an image registry without a
> password on port 5000, and Virtax listens on ports of its own.

```sh
uname -r; ls -l /dev/kvm; df -h /var/lib             # is this computer fit for it?
sudo apt-get update && sudo apt-get install -y git curl build-essential
curl -fsSL https://sh.rustup.rs | sh -s -- -y && . ~/.cargo/env   # Rust, if it is not there

git clone https://github.com/himanshu-systems/Virtax turning-point && cd turning-point
lab/up.sh                                            # 4 to 7 minutes: this computer becomes a one-node cluster
. ~/.turning-point/env                               # in every new terminal

cargo run --release -p tp -- selftest                # T01 to T10, about 5 minutes
cargo run --release -p tp -- demo split --controls --finish
```

Each run ends with the path of a page, `runs/<run>/report.html`. It is one file and needs no network. `lab/up.sh` does what Virtax's own guide
does and adds the guest image and the guest service of this project. If the server is not fit, it says why before it changes anything.

`./verify.sh --rust` adds the Rust tests, and `./verify.sh --live` the checks on a cluster. A private fork gets a smaller runner, 2 CPUs and 7 GiB; the workflow works there too, and uses the
minutes of the account.

## For judges: break it yourself

**A sealed challenge.** The program breaks things at random and prints a sha-256 of what it broke *before* anything runs. The
seal is opened only after the diagnosis, and you can check it with `sha256sum`.

```sh
cargo run --release -p tp -- challenge --rounds 3
```

**Be the agent.** You get the same six tools as the agent. Write wrong code, restart the queue, process deliveries with a bad build,
in any order. Then `submit`, and see whether it understands what you did. This is what the film shows.

```sh
cargo run --release -p tp -- break --model script
```

**Take a save away.** `--without` hides the best saves before the search. It has to find another way, or say that there is none.

```sh
cargo run --release -p tp -- demo split --without S2 --finish
```

**Do not trust our program.** The claim with nothing but Virtax's own command line, and the journals checked by a Python script that shares no code with us.

```sh
lab/two-forks.sh
python3 evidence/check.py && python3 evidence/check.py --tamper
```

**A real model, nothing planted.** This fetches an open model and serves it on the same computer.

```sh
lab/model.sh && cargo run --release -p tp -- run --all --depth 2 --tries 6 --finish --clean
```

<details>
<summary><b>The eleven failures it can plant</b></summary>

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

</details>

<details>
<summary><b>Other models, and limits for the search</b></summary>

Any server with OpenAI's chat interface works (`TP_MODEL_URL`, `TP_MODEL_KEY`), and so does Claude
(`--model claude:<model>` with `ANTHROPIC_API_KEY`).

Normal recovery examines two living saves by default. `--all` studies every selected save after a failure,
even after handoff. Limit it with `--depth`. `--tokens` caps each attempt and `--search-budget` caps
output tokens separately for the search and the fresh retry baseline (default 400,000 each).
For a fixed set of 10 or 20 seeds, follow the [study protocol](docs/real-recovery.md).

</details>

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

## How it is built

Rust, with `unsafe` forbidden in the whole workspace. Every event is on disk in a journal before the next step begins, and the pages, counts and tables are made from the journals alone.

| Where | What |
|---|---|
| [`crates/tp`](crates/tp) | the controller: saves, copies, the search, the gates, the report |
| [`crates/guest`](crates/guest), [`crates/contract`](crates/contract) | the service inside the machine, and what it and the host say to each other |
| [`lab/`](lab) | a computer becomes a one-node cluster; the model; the study |
| [`evidence/`](evidence/README.md) | every journal and page, and `check.py`, which shares no code with the program |
| [`docs/`](docs) | [how it works](docs/how-it-works.md), [measurements](docs/measurements.md), [the study](docs/real-recovery.md), [what else is there](docs/rivals.md), [the plan it was built from, page by page](docs/fieldbook-check.md) |
| [`demo/`](demo/README.md) | what is recorded in the film and what is drawn, its script, and the programs that made it |

## What was built during the event

Everything in this repository, from the first commit on 29 December 2026: the guest service, the controller, the checks, the
report, the scripts that turn a computer into a cluster, the workflows and the film. It stands on Virtax 0.1.26 and its Rust SDK, Redis, and
the crates in `Cargo.toml`. The typeface of the report is Overpass (its license is beside it).

Work that was there before and is close to this:

- **Interleave** forks a machine and its conversation *together* and restarts an agent from each step. **Forkline** rejects a
  branch whose service lost its memory. Neither tests the conversation apart from the living machine. [More, with the commits
  we read](docs/rivals.md).
- The *Executable Prefix Values* paper studies which prefix of a run is worth going on from.
- The projects lumuti118/virtax-probe and agadape/virtax-hackathon wrote down what goes wrong when Virtax is brought up on a
  small computer. That saved us hours.

MIT [license](LICENSE).
