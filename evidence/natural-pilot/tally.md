- 3 runs began. In 1 a machine or the model's server failed before the agent was done, or somebody stopped the run; they are in the table and in no count.
- 0 of 2 did the job by themselves. 2 failed.
- Of the 2 that failed, 0 had broken their machine, 0 of those with right code in it.
- Handed back: 0 without asking a model again, 0 after new tries, 2 not at all.
- New tries from the newest living save: old conversation 0 of 4 (0–49%), clean conversation 0 of 4 (0–49%). Tries of one run are alike, so these intervals are narrower than they should be.
- Run by run, which is the fair way to count: the clean conversation did better in 0, the old one in 0, no difference in 2 (sign test, p = 1.00).
- Starting over from the first save: 0 of 3 pass.
- The machines: 21 points of a running machine, each kept for good after 219 ms; 16 living copies made from points, each answering after 257 ms; 6 machines started without a point, each answering after 1335 ms (all medians).

| Run | The agent's own run | Machine it left | Its code | KEEP | RESET | Start over | Handed back | Diagnosis |
|---|---|---|---|---|---|---|---|---|
| natural-0000c9 | it handed its work in | alive | wrong | 0 of 2 | 0 of 2 | 0 of 2 | nothing (NO_RECOVERY) | Not separable: these counts do not say. |
| natural-0000ca | somebody stopped it | alive | wrong | 0 of 1 | 0 of 2 |  | nothing (CANCELLED) | no diagnosis |
| natural-0000cb | its turns are used up | alive | wrong | 0 of 2 | 0 of 2 | 0 of 1 | nothing (SEARCHING) | no diagnosis |
