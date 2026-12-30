//! SIMULATED machines: a directory for the disk and plain data for the memory.
//!
//! The guest's own [`World`] answers in them, so what is refused here is refused in a real machine. A copy of the
//! directory and the data stands in for a point. Nothing here is evidence about Virtax.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tp_contract::{Moment, Reply, Request};
use tp_guest::queue::Plain;
use tp_guest::world::{Memory, World};

use super::{Captured, Faults, From, Inventory, Machine, Point, Tag, millis};

pub struct Sim {
    directory: PathBuf,
    rustc: String,
    next: AtomicU64,
    pub(super) faults: Faults,
}

/// What a real machine would have in memory.
#[derive(Serialize, Deserialize)]
struct Held {
    queue: Plain,
    memory: Memory,
}

#[derive(Serialize, Deserialize)]
struct Card {
    tag: Tag,
    of: Option<String>,
}

impl Sim {
    pub fn open(directory: &Path) -> Result<Self> {
        for kind in ["machines", "points"] {
            std::fs::create_dir_all(directory.join(kind))?;
        }
        // The compiler and the programs start in directories of their own, where a relative path names nothing.
        let directory = directory.canonicalize()?;
        Ok(Self { directory, rustc: rustc()?, next: AtomicU64::new(1), faults: Faults::default() })
    }

    fn place(&self, kind: &str) -> Result<(String, PathBuf)> {
        loop {
            let id = format!("sim-{}-{}", kind.trim_end_matches('s'), self.next.fetch_add(1, Ordering::Relaxed));
            let path = self.directory.join(kind).join(&id);
            match std::fs::create_dir(&path) {
                Ok(()) => return Ok((id, path)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error.into()),
            }
        }
    }

    pub fn start(&self, from: From<'_>, tag: &Tag) -> Result<Machine> {
        let (id, path) = self.place("machines")?;
        let blank = Held { queue: Plain::new(), memory: Memory { parked: true, ..Memory::default() } };
        let of = match from {
            From::Image => {
                unpack(&path.join("root"))?;
                write(&path.join("held.json"), &blank)?;
                None
            }
            From::Point(point) => {
                copy(&self.directory.join("points").join(&point.id), &path)?;
                Some(point.id.clone())
            }
            From::DiskOf(point) => {
                copy(&self.directory.join("points").join(&point.id).join("root"), &path.join("root"))?;
                write(&path.join("held.json"), &blank)?;
                Some(point.id.clone())
            }
        };
        write(&path.join("card.json"), &Card { tag: tag.clone(), of })?;
        let machine = Machine { id: id.clone(), trial: tag.trial.clone() };
        if let From::Point(_) = from {
            self.ask(&machine, &Request::Hook { moment: Moment::AfterStartFromPoint })?;
        }
        self.ask(&machine, &Request::Named { machine: id })?;
        Ok(machine)
    }

    pub fn ask(&self, machine: &Machine, request: &Request) -> Result<Reply> {
        let path = self.directory.join("machines").join(&machine.id);
        let held: Held = read(&path.join("held.json")).with_context(|| format!("there is no machine {}", machine.id))?;
        let queue = Arc::new(Mutex::new(held.queue));
        let mut world = World::open(&path.join("root"), Box::new(Arc::clone(&queue)), &self.rustc, None)?.with_memory(held.memory);
        let reply = world.answer(request.clone())?;
        let queue = queue.lock().expect("no panic holds it").clone();
        write(&path.join("held.json"), &Held { queue, memory: world.memory() })?;
        Ok(reply)
    }

    pub fn capture(&self, machine: &Machine, tag: &Tag) -> Result<Captured> {
        let start = Instant::now();
        self.ask(machine, &Request::Hook { moment: Moment::BeforeCapture })?;
        let (id, path) = self.place("points")?;
        copy(&self.directory.join("machines").join(&machine.id), &path)?;
        write(&path.join("card.json"), &Card { tag: tag.clone(), of: Some(machine.id.clone()) })?;
        let ms = millis(start);
        Ok(Captured { point: Point { id, of: machine.id.clone() }, kept_ms: ms })
    }

