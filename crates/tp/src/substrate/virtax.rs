//! Real machines, through Virtax's own Rust SDK.
//!
//! The SDK's waits have no limit of their own, and letting go of one does not take back what was asked. So each has a
//! deadline here, and whoever asks again looks by label first ([`super::Substrate::start`]).

use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use tokio_stream::StreamExt;
use tp_contract::{Reply, Request};
use virtax::{Arrival, Bytes, Client, DiskState, Ended, Exec, PointState, RemoveDisks, Size, Typed, UsesService, Written};

use super::{Captured, Faults, From, Heard, Inventory, Machine, Point, Tag, millis};

const RUN: &str = "tp.run";
const ROLE: &str = "tp.role";
const TRIAL: &str = "tp.trial";
const IMAGE: &str = "tp.image";
const HELPER: [&str; 2] = ["/usr/local/bin/tp-guest", "rpc"];

pub struct Cluster {
    client: Client,
    image: String,
    pub(super) faults: Faults,
}

/// A wait of the SDK's, with an end.
async fn within<T, E: Into<anyhow::Error>>(
    seconds: u64,
    what: &str,
    wait: impl Future<Output = Result<T, E>>,
) -> Result<T> {
    match tokio::time::timeout(Duration::from_secs(seconds), wait).await {
        Ok(done) => done.map_err(Into::into).with_context(|| what.to_owned()),
        Err(_) => Err(anyhow!("{what}: no end after {seconds} s; it may still be under way")),
    }
}

impl Cluster {
    /// Reads `VIRTAX_API`, `VIRTAX_API_KEY` and `TP_GUEST_IMAGE`, which `lab/up.sh` leaves in its `env`.
    pub async fn connect() -> Result<Self> {
        let client = within(20, "reaching the cluster (VIRTAX_API, VIRTAX_API_KEY)", Client::from_env()).await?;
        let image = std::env::var("TP_GUEST_IMAGE").context("TP_GUEST_IMAGE is not set: source the lab's env file")?;
        Ok(Self { client, image, faults: Faults::default() })
    }

    /// The guest image, with the digest that the registry gave it when `lab/up.sh` pushed it.
    pub fn image(&self) -> String {
        std::env::var("TP_GUEST_IMAGE_DIGEST").map_or_else(|_| self.image.clone(), |digest| format!("{} {digest}", self.image))
    }

    pub async fn version(&self) -> Result<String> {
        let version = within(20, "asking for the version", self.client.version()).await?;
        Ok(format!("virtax {} (rules {})", version.build, version.rules))
    }

    /// The disk of the guest image. Made once for a cluster and copied for every new machine.
    async fn image_disk(&self) -> Result<virtax::DiskId> {
        let label = tp_contract::digest_bytes(self.image.as_bytes());
        let known = within(20, "listing disks", self.client.disks().list().label(IMAGE, &label).into_future()).await?;
        let usable = known.into_iter().find(|disk| !matches!(disk.state, DiskState::Failed { .. }));
        let id = match usable {
            Some(disk) => disk.id,
            None => {
                let make = self.client.disks().from_image(&self.image).name("tp-guest").label(IMAGE, &label);
                within(60, "making a disk of the guest image", make.into_future()).await?.id
            }
        };
        let disk = within(600, "fetching the guest image", self.client.disk(&id).ready()).await?;
        match disk.state {
            DiskState::Ready => Ok(id),
            other => bail!("the guest image could not be made a disk: {other:?}"),
        }
    }

    pub async fn start(&self, from: From<'_>, tag: &Tag) -> Result<Machine> {
        let origin = match from {
            From::Image => self.image_disk().await?,
            From::Point(point) | From::DiskOf(point) => {
                let point = within(20, "reading the point", self.client.point(point.id.as_str()).get()).await?;
                if let Some(why) = &point.doubtful {
                    bail!("Virtax cannot vouch for point {}: {why}", point.id);
                }
                point.disk("boot").cloned().with_context(|| format!("point {} has no boot disk", point.id))?
            }
        };
        let name = format!("{}-{}", tag.run, tag.trial).to_lowercase();
        let labels = || [(RUN, tag.run.clone()), (ROLE, tag.role.clone()), (TRIAL, tag.trial.clone())];
        // Never the point's own disk: it is frozen, and every machine writes to a copy of its own.
        let disk = within(60, "copying the boot disk", self.client.disk(&origin).copy().name(&name).labels(labels()).wait()).await?;
        let started = match from {
            From::Point(point) => {
                let mut make = self.client.machines().create_from_point(point.id.as_str(), &disk.id).name(&name);
                for (key, value) in labels() {
                    make = make.label(key, value);
                }
                within(120, "starting a machine from the point", make.wait()).await
            }
            From::Image | From::DiskOf(_) => {
                let size = Size::default().cpus(1).memory(Bytes::gib(1));
                // No net at all: a machine that agents work in needs nobody, so nobody can be reached from it.
                let mut make = self
                    .client
                    .machines()
                    .create_oci(&disk.id, size)
                    .name(&name)
                    // Arguments and no command: the image names its program in CMD, and with a command of our own
                    // Virtax would hand it the image's CMD as arguments on top.
                    .args(["/usr/local/bin/tp-guest", "boot"])
                    .env("TP_RUSTC", "/usr/local/bin/tp-rustc")
                    .service(UsesService::new("turning-point"));
                for (key, value) in labels() {
                    make = make.label(key, value);
                }
                within(120, "starting a machine", make.wait()).await
            }
        };
        match started? {
            Arrival::Arrived(machine) => Ok(Machine { id: machine.id.to_string(), trial: tag.trial.clone() }),
            Arrival::CalledOff { machine, why, .. } => bail!("{} was called off: {why}", machine.id),
            Arrival::Overtaken(machine) => bail!("somebody else changed {} while it started", machine.id),
        }
    }

