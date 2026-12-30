//! The command line.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, anyhow, bail};
use clap::{Args, Parser, Subcommand, ValueEnum};
use tp::agent::{Caps, Message};
use tp::challenge::{Round, Seal};
use tp::finish::{self, Past};
use tp::hands;
use tp::lab::{Lab, Plan};
use tp::model::Model;
use tp::record::{self, Event, Journal, Policy, Status};
use tp::recover::{Effort, Found};
use tp::scenarios::Kind;
use tp::selftest::Bench;
use tp::substrate::{Mode, Substrate};
use tp::task::{self, Rng};
use tp::stop;
use tp::talk::{bad, bold, dim, good};
use tp::tally;

#[derive(Parser)]
#[command(name = "tp", version, about = "Turning Point: did the machine break, or the thinking? Rolls back only that.")]
struct Cli {
    /// Where runs are kept
    #[arg(long, global = true, default_value = "runs")]
    runs: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Break something on purpose and watch it be found and repaired
    Demo(Demo),
    /// Break things at random. What was broken is sealed first and told only after the diagnosis
    Challenge {
        #[arg(long, default_value_t = 3)]
        rounds: usize,
        #[command(flatten)]
        common: Common,
    },
    /// Be the agent yourself: break the run by hand, in any way you like, and see whether it is understood
    Break(Run),
    /// Let an agent work, and recover its run if it fails
    Run(Run),
    /// T01 to T10: break machines, answers and models on purpose, and check what is done about it
    Selftest {
        #[arg(long, value_enum, default_value = "virtax")]
        backend: Backend,
        /// Only these, such as T05
        only: Vec<String>,
    },
    /// Finish the batch in the machine a run handed over. Works once
    Finish { run: String },
    /// Write a run's page again, from its journal
    Report { run: String },
    /// Count over every run in the runs directory: tally.json, tally.md and tally.html
    Tally,
    /// Remove every machine, point and disk of a run
    Gc { run: String },
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Backend {
    /// Real machines (source the env file of lab/up.sh first)
    Virtax,
    /// Directories that stand in for machines, for a computer without KVM. Labelled SIMULATED
    Sim,
}

#[derive(Args)]
struct Common {
    #[arg(long, value_enum, default_value = "virtax")]
    backend: Backend,
    /// Decides the batch, the plant and the unseen cases. New every time unless given
    #[arg(long)]
    seed: Option<u64>,
    /// Tries of each policy from one save
    #[arg(long, default_value_t = 5, value_parser = clap::value_parser!(u32).range(1..=1000))]
    tries: u32,
    /// Output-token ceiling for recovery and separately for the fresh retry comparison
    #[arg(long, default_value_t = 400_000)]
    search_budget: u64,
    /// Maximum living saves to examine (default 2, or all in study mode)
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    depth: Option<u32>,
    /// Study every selected living save on failure, plus a fresh retry
    #[arg(long)]
    all: bool,
    /// Take these saves away before the search, such as S3,S4, and see what is found without them
    #[arg(long, value_delimiter = ',')]
    without: Vec<String>,
    /// Also show what the same right code gives with only its files, only its disk, and the whole Point
    #[arg(long)]
    controls: bool,
    /// Finish the batch in the recovered machine too
    #[arg(long)]
    finish: bool,
    /// Remove every machine and point at the end, the recovered one as well
    #[arg(long)]
    clean: bool,
    #[arg(long, default_value_t = 8)]
    turns: u32,
    #[arg(long, default_value_t = 8000)]
    tokens: u64,
    #[arg(long, default_value_t = 900)]
    seconds: u64,
}

#[derive(Args)]
struct Demo {
    /// split, lost-queue, wrong-theory, both, wrong-rows, history-helps, another-try, too-late, hopeless, quiet or files-only
    scenario: String,
    /// Who tries again: a script that says it is one, local[:<model>] or claude:<model>
    #[arg(long, default_value = "script")]
    model: String,
    #[command(flatten)]
    common: Common,
}

#[derive(Args)]
struct Run {
    /// local[:<model>] or claude:<model>. For `break` also a script that says it is one
    #[arg(long, default_value = "local")]
    model: String,
    #[command(flatten)]
    common: Common,
}

#[tokio::main]
async fn main() -> ExitCode {
    match Box::pin(run(Cli::parse())).await {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("{} {error:#}", bad("tp:"));
            ExitCode::from(if stop::asked() { 130 } else { 2 })
        }
    }
}

