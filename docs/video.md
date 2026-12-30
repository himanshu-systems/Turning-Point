# A live recording, 2 minutes 50

There is a finished film, made as code: [`video/`](../video/README.md). This is the script for recording the program itself instead,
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
| 0:00 | `target/release/tp demo split --controls --finish`, stopped at the line of S3 | "An agent is repairing this service. Eight accepted deliveries exist only in its memory. Here, at save three, the agent restarts it. They are gone. Three steps later it writes the right code. Now what do you roll back to? No single save has both." |
| 0:25 | "S6 rejected before any model call", then `GRAFT machine of S2, source of S6` | "Every save is a Virtax Point: memory, processes and disk of a running machine. Turning Point rejects the dead ones for nothing. Then it wakes the living machine of save two and gives it the code of save six. No model was asked." |
| 0:45 | the five gates, slowly | "Five gates, on three fresh copies. This one uses the deliveries up, and a third copy still has all eight." |
| 1:00 | the three `control` lines | "The same right code with only the files: fail. With a disk snapshot: fail, eight deliveries lost. With the whole Point: pass. That is why this needs Virtax." |
| 1:15 | `report.html` of that run, the track diagram, then "What was kept" | "Blue is the machine, orange is the thinking. The machine broke here. The thinking did not. The agent left 4 of 12 deliveries, we hand back 12." |
| 1:25 | `target/release/tp challenge --rounds 1`, the seal first | "But I could have staged that. So the program breaks something at random, and seals what it broke before it starts. This is the sha-256." |
| 1:35 | twins starting from the same save, old conversation and clean one | "When the code is wrong, the same machine is woken twice at the same instant. One has the agent's old conversation, one has a clean one. Nothing else differs." |
| 1:55 | the diagnosis, then "the seal opens", then `printf … \| sha256sum` | "It says what broke. Now the seal opens. And the hash fits." |
| 2:10 | the page of the study, the table with every run | *(only if the study was run: say its counts from the README, also the ones that are bad for us. Without it, show `tp challenge` here: the seal, the diagnosis, then `sha256sum`)* |
| 2:35 | `demo files-only --controls`, the line `control FILES ONLY PASS` | "And here you do not need us: nothing was handled yet, so plain Git does just as well." |
| 2:45 | the README, "Run it" | "One script makes a Linux server a cluster. `tp break` lets you be the agent, and break it your way." |

## If something goes wrong while recording

- `tp gc <run>` removes everything of a run, by its label.
- `tp report <run>` writes a page again from its journal.
- If a judge asks whether this is only our program talking: `lab/two-forks.sh` shows the claim with nothing but `vx`, and
  `python3 evidence/check.py` checks every journal without our code.
- Show a failure rather than hide it. The journal of every run is kept, and a judge may ask for one.

## Handing in

- The repository is public, and the README opens with what it does.
- The video is at most 3 minutes.
- Every member of the team has joined the Discord channel `#virtax-hackathon`.
- Read the rules once more at https://virtax.dev/hackathon/ before sending. The deadline is 2 January 2027, 23:59 CET, which is
  3 January, 04:29 in India. The last submission counts.
