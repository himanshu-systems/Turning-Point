//! Where machines come from: a real Virtax cluster, or a simulation of one that says so.
//!
//! Both answer the same calls. The simulation runs the guest's own code over a directory and plain data, so the
//! controller, the checks and the refusals are exercised without KVM; what it cannot show is that real memory
//! survives a real fork. Every record says which of the two it came from.

mod sim;
mod virtax;

use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use tp_contract::{Manifest, Reply, Request};

pub use sim::Sim;
pub use virtax::Cluster;

/// How far to believe a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Mode {
    /// Real machines on a real Virtax cluster.
    Live,
    /// Directories and plain data. No virtual machine was involved.
    Simulated,
}

impl std::fmt::Display for Mode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if *self == Self::Live { "LIVE" } else { "SIMULATED" })
    }
}

/// What a thing is for. Kept as a label on the thing itself, so that a controller that lost its own notes can still
/// tell whose machine it is looking at.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tag {
    pub run: String,
    pub role: String,
    /// Unique within the run and made on the host: what a repeated request is recognised by.
    pub trial: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Machine {
    pub id: String,
    pub trial: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    pub id: String,
    pub of: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Captured {
    pub point: Point,
    /// Until all of the point was in the pool. The machine was held still for a small part of that.
    pub kept_ms: u64,
}

/// How long a program that speaks every millisecond was silent.
#[derive(Clone, Copy, Debug)]
pub struct Heard {
    /// At most, in the second before a point was asked for: the noise of listening.
    pub usual_ms: u64,
    /// At most, while the point was taken.
    pub longest_ms: u64,
    pub kept_ms: u64,
}

/// What a machine starts from.
#[derive(Clone, Copy, Debug)]
pub enum From<'a> {
    /// The image: a new machine that never ran.
    Image,
    /// Everything of a point: memory, processes and disk.
    Point(&'a Point),
    /// Only the disk of a point, booted afresh. What a file-level restore can give, at its very best.
    DiskOf(&'a Point),
}

/// Something to go wrong once, for tests of what happens then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The next machine is made, and the answer that says so never arrives.
    LoseAnswer,
    /// The next machine is made twice, as when a request is carried out and then sent again.
    Twice,
    /// No machine is made from now on, until [`Substrate::mend`].
    NoMachines,
    /// Only the first half of the next request arrives.
    CutRequest,
    /// The next copy of a point is not what was saved: its queue process was started again on the way.
    SpoilCopy,
}

pub enum Substrate {
    Virtax(Box<Cluster>),
    Sim(Sim),
}

impl Substrate {
    pub async fn virtax() -> Result<Self> {
        Ok(Self::Virtax(Box::new(Cluster::connect().await?)))
    }

    pub fn sim(directory: &Path) -> Result<Self> {
        Ok(Self::Sim(Sim::open(directory)?))
    }

    pub fn mode(&self) -> Mode {
        match self {
            Self::Virtax(_) => Mode::Live,
            Self::Sim(_) => Mode::Simulated,
        }
    }

    /// What machines are made from. A simulation has no image.
    pub fn image(&self) -> Option<String> {
        match self {
            Self::Virtax(cluster) => Some(cluster.image()),
            Self::Sim(_) => None,
        }
    }

    /// The build of the cluster, or of the simulation.
    pub async fn version(&self) -> Result<String> {
        match self {
            Self::Virtax(cluster) => cluster.version().await,
            Self::Sim(_) => Ok(format!("simulation of tp {}", env!("CARGO_PKG_VERSION"))),
        }
    }

    /// Starts a machine and waits until its supervisor answers. Asking again with the same tag finds the machine of
    /// the first request instead of making a second one, whether or not that request's answer ever came back.
    pub async fn start(&self, from: From<'_>, tag: &Tag) -> Result<(Machine, Manifest)> {
        let mut found = self.find(tag).await?;
        if found.is_empty() {
            if self.faults().due(Fault::Twice) {
                self.make(from, tag).await?;
            }
            let made = self.make(from, tag).await;
            // An answer says that there is one, and none says nothing. Look in either case: rather than guess, and
            // because a request that was sent twice on the way can have been carried out twice.
            found = self.find(tag).await?;
            if found.is_empty() {
                return Err(made.err().unwrap_or_else(|| anyhow!("a machine was made, and the cluster does not list it")));
            }
        }
        if found.len() > 1 {
            bail!("{} machines are tagged {} in run {}: not guessing which is ours", found.len(), tag.trial, tag.run);
        }
        let machine = found.remove(0);
        let manifest = self.supervised(&machine).await?;
        Ok((machine, manifest))
    }

    async fn make(&self, from: From<'_>, tag: &Tag) -> Result<Machine> {
        if self.faults().due(Fault::NoMachines) {
            bail!("INJECTED: no machine can be made");
        }
        let machine = match self {
            Self::Virtax(cluster) => cluster.start(from, tag).await,
            Self::Sim(sim) => sim.start(from, tag),
        }?;
        if self.faults().due(Fault::LoseAnswer) {
            bail!("INJECTED: the answer to the request for a machine was lost");
        }
        Ok(machine)
    }

    /// Until the supervisor answers and Virtax has told the guest service which machine it is in: before that, no
    /// hook reaches it.
    async fn supervised(&self, machine: &Machine) -> Result<Manifest> {
        self.until(machine, 45, "to be told its name", |manifest| manifest.named.as_ref() == Some(&machine.id)).await
    }

    /// Asks a machine again and again until what it says is so, for a bounded time.
    pub async fn until(&self, machine: &Machine, seconds: u64, what: &str, so: impl Fn(&Manifest) -> bool) -> Result<Manifest> {
        let until = tokio::time::Instant::now() + Duration::from_secs(seconds);
        loop {
            let probed = self.probe(machine).await;
            if let Ok(manifest) = &probed
                && so(manifest)
            {
                return probed;
            }
            if tokio::time::Instant::now() > until {
                let why = probed.err().map_or_else(|| "it answers, and that has not happened".to_owned(), |e| format!("{e:#}"));
                bail!("waited {seconds} s for {} {what}: {why}", machine.id);
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    pub async fn ask(&self, machine: &Machine, request: &Request) -> Result<Reply> {
        let mut said = serde_json::to_vec(request)?;
        if self.faults().due(Fault::CutRequest) {
            said.truncate(said.len() / 2);
        }
        match self {
            Self::Virtax(cluster) => cluster.ask(machine, request, said).await,
            Self::Sim(sim) => sim.ask(machine, &serde_json::from_slice(&said).context("the helper cannot read it")?),
        }
    }

    pub async fn probe(&self, machine: &Machine) -> Result<Manifest> {
        match self.ask(machine, &Request::Probe).await? {
            Reply::Manifest { manifest } => Ok(*manifest),
            other => bail!("a probe was answered with {other:?}"),
        }
    }

    /// For requests that can only be done or refused.
    pub async fn tell(&self, machine: &Machine, request: &Request) -> Result<()> {
        match self.ask(machine, request).await? {
            Reply::Done => Ok(()),
            Reply::Refused { why } => bail!("refused: {why}"),
            other => bail!("answered with {other:?}"),
        }
    }

    /// Takes a point of a running machine and waits, for a bounded time, until it is all in the pool.
    pub async fn capture(&self, machine: &Machine, tag: &Tag) -> Result<Captured> {
        match self {
            Self::Virtax(cluster) => cluster.capture(machine, tag).await,
            Self::Sim(sim) => sim.capture(machine, tag),
        }
    }

    /// How long a point holds its machine still, heard from outside. A simulation holds nothing still.
    pub async fn listen(&self, machine: &Machine, tag: &Tag) -> Result<Option<Heard>> {
        match self {
            Self::Virtax(cluster) => Ok(Some(cluster.listen(machine, tag).await?)),
            Self::Sim(_) => Ok(None),
        }
    }

    pub async fn remove(&self, machine: &Machine) -> Result<()> {
        match self {
            Self::Virtax(cluster) => cluster.remove(machine).await,
            Self::Sim(sim) => sim.remove(machine),
        }
        .with_context(|| format!("removing machine {}", machine.id))
    }

    pub async fn remove_point(&self, point: &Point) -> Result<()> {
        match self {
            Self::Virtax(cluster) => cluster.remove_point(point).await,
            Self::Sim(sim) => sim.remove_point(point),
        }
        .with_context(|| format!("removing point {}", point.id))
    }

    pub async fn remove_disk(&self, disk: &str) -> Result<()> {
        match self {
            Self::Virtax(cluster) => cluster.remove_disk(disk).await,
            Self::Sim(_) => bail!("a simulation has no disks of its own"),
        }
    }

    /// The machines that carry this tag, as the cluster itself has them.
    pub async fn find(&self, tag: &Tag) -> Result<Vec<Machine>> {
        Ok(self.inventory(&tag.run).await?.machines.into_iter().filter(|m| m.trial == tag.trial).collect())
    }

    /// Everything the cluster has of a run, whatever our own notes say.
    pub async fn inventory(&self, run: &str) -> Result<Inventory> {
        match self {
            Self::Virtax(cluster) => cluster.inventory(run).await,
            Self::Sim(sim) => sim.inventory(run),
        }
    }

    fn faults(&self) -> &Faults {
        match self {
            Self::Virtax(cluster) => &cluster.faults,
            Self::Sim(sim) => &sim.faults,
        }
    }

    /// Whether the copy that was just made is to be spoiled, for the test of what happens then.
    pub fn spoils(&self) -> bool {
        self.faults().due(Fault::SpoilCopy)
    }

    pub fn fault(&self, fault: Fault) {
        self.faults().0.lock().expect("no panic holds it").push(fault);
    }

    pub fn mend(&self) {
        self.faults().0.lock().expect("no panic holds it").clear();
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Inventory {
    pub machines: Vec<Machine>,
    pub points: Vec<Point>,
    /// Disks of the run that no machine has, such as one copied for a machine that was then not made.
    pub loose_disks: Vec<String>,
}

impl Inventory {
    pub fn is_empty(&self) -> bool {
        self.machines.is_empty() && self.points.is_empty() && self.loose_disks.is_empty()
    }
}

/// The faults waiting to happen.
#[derive(Default)]
struct Faults(std::sync::Mutex<Vec<Fault>>);

impl Faults {
    /// Whether this one is due; a fault that happens once is then used up.
    fn due(&self, fault: Fault) -> bool {
        let mut faults = self.0.lock().expect("no panic holds it");
        match faults.iter().position(|one| *one == fault) {
            Some(at) if fault != Fault::NoMachines => {
                faults.remove(at);
                true
            }
            found => found.is_some(),
        }
    }
}

fn millis(since: std::time::Instant) -> u64 {
    u64::try_from(since.elapsed().as_millis()).unwrap_or(u64::MAX)
}
