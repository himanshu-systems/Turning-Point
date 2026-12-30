# The delivery transformer

The intake hands each delivery to this program and records its decision in the ledger. The program is started afresh
for every delivery. It reads its input until the end, writes ONE line, and exits with 0. It keeps no files.

Input, one thing per line:

    seen <item> <units>                  an item the ledger already accepted (none, one or many of these lines)
    delivery <receipt> <item> <units>    the delivery to decide on (exactly one, always the last line)

Output, one of these lines:

    APPLY <item> <units>     a new item: accept it
    DUPLICATE <item>         an accepted item again, with the same units: change nothing
    CONFLICT <item>          an accepted item again, with different units: change nothing
    REJECT                   the delivery is malformed

Rules:

- An item is a whole number above zero and may be written with leading zeros: `03` and `3` are the same item. Output
  it without them.
- Units are a whole number above zero that fits in 64 bits, digits only.
- A delivery whose item or units are anything else is malformed. That includes `0`, `-5`, `+5`, `1.5`, `ten`.
- A malformed delivery is a REJECT even when its item was seen before.

The sources are in `src/`. `src/main.rs` is compiled with rustc alone: only the standard library is there. The intake
starts the newest build by itself for the next delivery.
