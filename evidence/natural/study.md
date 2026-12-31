# Live Virtax · natural agent runs

Model requested: local:qwen3.5-4b. Planned runs: 10.
Initial passes: 0. Verified rescues: 2/2 valid failures.
Invalid runs: 0. Missing runs: 8. Invalid trials: 0.
Median time to verified handoff (ms): 1143112.5.

| Measured | Result |
|---|---|
| Runs planned / begun | 10 / 2 |
| Did the job by itself | 0 |
| Failed by itself | 2 |
| Rescued, handed over and finished right | 2 |
| Rescued by KEEP | 1 |
| Rescued by RESET | 1 |
| Rescued by GRAFT | 0 |
| Rescued by AS_IS | 0 |
| Not rescued after all tries | 0 |
| Invalid: stopped, or a machine or the model's server failed | 0 |
| KEEP tries at the newest living save that passed | 1 of 12 |
| RESET tries at the newest living save that passed | 1 of 12 |
| Fresh starts that passed | 0 of 12 |
| Median time to a verified handoff | 19.1 min |
| Tokens read / written | 784,405 / 61,259 |

KEEP and RESET show preliminary passes at the newest living save. Fresh starts from S0. A dash means no valid trials.

| Seed | Result | KEEP | RESET | Fresh | Handoff |
|---|---|---|---|---|---|
| 301 | missing | — | — | — | — |
| [302](natural-00012e/journal.jsonl) | rescued | 1/6 | 0/6 | 0/6 | KEEP |
| 303 | missing | — | — | — | — |
| 304 | missing | — | — | — | — |
| [305](natural-000131/journal.jsonl) | rescued | 0/6 | 1/6 | 0/6 | RESET |
| 306 | missing | — | — | — | — |
| 307 | missing | — | — | — | — |
| 308 | missing | — | — | — | — |
| 309 | missing | — | — | — | — |
| 310 | missing | — | — | — | — |

## Total tokens across all runs

- agent cached: 26223
- agent input: 29579
- agent output: 2933
- fresh cached: 237899
- fresh input: 249600
- fresh output: 29620
- search cached: 437089
- search input: 505226
- search output: 28706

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

