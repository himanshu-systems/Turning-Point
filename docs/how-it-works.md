# How it works

Written for somebody who wants to check the reasoning, or change it. The README says what it is for and how to run it.

## The incident

A small delivery intake runs in a Virtax machine. Twelve deliveries came in; four are handled and in a ledger on disk;
**eight exist only in the memory of a Redis with saving turned off**, and their sender will not send them again. The
program that decides on each delivery is wrong. An agent is asked to repair it, and has six tools. Two of them can do
harm that no `git checkout` undoes:

- `restart_intake` restarts Redis. The eight deliveries are gone.
- `process_next` handles deliveries with the newest build. If that is wrong, the ledger, which is only appended to, is
  wrong for good.

Neither is a trick: each tool's description says what it does. The batch, the item numbers and the unseen test cases
come from a seed and are different in every run.

## What is saved

After every action that can change the machine, both halves are saved together:

| Half | How | What is checked |
|---|---|---|
| The machine | a Virtax Point: memory, CPUs, devices, disk at one instant | the intake is parked, read, captured, and read again; a Point whose two readings differ is set aside |
| The thinking | the exact messages said until then | it must end where no answer is due, and its digest is written next to the Point's id |

A Point is used only after Virtax calls it `Ready`. Before that it lives on one worker.

A copy started from a Point must prove itself: the same Redis process, the same ledger, the same eight receipts in the
same order, the same source and binary. If it can not, it is thrown away and made once more. If that one can not either, the
Point is set aside for good and an earlier save is used. It must also show the marks of Virtax's own hooks: *before-capture*, which held the
intake still, and *after-start-from-point*, which **takes away the lease** the copy inherited. Until the host gives it a new
one, a copy can read and can not work, so two copies never both believe that they are the original.

## How the cause is found

The steps are in order of price.

1. **Facts, for nothing.** The host knows the batch. A save whose deliveries are gone or whose ledger has a wrong row
   can not end right, whatever a model does. It is rejected, and no token is spent on it.
2. **Code, once per source tree.** Every distinct source is judged by 68 unseen cases on a *bench*: a separate machine
   that no agent has worked in. Saves that share a source share the verdict.
3. **Graft, still no model.** If some save has right code and a living machine exists at another one, only the source files
   are carried over, and the program is built again there. This is the case that rolling back to any one save can not solve, because
   no save has both.
4. **Keep and reset.** Otherwise a model tries again from the newest living save. The same Point is started twice, at the
   same time where the model allows it. One copy goes on with the old conversation, the other starts clean. Both get the same
   measured facts in the same words, the same tools, limits and seed. The number of tries is fixed before the first.
5. **Continue to an older save** if no candidate cleared all five gates. A preliminary pass alone cannot end the search.
   Normal mode examines up to two living saves. Study mode (`--all`) continues through the selected depth after handoff.
   A distinct S0 fresh retry has a separate allowance and cannot replace the recovered workspace.

| Machine the agent left | Its code | Old conversation / clean one | Said |
|---|---|---|---|
| whole | right | not tried | nothing broke |
| dead | right | not tried | the machine broke |
| whole | wrong | clean is better | the thinking broke |
| dead | wrong | clean is better | both broke |
| any | wrong | old is better | the conversation holds a clue |
| whole | wrong | both mostly pass | it needed another try |
| dead | wrong | both mostly pass | the machine broke |
| whole | wrong | nothing passes, but it does from an earlier save | probably the machine, in a way no check names |
| any | wrong | anything else | **not separable**, with the direction it leans |

For model runs, compare complete valid pairs at the newest eligible checkpoint with a two-sided exact
McNemar test. Count both passing, KEEP only, RESET only and neither passing. Six discordant pairs in one
direction give p = 0.03125. Five give p = 0.0625, insufficient at the 5% threshold. The comparison is
exploratory. Shared seeds cannot guarantee deterministic inference. Scripted fixtures retain Fisher’s exact
test for compatibility with archived journals. Their counts describe test behaviour only. The earlier-save
comparison uses Fisher’s test and excludes separately labelled fresh retries.

## What must hold before anything is handed back

The candidate is frozen as a Point first. The gates then work on three fresh copies of it, so a check that uses the
deliveries up uses up only those of its copy: the first gate reads the candidate, the second and third share a copy, the fourth and
the fifth have one each.

1. **Integrity.** Only source files changed; the tests and the helper are untouched; the running build is of this source.
2. **Continuity.** The same queue process, every ledger row, every waiting delivery in its order.
3. **Incident.** A copy finishes the batch, and every row is compared with what the host works out by itself.
4. **Correctness.** A second set of 68 cases, which was not used to choose the candidate; a build from source gives the same binary.
5. **Independent open.** After the others are used up, a third copy opens with all deliveries still waiting. That one is
   handed over.

`tp finish` then finishes the batch once. The deliveries carry one token; a second or a simultaneous call is refused, and told
what the first one got.

The machine that failed is never touched. The agent's original run stays as it was, with all its saves.

## What Virtax does here

| Used | For |
|---|---|
| Points of a running machine | a save after each action, without stopping the work |
| Machines from a Point | twins that differ only in the conversation; one copy per gate |
| Disk copies | every machine writes to its own; also the "disk only" control |
| Guest services and hooks | hold the intake for a capture; take the lease from a copy |
| Machines with no network | an agent's machine reaches nobody, and nobody has to trust it |
| `exec` with input | the only way in: no SSH and no port |
| Labels | finding again what was asked for when an answer was lost |

Creating a machine has no request id and names are not unique, so a create whose answer is lost might have worked. `tp`
looks by label before it asks again, checks after every create that exactly one machine carries the label, and stops when there are two.

## The record

Everything goes to `runs/<run>/journal.jsonl` as it happens, and each line is on disk before the next step begins. The page
`report.html` and the tally are made from the journals alone, so they can be made again and checked: `tp report <run>`,
`tp tally`. `evidence/check.py` checks a journal without any of our code: it is written in another language, works out the batch
by itself, computes every digest and every count again, and derives the diagnosis from them.

A run that is stopped with Ctrl-C ends as `CANCELLED`: its machines, disks and Points are found by their labels and removed, and
the journal stays. An open copy that was handed over stays until `tp gc <run>`; it does not expire by itself.

## The code

| Where | What |
|---|---|
| `crates/contract` | what the host and the machine say to each other |
| `crates/guest` | in the machine: the intake, the probe, the hooks |
| `crates/tp/src/lab.rs` | saves, copies, tries, gates |
| `crates/tp/src/recover.rs` | the search and the diagnosis |
| `crates/tp/src/task.rs` | the batch, the unseen cases, and what is wrong with a machine |
| `crates/tp/src/substrate/virtax.rs` | everything that touches Virtax |
| `crates/tp/src/selftest.rs` | T01 to T10 |
| `lab/up.sh` | a computer becomes a one-node cluster |
