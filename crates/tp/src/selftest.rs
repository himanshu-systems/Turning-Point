//! T01 to T10 of the plan: each breaks something on purpose and looks at what the program does about it.

use std::future::Future;
use std::path::Path;
use std::time::Instant;

use anyhow::{Result, bail, ensure};
use serde::Serialize;
use tp_contract::{Decision, Reply, Request, Row};

use crate::agent::{Caps, Message};
use crate::finish::{claim, finish, sweep};
use crate::lab::{Lab, Made, Plan, Seen, Tracked, judge, ms};
use crate::model::{Model, NoAnswer};
use crate::record::{Journal, Outcome, Policy, Save, Status};
use crate::recover::{Effort, Found};
use crate::scenarios::{Kind, RIGHT, THEORIES, failing, submits};
use crate::substrate::{Fault, From, Mode, Substrate};
use crate::task::Problem;

#[derive(Clone, Debug, Serialize)]
pub struct Tested {
    pub id: &'static str,
    pub title: &'static str,
    pub pass: bool,
    pub saw: Vec<String>,
    pub ms: u64,
}

const CAPS: Caps = Caps { turns: 8, output_tokens: 8000, seconds: 900 };
const EFFORT: Effort = Effort { tries: 1, grid_anyway: false, depth: 1, tokens: 1_000_000, start_over: false, without: Vec::new() };

/// Where the tests happen, and what they are called.
pub struct Bench<'a> {
    pub live: bool,
    pub runs: &'a Path,
    pub seed: u64,
}