    pub fn remove(&self, machine: &Machine) -> Result<()> {
        Ok(std::fs::remove_dir_all(self.directory.join("machines").join(&machine.id))?)
    }

    pub fn remove_point(&self, point: &Point) -> Result<()> {
        Ok(std::fs::remove_dir_all(self.directory.join("points").join(&point.id))?)
    }

    pub fn inventory(&self, run: &str) -> Result<Inventory> {
        let cards = |kind: &str| -> Result<Vec<(String, Card)>> {
            let mut cards = Vec::new();
            for entry in std::fs::read_dir(self.directory.join(kind))? {
                let entry = entry?;
                // Without a card it is another run's, which is just making it or taking it away.
                let card: Card = match std::fs::read(entry.path().join("card.json")) {
                    Ok(card) => serde_json::from_slice(&card)?,
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                    Err(error) => return Err(error.into()),
                };
                if card.tag.run == run {
                    cards.push((entry.file_name().to_string_lossy().into_owned(), card));
                }
            }
            cards.sort_by(|a, b| a.0.cmp(&b.0));
            Ok(cards)
        };
        Ok(Inventory {
            machines: cards("machines")?.into_iter().map(|(id, card)| Machine { id, trial: card.tag.trial }).collect(),
            points: cards("points")?.into_iter().map(|(id, card)| Point { id, of: card.of.unwrap_or_default() }).collect(),
            loose_disks: Vec::new(),
        })
    }
}

/// The compiler itself: `rustc` on a developer's PATH is often rustup's, which wants a HOME that agents' programs
/// are not given.
fn rustc() -> Result<String> {
    let asked = std::process::Command::new("rustc").args(["--print", "sysroot"]).output().context("the simulation needs rustc on the PATH")?;
    let sysroot = String::from_utf8(asked.stdout)?;
    Ok(format!("{}/bin/rustc", sysroot.trim()))
}

/// What the guest image holds, for the parts that matter here.
fn unpack(root: &Path) -> Result<()> {
    for (path, content) in [
        ("srv/transformer/README.md", crate::task::SPEC),
        ("srv/transformer/src/main.rs", crate::task::STARTER),
        ("opt/tp/public_cases.json", crate::task::PUBLIC_CASES),
    ] {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().expect("a path of ours"))?;
        std::fs::write(path, content)?;
    }
    Ok(())
}

fn copy(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let to = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &to)?;
        } else {
            std::fs::copy(entry.path(), to)?;
        }
    }
    Ok(())
}

fn write<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let beside = path.with_extension("half");
    std::fs::write(&beside, serde_json::to_vec(value)?)?;
    Ok(std::fs::rename(beside, path)?)
}

fn read<T: for<'a> Deserialize<'a>>(path: &Path) -> Result<T> {
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relative_directory_is_as_good_as_any() {
        let relative = PathBuf::from(format!("../../target/tp-relative-{}", std::process::id()));
        let sim = Sim::open(&relative).unwrap();
        let machine = sim.start(From::Image, &Tag { run: "r".into(), role: "source".into(), trial: "t".into() }).unwrap();
        let built = sim.ask(&machine, &Request::Build);
        std::fs::remove_dir_all(&relative).unwrap();
        assert!(matches!(built.unwrap(), Reply::Built { built } if built.ok));
    }

    #[test]
    fn runs_that_share_a_directory_do_not_trip_over_each_other() {
        let directory = std::env::temp_dir().join(format!("tp-shared-{}", std::process::id()));
        let tag = |run: &str| Tag { run: run.into(), role: "trial".into(), trial: "t".into() };
        std::thread::scope(|scope| {
            let busy = scope.spawn(|| {
                let sim = Sim::open(&directory).unwrap();
                for _ in 0..60 {
                    let machine = sim.start(From::Image, &tag("busy")).unwrap();
                    sim.remove(&machine).unwrap();
                }
            });
            let sim = Sim::open(&directory).unwrap();
            let mine = sim.start(From::Image, &tag("quiet")).unwrap();
            while !busy.is_finished() {
                assert_eq!(sim.inventory("quiet").unwrap().machines, std::slice::from_ref(&mine));
            }
        });
        std::fs::remove_dir_all(directory).unwrap();
    }
}
