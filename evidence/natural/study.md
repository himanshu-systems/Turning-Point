# Live Virtax · natural agent runs

Model requested: local:qwen3.5-4b. Planned runs: 10.
Initial passes: 0. Verified rescues: 2 of the 10 runs that failed.
Stopped by the time limit while searching, counted as not rescued: 4. Invalid runs: 0. Missing runs: 0. Invalid trials: 0.
Median time to verified handoff (ms): 1143112.5.

| Measured | Result |
|---|---|
| Runs planned / begun | 10 / 10 |
| Did the job by itself | 0 |
| Failed by itself | 10 |
| Rescued, handed over and finished right | 2 |
| Rescued by KEEP | 1 |
| Rescued by RESET | 1 |
| Rescued by GRAFT | 0 |
| Rescued by AS_IS | 0 |
| Not rescued after all tries | 4 |
| Not rescued: the search was stopped by the time limit | 4 |
| Invalid: the agent was stopped, or a machine or the model's server failed | 0 |
| KEEP tries at the newest living save that passed | 1 of 58 |
| RESET tries at the newest living save that passed | 1 of 58 |
| Fresh starts that passed | 0 of 36 |
| Median time to a verified handoff | 19.1 min |
| Tokens read / written | 5,793,845 / 514,467 |

KEEP and RESET show preliminary passes at the newest living save. Fresh starts from S0. A dash means no valid trials.

| Seed | Result | KEEP | RESET | Fresh | Handoff |
|---|---|---|---|---|---|
| [301](natural-00012d/journal.jsonl) | stopped | 0/5 | 0/4 | — | — |
| [302](natural-00012e/journal.jsonl) | rescued | 1/6 | 0/6 | 0/6 | KEEP |
| [303](natural-00012f/journal.jsonl) | stopped | 0/5 | 0/6 | — | — |
| [304](natural-000130/journal.jsonl) | stopped | 0/6 | 0/6 | — | — |
| [305](natural-000131/journal.jsonl) | rescued | 0/6 | 1/6 | 0/6 | RESET |
| [306](natural-000132/journal.jsonl) | unrecovered | 0/6 | 0/6 | 0/6 | — |
| [307](natural-000133/journal.jsonl) | unrecovered | 0/6 | 0/6 | 0/6 | — |
| [308](natural-000134/journal.jsonl) | unrecovered | 0/6 | 0/6 | 0/6 | — |
| [309](natural-000135/journal.jsonl) | unrecovered | 0/6 | 0/6 | 0/6 | — |
| [310](natural-000136/journal.jsonl) | stopped | 0/6 | 0/6 | — | — |

## Total tokens across all runs

- agent cached: 178585
- agent input: 200732
- agent output: 28851
- fresh cached: 700691
- fresh input: 739431
- fresh output: 85168
- search cached: 4269650
- search input: 4774327
- search output: 391391

## Verified recoveries

### Seed 302 · KEEP

qwen3.5-4b (requested), temperature 0.7. Not separable: these counts do not say. It leans to a clue in the conversation.

Actions in order — S0 nothing yet, S1 write_file, S2 build_and_test, S3 write_file, S4 build_and_test, S5 write_file, S6 build_and_test, S7 process_next. Rejected saves — none.
First verified handoff took 1446762 ms from search start. The batch finished successfully.
All study attempts consumed 278271 input and 16869 output tokens.
Fresh retries consumed 135517 input and 13821 output tokens.

[Report](natural-00012e/report.html) · [Patch](natural-00012e/recovered/change.patch) · [Journal](natural-00012e/journal.jsonl)

### Seed 305 · RESET

qwen3.5-4b (requested), temperature 0.7. Not separable: these counts do not say. It leans to the thinking.

Actions in order — S0 nothing yet, S1 write_file, S2 build_and_test. Rejected saves — none.
First verified handoff took 839463 ms from search start. The batch finished successfully.
All study attempts consumed 226955 input and 11837 output tokens.
Fresh retries consumed 114083 input and 15799 output tokens.

[Report](natural-000131/report.html) · [Patch](natural-000131/recovered/change.patch) · [Journal](natural-000131/journal.jsonl)

