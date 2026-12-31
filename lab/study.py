#!/usr/bin/env python3
"""Fixed-seed live study. The smoke test uses only a planted simulator fixture."""
import argparse
import collections
import json
import os
from pathlib import Path
import shutil
import signal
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
        cut = line["cut"]
        valid = line["valid"] and (cut or bool(of("diagnosed")))
        rescued = valid and not line["passed"] and line["handed"] and line["finished"] is True
        result = ("invalid" if not valid else "initial pass" if line["passed"] else
                  "rescued" if rescued else "stopped" if cut else "unrecovered")
        totals[result] += 1
        # What the agent did by itself is known even when the recovery after it was cut short.
        totals["failed by itself"] += any(e["to"] == "STALLED" for e in of("state"))
        if rescued:
            totals["by " + line["handed"]] += 1
        for key in ("keep", "reset", "over"):
            totals[key + " passed"] += line[key]["passed"]
            totals[key + " tries"] += line[key]["of"]
        trials = [e["trial"] for e in of("trial_ended")]
        totals["invalid trials"] += line["spoiled"]
        usage = collections.Counter()
        for e in of("said"):
            totals["read"] += e["usage"]["input"]  # tries that were cut short too
            totals["written"] += e["usage"]["output"]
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
    failed = totals["rescued"] + totals["unrecovered"] + totals["stopped"]
    title = "SIMULATED · planted plumbing check" if plan["smoke"] else "Live Virtax · natural agent runs"
    report = [f"# {title}", "", f"Model requested: {plan['model']}. Planned runs: {len(rows)}.",
              f"Initial passes: {totals['initial pass']}. Verified rescues: {totals['rescued']} of the {failed} runs that failed.",
              f"Stopped by the time limit while searching, counted as not rescued: {totals['stopped']}. Invalid runs: {totals['invalid']}. Missing runs: {totals['missing']}. Invalid trials: {totals['invalid trials']}.",
              f"Median time to verified handoff (ms): {statistics.median(times) if times else 'unavailable'}.",
              "", "| Measured | Result |", "|---|---|",
              f"| Runs planned / begun | {len(rows)} / {len(rows) - totals['missing']} |",
              f"| Did the job by itself | {totals['initial pass']} |",
              f"| Failed by itself | {totals['failed by itself']} |",
              f"| Rescued, handed over and finished right | {totals['rescued']} |",
              *(f"| Rescued by {k} | {totals['by ' + k]} |" for k in ("KEEP", "RESET", "GRAFT", "AS_IS")),
              f"| Not rescued after all tries | {totals['unrecovered']} |",
              f"| Not rescued: the search was stopped by the time limit | {totals['stopped']} |",
              f"| Invalid: the agent was stopped, or a machine or the model's server failed | {totals['invalid']} |",
              f"| KEEP tries at the newest living save that passed | {totals['keep passed']} of {totals['keep tries']} |",
              f"| RESET tries at the newest living save that passed | {totals['reset passed']} of {totals['reset tries']} |",
              f"| Fresh starts that passed | {totals['over passed']} of {totals['over tries']} |",
              f"| Median time to a verified handoff | {f'{statistics.median(times) / 60000:.1f} min' if times else 'none'} |",
              f"| Tokens read / written | {totals['read']:,} / {totals['written']:,} |",
              "", "KEEP and RESET show preliminary passes at the newest living save. Fresh starts from S0. A dash means no valid trials.",
              "", "| Seed | Result | KEEP | RESET | Fresh | Handoff |", "|---|---|---|---|---|---|", *rows,
              "", "## Total tokens across all runs", "", *[f"- {k}: {v}" for k, v in sorted(costs.items())],
              "", "## Verified recoveries", "", *(cases or ["None recorded."])]
    (root / "study.md").write_text("\n".join(report) + "\n")
    print(root / "study.md")
    return not (totals["invalid"] or totals["stopped"] or totals["missing"])


