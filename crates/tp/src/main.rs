//! The command line.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand, ValueEnum};
use tp::agent::Caps;
use tp::finish::{self, Past};
use tp::lab::{Lab, Plan};
use tp::model::Model;
use tp::record::{self, Journal, Policy, Status};
use tp::recover::{Effort, Found};
use tp::scenarios::Kind;
use tp::selftest::Bench;
use tp::substrate::{Mode, Substrate};
use tp::task::Rng;
use tp::talk::{bad, bold, dim, good};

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
    #[arg(long, default_value_t = 4)]
    tries: u32,
    /// Try again with a model even where right code is there already, and from the first save too
    #[arg(long)]
    all: bool,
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
    /// split, lost-queue, wrong-theory, both, wrong-rows, history-helps, another-try, too-late, hopeless or quiet
    scenario: String,
    /// Who tries again: a script that says it is one, local[:<model>] or claude[:<model>]
    #[arg(long, default_value = "script")]
    model: String,
    #[command(flatten)]
    common: Common,
}

#[derive(Args)]
struct Run {
    /// local[:<model>] or claude[:<model>]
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
            ExitCode::from(2)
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
            let found = one(&runs, Some(kind), kind.run(seed), model, seed, &demo.common).await?;
            let (status, cause) = kind.answer();
            let right = found.status == status && found.diagnosis.cause == cause;
            println!("\nplanted: {}\nfound:   {:?}, {}  {}", kind.words(), found.diagnosis.cause, found.status, if right { good("as planted") } else { bad("NOT what was planted") });
            Ok(right)
        }
        Command::Run(run) => {
            let seed = run.common.seed.unwrap_or_else(Rng::fresh_seed);
            let found = one(&runs, None, Model::named(&run.model)?, Model::named(&run.model)?, seed, &run.common).await?;
            Ok(found.candidate.is_some())
        }
        Command::Selftest { backend, only } => {
            let seed = Rng::fresh_seed();
            let bench = Bench { live: backend == Backend::Virtax, runs: &runs, seed };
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
            finish::finish(&substrate, &journal, &past.truth, &machine, &client).await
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

async fn substrate(mode: Mode, runs: &Path) -> Result<Substrate> {
    match mode {
        Mode::Live => Substrate::virtax().await,
        Mode::Simulated => Substrate::sim(&runs.join(".sim")),
    }
}

async fn one(runs: &Path, kind: Option<Kind>, agent: Model, model: Model, seed: u64, common: &Common) -> Result<Found> {
    let mode = if common.backend == Backend::Virtax { Mode::Live } else { Mode::Simulated };
    let scenario = kind.map_or("natural", Kind::name);
    let run = format!("{scenario}-{:06x}", seed & 0x00ff_ffff);
    let directory = runs.join(&run);
    let plan = Plan {
        run: run.clone(),
        scenario: scenario.to_owned(),
        planted: kind.map(|k| k.words().to_owned()),
        seed,
        caps: Caps { turns: common.turns, output_tokens: common.tokens, seconds: common.seconds },
        waiting: kind.is_none_or(Kind::waiting),
    };
    let lab = Lab::open(substrate(mode, runs).await?, model, &directory, plan, false).await?;
    let tracked = lab.track(&agent, kind.is_some_and(Kind::late)).await?;
    let effort = Effort { tries: common.tries, grid_anyway: common.all, depth: 2, tokens: 400_000, start_over: common.all };
    let found = lab.recover(&tracked, effort).await?;
    if let Some(tree) = &found.patch {
        finish::patch(&directory, tree)?;
    }
    if common.controls
        && let (Some(tree), Some(save)) = (&found.patch, tracked.saves.iter().rev().find(|s| s.alive()))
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
        finish::sweep(&lab.substrate, &run, &[]).await?;
    } else if found.status == Status::OpenChecked && !common.finish {
        println!("\n{} tp finish {run}   {}", bold("next:"), dim(&format!("and later: tp gc {run}")));
    }
    println!("{}", dim(&format!("journal: {}", directory.join("journal.jsonl").display())));
    Ok(found)
}
