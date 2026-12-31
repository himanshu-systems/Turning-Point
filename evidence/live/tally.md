- 17 runs began. In 1 a machine or the model's server failed before the agent was done, or somebody stopped the agent; they are in the table and in no count.
- 17 of these runs were broken on purpose, and in 17 a script tried again in place of a model. They test this program. They say nothing about how often agents fail, or which conversation is better, so the scripted counts stand in their rows and are not added up.
- 0 of 16 did the job by themselves. 16 failed.
- Of the 16 that failed, 9 had broken their machine, 5 of those with right code in it.
- Handed back: 4 without asking a model again, 10 after new tries, 2 not at all.
- The machines: 87 points of a running machine, each kept for good after 92 ms; 145 living copies made from points, each answering after 376 ms; 39 machines started without a point, each answering after 1321 ms (all medians).

| Run | The agent's own run | Machine it left | Its code | KEEP | RESET | Start over | Handed back | Diagnosis |
|---|---|---|---|---|---|---|---|---|
| another-try-55ff14 | it handed its work in | alive | wrong | 4 of 4 | 4 of 4 |  | KEEP, finished right | It needed another try. Either conversation works. |
| both-fcd8f4 | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | wrong | 0 of 4 | 4 of 4 |  | RESET, finished right | Both broke: the machine, and the thinking. |
| by-hand-49ded8 | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | wrong | 0 of 4 | 4 of 4 |  | RESET, finished right | Both broke: the machine, and the thinking. |
| files-only-934a8c | it handed its work in | alive | wrong | 0 of 4 | 4 of 4 |  | RESET, finished right | The thinking broke. Keep the machine, drop the conversation. |
| history-helps-46cf91 | it handed its work in | alive | wrong | 4 of 4 | 0 of 4 |  | KEEP, finished right | The old conversation holds a clue. Keep it. |
| hopeless-33258c | it handed its work in | alive | wrong | 0 of 4 | 0 of 4 |  | nothing (NO_RECOVERY) | Not separable: these counts do not say. |
| hopeless-d53ec2 | somebody stopped it | alive | wrong |  |  |  | nothing (CANCELLED) | no diagnosis |
| lost-queue-660b95 | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | right |  |  |  | AS IS, finished right | The machine broke, not the thinking. The code was right. |
| quiet-abb939 | it handed its work in | alive | wrong | 0 of 4 | 4 of 4 |  | RESET, finished right | The thinking broke. Keep the machine, drop the conversation. |
| sealed-0d7d88 | it handed its work in | alive | wrong | 0 of 4 | 4 of 4 |  | RESET | The thinking broke. Keep the machine, drop the conversation. |
| sealed-7f64a8 | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | right |  |  |  | AS IS | The machine broke, not the thinking. The code was right. |
| sealed-d39ea1 | it handed its work in | ledger row 6 says APPLY 3 300 and must say DUPLICATE 3; ledger row 10 says APPLY 8 800 and must say DUPLICATE 8 | wrong | 0 of 4 | 4 of 4 |  | RESET | Both broke: the machine, and the thinking. |
| split-1822b1 | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | right |  |  |  | GRAFT, finished right | The machine broke, not the thinking. The code was right. |
| split-e531b9 | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | right |  |  |  | GRAFT, finished right | The machine broke, not the thinking. The code was right. |
| too-late-4dc22b | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | right |  |  |  | nothing (NO_RECOVERY) | The machine broke, not the thinking. The code was right. |
| wrong-rows-3c1233 | it handed its work in | ledger row 6 says APPLY 3 300 and must say DUPLICATE 3; ledger row 10 says APPLY 8 800 and must say DUPLICATE 8 | wrong | 0 of 4 | 4 of 4 |  | RESET, finished right | Both broke: the machine, and the thinking. |
| wrong-theory-aa9ef5 | it handed its work in | alive | wrong | 0 of 4 | 4 of 4 |  | RESET, finished right | The thinking broke. Keep the machine, drop the conversation. |
