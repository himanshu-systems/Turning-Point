# The fieldbook, page by page

This project was built from a plan of 43 pages, the *Turning Point Fieldbook*, revision 2. Here every page that asks for something is
held against what exists, with the place where you can see it.

| Mark | Means |
|---|---|
| **live** | shown on real Virtax; the journals are in [`evidence/live`](../evidence/README.md) |
| **sim** | shown by a test or in the simulator only |
| **other** | done in another way on purpose; the reason is given |
| **open** | not done |

`T01` to `T10` are the parts of `tp selftest`. `check.py` is [`evidence/check.py`](../evidence/check.py).

## What is open

Read this first. The rest of the page is the better news.

| Page | Asked | Why it is open |
|---|---|---|
| U4, 28, 35 | 10 to 20 runs of a real agent, and the ones that failed by themselves rescued | the study of ten is finished, with a small open model on real Virtax: all ten failed by themselves, [2 were rescued](real-recovery-case-study.md) and [8 were not](real-recovery.md). Of 3 trial runs before it, with fewer tries, [none was](real-recovery.md#what-three-runs-showed) |
| U5, 38 | "rescued / failed runs tried", KEEP and RESET per save of a real model | trial runs: 0 of 3 rescued, KEEP 0 of 5 tries, RESET 0 of 6. The study of ten: 2 of 10, KEEP 2 of 99, RESET 1 of 99, per save in the [journals](../evidence/natural/study.md). Too few to say how often this helps. **No rate of ours does** |
| U4, 28, 31 | a second person installs it from the README | nobody has yet. A new clone was built and run here, and every `live` job starts from an empty computer |
| U5, 35 | save and fork times of the team's own server | the times in the README are those of a GitHub runner |
| 31 | who did what, the Discord channel, handing in | for the team |

## The five update pages

| Page | Asked | Mark | Where |
|---|---|---|---|
| U1 | no trial id from inside a copy (#2980) | live | ids and leases come from the host; `crates/tp/src/lab.rs` |
| U1 | own deadline on every wait (#2816) | live | every call in `crates/tp/src/substrate/virtax.rs` is inside `within(…)` |
| U1 | a host that restarted makes a run worthless (#2966) | other | `tp` runs on that host and ends with it, and no later command captures anything. The README says to begin a new run |
| U2 | wake one living machine twice, with the old conversation and a clean one | live | `both`, `wrong-theory`, `history-helps`, `another-try` |
| U2 | the table of what each result means | live | one scenario per row, and `check.py` derives the same answer from the counts by itself |
| U2 | reject a dead save before any money is spent | live | `lost-queue`: 0 tries, 0 tokens. `check.py`: no model was asked about a dead save |
| U2 | at least five tries, shown as counts | sim | `--tries 5`; the archived planted runs use 4, because a script gives the same answer every time |
| U2, 31 | credit Interleave, Forkline and Executable Prefix Values | done | README, [rivals.md](rivals.md) |
| U3, 6 | look at the rivals again, and keep the commits | done | [rivals.md](rivals.md), 30 December |
| U4 | Redis with saving off, not a queue made by hand | live | `crates/guest/src/queue.rs` |
| U4 | Virtax's own hook, and confirm the pause anyway | live | hooks hold the intake; the host reads the machine before and after each capture |
| U4 | planted failures are called planted | live | on every page and in every journal |
| U5 | a case where Git and a fresh agent do as well | live | `files-only`; and `quiet`, where a disk snapshot does |
| U5 | one command that breaks it in a new way each time | live | `tp challenge`, sealed with sha-256; `tp break`, by hand |
| U5 | same queue and process after a copy | live | T01 |

## The product and its rivals, pages 3 to 9

| Page | Asked | Mark | Where |
|---|---|---|---|
| 3 | out comes a machine that runs, a patch, results, costs, the Point it came from | live | `recovered/change.patch` and `report.html` of a run; `patch -p1` gives exactly the file that passed |
| 3 | an honest "nothing found" is a result | live | `hopeless`, `too-late` |
| 5 | two failures that look alike: one repaired in place, one already lost | live | `wrong-theory` and `both` |
| 7 | capture only at settled moments, never during a call | live | "saved … at a settled boundary" in `check.py` |
| 7 | compare random state too | other | copies of Redis hold no random state that matters here; ids come from the host |
| 8 | four controls: retry, files, disk, whole machine | live | `--controls` for three, `--all` starts over |
| 8 | restart only the queue's process on a living copy | live | T02 |
| 9 | count a failure that repeats | sim | three same failures of the same source stop the agent: STALLED |
| 9 | facts from probes, not from what the agent said | live | the brief in `crates/tp/src/agent.rs` holds measured facts only |

## The machine and its task, pages 10 to 17

| Page | Asked | Mark | Where |
|---|---|---|---|
| 10 | model, budget, words, judge and expected answers outside the machine | live | nothing of them is in the image; `guest/Dockerfile` |
| 10 | a controller in Python, a supervisor in Go | other | both in Rust, as the team asked. Virtax has an SDK for it |
| 10 | a console in the browser | other | a command line, and one page per run. Page U4 says to cut it |
| 11 | twelve deliveries: 4 rows and 1,000 units, 8 waiting; then 10 items, 5,500 units, 2 duplicates | live | `check.py` works it out a second time |
| 11 | new ids for each run | live | from the seed; `begun` in a journal |
| 11 | the agent's build runs as somebody without rights | live | user `tp-agent`; T07 runs a program that attacks its machine |
| 12 | context lost, queue lost, history helps, files only, abstain | live | `wrong-theory`, `lost-queue`, `history-helps`, `files-only`, `too-late` |
| 12 | a total written into the code must fail | live | T07 |
| 13 | a manifest with each save, digests from canonical JSON | live | `saved` in a journal; `check.py` computes each again |
| 13 | true to the save, and fit for the task, are two questions | live | a copy is compared with its save; a save is judged by the batch |
| 13 | a wrong copy is made once more, twice sets the Point aside | live | T02. The wrong copy is made by us: Virtax gave none |
| 13 | no answer is not a failure of the task | live | `INFRA_ERROR`, T06 and T08 |
| 14 | look at the computer before installing | live | `lab/up.sh` says what is missing, and changes nothing |
| 14 | one build of Virtax, one of the SDK | live | 0.1.26 for both |
| 14 | the first gate: two living copies, one moves, two do not | live | T01, and `lab/two-forks.sh` |
| 15 | park, read, capture, wait, read again, only then bind the words to it | live | `crates/tp/src/lab.rs`; T03 |
| 15 | writes whole or not at all | live | T04 |
| 16 | the same with nothing but `vx` | live | `lab/two-forks.sh` |
| 17 | the first build in a copy, measured apart (#2412) | live | T01 |
| 17 | a machine that is back from its disk is not the one it was: look again before using it | live | T09: `tp finish` refuses it, and nothing is finished |
| 17 | memory under many copies (#2413), depth (#2398) | other | copies are made side by side from one Point, never from copies of copies, and at most a few at a time. No storm was measured |

## Safety, search and judging, pages 18 to 25

| Page | Asked | Mark | Where |
|---|---|---|---|
| 18 | no secrets in a machine, no way out, no way to a sibling | live | no network card at all; T10 tries the addresses from the computer first, so silence means something |
| 18 | encrypt, redact, expire | other | everything in these machines is made up, so there is nothing to hide. Do not put real data in |
| 19 | newest first, equal tries, stop at the first that passes; or the whole grid | live | `--all` ran the whole grid of one save in `evidence/natural-pilot`. More than one save, and going on after a failed gate, have tests in the simulator only |
| 19 | the next candidate if one does not open | live | T02, last part |
| 20 | the kinds of outcome, kept apart; counts with their intervals | live | page of a run; `tp tally` |
| 20 | work kept, cost, time | live | "What was kept" and the counts on the page of a run. Tokens, not money |
| 21 | five gates on fresh copies | live | three copies: the second and third gate share one, since the third only goes on where the second has looked. `gated` in a journal |
| 21 | programs that cheat | live | T07 |
| 22 | freeze the candidate first, hand over one that still waits, finish once | live | T09 |
| 23 | write down the wish before the deed; take one lost machine back, never guess between two | live | T05 |
| 23 | SQLite, eight tables | other | one file with a line per event, on disk before the next step. Page U4: "one JSON file per run" is enough |
| 23 | leases that count up | other | a lease is a name, and says which one it replaces; a late one is refused, T09 |
| 24 | eight endpoints | other | nine commands. Page U4 says to cut them |
| 24 | the states of a run, CANCELLED too | live | `state` in a journal; Ctrl-C |
| 24 | EXPIRED | other | an open copy stays until `tp gc` |
| 25 | typed tools, writes that name what they replace | live | T04 |
| 25 | tools to list and to read | other | the one file is in the brief, whole |

## Tests, costs, demo and proof, pages 26 to 38

| Page | Asked | Mark | Where |
|---|---|---|---|
| 26 | T01 to T10 | live | `selftest.json` |
| 27 | caps, and no half pair | sim | a pair begins only if both fit into the tokens left |
| 28 | gates G0 to G2 | live / open | with a script as the model. With a real one: see the top |
| 29 | the recording plan | other | a film of 3 minutes with the program recorded on real Virtax, [demo/](../demo/README.md). Two earlier films were made as code from the records, [film/](../film/README.md) and [video/](../video/README.md). [video.md](video.md) is the script for a live recording |
| 30 | a judge picks, changes the seed, or takes a save away | live | `challenge`, `--seed`, `--without` |
| 31 | pins, licenses, what was there before, cleanup | done | base images by digest, `Cargo.lock`, README, `tp gc` |
| 35 | everything needed to check it without a key | done | `evidence/` |
| 36 | an offline checker; an edit that keeps the total must be refused | live | `check.py --tamper`, 17 ways. The file the plan speaks of did not come with it, so this one is new |
| 37 | two timelines, and where the requirement broke | live | the picture on each page; "that began with S3" |
| 37 | restart in one twin, only the program in the other | live | T02 |
| 38 | six policies under one budget | other | page U4 says to cut it. `--all` gives start over, KEEP, RESET and the search in one run |

## Where we went another way than the plan, or further

- **A guest service has 5 seconds for a hook.** The plan names the 10 s of the worker
  ([`hooks.rs`](https://github.com/boxd-sh/virtax/blob/v0.1.26/worker/bin/src/services/hooks.rs#L15)). That is right, but the init in
  the machine gives each service only 5 s and then goes on
  ([`services.rs`](https://github.com/boxd-sh/virtax/blob/v0.1.26/guest/init/src/services.rs#L36)).
- **One Point is not always enough.** The plan goes back to the newest save that can finish. If the agent lost the queue first and
  found the right code later, no save has both. So right code is carried from a dead save to a living one, without a model. This is
  ours, and it is the case in the picture of the README.
- **A gap in the counts needs a test.** The plan reads 1 of 5 against 4 of 5 as an answer. Two equal conversations give that gap or
  a wider one in about 1 of 5 studies. Here such a result is called not separable.