async fn run(cli: Cli) -> Result<bool> {
    let runs = cli.runs;
    match cli.command {
        Command::Demo(demo) => {
            let kind = Kind::named(&demo.scenario).with_context(|| format!("there is no scenario {:?}", demo.scenario))?;
            let seed = demo.common.seed.unwrap_or_else(Rng::fresh_seed);
            let model = if demo.model == "script" { kind.stand_in(seed) } else { Model::named(&demo.model)? };
            let found = one(&runs, Job::planted(kind, seed), model, seed, &demo.common).await?;
            let (status, cause) = kind.answer();
            let right = found.status == status && found.diagnosis.cause == cause;
            println!("\nplanted: {}\nfound:   {:?}, {}  {}", kind.words(), found.diagnosis.cause, found.status, if right { good("as planted") } else { bad("NOT what was planted") });
            Ok(right)
        }
        Command::Run(run) => {
            let seed = run.common.seed.unwrap_or_else(Rng::fresh_seed);
            let job = Job { name: "natural", planted: None, agent: Model::named(&run.model)?, deliveries: task::ALL, late: false, planted_by_script: false };
            let found = one(&runs, job, Model::named(&run.model)?, seed, &run.common).await?;
            Ok(found.candidate.is_some())
        }
        Command::Break(run) => {
            let seed = run.common.seed.unwrap_or_else(Rng::fresh_seed);
            let model = if run.model == "script" { hands::stand_in() } else { Model::named(&run.model)? };
            let job = Job { name: "by-hand", planted: Some("whatever the person at the keyboard did".into()), agent: hands::yours(), deliveries: task::ALL, late: false, planted_by_script: false };
            let found = one(&runs, job, model, seed, &run.common).await?;
            println!("\n{} {}", bold("what broke:"), found.diagnosis.headline);
            Ok(true)
        }
        Command::Challenge { rounds, common } => challenge(&runs, rounds, &common).await,
        Command::Tally => {
            let tally = tally::write(&runs)?;
            print!("{}", tally.markdown());
            println!("{}", dim(&format!("page: {}", runs.join("tally.html").display())));
            Ok(true)
        }
        Command::Selftest { backend, only } => {
            let seed = Rng::fresh_seed();
            // In a place of their own: these are tests of this program, and no tally counts them.
            let place = runs.join("selftest");
            let bench = Bench { live: backend == Backend::Virtax, runs: &place, seed };
            let mode = if bench.live { Mode::Live } else { Mode::Simulated };
            println!("{} {mode}, seed {seed:#x}", bold("selftest"));
            let done = bench.all(&only).await;
            let passed = done.iter().filter(|t| t.pass).count();
            std::fs::create_dir_all(&runs)?;
            std::fs::write(runs.join("selftest.json"), serde_json::to_string_pretty(&serde_json::json!({"mode": mode, "seed": seed, "tests": done}))?)?;
            println!("{} {passed} of {} passed, {mode}", bold("selftest:"), done.len());
            Ok(passed == done.len())
        }
        Command::Finish { run } => {
            let directory = place(&runs, &run)?;
            let (journal, entries) = Journal::resume(&directory, false)?;
            let past = Past::read(entries)?;
            let machine = past.open()?;
            let substrate = substrate(past.mode, &runs).await?;
            let client = format!("finish-{:08x}", Rng::fresh_seed() >> 32);
            let pass = finish::finish(&substrate, &journal, &past.truth, &machine, &client).await?;
            write_report(&directory)?;
            Ok(pass)
        }
        Command::Report { run } => {
            write_report(&place(&runs, &run)?)?;
            Ok(true)
        }
        Command::Gc { run } => {
            let past = Past::read(record::read(&place(&runs, &run)?)?)?;
            finish::sweep(&substrate(past.mode, &runs).await?, &past.run, &[]).await?;
            println!("nothing of {} is left on the cluster; its journal stays", past.run);
            Ok(true)
        }
    }
}

