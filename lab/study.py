#!/usr/bin/env python3
"""Fixed-seed live study. The smoke test uses only a planted simulator fixture."""
import argparse
import collections
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys


def summarize(root, plan):
    lines = {r["run"]: r for r in json.loads((root / "tally.json").read_text())["lines"]}
    rows, costs, times, cases = [], collections.Counter(), [], []
    totals = collections.Counter()
    for seed in plan["seeds"]:
        name = f"{plan['scenario']}-{seed:06x}"
        folder = root / name
        if name not in lines:
            totals["missing"] += 1
            rows.append(f"| {seed} | missing | — | — | — | — |")
            continue
        line = lines.pop(name)
        events = [json.loads(s) for s in (folder / "journal.jsonl").read_text().splitlines()]
        def of(event):
            return [e for e in events if e["event"] == event]
        start = of("begun")[0]
        smoke = plan["smoke"]
        if (start["seed"] != seed or start["mode"] != ("SIMULATED" if smoke else "LIVE")
                or start["scripted"] != smoke or bool(start["planted"]) != smoke
                or start["scenario"] != plan["scenario"]):
            raise ValueError(f"mixed or unexpected evidence in {name}")
        valid = line["valid"] and bool(of("diagnosed"))
        rescued = valid and not line["passed"] and line["handed"] and line["finished"] is True
        result = ("invalid" if not valid else "initial pass" if line["passed"] else
                  "rescued" if rescued else "unrecovered")
        totals[result] += 1
        trials = [e["trial"] for e in of("trial_ended")]
        totals["invalid trials"] += line["spoiled"]
        usage = collections.Counter()
        for e in of("said"):
            if e["trial"] == "run":
                usage.update({"agent " + k: v for k, v in e["usage"].items()})
        for t in trials:
            group = "fresh" if t["save"] == "S0" and line["base"] != "S0" else "search"
            usage.update({group + " " + k: v for k, v in t["usage"].items()})
        costs.update(usage)
        if max(usage["search output"], usage["fresh output"]) > plan["budget"]:
            raise ValueError(f"budget exceeded in {name}")
        def count(key):
            c = line[key]
            return f"{c['passed']}/{c['of']}" if c["of"] else "—"
        rows.append(f"| [{seed}]({name}/journal.jsonl) | {result} | {count('keep')} | {count('reset')} | {count('over')} | {line['handed'] or '—'} |")
        if rescued:
            begin = next(e["at"] for e in of("state") if e["to"] == "SEARCHING")
            duration = of("handed_over")[0]["at"] - begin
            times.append(duration)
            saves = ', '.join(e["save"]["id"] + ' ' + e["save"]["after"] for e in of("saved"))
            rejected = ', '.join(e["save"] for e in of("skipped")) or 'none'
            cases.append(f"""### Seed {seed} · {line['handed']}

{start['model']}. {line['headline']}

Actions in order — {saves}. Rejected saves — {rejected}.
First verified handoff took {duration} ms from search start. The batch finished successfully.
All study attempts consumed {usage['search input']} input and {usage['search output']} output tokens.
Fresh retries consumed {usage['fresh input']} input and {usage['fresh output']} output tokens.

[Report]({name}/report.html) · [Patch]({name}/recovered/change.patch) · [Journal]({name}/journal.jsonl)
""")
    if lines:
        raise ValueError("unexpected runs in study directory")
    failed = totals["rescued"] + totals["unrecovered"]
    title = "SIMULATED · planted plumbing check" if plan["smoke"] else "Live Virtax · natural agent runs"
    report = [f"# {title}", "", f"Model requested: {plan['model']}. Planned runs: {len(rows)}.",
              f"Initial passes: {totals['initial pass']}. Verified rescues: {totals['rescued']}/{failed} valid failures.",
              f"Invalid runs: {totals['invalid']}. Missing runs: {totals['missing']}. Invalid trials: {totals['invalid trials']}.",
              f"Median time to verified handoff (ms): {statistics.median(times) if times else 'unavailable'}.",
              "", "KEEP and RESET show preliminary passes at the newest living save. Fresh starts from S0. A dash means no valid trials.",
              "", "| Seed | Result | KEEP | RESET | Fresh | Handoff |", "|---|---|---|---|---|---|", *rows,
              "", "## Total tokens across all runs", "", *[f"- {k}: {v}" for k, v in sorted(costs.items())],
              "", "## Verified recoveries", "", *(cases or ["None recorded."])]
    (root / "study.md").write_text("\n".join(report) + "\n")
    print(root / "study.md")
    return not (totals["invalid"] or totals["missing"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--count", type=int, choices=[10, 20], default=10)
    parser.add_argument("--model", default="local")
    parser.add_argument("--bin", default="target/release/tp")
    parser.add_argument("--smoke", action="store_true")
    parser.add_argument("--plan", action="store_true")
    args = parser.parse_args()
    smoke = args.smoke
    if not smoke and args.model.split(":")[0] not in ("local", "claude"):
        parser.error("a live model is required")
    plan = dict(smoke=smoke, scenario="wrong-theory" if smoke else "natural",
                model="script" if smoke else args.model, seeds=[301] if smoke else list(range(301, 301 + args.count)),
                tries=4 if smoke else 6, depth=2, turns=8, tokens=8000, budget=192000, seconds=1500)
    if args.plan:
        print(json.dumps(plan, indent=2))
        return True
    if not smoke and (not Path("/dev/kvm").exists() or not os.getenv("TP_GUEST_IMAGE")):
        parser.error("use the Linux Virtax server and source ~/.turning-point/env")
    cmd = [args.bin, "--runs", str(args.out)]
    subprocess.run([args.bin, "--version"], check=True)
    args.out.mkdir(parents=True, exist_ok=False)
    (args.out / "plan.json").write_text(json.dumps(plan, indent=2) + "\n")
    task = ["demo", "wrong-theory", "--backend", "sim"] if smoke else ["run", "--backend", "virtax", "--model", args.model]
    errors = False
    for seed in plan["seeds"]:
        options = [arg for k in ("tries", "depth", "turns", "tokens", "seconds") for arg in ("--" + k, str(plan[k]))]
        result = subprocess.run(cmd + task + ["--seed", str(seed), "--all", "--finish", "--clean",
                                              "--search-budget", str(plan["budget"])] + options)
        with (args.out / "attempts.jsonl").open("a") as log:
            print(json.dumps(dict(seed=seed, exit=result.returncode)), file=log)
        if result.returncode not in (0, 1) or (smoke and result.returncode):
            errors = True
            break  # inspect infrastructure before creating more machines
    subprocess.run(cmd + ["tally"], check=True)
    complete = summarize(args.out, plan)
    subprocess.run([sys.executable, "-I", "evidence/check.py", str(args.out)], check=True)
    return complete and not errors


if __name__ == "__main__":
    sys.exit(0 if main() else 1)