def finish(root, plan, binary):
    subprocess.run([binary, "--runs", str(root), "tally"], check=True)
    complete = summarize(root, plan)
    subprocess.run([sys.executable, "-I", "evidence/check.py", str(root)], check=True)
    return complete


def join(root, parts, binary):
    """One study out of parts that were made on several computers, each with the same whole plan and its own seeds."""
    plans = [json.loads((p / "plan.json").read_text()) for p in parts]
    if any(p != plans[0] for p in plans):
        raise ValueError("these parts follow different plans")
    attempts = [json.loads(s) for p in parts for s in (p / "attempts.jsonl").read_text().splitlines()]
    seeds = [a["seed"] for a in attempts]
    if len(set(seeds)) != len(seeds) or set(seeds) - set(plans[0]["seeds"]):
        raise ValueError("a seed is there twice, or is not in the plan")
    root.mkdir(parents=True, exist_ok=False)
    (root / "plan.json").write_text(json.dumps(plans[0], indent=2) + "\n")
    attempts.sort(key=lambda a: a["seed"])
    (root / "attempts.jsonl").write_text("".join(json.dumps(a) + "\n" for a in attempts))
    for part in parts:
        for folder in part.glob(plans[0]["scenario"] + "-*"):
            shutil.copytree(folder, root / folder.name)
            if not (root / folder.name / "report.html").exists():  # a log holds the journals and not the pages
                subprocess.run([binary, "report", str(root / folder.name)], check=True)
    return finish(root, plans[0], binary)


def attempt(command, minutes):
    """The exit code, and whether the time was up. It is then stopped the way a person stops it, so that it clears up."""
    process = subprocess.Popen(command)
    try:
        return process.wait(minutes and minutes * 60), False
    except subprocess.TimeoutExpired:
        process.send_signal(signal.SIGINT)
    try:
        return process.wait(300), True
    except subprocess.TimeoutExpired:
        process.kill()
        return process.wait(), True


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--count", type=int, choices=[10, 20], default=10)
    parser.add_argument("--model", default="local")
    parser.add_argument("--bin", default="target/release/tp")
    parser.add_argument("--smoke", action="store_true")
    parser.add_argument("--plan", action="store_true")
    parser.add_argument("--seed", type=int, help="only this seed of the plan, for a study on several computers")
    parser.add_argument("--minutes", type=int, help="stop a run after so long; it then counts as invalid")
    parser.add_argument("--join", type=Path, nargs="+", help="make --out from the directories of such a study")
    args = parser.parse_args()
    if args.join:
        return join(args.out, args.join, args.bin)
    smoke = args.smoke
    if not smoke and args.model.split(":")[0] not in ("local", "claude"):
        parser.error("a live model is required")
    plan = dict(smoke=smoke, scenario="wrong-theory" if smoke else "natural",
                model="script" if smoke else args.model, seeds=[301] if smoke else list(range(301, 301 + args.count)),
                tries=4 if smoke else 6, depth=2, turns=8, tokens=8000, budget=192000, seconds=1500)
    if args.seed is not None and args.seed not in plan["seeds"]:
        parser.error("the plan does not have this seed")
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
    for seed in plan["seeds"] if args.seed is None else [args.seed]:
        options = [arg for k in ("tries", "depth", "turns", "tokens", "seconds") for arg in ("--" + k, str(plan[k]))]
        code, stopped = attempt(cmd + task + ["--seed", str(seed), "--all", "--finish", "--clean",
                                              "--search-budget", str(plan["budget"])] + options, args.minutes)
        with (args.out / "attempts.jsonl").open("a") as log:
            print(json.dumps(dict(seed=seed, exit=code, **({"stopped": True} if stopped else {}))), file=log)
        if code not in (0, 1) or (smoke and code):
            errors = True
            break  # inspect infrastructure before creating more machines
    if args.seed is not None and not smoke:
        subprocess.run([sys.executable, "-I", "evidence/check.py", str(args.out)], check=True)
        return not errors
    return finish(args.out, plan, args.bin) and not errors


if __name__ == "__main__":
    sys.exit(0 if main() else 1)
