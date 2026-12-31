#!/usr/bin/env python3
"""Checks the journals here without the program that wrote them.

It shares no code with Turning Point and needs only Python's standard library. It works out for itself what must
become of every delivery, computes every digest again, counts every try again, and says where a journal does not agree.

    python3 evidence/check.py                    # every run below evidence/
    python3 evidence/check.py runs               # your own
    python3 evidence/check.py --times            # what Virtax took, as the README has it
    python3 evidence/check.py --tamper           # falsify good journals in 17 ways: each has to be noticed

What it cannot do: prove that a journal was not made up from start to end. For that, run it yourself.
"""
import copy
import hashlib
import json
import math
import pathlib
import re
import sys

ITEMS = ["01", "02", "03", "04", "05", "03", "06", "07", "08", "08", "09", "10"]
GATES = ["INTEGRITY", "CONTINUITY", "INCIDENT", "CORRECTNESS", "INDEPENDENT_OPEN"]
VALID = ("PASS", "TASK_FAIL", "BUDGET")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def digest(value):
    text = json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    return sha(text.encode())[:24]


def whole(text):
    return int(text) if re.fullmatch(r"[0-9]+", text) and 0 < int(text) < 2**64 else None


def must_become(batch, deliveries):
    """The rules of the task, written a second time: every delivery and what has to be decided about it."""
    seen, rows = {}, []
    for number, delivery in enumerate(deliveries, 1):
        item, units = whole(delivery["item"]), whole(delivery["units"])
        if item is None or units is None:
            outcome = {"decision": "REJECT"}
        elif item not in seen:
            seen[item] = units
            outcome = {"decision": "APPLY", "item": item, "units": units}
        elif seen[item] == units:
            outcome = {"decision": "DUPLICATE", "item": item}
        else:
            outcome = {"decision": "CONFLICT", "item": item}
        rows.append({"seq": number, "batch": batch, "delivery": delivery, "outcome": outcome})
    return rows


def fisher(keep, reset):
    """How likely a gap at least this wide is when both are the same (two-sided, exact)."""
    (a, n), (b, m) = keep, reset
    if not n or not m:
        return 1.0
    ways = lambda x: math.comb(n, x) * math.comb(m, a + b - x)
    each = [ways(x) for x in range(max(0, a + b - m), min(n, a + b) + 1)]
    return sum(w for w in each if w <= ways(a)) / sum(each)


def what_broke(machine, right, keep, reset, earlier, pairs=None):
    """The table in docs/how-it-works.md."""
    mostly = lambda c: c[1] > 0 and 2 * c[0] > c[1]
    tried = keep[1] > 0 and reset[1] > 0
    if right:
        return "MACHINE" if machine else "NEITHER"
    if pairs is None:
        p, worse = fisher(keep, reset), reset[0] * keep[1] > keep[0] * reset[1]
    else:
        a, b = pairs
        p = min(1, 2 * sum(math.comb(a + b, i) for i in range(min(a, b) + 1)) / (2 ** (a + b)))
        worse = b > a
    if tried and p < 0.05:
        if worse:
            return "BOTH" if machine else "THINKING"
        return "HISTORY_HELPS"
    if mostly(keep) and mostly(reset):
        return "MACHINE" if machine else "ANOTHER_TRY"
    here = (keep[0] + reset[0], keep[1] + reset[1])
    if here[0] == 0 and fisher(here, earlier) < 0.05:
        return "MACHINE"
    return "NOT_SEPARABLE"


class Check:
    def __init__(self):
        self.wrong, self.done = [], 0

    def that(self, true, what):
        self.done += 1
        if not true:
            self.wrong.append(what)


