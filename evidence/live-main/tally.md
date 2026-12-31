- 17 runs began. In 1 a machine or the model's server failed before the agent was done, or somebody stopped the agent; they are in the table and in no count.
- 17 of these runs were broken on purpose, and in 17 a script tried again in place of a model. They test this program. They say nothing about how often agents fail, or which conversation is better, so the scripted counts stand in their rows and are not added up.
- 0 of 16 did the job by themselves. 16 failed.
- Of the 16 that failed, 10 had broken their machine, 5 of those with right code in it.
- Handed back: 4 without asking a model again, 10 after new tries, 2 not at all.
- The machines: 87 points of a running machine, each kept for good after 116 ms; 169 living copies made from points, each answering after 642 ms; 39 machines started without a point, each answering after 1495 ms (all medians).

| Run | The agent's own run | Machine it left | Its code | KEEP | RESET | Start over | Handed back | Diagnosis |
|---|---|---|---|---|---|---|---|---|
| another-try-1b6d8f | it handed its work in | alive | wrong | 5 of 5 | 5 of 5 |  | KEEP, finished right | It needed another try. Either conversation works. |
| both-778f3a | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | wrong | 0 of 5 | 5 of 5 |  | RESET, finished right | Both broke: the machine, and the thinking. |
| by-hand-8d3d61 | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | wrong | 0 of 5 | 5 of 5 |  | RESET, finished right | Both broke: the machine, and the thinking. |
| files-only-11e638 | it handed its work in | alive | wrong | 0 of 5 | 5 of 5 |  | RESET, finished right | The thinking broke. Keep the machine, drop the conversation. |
| history-helps-821998 | it handed its work in | alive | wrong | 5 of 5 | 0 of 5 |  | KEEP, finished right | The old conversation holds a clue. Keep it. |
| hopeless-6394c2 | it handed its work in | alive | wrong | 0 of 5 | 0 of 5 |  | nothing (NO_RECOVERY) | Not separable: these counts do not say. |
| hopeless-b7fbd1 | somebody stopped it | alive | wrong |  |  |  | nothing (CANCELLED) | no diagnosis |
| lost-queue-4a76bb | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | right |  |  |  | AS IS, finished right | The machine broke, not the thinking. The code was right. |
| quiet-2368ce | it handed its work in | alive | wrong | 0 of 5 | 5 of 5 |  | RESET, finished right | The thinking broke. Keep the machine, drop the conversation. |
| sealed-5cb7b8 | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | right |  |  |  | AS IS | The machine broke, not the thinking. The code was right. |
| sealed-775bcb | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | wrong | 0 of 5 | 5 of 5 |  | RESET | Both broke: the machine, and the thinking. |
| sealed-7a6858 | it handed its work in | ledger row 6 says APPLY 3 300 and must say DUPLICATE 3 | wrong | 0 of 5 | 5 of 5 |  | RESET | Both broke: the machine, and the thinking. |
| split-4edcb7 | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | right |  |  |  | GRAFT, finished right | The machine broke, not the thinking. The code was right. |
| split-c094f3 | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | right |  |  |  | GRAFT, finished right | The machine broke, not the thinking. The code was right. |
| too-late-60b04d | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | right |  |  |  | nothing (NO_RECOVERY) | The machine broke, not the thinking. The code was right. |
| wrong-rows-01725f | it handed its work in | ledger row 6 says APPLY 3 300 and must say DUPLICATE 3 | wrong | 0 of 5 | 5 of 5 |  | RESET, finished right | Both broke: the machine, and the thinking. |
| wrong-theory-de7b34 | it handed its work in | alive | wrong | 0 of 5 | 5 of 5 |  | RESET, finished right | The thinking broke. Keep the machine, drop the conversation. |
