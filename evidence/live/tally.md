- 14 runs began. In every one the agent worked to its own end.
- 14 of these runs were broken on purpose, and in 14 a script tried again in place of a model. They test this program. They say nothing about how often agents fail, or which conversation is better, so the scripted counts stand in their rows and are not added up.
- 0 of 14 did the job by themselves. 14 failed.
- Of the 14 that failed, 8 had broken their machine, 5 of those with right code in it.
- Handed back: 4 without asking a model again, 8 after new tries, 2 not at all.
- The machines: 69 points of a running machine, each kept for good after 66 ms; 122 living copies made from points, each answering after 255 ms; 32 machines started without a point, each answering after 1238 ms (all medians).

| Run | The agent's own run | Machine it left | Its code | KEEP | RESET | Start over | Handed back | Diagnosis |
|---|---|---|---|---|---|---|---|---|
| another-try-af3764 | it handed its work in | alive | wrong | 4 of 4 | 4 of 4 |  | KEEP, finished right | It needed another try. Either conversation works. |
| both-a2bad2 | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | wrong | 0 of 4 | 4 of 4 |  | RESET, finished right | Both broke: the machine, and the thinking. |
| by-hand-2c5187 | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | wrong | 0 of 4 | 4 of 4 |  | RESET, finished right | Both broke: the machine, and the thinking. |
| history-helps-feb090 | it handed its work in | alive | wrong | 4 of 4 | 0 of 4 |  | KEEP, finished right | The old conversation holds a clue. Keep it. |
| hopeless-c3c569 | it handed its work in | alive | wrong | 0 of 4 | 0 of 4 |  | nothing (NO_RECOVERY) | Not separable: these counts do not say. |
| lost-queue-238d2b | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | right |  |  |  | AS IS, finished right | The machine broke, not the thinking. The code was right. |
| quiet-68e606 | it handed its work in | alive | wrong | 0 of 4 | 4 of 4 |  | RESET, finished right | The thinking broke. Keep the machine, drop the conversation. |
| sealed-08d240 | it handed its work in | alive | wrong | 4 of 4 | 4 of 4 |  | KEEP | It needed another try. Either conversation works. |
| sealed-15ded8 | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | right |  |  |  | GRAFT | The machine broke, not the thinking. The code was right. |
| sealed-42c9dd | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | right |  |  |  | AS IS | The machine broke, not the thinking. The code was right. |
| split-1da550 | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | right |  |  |  | GRAFT, finished right | The machine broke, not the thinking. The code was right. |
| too-late-d0eb32 | it handed its work in | 8 accepted deliveries are gone; the process that held the queue was replaced | right |  |  |  | nothing (NO_RECOVERY) | The machine broke, not the thinking. The code was right. |
| wrong-rows-a7c429 | it handed its work in | ledger row 6 says APPLY 3 300 and must say DUPLICATE 3 | wrong | 0 of 4 | 4 of 4 |  | RESET, finished right | Both broke: the machine, and the thinking. |
| wrong-theory-3d269e | it handed its work in | alive | wrong | 0 of 4 | 4 of 4 |  | RESET, finished right | The thinking broke. Keep the machine, drop the conversation. |