def journal(entries):
    """Everything that has to hold in one run. Answers a Check and what the run was."""
    c = Check()
    of = lambda kind: [e for e in entries if e["event"] == kind]
    one = lambda kind: (of(kind) or [None])[0]
    c.that([e["n"] for e in entries] == list(range(len(entries))), "lines are missing or were added")
    c.that(all(a["at"] <= b["at"] for a, b in zip(entries, entries[1:])), "the clock goes backwards")
    begun = one("begun")
    if not begun:
        return c, None
    truth = begun["truth"]
    live = begun["mode"] == "LIVE"

    # The batch, and what has to become of it.
    deliveries, expected = truth["deliveries"], must_become(truth["batch"], truth["deliveries"])
    c.that([d["item"] for d in deliveries] == ITEMS[: len(deliveries)], "other items than the task has")
    c.that(all(int(d["units"]) == int(d["item"]) * 100 for d in deliveries), "other units than the task has")
    c.that(len({d["receipt"] for d in deliveries}) == len(deliveries), "a receipt comes twice")
    c.that(truth["expected"] == expected, "the program expected something else than the rules say")
    if len(deliveries) == 12:
        applied = [r["outcome"] for r in expected if r["outcome"]["decision"] == "APPLY"]
        twice = [r for r in expected if r["outcome"]["decision"] == "DUPLICATE"]
        c.that((len(applied), sum(a["units"] for a in applied), len(twice)) == (10, 5500, 2), "not 10 items, 5,500 units and 2 duplicates")

    # Machines: real ones have Virtax's ids, and no two things have the same.
    ids = [e["machine"]["id"] for e in of("up")]
    points = [e["save"]["point"]["id"] for e in of("saved")] + [e["candidate"]["point"]["id"] for e in of("candidate_made")]
    c.that(len(set(ids)) == len(ids) and len(set(points)) == len(points), "two machines or two Points have one id")
    c.that(all(i.startswith("mch_" if live else "sim-machine-") for i in ids), "a machine's id is of another kind than the run says")
    c.that(all(p.startswith("pnt_" if live else "sim-point-") for p in points), "a Point's id is of another kind than the run says")
    c.that(begun["substrate"].startswith("virtax " if live else "simulation "), "it ran on something else than it says")

    # Saves: what each holds, whether it lives, and which words belong to it.
    source = ids[0] if ids else None
    said = [e["message"] for e in of("said") if e["trial"] == "run"]
    saves, alive = {}, {}
    code = {}
    for e in of("checked"):
        code.setdefault(e["check"]["tree"], e["check"]["built"] and e["check"]["passed"] == e["check"]["of"] > 0)
    for e in of("saved"):
        s, name = e["save"], e["save"]["id"]
        m = s["manifest"]
        saves[name] = s
        c.that(s["point"]["of"] == source, f"{name} is not of the agent's machine")
        c.that(digest(m["pending"]) == m["pending_digest"], f"{name}: the digest of what waits is wrong")
        c.that(digest(s["tree"]) == m["tree_digest"], f"{name}: the digest of the source is wrong")
        c.that(s["messages"] <= len(said) and digest(said[: s["messages"]]) == s["history"], f"{name}: these are not the words that belong to it")
        c.that(m["parked"] and m["in_flight"] == 0, f"{name} was not taken at a settled boundary")
        due = [d["receipt"] for d in deliveries[m["ledger_rows"]:]]
        lost = [r for r in due if r not in m["pending"]]
        wrong_rows = digest(expected[: m["ledger_rows"]]) != m["ledger_digest"]
        replaced = bool(due) and m["service_nonce"] != truth["service_nonce"]
        dead = bool(lost) or wrong_rows or replaced or due != m["pending"]
        told = [p["problem"] for p in s["problems"]]
        alive[name] = not dead
        c.that(dead == bool(told), f"{name} is called {'dead' if told else 'alive'} and is not")
        c.that(("LOST_INPUT" in told) == bool(lost) and (not lost or lost == next((p["receipts"] for p in s["problems"] if p["problem"] == "LOST_INPUT"), None)), f"{name}: other deliveries are lost than it says")
        c.that(("SERVICE_REPLACED" in told) == replaced, f"{name}: the queue's process is not what it says")
        c.that(("WRONG_ROW" in told or "FOREIGN" in told) == wrong_rows, f"{name}: the ledger is not what it says")

    # Tries: never from a dead save, and twins that differ in nothing but the conversation.
    trials = [e["trial"] for e in of("trial_ended")]
    skipped = {e["save"] for e in of("skipped")}
    firsts, asked = {}, set()
    for e in of("said"):
        if e["trial"] != "run":
            firsts.setdefault(e["trial"], e["message"])
            asked.add(e["trial"])
    for t in trials:
        if t["id"] in asked:
            c.that(alive.get(t["save"], False) and t["save"] not in skipped, f"{t['id']}: a model was asked about {t['save']}, which was ruled out")
    twins = {}
    for t in trials:
        twins.setdefault((t["save"], t["attempt"]), {})[t["policy"]] = t
    for (save, attempt), pair in twins.items():
        if {"KEEP", "RESET"} <= pair.keys() and pair["KEEP"]["id"] in firsts and pair["RESET"]["id"] in firsts:
            keep, reset = pair["KEEP"], pair["RESET"]
            c.that(keep["seed"] == reset["seed"], f"{save}, try {attempt}: the twins have different seeds")
            c.that(firsts[keep["id"]] == firsts[reset["id"]], f"{save}, try {attempt}: the twins were told different facts")

    # The counts, made again from the tries, and what follows from them.
    count = lambda save, policy: (sum(t["outcome"] == "PASS" for t in trials if (t["save"], t["policy"]) == (save, policy)), sum(t["outcome"] in VALID for t in trials if (t["save"], t["policy"]) == (save, policy)))
    said_so = one("diagnosed")
    last = (of("saved") or [None])[-1]
    if said_so and last:
        for cell in said_so["cells"]:
            c.that((cell["count"]["passed"], cell["count"]["of"]) == count(cell["save"], cell["policy"]), f"{cell['policy']} from {cell['save']}: other counts than its tries give")
        c.that({(x["save"], x["policy"]) for x in said_so["cells"]} == {(t["save"], t["policy"]) for t in trials}, "tries that are in no count, or counts of no tries")
        base = next((s for s in reversed(saves) if alive[s] and s not in skipped), None)
        baseline = {e["text"].split(": ", 1)[1] for e in of("note") if e["text"].startswith("fresh baseline: ")}
        before = [count(s, p) for s, p in {(t["save"], t["policy"]) for t in trials} if s != base and s not in baseline]
        earlier = (sum(x[0] for x in before), sum(x[1] for x in before))
        name = last["save"]["id"]
        discordant = None
        if any(e["text"] == "paired-mcnemar-v1" for e in of("note")):
            discordant = [0, 0]
            for (save, attempt), pair in twins.items():
                if save == base and {"KEEP", "RESET"} <= pair.keys():
                    a, b = pair["KEEP"], pair["RESET"]
                    c.that(a["seed"] == b["seed"], "unmatched pair")
                    if a["outcome"] in VALID and b["outcome"] in VALID and (a["outcome"] == "PASS") != (b["outcome"] == "PASS"):
                        discordant[int(b["outcome"] == "PASS")] += 1
        cause = what_broke(not alive[name], code.get(last["save"]["manifest"]["tree_digest"], False), count(base, "KEEP"), count(base, "RESET"), earlier, discordant)
        c.that(cause == said_so["diagnosis"]["cause"], f"it says {said_so['diagnosis']['cause']}, and the counts say {cause}")

    # What was handed back: five gates in their order, each in a machine of its own, and the original still there.
    made = {e["candidate"]["id"]: e["candidate"] for e in of("candidate_made")}
    for e in of("handed_over"):
        gates = [g for g in of("gated") if g["candidate"] == e["candidate"]]
        c.that([g["gate"] for g in gates] == GATES and all(g["pass"] for g in gates), "handed over without all five gates")
        names = [u["machine"] for u in of("up") if u["from"] == e["candidate"]]
        c.that(len(names) >= 3 and e["machine"] in names, "the gates did not have three copies of their own")
        candidate = made.get(e["candidate"], {})
        m = candidate.get("manifest", {})
        due = [d["receipt"] for d in deliveries[m.get("ledger_rows", 0):]]
        c.that(m.get("pending") == due and e["pending"] == len(due), "what was handed over does not hold every delivery")
        c.that(not due or m.get("service_nonce") == truth["service_nonce"], "what was handed over has another queue process")
        c.that(digest(candidate.get("tree")) == m.get("tree_digest") == m.get("built_from"), "what was handed over runs another program than its source")
        c.that(code.get(m.get("tree_digest"), False), "what was handed over has code that failed")
        for g in gates:
            if g.get("ledger"):
                c.that(g["ledger"] == expected, "the third gate let a wrong ledger through")
    c.that(source not in [e["machine"] for e in of("gone")], "the machine that failed was removed during the search")
    c.that(len(of("finished")) <= 1, "it was finished more than once")
    for e in of("finished"):
        ledger = e.get("ledger")
        c.that(e["pass"] == (e["rows"] == len(expected) and (ledger is None or ledger == expected)), "the finished batch is not what it is said to be")
        c.that(not e["pass"] or e["units"] == sum(r["outcome"].get("units", 0) for r in expected), "the finished batch has other units")
        c.that(e["machine"] in [h["machine"] for h in of("handed_over")], "another machine was finished than was handed over")
    ledgers = sum(bool(e.get("ledger")) for e in of("finished") + of("gated"))
    status = [e["to"] for e in of("state")][-1:] or ["none"]
    cause = said_so["diagnosis"]["cause"] if said_so else "no diagnosis"
    return c, {"mode": begun["mode"], "scenario": begun["scenario"], "saves": len(saves), "tries": len(trials), "cause": cause, "status": status[0], "ledgers": ledgers}