fn place(runs: &Path, run: &str) -> Result<PathBuf> {
    let place = if Path::new(run).join("journal.jsonl").is_file() { PathBuf::from(run) } else { runs.join(run) };
    if !place.join("journal.jsonl").is_file() {
        bail!("there is no run {run:?} in {}", runs.display());
    }
    Ok(place)
}

fn write_report(directory: &Path) -> Result<()> {
    let page = directory.join("report.html");
    std::fs::write(&page, tp::report::run(&record::read(directory)?)?)?;
    println!("{}", dim(&format!("page: {}   journal: {}", page.display(), directory.join("journal.jsonl").display())));
    Ok(())
}

async fn substrate(mode: Mode, runs: &Path) -> Result<Substrate> {
    match mode {
        Mode::Live => Substrate::virtax().await,
        Mode::Simulated => Substrate::sim(&runs.join(".sim")),
    }
}

/// The run that is to fail.
struct Job {
    name: &'static str,
    planted: Option<String>,
    agent: Model,
    deliveries: usize,
    late: bool,
    planted_by_script: bool,
}

impl Job {
    fn planted(kind: Kind, seed: u64) -> Self {
        Self { name: kind.name(), planted: Some(kind.words().to_owned()), agent: kind.run(seed), deliveries: kind.deliveries(), late: kind.late(), planted_by_script: true }
    }
}

async fn challenge(runs: &Path, rounds: usize, common: &Common) -> Result<bool> {
    let seals: Vec<Seal> = Seal::draw(rounds);
    println!("{} what is broken in each round, as sha-256, before anything runs:", bold("sealed"));
    for (at, seal) in seals.iter().enumerate() {
        println!("  round {}  {}", at + 1, seal.digest());
    }
    let mut done: Vec<Round> = Vec::new();
    for (at, seal) in seals.iter().enumerate() {
        println!("\n{}", bold(&format!("round {} of {rounds}", at + 1)));
        let job = Job { name: "sealed", planted: Some(format!("sealed: sha-256 {}", seal.digest())), ..Job::planted(seal.kind, seal.seed) };
        let run = format!("sealed-{:06x}", seal.seed & 0x00ff_ffff);
        let found = one(runs, job, seal.kind.stand_in(seal.seed), seal.seed, common).await;
        let (status, cause) = seal.kind.answer();
        if stop::asked() {
            bail!("stopped by hand, in round {} of {rounds}", at + 1);
        }
        let mut round = Round { run, sealed: seal.digest(), opened: seal.opened(), planted: seal.kind.words().into(), found: None, status: None, headline: String::new(), right: false };
        match found {
            Ok(found) => {
                round.right = found.status == status && found.diagnosis.cause == cause;
                (round.found, round.status, round.headline) = (Some(found.diagnosis.cause), Some(found.status), found.diagnosis.headline);
            }
            // A round that could not be run is a round that was not won.
            Err(error) => round.headline = format!("it could not be run: {error:#}"),
        }
        println!("{} {}\n  planted: {}\n  {}", bold("the seal opens:"), round.opened, round.planted, if round.right { good("found as planted") } else { bad("NOT found as planted") });
        if let Ok((journal, _)) = Journal::resume(&runs.join(&round.run), true) {
            journal.write(Event::Note { text: format!("the seal opens: {}: {}", round.opened, round.planted) })?;
            write_report(&runs.join(&round.run))?;
        }
        done.push(round);
    }
    println!("\n{}", bold("round  sealed as      planted         found"));
    for (at, (round, seal)) in done.iter().zip(&seals).enumerate() {
        println!("  {:<4} {}…  {:<14}  {}  {}", at + 1, &round.sealed[..12], seal.kind.name(), if round.right { good("yes") } else { bad("NO ") }, round.headline);
    }
    if let Some(first) = done.first() {
        println!("{}", dim(&format!("check a seal yourself: printf '%s' '{}' | sha256sum", first.opened)));
    }
    std::fs::create_dir_all(runs)?;
    std::fs::write(runs.join("challenge.json"), serde_json::to_string_pretty(&done)? + "\n")?;
    Ok(done.iter().all(|round| round.right))
}

