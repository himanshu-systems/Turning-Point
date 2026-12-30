# What else is there

Read on 30 December 2026, at these commits: the README of each, and the code of the closest where it handles the conversation. We ran none of it. The hackathon was still
open, so any of them may have changed since.

**What we looked for:** somebody who starts one living machine twice, once with the agent's old conversation and once with a clean one,
to learn which of the two is broken. We did not find it in these repositories. That is a search, and no proof that nobody has it.

## Closest

| Project | Commit | What it does | What is different here |
|---|---|---|---|
| [Interleave](https://github.com/justrach/hackerman) | `99a046251b92` | forks a running project with the conversation of its agent, and restarts agents from each step to see where success flips | "a conversation forks with its machine" (its README, and `round/round2.py`). Here the two are taken apart: that is the test |
| [Forkline](https://github.com/boothlord/forkline) | `974144f17f70` | one branch per strategy from one memory state; a branch whose service lost its memory is rejected | it chooses among new strategies from one point. Here every save of a failed run is searched, and good code of a dead save is carried to a living one |
| [Snapreacher](https://github.com/Lambersonistaken/snapreacher) | `b0fb303da34f` | saves the machine before every model call; a person restarts any step with the same answer, a new one, or their own | the person picks the step. Here nobody picks, and five gates decide |
| [Checkpoint Agent](https://github.com/Ghost-Quantum/checkpoint-agent) | `0f0ebf6ec9b6` | saves before risky work, checks, keeps or rolls back | it drops what failed. Here the failed run is searched for what is still worth having |
| [Agent Rewind](https://github.com/spei04/agent-rewind) | `439fca552bf8` | tries again from saved files and policy state, and confirms with new tries | files, not processes |

## Around it

| Project | Commit | In one line |
|---|---|---|
| [Undo for AI agents](https://github.com/nikolas-sapa/virtax-hackathon) | `7a98088ce2a5` | rolls back every machine that may have heard a wrong guess |
| [Ramify](https://github.com/JahanzaibMohsin9/ramify) | `d8adccb79b5e` | forks a whole cluster and breaks each copy in another way |
| [MITOSIS](https://github.com/zalana28/mitosis) | `3f0d892de24b` | version control and speculative futures for running machines |
| [Lazarus](https://github.com/nightloom-dev/virtex-agent) | `a8031358df7f` | keeps a machine alive when its worker dies |
| [Headstart](https://github.com/SaltyTaro/headstart) | `6cf856353c15` | starts a machine before its memory has arrived |
| [Rewind](https://github.com/helenn-szn/Rewind) | `408295527313` | a trap server that saves an attacker's machine after every command |
| [Afterpoint](https://github.com/CallumMales11/afterpoint-virtax) | `49d293aa54f8` | finds an allocation again after its answer was lost |
| [Virtax PointTree](https://github.com/zuhalsicim/virtax-pointtree) | `d3e0b1ccefaa` | halves its way to a regression among saved stages |
| [Greybox](https://github.com/MatrixTechTeam/Rehearsal) | `8e679e58c843` | tries an agent's change on a fork of a database, for a person to approve |
| [Branchbox](https://github.com/gyubinh001/branchbox) | `420290a2e3b4` | steps of an agent as transactions |
| [NIVRA](https://github.com/Timioni001/NIVRA) | `4b90ed481c47` | prepare once, fork, run apart |
| [ForkRace](https://github.com/agungvg/forkrace-virtax) | `347bd2f0ae5b` | races alternatives and scores them |
| [Automata Workers](https://github.com/windgksh/AutomataWorkersPublic) | `71c3dec42276` | a fresh machine for every test of a batch of patches |
| [vx-ipv6](https://github.com/toufiqfarhan0/virtax-h) | `7a1738feee6f` | gives every machine an IPv6 address |

If a project here is described wrongly, that is our mistake. Tell us and we correct it.