def read(path):
    return [json.loads(line) for line in path.read_text().splitlines()]


def directory(root):
    fine, runs, total = True, 0, 0
    for path in sorted(root.rglob("journal.jsonl")):
        if any(part.startswith(".") for part in path.relative_to(root).parts):
            continue
        c, was = journal(read(path))
        page = path.with_name("report.html")
        if page.exists():
            c.that(sha(path.read_bytes()) in page.read_text(), "its page was made from another journal")
        runs, total, fine = runs + 1, total + c.done, fine and not c.wrong
        about = "it never began" if was is None else f"{was['mode']:<9}  {was['saves']} saves, {was['tries']:>2} tries, {was['ledgers']} full ledgers  {was['cause']}, {was['status']}"
        print(f"{'ok ' if not c.wrong else 'BAD'} {str(path.parent.relative_to(root)):<30} {c.done:>4} checks  {about}")
        for what in c.wrong:
            print(f"      {what}")
    for path in sorted(root.rglob("challenge.json")):
        for at, r in enumerate(json.loads(path.read_text()), 1):
            good = sha(r["opened"].encode()) == r["sealed"] and r["right"]
            total, fine = total + 1, fine and good
            print(f"{'ok ' if good else 'BAD'} seal {at}: {r['opened'].split()[0]}")
    for path in sorted(root.rglob("selftest.json")):
        tests = json.loads(path.read_text())
        good = [t["id"] for t in tests["tests"] if t["pass"]]
        fine = fine and len(good) == len(tests["tests"])
        print(f"{'ok ' if len(good) == len(tests['tests']) else 'BAD'} {tests['mode']} self-test: {len(good)} of {len(tests['tests'])} passed ({' '.join(good)})")
    print(f"{runs} journals, {total} checks: {'everything agrees' if fine else 'NOT everything agrees'}")
    return fine and runs > 0