async fn one(runs: &Path, job: Job, model: Model, seed: u64, common: &Common) -> Result<Found> {
    let mode = if common.backend == Backend::Virtax { Mode::Live } else { Mode::Simulated };
    let scenario = job.name;
    let run = format!("{scenario}-{:06x}", seed & 0x00ff_ffff);
    let directory = runs.join(&run);
    let plan = Plan {
        run: run.clone(),
        scenario: scenario.to_owned(),
        planted: job.planted.clone(),
        seed,
        caps: Caps { turns: common.turns, output_tokens: common.tokens, seconds: common.seconds },
        deliveries: job.deliveries,
    };
    stop::listen();
    let open = async {
        tokio::select! {
            biased;
            () = stop::wanted() => Err(anyhow!("stopped by hand")),
            open = Lab::open(substrate(mode, runs).await?, model, &directory, plan, false) => open,
        }
    };
    let lab = match open.await {
        Ok(lab) => lab,
        Err(error) => {
            // No journal names its machine as begun, but its label does.
            if let Err(left) = finish::sweep(&substrate(mode, runs).await?, &run, &[]).await {
                eprintln!("{} {left:#}", bad("and something of it is left:"));
            }
            return Err(error);
        }
    };
    let done = tokio::select! {
        biased;
        () = stop::wanted() => None,
        done = work(&lab, &job, common) => Some(done),
    };
    let Some(found) = done else {
        println!("\n{}", bold("stopped by hand"));
        lab.state(Status::Cancelled, "stopped by hand")?;
        finish::sweep(&lab.substrate, &run, &[]).await?;
        write_report(&directory)?;
        bail!("stopped by hand. Nothing of {run} is left on the cluster; its journal stays");
    };
    let found = found?;
    write_report(&directory)?;
    Ok(found)
}

/// The agent's run, the recovery, and what was asked for after it.
async fn work(lab: &Lab, job: &Job, common: &Common) -> Result<Found> {
    let run = &lab.run;
    let tracked = lab.track(&job.agent, job.late).await?;
    // A plant that did not take hold would make a right diagnosis look wrong, or a wrong one right.
    if job.planted_by_script
        && let Some(refused) = tracked.conversation.iter().find_map(|m| if let Message::Tools { results } = m { results.iter().find(|r| r.error) } else { None })
    {
        lab.close_bench().await?;
        finish::sweep(&lab.substrate, run, &[]).await?;
        bail!("the failure could not be planted: {} was answered with {:?}", refused.name, refused.text);
    }
    let effort = Effort {
        tries: common.tries,
        grid_anyway: common.all,
        depth: common.depth.map_or(if common.all { usize::MAX } else { 2 }, |n| n as usize),
        tokens: common.search_budget,
        start_over: common.all,
        without: common.without.clone(),
    };
    let found = lab.recover(&tracked, effort).await?;
    if let Some(tree) = &found.patch {
        finish::patch(&lab.journal.directory, tree)?;
    }
    if common.controls
        && let (Some(tree), Some(save)) = (&found.patch, tracked.saves.iter().rev().find(|s| s.alive() && !common.without.contains(&s.id)))
    {
        println!("{}", bold("the same right code, with less than a Point:"));
        for policy in [Policy::Files, Policy::Disk, Policy::Whole] {
            lab.control(policy, save, tree).await?;
        }
    }
    if common.finish && let Some(open) = &found.open {
        finish::finish(&lab.substrate, &lab.journal, &lab.truth, open, "finish").await?;
    }
    lab.close_bench().await?;
    if common.clean {
        finish::sweep(&lab.substrate, run, &[]).await?;
    } else if found.status == Status::OpenChecked && !common.finish {
        println!("\n{} tp finish {run}   {}", bold("next:"), dim(&format!("and later: tp gc {run}")));
    }
    Ok(found)
}
