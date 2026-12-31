# A real rescue, step by step

Seed 305 of the [study](real-recovery.md), 31 December 2026. A real model, on real Virtax, and nothing planted: the agent made this mistake by itself.
Everything below is in [its journal](../evidence/natural/natural-000131/journal.jsonl), and
[its page](../evidence/natural/natural-000131/report.html) shows the same. The clock is UTC.

## 1. What the agent was asked to do

A machine takes deliveries in, and a small Rust program decides about each one: `APPLY`, `DUPLICATE`, `CONFLICT` or `REJECT`. The program
was wrong, 2 of 5 public tests passed, and 8 deliveries waited in the memory of a running process. The agent had to make the program follow the
README, and it had 8 turns.

## 2. Its mistake

It rewrote the program in one go, built it, saw **5 of 5 public tests pass**, and handed its work in. It took five minutes.

The README names `+5` among the numbers that must be answered with `REJECT`. The agent read numbers with Rust's own `parse`, which accepts
a plus sign, so its program took `+5` for a 5. No public test covers that.

## 3. Which saves were of no use

| Save | Taken after | Machine | Its newest build |
|---|---|---|---|
| S0 | nothing yet | alive, 8 waiting | 10 of 68 unseen cases |
| S1 | `write_file` | alive, 8 waiting | 10 of 68, the new source was not built yet |
| S2 | `build_and_test` | alive, 8 waiting | 59 of 68 |

No machine was broken: the same process held the queue in all three. But no save held right code either. So there was nothing to hand back
as it stood, and nothing to put on an older machine (GRAFT).

## 4. How Turning Point saw it

At 13:34:54, four seconds after the agent had handed in, 68 cases that the agent never saw were run against its build: **59 of 68**. All nine
failures were a number with a plus sign. The public tests alone would have let this through.

## 5. Which policy worked

Each try got a living copy of S2, with the 8 deliveries still in memory, and was told only that an independent check had failed, not where.

| Time | Try | Conversation | What it did | Unseen cases |
|---|---|---|---|---|
| 13:37:08 | T01 | old (KEEP) | handed the same code in again | 59 of 68 |
| 13:40:34 | T02 | clean (RESET) | wrote the program anew, same mistake | 59 of 68 |
| 13:43:06 | **T03** | **clean (RESET)** | checked that every character is a digit | **68 of 68** |
| 13:48:50 | T04 | old (KEEP) | wrote the program anew, same mistake | 59 of 68 |

The repair is the same three lines, once for the item and once for the units:

```diff
+    if !s.chars().all(|c| c.is_ascii_digit()) {
+        return None;
+    }
```

## 6. The five gates

On three fresh copies of the machine that T03 left, between 13:48:51 and 13:48:53:

| Gate | What it saw |
|---|---|
| Integrity | only `src/main.rs` changed; tests and helper untouched; the running build is of this source |
| Continuity | the same queue process as at the start, 4 rows, 8 waiting in their order |
| Incident | 12 deliveries handled, 5,500 units, 2 duplicates, 0 waiting |
| Correctness | 68 of 68 cases of a second set; a build from source gives the same binary |
| Independent open | a third copy, opened after the others were used up, still had its 8 waiting |

## 7. Did the machine finish its work?

Yes. The copy that was handed over had 4 deliveries done and 8 waiting. It finished with **12 handled, 5,500 units, 2 duplicates and 0
waiting**, and nothing was done twice. The process was never restarted.

## 8. Time and tokens

| | |
|---|---|
| From the failure to a verified machine | **14.0 minutes**, for T01 to T04 and the gates |
| T03 alone | 2.5 minutes, 737 tokens written, 7,156 read |
| The whole search of the study | 24 tries, 11,837 tokens written |
| Model and computer | Qwen3.5-4B, Q4_K_M, on a runner with 2 CPUs and no graphics card |

The study goes on after the first rescue, so that every seed gets the same number of tries. That is why the batch was finished at
16:08, when the last try had ended. In normal use Turning Point stops at the first machine that passes.

## What this does not show

- **It does not show that a clean conversation is better.** From S2, 1 of 6 clean tries passed, and 0 of 6 with the old conversation. That is far too few
  to tell apart (p = 1.0), and Turning Point says so itself: "Not separable: these counts do not say. It leans to the thinking."
- **It does not show that starting over would have failed.** None of the 6 fresh starts passed, but they were 6 against 24 tries from the saves.
- It is one run. [The study](real-recovery.md) has all of them, with those that were not rescued.
