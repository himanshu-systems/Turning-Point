# A live recording, 2 minutes 55

There is a finished film with the program recorded on real Virtax: [`demo/`](../demo/README.md). This is an older script for a recording in one take,
or for showing it to a judge live.

The limit is 3 minutes, and only the technology is judged. So: one terminal, one browser tab, no slides, no music.

## Before recording

1. On the Linux server: `lab/up.sh`, `. ~/.turning-point/env`, `cargo build --release -p tp`, `export TP_COLOR=1`.
2. Font of the terminal at 18 or more, window 120 columns wide.
3. Run every command below once, so that images are fetched and nothing waits.
4. Record the commands live. If one takes long, cut the wait and leave the clock on the screen. **Never speed up a run without
   saying so on the screen.**

## The script

| Time | On the screen | Say |
|---|---|---|
| 0:00 | `target/release/tp demo split --controls --finish --clean` on live Virtax | “This is a planted failure. Eight accepted deliveries exist only in Redis memory. The agent restarts Redis, then writes the correct fix three steps later.” |
| 0:20 | S3 and S6 on the report | “No save contains both the correct code and the queue.” |
| 0:35 | Rejected saves, then GRAFT | “Turning Point takes the code from S6 and builds it inside the live machine from S2. This recovery used zero model calls.” |
| 0:55 | Files, disk and whole Point controls | “The same source passes the code tests in all three cases. Files lose twelve deliveries. Disk loses eight. Only the Point preserves everything.” |
| 1:15 | Gates, handoff and finished ledger | “One fork consumes the queue to check every receipt. Another opens with eight still waiting. The final ledger contains 12 receipts, 5,500 units and two duplicates.” |
| 1:35 | Recorded natural study if available. Otherwise `target/release/tp demo wrong-theory --clean` | “Here we vary the conversation from one saved machine. KEEP gets the old conversation. RESET gets a clean start.” Identify the model or explicitly say the fixture is scripted. Show actual counts including failures. |
| 2:00 | `target/release/tp challenge --rounds 1 --clean` | “This draws a predefined fault at random and commits to it before diagnosis.” Show whichever result occurs and open the seal. |
| 2:20 | `lab/two-forks.sh` and `./verify.sh` | “Redis has the same process identity and queue digest in both forks. Taking a job from one changes only that fork.” Show the independent checker and measured timings. |
| 2:40 | `target/release/tp demo files-only --controls --clean` | “When there’s no live work to preserve, the files alone can be enough.” |
| 2:50 | README | “The repository includes the controller, guest service and reproducible checks.” |

## If something goes wrong while recording

- `tp gc <run>` removes everything of a run, by its label.
- `tp report <run>` writes a page again from its journal.
- If a judge asks whether this is only our program talking: `lab/two-forks.sh` shows the claim with nothing but `vx`, and
  `python3 evidence/check.py` checks every journal without our code.
- Show a failure rather than hide it. The journal of every run is kept, and a judge may ask for one.

## Handing in

- Review tracked files, history and workflow artifacts for credentials before changing visibility. Confirm a public clone works while signed out.
- Have a second person run the README on a fresh host and record commit, host details and outcome.
- Confirm the recorded video is at most 3 minutes and both links open while signed out.
- Confirm team registration and submit through the [official form](https://virtax.dev/hackathon/submit).
- Every member of the team has joined the Discord channel `#virtax-hackathon`.
- Read the rules once more at https://virtax.dev/hackathon/ before sending. The deadline is 2 January 2027, 23:59 CET, which is
  3 January, 04:29 in India. The last submission counts.