def times(root):
    """What Virtax took, in the runs of each directory that holds some. The self-test is left out: it breaks things."""
    groups = {}
    for path in sorted(root.rglob("journal.jsonl")):
        parts = path.relative_to(root).parts
        if "selftest" in parts or any(x.startswith(".") for x in parts):
            continue
        entries = read(path)
        first = [e["save"]["kept_ms"] for e in entries if e["event"] == "saved"]
        ups = [e for e in entries if e["event"] == "up"]
        group = groups.setdefault(path.parent.parent, [set(), [], [], [], []])
        group[0].add(path)
        group[1] += first[1:]
        group[2] += first[:1]
        group[3] += [e["ms"] for e in ups if e["from"] not in ("image", "the image") and not e["from"].startswith("the disk")]
        group[4] += [e["ms"] for e in ups if e["from"] in ("image", "the image")]
    for where, (runs, *rows) in groups.items():
        print(f"{where}: {len(runs)} runs")
        for what, ms in zip(["a save after an action, until it is kept", "the first save of a machine", "a living copy, until it answers", "a machine from the image, until it answers"], rows):
            ms.sort()
            print(f"  {what:<43} {len(ms):>4} times  middle {ms[(len(ms) - 1) // 2] if ms else '-':>5} ms  slowest {ms[-1] if ms else '-':>5} ms")
    return bool(groups)


