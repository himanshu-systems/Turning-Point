# Every claim in the film, and where it comes from

"The log" is the full log of the live test on `main` (commit c8fa18d), run 52817420279, 30 December 2026, 18:52 to 19:19 UTC, on a real Virtax cluster (Ubuntu 26.04, 2 CPUs, 8 GB). The agent in it is a script, not an AI model, and the failures were planted. The film says both.

| Line | Said | Seen in |
|---|---|---|
| 1a | Eight deliveries wait in memory only | log: `S0 … 4 rows, 8 waiting`; `restart the intake (its queue is only in memory)` |
| 1c | No crash, no error | log: the answer to the restart is only `The intake was restarted.` |
| 2a, 2b | Git keeps files, a disk snapshot the disk, a Virtax Point the running memory too | measured by the three controls, line 5 |
| 3a | Real run, script as the agent, saved after every action | log: `LIVE virtax`, `model SCRIPTED`, saves S0 to S6 of `split-4edcb7` |
| 3b | It restarts the queue, eight are gone | log: `S3 after restart_intake … 0 waiting … 8 accepted deliveries are gone` |
| 3c | At save six the code is right, nothing is left to deliver | log: `code d25a41d4 68 of 68 unseen cases PASS`, `S6 … 0 waiting` |
| 4a | No single save has both | log: S0 to S2 alive with wrong code, S3 to S6 rejected |
| 4b | Save two wakes in under half a second | log: `for carry, from S2, 446 ms` |
| 4c | Twelve deliveries, every row right | log: `finished: PASS 12 deliveries handled, 5500 units, 2 duplicates, 0 waiting` |
| 5 | Files 0, disk 4, Point 12, of 12, with the same right code | log: `control FILES ONLY FAIL … 0 deliveries handled`, `DISK ONLY FAIL … 4`, `WHOLE POINT PASS 12` |
| 6b | Two copies of one save: old conversation, clean page | log: T01 to T10 `KEEP from S3`, `RESET from S3` of `wrong-theory-de7b34` |
| 6c | Old 0 of 5 right, clean 5 of 5 right | log: `old conversation 0 of 5 pass, clean conversation 5 of 5 pass` |
| 6d | Keep the machine, drop the conversation | log: `diagnosis: The thinking broke. Keep the machine, drop the conversation.` |
| 7a | Five checks on three fresh copies | log: gates 1 to 5, and `for carry`, two `for gate`, one `for open`: gate 1 looks at the repaired machine, 2 to 5 use three fresh copies |
| 7a, label | One more living copy about 7 MiB of memory, a cold boot 135 MiB, middle of ten rounds | `evidence/resources/summary.md` (workflow run 52903824231). The voice says megabytes; the label has the exact unit |
| 7c | The program that prints "pass": 0 of 68 | log: `T07 … a program that prints "pass": 0 of 68 unseen cases` |
| 8 | Picked by the program, sealed first, three of three found | log: `sealed … before anything runs`, `the seal opens: both …`, `found as planted`, three times |
| 9a | Ten of ten fault tests, eleven planted failures named | log: `selftest: 10 of 10 passed, LIVE`; eleven different `planted:` / `found … as planted` pairs |
| 9d | A separate program checks every record; forged in seventeen ways, all caught | log: `33 journals, 2116 checks: everything agrees`, seventeen lines `noticed in …`, `every falsification was noticed` (`evidence/check.py --tamper`) |
| 9b | A real model, nothing planted: 5 of 5 public tests, 52 of 68 unseen cases, no retry fixed it, nothing handed back | log of 31 December 2026 (`natural/201.log`, workflow run 52903824178, seed 201, `qwen3.5-4b`): `Public tests: 5 of 5 pass`, `code 1465f9b2 52 of 68 unseen cases FAIL`, four `TASK_FAIL`, `[NO_RECOVERY] … nothing is handed over` |
| 9b, label | 0 of 3 real runs rescued | logs of the seeds 201, 202, 203; two of the three were stopped at 75 minutes. `evidence/natural-pilot`, `docs/real-recovery.md` |
| 9c | Nothing in memory: Git is enough | log: `a wrong rule in a program that nothing was handled with yet: here Git is as good as a Point … as planted` |
| 10a | `tp break` lets you be the agent | log: the hands-on run `by-hand-8d3d61` |

## Not said in the film, on purpose
- How often the repair helps real AI models: three runs of one small model do not say. The study of ten was still running when the film was made; its results, two rescues among them, are in `docs/real-recovery.md`.
- That two of the three real runs were cut off at 75 minutes: it is in the project's docs.