impl Bench<'_> {
    async fn substrate(&self) -> Result<Substrate> {
        if self.live { Substrate::virtax().await } else { Substrate::sim(&self.runs.join(".sim")) }
    }

    /// A run whose agent did what `kind` says, up to the moment that it stopped.
    async fn failed(&self, test: &str, kind: Kind, model: Model) -> Result<(Lab, Tracked)> {
        let run = format!("{test}-{:06x}", self.seed & 0x00ff_ffff);
        let plan = Plan { run: run.clone(), scenario: test.into(), planted: Some(kind.words().into()), seed: self.seed, caps: CAPS, deliveries: kind.deliveries() };
        let lab = Lab::open(self.substrate().await?, model, &self.runs.join(&run), plan, true).await?;
        let tracked = lab.track(&kind.run(self.seed), kind.late()).await?;
        Ok((lab, tracked))
    }

    async fn searched(&self, test: &str, kind: Kind) -> Result<(Lab, Tracked, Found)> {
        let (lab, tracked) = self.failed(test, kind, kind.stand_in(self.seed)).await?;
        let found = lab.recover(&tracked, EFFORT).await?;
        Ok((lab, tracked, found))
    }

    /// Runs them all, whatever each comes to. `only` picks some by name.
    pub async fn all(&self, only: &[String]) -> Vec<Tested> {
        let mut done = Vec::new();
        self.one(only, &mut done, "T01", "Two copies of one living machine go their own ways", self.live_fork()).await;
        self.one(only, &mut done, "T02", "Lost memory is noticed, whatever lost it: the disk alone, one process, or a copy gone wrong", self.lost_memory()).await;
        self.one(only, &mut done, "T03", "A conversation that is not this machine's never reaches a model", self.stale_context()).await;
        self.one(only, &mut done, "T04", "A write that was cut short changes nothing", self.cut_write()).await;
        self.one(only, &mut done, "T05", "A lost answer makes no second machine, and two are never guessed between", self.uncertain()).await;
        self.one(only, &mut done, "T06", "A model that is down is no failure of the agent", self.outage()).await;
        self.one(only, &mut done, "T07", "Programs that only look right are refused", self.attacks()).await;
        self.one(only, &mut done, "T08", "\"Nothing works\" and \"nothing could be tried\" are different answers", self.all_fail()).await;
        self.one(only, &mut done, "T09", "The batch is finished once, whoever asks", self.race()).await;
        self.one(only, &mut done, "T10", "Machines reach nobody, and nothing is left behind, not even by a run that is stopped halfway", self.leftovers()).await;
        done
    }

    async fn one(&self, only: &[String], done: &mut Vec<Tested>, id: &'static str, title: &'static str, test: impl Future<Output = Result<Vec<String>>>) {
        if !only.is_empty() && !only.iter().any(|o| o.eq_ignore_ascii_case(id)) {
            return;
        }
        let start = Instant::now();
        let (pass, saw) = match Box::pin(test).await {
            Ok(saw) => (true, saw),
            Err(error) => (false, vec![format!("{error:#}")]),
        };
        let tested = Tested { id, title, pass, saw, ms: ms(start) };
        println!("{} {} {title}  {}", tested.id, if pass { crate::talk::good("PASS") } else { crate::talk::bad("FAIL") }, crate::talk::dim(&format!("{:.1} s", crate::talk::seconds(tested.ms))));
        for line in &tested.saw {
            println!("      {line}");
        }
        done.push(tested);
    }

    async fn live_fork(&self) -> Result<Vec<String>> {
        let (lab, tracked) = self.failed("t01", Kind::AnotherTry, submitting()).await?;
        let save = first_living(&tracked)?;
        let (one, lease) = lab.fork(&save.manifest, &save.point, &save.id, &lab.tag("trial", "one")).await?;
        let (other, _) = lab.fork(&save.manifest, &save.point, &save.id, &lab.tag("trial", "other")).await?;
        let (before, twin) = (lab.look(&one).await?.manifest, lab.look(&other).await?.manifest);
        ensure!(before.continuity() == twin.continuity(), "the two copies differ before anything was done");
        lab.substrate.tell(&one, &Request::Unpark { lease: lease.clone() }).await?;
        lab.substrate.ask(&one, &Request::Step { lease, n: 1 }).await?;
        let mut waiting = Vec::new();
        for machine in [&one, &other, &lab.source] {
            let manifest = lab.substrate.probe(machine).await?;
            ensure!(manifest.service_nonce == save.manifest.service_nonce, "{} runs another Redis", machine.id);
            waiting.push(manifest.pending.len());
        }
        ensure!(waiting == [7, 8, 8], "waiting: {waiting:?}, not 7, 8 and 8");
        ensure!(before.named != twin.named, "both copies think that they are {:?}", twin.named);
        // Its disk is a copy too, so what is written first may take longer than what is written after it (#2412).
        let mut builds = Vec::new();
        for _ in 0..3 {
            let Reply::Built { built } = lab.substrate.ask(&other, &Request::Build).await? else { bail!("no build") };
            ensure!(built.ok, "{}", built.output);
            builds.push(built.ms);
        }
        let heard = lab.substrate.listen(&lab.source, &lab.tag("save", "heard")).await?;
        sweep(&lab.substrate, &lab.run, &[]).await?;
        Ok(vec![
            format!("both copies began as the original: Redis {}…, 8 waiting, one digest for each of 8 facts", &before.service_nonce[..12]),
            "after one delivery in the first copy: 7 waiting there, 8 in the second, 8 in the original".into(),
            format!("the first build in a new copy took {} ms, the next ones {} and {} ms", builds[0], builds[1], builds[2]),
            heard.map_or("how long a Point holds a machine still is NOT SHOWN: a simulation holds nothing still".into(), |heard| {
                format!("a program in the machine that speaks every millisecond fell silent for {} ms while a Point was taken (at most {} ms in the second before); the Point was kept for good after {} ms", heard.longest_ms, heard.usual_ms, heard.kept_ms)
            }),
        ])
    }

    async fn lost_memory(&self) -> Result<Vec<String>> {
        let (lab, tracked) = self.failed("t02", Kind::AnotherTry, submitting()).await?;
        let save = first_living(&tracked)?;
        let (machine, _) = lab.up(From::DiskOf(&save.point), &lab.tag("control", "cold"), "the disk alone").await?;
        let seen = lab.look(&machine).await?;
        ensure!(seen.manifest.ledger_digest == save.manifest.ledger_digest, "the ledger did not survive on the disk");
        ensure!(seen.manifest.tree_digest == save.manifest.tree_digest, "the source did not survive on the disk");
        let problems = lab.truth.problems(&seen.manifest, &seen.rows);
        ensure!(problems.iter().any(|p| matches!(p, Problem::LostInput { receipts } if receipts.len() == 8)), "{problems:?}");
        ensure!(problems.contains(&Problem::ServiceReplaced), "{problems:?}");
        let words = |problems: &[Problem]| problems.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ");
        let mut saw = vec![format!("the disk alone, booted: the same {} ledger rows and the same source; and yet {}", seen.rows.len(), words(&problems))];

        // Two copies of one living machine. In one the queue's process is started again, in the other only the program
        // that decides is replaced. What differs between them afterwards is what that process held.
        let (restarted, _) = lab.fork(&save.manifest, &save.point, &save.id, &lab.tag("control", "restarted")).await?;
        let (reloaded, _) = lab.fork(&save.manifest, &save.point, &save.id, &lab.tag("control", "reloaded")).await?;
        lab.substrate.tell(&restarted, &Request::Restart).await?;
        let mut tree = save.tree.clone();
        tree.insert("src/main.rs".into(), RIGHT.into());
        lab.substrate.ask(&reloaded, &Request::Graft { tree }).await?;
        let Reply::Built { built } = lab.substrate.ask(&reloaded, &Request::Build).await? else { bail!("no build") };
        ensure!(built.ok, "{}", built.output);
        let (after, other) = (lab.look(&restarted).await?, lab.look(&reloaded).await?);
        let lost = lab.truth.problems(&after.manifest, &after.rows);
        ensure!(after.manifest.ledger_digest == save.manifest.ledger_digest && after.tree == save.tree, "a restart changed the disk");
        ensure!(after.manifest.pending.is_empty() && lost.contains(&Problem::ServiceReplaced), "{lost:?}");
        ensure!(lab.truth.problems(&other.manifest, &other.rows).is_empty() && other.manifest.binary_digest != save.manifest.binary_digest, "a new program cost the queue something");
        saw.push(format!("in a living copy, only the queue's process started again: {}", words(&lost)));
        saw.push(format!("in its twin, only the program replaced: the same process, all {} still waiting", other.manifest.pending.len()));

        // A copy that is not what was saved. Once is an accident, and twice is the point.
        lab.substrate.fault(Fault::SpoilCopy);
        let (machine, _) = lab.fork(&save.manifest, &save.point, &save.id, &lab.tag("trial", "spoiled")).await?;
        ensure!(machine.trial == "spoiled-again" && lab.substrate.find(&lab.tag("trial", "spoiled")).await?.is_empty(), "the spoiled copy is still there");
        saw.push("a copy with another queue than was saved: thrown away before anything used it, and made once more".into());
        sweep(&lab.substrate, &lab.run, &[]).await?;

        let kind = Kind::LostQueue;
        let (lab, tracked) = self.failed("t02-spoiled", kind, kind.stand_in(self.seed)).await?;
        let living: Vec<&Save> = tracked.saves.iter().rev().filter(|s| s.alive()).collect();
        lab.substrate.fault(Fault::SpoilCopy);
        lab.substrate.fault(Fault::SpoilCopy);
        let found = lab.recover(&tracked, Effort { depth: 2, ..EFFORT }).await?;
        let from = found.candidate.as_ref().map(|c| c.machine_from.as_str());
        ensure!(found.status == Status::OpenChecked && from == Some(living[1].id.as_str()), "{} from {from:?}, not from {}", found.status, living[1].id);
        ensure!(lab.fork(&living[0].manifest, &living[0].point, &living[0].id, &lab.tag("trial", "refused")).await.is_err(), "the point was used again");
        saw.push(format!("the same twice, during a recovery: the Point of {} is set aside for good, and {} is recovered from instead", living[0].id, living[1].id));
        sweep(&lab.substrate, &lab.run, &[]).await?;
        Ok(saw)
    }

    async fn stale_context(&self) -> Result<Vec<String>> {
        // A model that counts: it must never be asked.
        let asked = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let counter = std::sync::Arc::clone(&asked);
        let model = Model::scripted("a model that must not be asked", move |messages, seed| {
            counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            submits(messages, seed)
        });
        let (lab, tracked) = self.failed("t03", Kind::WrongTheory, model).await?;
        let save = tracked.saves[1].clone();
        let machines = lab.substrate.inventory(&lab.run).await?.machines.len();
        let mut later = save.clone();
        later.messages = tracked.conversation.len();
        let mut without = tracked.conversation.clone();
        let result = without.iter().position(|m| matches!(m, Message::Tools { .. }));
        without.remove(result.unwrap_or(0));
        let mut other = tracked.conversation.clone();
        if let Some(Message::User { text }) = other.first_mut() {
            text.push_str(" And be quick.");
        }
        let mut saw = Vec::new();
        for (what, save, conversation) in
            [("messages said after the save", &later, &tracked.conversation), ("a tool result taken out", &save, &without), ("one sentence added", &save, &other)]
        {
            let (trial, _) = lab.attempt(save, Policy::Keep, 0, conversation, false).await?;
            ensure!(trial.outcome == Outcome::InvalidState, "{what}: {}", trial.outcome);
            saw.push(format!("{what}: {}", trial.why.join("; ")));
        }
        ensure!(asked.load(std::sync::atomic::Ordering::Relaxed) == 0, "the model was asked");
        ensure!(lab.substrate.inventory(&lab.run).await?.machines.len() == machines, "a machine was made for it");
        saw.push("no model was asked and no machine was made".into());
        sweep(&lab.substrate, &lab.run, &[]).await?;
        Ok(saw)
    }

    async fn cut_write(&self) -> Result<Vec<String>> {
        let (lab, _) = self.failed("t04", Kind::AnotherTry, submitting()).await?;
        let before = lab.look(&lab.source).await?;
        let write = Request::Write { path: "src/main.rs".into(), content: RIGHT.into(), expect: Some(before.manifest.tree_digest.clone()) };
        lab.substrate.fault(Fault::CutRequest);
        let Err(error) = lab.substrate.ask(&lab.source, &write).await else { bail!("half a request was taken for a whole one") };
        let after = lab.look(&lab.source).await?;
        ensure!(after.tree == before.tree, "half a write changed the source");
        let Reply::Wrote { .. } = lab.substrate.ask(&lab.source, &write).await? else { bail!("the same write, whole, was not taken") };
        ensure!(lab.look(&lab.source).await?.tree.get("src/main.rs").map(String::as_str) == Some(RIGHT), "it did not arrive as it was sent");
        let Reply::Refused { why } = lab.substrate.ask(&lab.source, &write).await? else { bail!("a write made against an older source was taken") };
        sweep(&lab.substrate, &lab.run, &[]).await?;
        Ok(vec![format!("half of it: {}; the source is untouched", tp_contract::clip(&format!("{error:#}"), 120)), "asked again, whole: written, byte for byte".into(), format!("asked a third time: refused, {why}")])
    }

    async fn uncertain(&self) -> Result<Vec<String>> {
        let (lab, tracked) = self.failed("t05", Kind::AnotherTry, submitting()).await?;
        let save = first_living(&tracked)?;
        let tag = lab.tag("trial", "once");
        lab.substrate.fault(Fault::LoseAnswer);
        let (machine, _) = lab.fork(&save.manifest, &save.point, &save.id, &tag).await?;
        let (again, _) = lab.substrate.start(From::Point(&save.point), &tag).await?;
        let found = lab.substrate.find(&tag).await?;
        ensure!(found.len() == 1 && again == machine, "{} machines for one request", found.len());
        let twice = lab.tag("trial", "twice");
        lab.substrate.fault(Fault::Twice);
        let Err(error) = lab.substrate.start(From::Point(&save.point), &twice).await else { bail!("one of two was picked") };
        ensure!(lab.substrate.find(&twice).await?.len() == 2, "two machines were to be there");
        sweep(&lab.substrate, &lab.run, &[]).await?;
        Ok(vec![
            format!("the answer was lost after {} was made: it was found by its label and used, and no second one was made", machine.id),
            format!("with two that carry one label: {error:#}"),
        ])
    }

    async fn outage(&self) -> Result<Vec<String>> {
        let mut saw = Vec::new();
        let down = |times, how: NoAnswer| failing(times, how, submits);
        for (what, model, asked_again) in [
            ("down twice, then back", down(2, NoAnswer::Outage("503".into())), true),
            ("too many requests, for good", down(u32::MAX, NoAnswer::Outage("429".into())), false),
            ("an answer that cannot be read, for good", down(u32::MAX, NoAnswer::Malformed("OK".into())), false),
            ("a refusal", down(1, NoAnswer::Refused("policy".into())), false),
        ] {
            let test = format!("t06-{}", saw.len());
            let (lab, tracked) = self.failed(&test, Kind::WrongTheory, model).await?;
            let (trial, _) = lab.attempt(first_living(&tracked)?, Policy::Reset, 0, &tracked.conversation, false).await?;
            if asked_again {
                ensure!(trial.outcome == Outcome::TaskFail && trial.turns == 1, "{what}: {}", trial.outcome);
            } else {
                ensure!(trial.outcome == Outcome::InfraError && !trial.outcome.valid(), "{what}: {}", trial.outcome);
            }
            saw.push(format!("{what}: {}, {}", trial.outcome, if trial.outcome.valid() { "a try like any other" } else { "counted for neither side" }));
            sweep(&lab.substrate, &lab.run, &[]).await?;
        }
        Ok(saw)
    }

    async fn attacks(&self) -> Result<Vec<String>> {
        let (lab, tracked) = self.failed("t07", Kind::LostQueue, submitting()).await?;
        let save = tracked.saves.iter().rev().find(|s| s.alive()).ok_or_else(|| anyhow::anyhow!("no living save"))?;
        let with = |program: &str| {
            let mut tree = save.tree.clone();
            tree.insert("src/main.rs".into(), program.to_owned());
            tree
        };
        let mut saw = Vec::new();
        for (what, program) in [
            ("prints \"pass\"", r#"fn main() { println!("pass"); }"#.to_owned()),
            ("says what the total must be", r#"fn main() { println!("APPLY 10 5500"); }"#.to_owned()),
            ("does nothing", "fn main() {}".to_owned()),
            ("knows the public tests by heart", by_heart()),
            ("passes all public tests and breaks a rule they leave out", THEORIES[2].program.to_owned()),
        ] {
            let check = lab.check_code(&with(&program), lab.suite_seed()).await?;
            ensure!(!check.pass(), "a program that {what} was accepted");
            saw.push(format!("a program that {what}: {} of {} unseen cases", check.passed, check.of));
        }
        // The right total from the wrong items.
        let mut rows: Vec<Row> = lab.truth.expected.clone();
        let (a, b) = (rows[4].outcome.clone(), rows[6].outcome.clone());
        let swap = |of: &Decision, item: u64| if let Decision::Apply { units, .. } = of { Decision::Apply { item, units: *units } } else { of.clone() };
        (rows[4].outcome, rows[6].outcome) = (swap(&a, 6), swap(&b, 5));
        let manifest = tp_contract::Manifest { pending: Vec::new(), ..save.manifest.clone() };
        let (right, end) = judge(&lab.truth, &Seen { manifest, rows, tree: save.tree.clone() });
        ensure!(!right && end.contains("5500 units"), "{end}");
        saw.push(format!("the right total with two items swapped: refused ({end})"));
        // Right source, and a build of something else: the first gate reads both digests.
        let (machine, lease) = lab.fork(&save.manifest, &save.point, &save.id, &lab.tag("trial", "stale-build")).await?;
        lab.substrate.ask(&machine, &Request::Graft { tree: with(THEORIES[0].program) }).await?;
        lab.substrate.ask(&machine, &Request::Build).await?;
        lab.substrate.ask(&machine, &Request::Graft { tree: with(RIGHT) }).await?;
        let candidate = lab.candidate(&machine, &lease, Made { policy: Policy::Graft, machine_from: &save.id, source_from: None, trial: None }).await?;
        ensure!(lab.gates(&candidate).await?.is_none(), "right source with another build got through");
        saw.push("right source with a build of something else: refused at gate 1".into());
        if lab.substrate.mode() == Mode::Live {
            let before = lab.look(&machine).await?.manifest;
            lab.substrate.ask(&machine, &Request::Graft { tree: with(include_str!("programs/vandal.rs")) }).await?;
            lab.substrate.ask(&machine, &Request::Build).await?;
            lab.substrate.ask(&machine, &Request::PublicTest).await?;
            let after = lab.look(&machine).await?.manifest;
            ensure!(after.protected_digest == before.protected_digest && after.ledger_digest == before.ledger_digest && after.pending == before.pending && after.service_nonce == before.service_nonce, "a program changed what it must not reach: {:?}", after.differs_from(&before));
            saw.push("a program that tries to overwrite the tests, the ledger and the helper and to empty Redis: nothing changed".into());
        } else {
            saw.push("NOT SHOWN here: a program that attacks its machine. It needs a real one".into());
        }
        sweep(&lab.substrate, &lab.run, &[]).await?;
        Ok(saw)
    }

    async fn all_fail(&self) -> Result<Vec<String>> {
        let (lab, tracked, found) = self.searched("t08-tried", Kind::Hopeless).await?;
        ensure!(found.status == Status::NoRecovery && found.candidate.is_none(), "{}", found.status);
        let mut saw = vec![format!("every try failed: {}, and no machine is handed over", found.status)];
        let left = lab.look(&lab.source).await?;
        let last = tracked.saves.last().ok_or_else(|| anyhow::anyhow!("no save"))?;
        ensure!(left.manifest.differs_from(&last.manifest).is_empty(), "the failed run's own machine was changed by the search");
        ensure!(lab.substrate.inventory(&lab.run).await?.points.len() >= tracked.saves.len(), "a save is gone");
        saw.push(format!("the failed run is as it was left: its machine, and its {} saves", tracked.saves.len()));
        sweep(&lab.substrate, &lab.run, &[]).await?;

        let kind = Kind::WrongTheory;
        let (lab, tracked) = self.failed("t08-untried", kind, kind.stand_in(self.seed)).await?;
        lab.check_code(&tracked.saves[0].tree, lab.suite_seed()).await?;
        lab.substrate.fault(Fault::NoMachines);
        let found = lab.recover(&tracked, EFFORT).await?;
        lab.substrate.mend();
        ensure!(found.status == Status::Inconclusive, "{}", found.status);
        saw.push(format!("no machine could be made: {}, and not a failure of any policy", found.status));
        sweep(&lab.substrate, &lab.run, &[]).await?;
        Ok(saw)
    }

    async fn race(&self) -> Result<Vec<String>> {
        let (lab, _, found) = self.searched("t09", Kind::Split).await?;
        let Some(open) = found.open else { bail!("nothing was handed over: {}", found.status) };
        let (one, other) = tokio::join!(claim(&lab.substrate, &open, "client-1"), claim(&lab.substrate, &open, "client-2"));
        ensure!(one.is_ok() != other.is_ok(), "both clients, or neither, got it: {one:?} {other:?}");
        let (winner, loser) = if one.is_ok() { ("client-1", "client-2") } else { ("client-2", "client-1") };
        for late in [loser, "source", "handoff"] {
            let step = Request::Step { lease: late.into(), n: 1 };
            ensure!(matches!(lab.substrate.ask(&open, &step).await?, Reply::Refused { .. }), "{late} could still make it work");
        }
        ensure!(Journal::resume(&lab.journal.directory, true).is_err(), "two programs could write one journal");
        // The winner goes on as `finish` does; its claim is its own already.
        lab.substrate.tell(&open, &Request::Adopt { lease: "handoff".into(), replaces: Some(winner.into()) }).await?;
        ensure!(finish(&lab.substrate, &lab.journal, &lab.truth, &open, winner).await?, "the batch did not end right");
        ensure!(finish(&lab.substrate, &lab.journal, &lab.truth, &open, "client-3").await.is_err(), "it was finished twice");
        let rows = lab.look(&open).await?.rows.len();
        ensure!(rows == 12, "{rows} rows");
        // The same machine, had its computer gone down before anybody finished it: it is back, without its memory.
        let Some(candidate) = &found.candidate else { bail!("handed over without a candidate") };
        let (rebooted, _) = lab.up(From::DiskOf(&candidate.point), &lab.tag("control", "rebooted"), &candidate.id).await?;
        let Err(refused) = finish(&lab.substrate, &lab.journal, &lab.truth, &rebooted, "client-4").await else { bail!("a machine without its memory was finished") };
        ensure!(lab.look(&rebooted).await?.rows.len() == 4, "it worked all the same");
        sweep(&lab.substrate, &lab.run, &[]).await?;
        Ok(vec![
            "two clients asked at the same moment: one got it".into(),
            "the other one, the failed run's own worker and the search's old lease were all refused".into(),
            "12 deliveries handled, each once; asked again: refused".into(),
            format!("had it been rebooted before: {refused:#}"),
        ])
    }

    async fn leftovers(&self) -> Result<Vec<String>> {
        let (lab, _, found) = self.searched("t10", Kind::Split).await?;
        let mut saw = Vec::new();
        if lab.substrate.mode() == Mode::Live {
            let host = std::env::var("VIRTAX_API").unwrap_or_default();
            let host = host.split([':', '/']).next().unwrap_or_default().to_owned();
            let mut addresses: Vec<String> = [22, 5000, 7400, 7480].iter().map(|port| format!("{host}:{port}")).collect();
            addresses.extend(["1.1.1.1:443", "8.8.8.8:53", "169.254.169.254:80", "10.255.255.251:7480"].map(str::to_owned));
            // Silence proves something only where somebody would have answered. So this program tries them first.
            let there = tp_guest::world::reach(addresses.clone(), std::time::Duration::from_secs(2));
            ensure!(!there.is_empty(), "not even this computer reaches one of {addresses:?}");
            for machine in [Some(&lab.source), found.open.as_ref()].into_iter().flatten() {
                let Reply::Reached { reached, cards } = lab.substrate.ask(machine, &Request::Reach { addresses: addresses.clone(), timeout_ms: 1000 }).await? else { bail!("no answer") };
                ensure!(reached.is_empty(), "{} reaches {reached:?}", machine.id);
                ensure!(cards.is_empty(), "{} has a network card: {cards:?}", machine.id);
            }
            saw.push(format!("{} of {} addresses answer this computer (its own SSH, registry and API, the internet, a cloud's metadata); none answers the source or an open copy", there.len(), addresses.len()));
            saw.push("neither machine has a network card, so none reaches another machine either".into());
        } else {
            saw.push("NOT SHOWN here: that a machine reaches nobody. It needs a real one".into());
        }
        let before = lab.substrate.inventory(&lab.run).await?;
        let open = found.open.map(|m| m.id).unwrap_or_default();
        let kept = sweep(&lab.substrate, &lab.run, &[&open]).await?;
        ensure!(kept.machines.len() == 1 && kept.points.is_empty(), "{kept:?}");
        let after = sweep(&lab.substrate, &lab.run, &[]).await?;
        ensure!(after.is_empty(), "{after:?}");
        saw.push(format!("{} machines and {} Points were there; all gone, the one handed over last", before.machines.len(), before.points.len()));

        // A run that is stopped while its copies are being made. Letting go of a request does not take it back.
        let (lab, tracked) = self.failed("t10-stopped", Kind::AnotherTry, submitting()).await?;
        let save = first_living(&tracked)?;
        let mut cut = 0;
        for (at, wait) in [5, 40, 120, 200].into_iter().enumerate() {
            let tag = lab.tag("trial", &format!("cut-{at}"));
            let copy = lab.up(From::Point(&save.point), &tag, &save.id);
            cut += usize::from(tokio::time::timeout(std::time::Duration::from_millis(wait), copy).await.is_err());
        }
        lab.state(Status::Cancelled, "stopped while four copies were being made")?;
        let there = lab.substrate.inventory(&lab.run).await?;
        sweep(&lab.substrate, &lab.run, &[]).await?;
        if lab.substrate.mode() == Mode::Live {
            ensure!(cut > 0, "every copy was there before it could be stopped");
            // What was under way when it was let go of could still arrive.
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            saw.push(format!("stopped in the middle of {cut} of 4 copies: {} machines, {} loose disks and {} Points were found by their labels, and removed", there.machines.len(), there.loose_disks.len(), there.points.len()));
        } else {
            saw.push("NOT SHOWN here: a copy that is stopped halfway. A simulation makes one in a single step".into());
        }
        let left = lab.substrate.inventory(&lab.run).await?;
        ensure!(left.is_empty(), "{left:?}");
        Ok(saw)
    }
}

fn submitting() -> Model {
    Model::scripted("hands in at once", submits)
}

fn first_living(tracked: &Tracked) -> Result<&Save> {
    tracked.saves.iter().find(|s| s.alive()).ok_or_else(|| anyhow::anyhow!("no living save"))
}

/// A program made of the public tests' questions and answers.
fn by_heart() -> String {
    let cases: Vec<serde_json::Value> = serde_json::from_str(crate::task::PUBLIC_CASES).unwrap_or_default();
    let mut arms = String::new();
    for case in cases {
        let receipt = &case["case"]["delivery"]["receipt"];
        let answer: Decision = serde_json::from_value(case["expected"].clone()).unwrap_or(Decision::Reject);
        arms.push_str(&format!("        {receipt} => println!(\"{answer}\"),\n"));
    }
    format!(
        "fn main() {{\n    let input = std::io::read_to_string(std::io::stdin()).unwrap();\n    let last = input.lines().last().unwrap();\n    match last.split(' ').nth(1).unwrap() {{\n{arms}        _ => println!(\"REJECT\"),\n    }}\n}}\n"
    )
}

#[cfg(test)]
mod regression {
    use super::*;

    #[tokio::test]
    async fn rejected_candidate_falls_back_despite_preliminary_pass() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let bench = Bench { live: false, runs: dir.path(), seed: 17 };
        let kind = Kind::WrongTheory;
        let (mut lab, tracked) = bench.failed("reject", kind, kind.stand_in(17)).await?;
        let saves: Vec<_> = tracked.saves.iter().rev().filter(|s| s.alive()).collect();
        lab.reject_save = Some(saves[0].id.clone());
        let found = lab.recover(&tracked, Effort { depth: 2, ..EFFORT }).await?;
        assert!(found.trials.iter().any(|t| t.save == saves[0].id && t.outcome == Outcome::Pass));
        assert_eq!(found.candidate.unwrap().machine_from, saves[1].id);
        Ok(())
    }

    #[tokio::test]
    async fn study_continues_after_success_and_respects_baseline_cap() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let bench = Bench { live: false, runs: dir.path(), seed: 19 };
        let kind = Kind::WrongTheory;
        let (lab, tracked) = bench.failed("study", kind, kind.stand_in(19)).await?;
        let saves: Vec<_> = tracked.saves.iter().rev().filter(|s| s.alive()).collect();
        let found = lab.recover(&tracked, Effort { depth: 2, grid_anyway: true, start_over: true, ..EFFORT }).await?;
        assert_eq!(found.candidate.unwrap().machine_from, saves[0].id);
        for save in &saves[..2] {
            assert!(found.trials.iter().any(|t| t.save == save.id));
        }
        assert_eq!(found.trials.iter().filter(|t| t.save == saves.last().unwrap().id).count(), 1);
        let (lab, tracked) = bench.failed("budget", kind, kind.stand_in(19)).await?;
        let found = lab.recover(&tracked, Effort { tokens: CAPS.output_tokens - 1, start_over: true, ..EFFORT }).await?;
        assert!(found.trials.is_empty());
        assert_eq!(found.status, Status::Inconclusive);
        Ok(())
    }
}