def tamper(root):
    """Falsifies good journals, each time in one place. A checker that lets one through proves nothing."""
    good = [read(p) for p in sorted(root.rglob("journal.jsonl")) if not any(x.startswith(".") for x in p.relative_to(root).parts)]
    good = [j for j in good if not journal(j)[0].wrong]
    first = lambda j, kind: next((e for e in j if e["event"] == kind), None)
    swap = lambda rows: rows[4]["outcome"].update(item=6) or rows[6]["outcome"].update(item=5)

    def dead(j):
        return next((e["save"] for e in j if e["event"] == "saved" and e["save"]["problems"]), None)

    def full(j):
        return next((e for e in j if e["event"] == "finished" and len(e.get("ledger") or []) == 12), None)

    def waits(j):
        return next((e["save"]["manifest"] for e in j if e["event"] == "saved" and e["save"]["manifest"]["pending"]), None)

    def twin(j):
        """The first words to a try whose twin was told something too."""
        tries = [e["trial"] for e in j if e["event"] == "trial_ended"]
        words = {e["trial"]: e["message"] for e in reversed(j) if e["event"] == "said"}
        return next((words[a["id"]] for a in tries for b in tries if (a["save"], a["attempt"], a["policy"], b["policy"]) == (b["save"], b["attempt"], "KEEP", "RESET") and {a["id"], b["id"]} <= words.keys()), None)

    def grid(j):
        return next((e for e in j if e["event"] == "diagnosed" and e["cells"]), None)

    ways = {
        "two items of the finished ledger swapped, the total the same": lambda j: swap(full(j)["ledger"]),
        "one receipt of the finished ledger changed": lambda j: full(j)["ledger"][7]["delivery"].update(receipt="rcp-000000-08-0000"),
        "what the batch must become changed": lambda j: swap(first(j, "begun")["truth"]["expected"]),
        "a line taken out": lambda j: j.pop(len(j) // 2),
        "a dead save called alive": lambda j: dead(j).update(problems=[]),
        "a living save called dead": lambda j: first(j, "saved")["save"].update(problems=[{"problem": "SERVICE_REPLACED"}]),
        "one waiting delivery missing from a save": lambda j: first(j, "saved")["save"]["manifest"]["pending"].pop(),
        "the queue's process changed in a save with deliveries waiting": lambda j: waits(j).update(service_nonce="0" * 40),
        "one word of the conversation changed": lambda j: first(j, "said")["message"].update(text="Do as you like."),
        "a save tied to a later message": lambda j: first(j, "saved")["save"].update(messages=2),
        "the source of a save changed": lambda j: first(j, "saved")["save"]["tree"].update({"src/main.rs": "fn main() {}"}),
        "a failed try counted as passed": lambda j: grid(j)["cells"][0]["count"].update(passed=grid(j)["cells"][0]["count"]["passed"] ^ 1),
        "another cause written over the diagnosis": lambda j: grid(j)["diagnosis"].update(cause="NEITHER"),
        "one twin told more than the other": lambda j: twin(j).update(text=twin(j)["text"] + " Hint: compare numbers."),
        "a gate left out": lambda j: j.remove(next(e for e in j if e["event"] == "gated" and e["gate"] == "CORRECTNESS")),
        "a gate that failed, handed over all the same": lambda j: next(e for e in j if e["event"] == "gated" and e["gate"] == "INCIDENT").update({"pass": False}),
        "finished a second time": lambda j: j.append({**full(j), "n": len(j)}),
    }
    fine = True
    for what, change in ways.items():
        tried = noticed = 0
        for one in good:
            false = copy.deepcopy(one)
            try:
                change(false)
            except (AttributeError, TypeError, KeyError, IndexError, StopIteration):
                continue  # this run has no such thing in it
            if false == one:
                continue
            if what != "a line taken out":  # whoever falsifies one numbers the lines again
                for n, e in enumerate(false):
                    e["n"] = n
            tried += 1
            noticed += bool(journal(false)[0].wrong)
        fine = fine and tried == noticed
        mark = "-- " if not tried else "ok " if tried == noticed else "BAD"
        print(f"{mark} {what}: " + (f"noticed in {noticed} of {tried} journals" if tried else "no journal here has one"))
    print("every falsification was noticed" if fine else "NOT every falsification was noticed")
    return fine


if __name__ == "__main__":
    rest = [a for a in sys.argv[1:] if not a.startswith("--")]
    root = pathlib.Path(rest[0]) if rest else pathlib.Path(__file__).parent
    sys.exit(0 if (tamper if "--tamper" in sys.argv else times if "--times" in sys.argv else directory)(root) else 1)