    /// `said` is what is sent; `request` only says how long it may take.
    pub async fn ask(&self, machine: &Machine, request: &Request, said: Vec<u8>) -> Result<Reply> {
        let limit: u64 = match request {
            Request::Build | Request::Cases { .. } | Request::PublicTest | Request::Step { .. } => 180,
            _ => 30,
        };
        let answered = async {
            let exec = Exec::new(HELPER).timeout(Duration::from_secs(limit));
            let typed = tokio_stream::iter([Typed::Chunk(said), Typed::End]);
            let mut written = self.client.machine(machine.id.as_str()).exec(exec, typed).await?;
            let (mut out, mut err) = (Vec::new(), Vec::new());
            while let Some(part) = written.next().await {
                match part? {
                    Written::Output(bytes) => out.extend(bytes),
                    Written::Errors(bytes) => err.extend(bytes),
                    Written::Exited(Ended::Code(0)) => return Ok(out),
                    Written::Exited(ended) => bail!("the helper ended with {ended:?}: {}", String::from_utf8_lossy(&err).trim()),
                    _ => {}
                }
            }
            bail!("the helper's output ended without saying how it ended")
        };
        let out = within(limit + 5, &format!("asking {}", machine.id), answered).await?;
        serde_json::from_slice(&out).with_context(|| format!("reading the helper's answer {:?}", String::from_utf8_lossy(&out)))
    }

    /// Takes a point and waits until it is ready. The first answer says only that the cluster agreed to take it: the
    /// machine is held still some time after that, and before the point is ready.
    pub async fn capture(&self, machine: &Machine, tag: &Tag) -> Result<Captured> {
        let name = format!("{}-{}", tag.run, tag.trial).to_lowercase();
        let start = Instant::now();
        let mut capture = self.client.machine(machine.id.as_str()).capture().name(name);
        for (key, value) in [(RUN, &tag.run), (ROLE, &tag.role), (TRIAL, &tag.trial)] {
            capture = capture.label(key, value.clone());
        }
        let point = within(60, "capturing", capture.into_future()).await?;
        let point = within(120, "waiting for the point", self.client.point(&point.id).ready()).await?;
        if let PointState::Failed { why } = &point.state {
            bail!("the point {} could not be kept: {why}", point.id);
        }
        if point.state != PointState::Ready || point.doubtful.is_some() || point.of.to_string() != machine.id {
            bail!("the point {} is no sound point of {}: {:?}, {:?}, of {}", point.id, machine.id, point.state, point.doubtful, point.of);
        }
        Ok(Captured { point: Point { id: point.id.to_string(), of: machine.id.clone() }, kept_ms: millis(start) })
    }

    /// Takes a point while a program in the machine speaks every millisecond, and hears how long it falls silent.
    pub async fn listen(&self, machine: &Machine, tag: &Tag) -> Result<Heard> {
        let exec = Exec::new([HELPER[0], "tick"]).timeout(Duration::from_secs(25));
        let mut said = self.client.machine(machine.id.as_str()).exec(exec, tokio_stream::iter([Typed::End])).await?;
        let mut last = Instant::now();
        let mut silence = |part: Option<Result<Written, virtax::Error>>| -> Result<u64> {
            match part {
                Some(Ok(Written::Output(_))) => {
                    let gap = millis(last);
                    last = Instant::now();
                    Ok(gap)
                }
                Some(Ok(_)) => Ok(0),
                Some(Err(error)) => Err(error.into()),
                None => bail!("the program stopped speaking for good"),
            }
        };
        silence(said.next().await)?;
        let before = Instant::now();
        let mut usual_ms = 0;
        while before.elapsed() < Duration::from_secs(1) {
            usual_ms = usual_ms.max(silence(within(10, "listening", async { Ok::<_, anyhow::Error>(said.next().await) }).await?)?);
        }
        let capture = self.capture(machine, tag);
        tokio::pin!(capture);
        let mut longest_ms = 0;
        let captured = loop {
            tokio::select! {
                done = &mut capture => break done?,
                part = said.next() => longest_ms = longest_ms.max(silence(part)?),
            }
        };
        Ok(Heard { usual_ms, longest_ms, kept_ms: captured.kept_ms })
    }

    pub async fn remove(&self, machine: &Machine) -> Result<()> {
        let handle = self.client.machine(machine.id.as_str());
        within(60, "stopping", handle.stop().force().wait()).await?;
        within(60, "removing", handle.remove().disks(RemoveDisks::All).into_future()).await?;
        Ok(())
    }

    pub async fn remove_point(&self, point: &Point) -> Result<()> {
        within(60, "removing", self.client.point(point.id.as_str()).remove()).await?;
        Ok(())
    }

    pub async fn inventory(&self, run: &str) -> Result<Inventory> {
        let machines = within(20, "listing machines", self.client.machines().list().label(RUN, run).into_future()).await?;
        let points = within(20, "listing points", self.client.points().list().label(RUN, run).into_future()).await?;
        let disks = within(20, "listing disks", self.client.disks().list().label(RUN, run).frozen(false).unused().into_future()).await?;
        Ok(Inventory {
            machines: machines
                .into_iter()
                .map(|m| Machine { id: m.id.to_string(), trial: m.labels.get(TRIAL).cloned().unwrap_or_default() })
                .collect(),
            points: points.into_iter().map(|p| Point { id: p.id.to_string(), of: p.of.to_string() }).collect(),
            loose_disks: disks.into_iter().map(|d| d.id.to_string()).collect(),
        })
    }

    pub async fn remove_disk(&self, disk: &str) -> Result<()> {
        within(60, "removing a disk", self.client.disk(disk).remove()).await?;
        Ok(())
    }
}
