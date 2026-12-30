//! What happens after a recovery: finishing the batch exactly once, and putting everything away.

use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use tp_contract::{Reply, Request};

use crate::lab::{Seen, judge, ms};
use crate::record::{Entry, Event, Journal, Status};
use crate::substrate::{Inventory, Machine, Mode, Point, Substrate};
use crate::task::Truth;

/// What a journal says a run was, for commands that come later.
pub struct Past {
    pub run: String,
    pub mode: Mode,
    pub truth: Truth,
    pub entries: Vec<Entry>,
}

impl Past {
    pub fn read(entries: Vec<Entry>) -> Result<Self> {
        let begun = entries.iter().find_map(|entry| match &entry.event {
            Event::Begun { run, mode, truth, .. } => Some((run.clone(), *mode, (**truth).clone())),
            _ => None,
        });
        let (run, mode, truth) = begun.context("this run ended before it began: its journal says nothing of a machine")?;
        Ok(Self { run, mode, truth, entries })
    }

    /// The machine that waits to be finished, unless it was.
    pub fn open(&self) -> Result<Machine> {
        if let Some(Event::Finished { saw, .. }) = self.entries.iter().map(|e| &e.event).find(|e| matches!(e, Event::Finished { .. })) {
            bail!("this run was finished already: {saw}");
        }
        self.entries
            .iter()
            .rev()
            .find_map(|entry| if let Event::HandedOver { machine, .. } = &entry.event { Some(machine.clone()) } else { None })
            .context("nothing was handed over in this run, so there is nothing to finish")
    }
}

/// Takes the handed-over machine for one client. The machine itself decides who was first, so two that ask at the
/// same moment, from anywhere, cannot both have it.
pub async fn claim(substrate: &Substrate, machine: &Machine, client: &str) -> Result<()> {
    substrate.tell(machine, &Request::Adopt { lease: client.to_owned(), replaces: Some("handoff".into()) }).await.context("somebody else is finishing this run, or did")
}

/// Has the intake handle what waits, once, and compares every row with what the host wrote down at the start.
pub async fn finish(substrate: &Substrate, journal: &Journal, truth: &Truth, machine: &Machine, client: &str) -> Result<bool> {
    claim(substrate, machine, client).await?;
    // Time has passed since the gates. If the computer under it went down, the machine may be back from its disk alone.
    let manifest = substrate.probe(machine).await?;
    let Reply::Ledger { rows } = substrate.ask(machine, &Request::Ledger).await? else { bail!("no ledger") };
    let lost = truth.problems(&manifest, &rows);
    if !lost.is_empty() {
        let lost: Vec<String> = lost.iter().map(ToString::to_string).collect();
        bail!("{} is not as it was handed over: {}. Nothing was finished", machine.id, lost.join("; "));
    }
    substrate.tell(machine, &Request::Unpark { lease: client.to_owned() }).await?;
    match substrate.ask(machine, &Request::Step { lease: client.to_owned(), n: 100 }).await? {
        Reply::Stepped { .. } => {}
        other => bail!("the intake did not go on: {other:?}"),
    }
    let manifest = substrate.probe(machine).await?;
    let Reply::Ledger { rows } = substrate.ask(machine, &Request::Ledger).await? else { bail!("no ledger") };
    let Reply::Tree { tree } = substrate.ask(machine, &Request::Tree).await? else { bail!("no tree") };
    let units = rows.iter().map(|r| if let tp_contract::Decision::Apply { units, .. } = r.outcome { units } else { 0 }).sum();
    let count = u32::try_from(rows.len())?;
    let ledger = rows.clone();
    let (pass, saw) = judge(truth, &Seen { manifest, rows, tree });
    journal.write(Event::Finished { machine: machine.clone(), pass, rows: count, units, saw, ledger })?;
    journal.write(Event::State { to: Status::Completed, why: "the batch is finished, in the copy that was opened".into() })?;
    Ok(pass)
}

/// Removes everything the cluster has of a run, except what `keep` names. Goes by the labels on the things
/// themselves, so it also finds what no journal knows of.
pub async fn sweep(substrate: &Substrate, run: &str, keep: &[&str]) -> Result<Inventory> {
    let start = Instant::now();
    loop {
        let found = substrate.inventory(run).await?;
        let kept = |id: &str| keep.contains(&id);
        let mut failed = None;
        for machine in found.machines.iter().filter(|m| !kept(&m.id)) {
            failed = substrate.remove(machine).await.err().or(failed);
        }
        for point in found.points.iter().filter(|p: &&Point| !kept(&p.id)) {
            failed = substrate.remove_point(point).await.err().or(failed);
        }
        for disk in &found.loose_disks {
            failed = substrate.remove_disk(disk).await.err().or(failed);
        }
        let left = substrate.inventory(run).await?;
        let over = left.machines.iter().all(|m| kept(&m.id)) && left.points.iter().all(|p| kept(&p.id)) && left.loose_disks.is_empty();
        if over {
            return Ok(left);
        }
        // Some things can go only after others are gone for good.
        if ms(start) > 60_000 {
            bail!("still there after a minute: {left:?}{}", failed.map(|e| format!(" ({e:#})")).unwrap_or_default());
        }
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }
}

/// What the source that passed changes in the one the agent was given.
pub fn change(tree: &tp_contract::Tree) -> String {
    let given = |path: &str| (path == "src/main.rs").then_some(crate::task::STARTER);
    tree.iter().filter(|(p, _)| p.as_str() != "README.md").map(|(path, new)| crate::diff::unified(path, given(path), new)).collect()
}

/// Writes the source that passed as files a person can take: the program, and what it changes.
pub fn patch(directory: &Path, tree: &tp_contract::Tree) -> Result<()> {
    std::fs::create_dir_all(directory.join("recovered"))?;
    std::fs::write(directory.join("recovered/change.patch"), change(tree))?;
    for (path, content) in tree.iter().filter(|(p, _)| p.as_str() != "README.md") {
        let to = directory.join("recovered").join(path);
        std::fs::create_dir_all(to.parent().context("a file has a directory")?)?;
        std::fs::write(to, content)?;
    }
    Ok(())
}
