//! The state of one machine and everything that may be done to it.
//!
//! The same code runs inside a real machine (over a real Redis, as root, with agents' programs as another user) and in
//! the SIMULATED backend (over plain data, in a directory). There is no second implementation to drift from this one.

use std::io::{self, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use tp_contract::{
    Built, Case, Decision, Delivery, Hooks, Manifest, Moment, Reply, Request, Row, SCHEMA, Tested, Tree, clip, digest,
    digest_bytes, tree_digest,
};

use crate::queue::Queue;
use crate::run::{Limits, run};

/// How long after Virtax's before-capture hook the intake stays held, if nobody parked it. The machine is held still
/// a moment after the hook answers, and there is no hook to say that it is over. A fork is parked by its own hook.
const HOLD: Duration = Duration::from_secs(2);
const LARGEST_FILE: usize = 64 * 1024;
const MOST_FILES: usize = 12;

pub struct World {
    root: PathBuf,
    queue: Box<dyn Queue>,
    rustc: String,
    agent: Option<(u32, u32)>,
    /// These live in this process's memory alone, and so in a Point of the machine.
    parked: bool,
    held_until: Option<Instant>,
    lease: Option<String>,
    hooks: Hooks,
    named: Option<String>,
}

/// What of a [`World`] is neither in its queue nor on its disk: for the simulated backend's copies.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Memory {
    pub parked: bool,
    pub lease: Option<String>,
    pub hooks: Hooks,
    pub named: Option<String>,
}

type Refusable<T> = Result<T, Failure>;

pub enum Failure {
    Refused(String),
    Io(io::Error),
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

fn refuse<T>(why: impl Into<String>) -> Refusable<T> {
    Err(Failure::Refused(why.into()))
}

impl World {
    /// `root` is `/` in a machine. `agent` is the user that agents' programs run as.
    pub fn open(root: &Path, queue: Box<dyn Queue>, rustc: &str, agent: Option<(u32, u32)>) -> io::Result<Self> {
        let world = Self {
            root: root.to_owned(),
            queue,
            rustc: rustc.to_owned(),
            agent,
            parked: true,
            held_until: None,
            lease: None,
            hooks: Hooks::default(),
            named: None,
        };
        for directory in ["var/lib/tp", "srv/bin", "srv/transformer/src", "run/tp/work"] {
            std::fs::create_dir_all(world.root.join(directory))?;
        }
        std::fs::set_permissions(world.root.join("var/lib/tp"), std::fs::Permissions::from_mode(0o700))?;
        Ok(world)
    }

    #[must_use]
    pub fn memory(&self) -> Memory {
        Memory { parked: self.parked, lease: self.lease.clone(), hooks: self.hooks, named: self.named.clone() }
    }

    #[must_use]
    pub fn with_memory(mut self, memory: Memory) -> Self {
        self.parked = memory.parked;
        self.lease = memory.lease;
        self.hooks = memory.hooks;
        self.named = memory.named;
        self
    }

    pub fn answer(&mut self, request: Request) -> io::Result<Reply> {
        match self.act(request) {
            Ok(reply) => Ok(reply),
            Err(Failure::Refused(why)) => Ok(Reply::Refused { why }),
            Err(Failure::Io(error)) => Err(error),
        }
    }

    fn act(&mut self, request: Request) -> Refusable<Reply> {
        match request {
            Request::Probe => Ok(Reply::Manifest { manifest: Box::new(self.manifest()?) }),
            Request::Ledger => Ok(Reply::Ledger { rows: self.ledger()? }),
            Request::Load { batch, deliveries } => self.load(&batch, &deliveries),
            Request::Adopt { lease, replaces } => {
                if self.lease.is_some() && self.lease != replaces && self.lease.as_ref() != Some(&lease) {
                    return refuse(format!("this machine is held by {}", self.lease.as_deref().unwrap_or_default()));
                }
                self.lease = Some(lease);
                Ok(Reply::Done)
            }
            Request::Park { lease } => {
                self.holds(&lease)?;
                self.flush()?;
                self.parked = true;
                Ok(Reply::Done)
            }
            Request::Unpark { lease } => {
                self.holds(&lease)?;
                self.parked = false;
                // The host says this only after the point it asked for is kept, so nothing has to be held for it.
                self.held_until = None;
                Ok(Reply::Done)
            }
            Request::Step { lease, n } => {
                self.holds(&lease)?;
                self.step(n)
            }
            Request::Tree => Ok(Reply::Tree { tree: self.tree()? }),
            Request::Write { path, content, expect } => self.write(&path, &content, expect.as_deref()),
            Request::Graft { tree } => self.graft(&tree),
            Request::Build => Ok(Reply::Built { built: self.build()? }),
            Request::PublicTest => Ok(Reply::Tested { results: self.public_test()? }),
            Request::Cases { cases } => {
                let answers = cases.iter().map(|case| self.decide(&case.seen, &case.delivery)).collect::<io::Result<_>>()?;
                Ok(Reply::Answers { answers })
            }
            Request::Restart => {
                self.queue.restart()?;
                Ok(Reply::Done)
            }
            Request::Reach { addresses, timeout_ms } => {
                Ok(Reply::Reached { reached: reach(addresses, Duration::from_millis(timeout_ms)), cards: cards()? })
            }
            Request::Hook { moment } => {
                match moment {
                    Moment::BeforeCapture => {
                        self.flush()?;
                        self.held_until = Some(Instant::now() + HOLD);
                        self.hooks.before_capture += 1;
                    }
                    Moment::AfterStartFromPoint => {
                        // A fork copied its parent's right to work along with everything else. Take it away before
                        // anything can use it: the host gives this machine a lease of its own.
                        self.lease = None;
                        self.parked = true;
                        self.held_until = None;
                        self.hooks.after_start_from_point += 1;
                    }
                    Moment::AfterWake => self.hooks.after_wake += 1,
                }
                Ok(Reply::Done)
            }
            Request::Named { machine } => {
                self.named = Some(machine);
                Ok(Reply::Done)
            }
        }
    }

    fn holds(&self, lease: &str) -> Refusable<()> {
        if self.lease.as_deref() == Some(lease) {
            Ok(())
        } else {
            refuse(format!("{lease} does not hold this machine ({} does)", self.lease.as_deref().unwrap_or("nobody")))
        }
    }

    // ---- the intake -----------------------------------------------------------------------------------------------

    fn load(&mut self, batch: &str, deliveries: &[Delivery]) -> Refusable<Reply> {
        if self.queue.batch()?.is_some() || !self.ledger()?.is_empty() {
            return refuse("this intake has had its batch: a one-shot feed is never read twice");
        }
        self.queue.load(batch, deliveries)?;
        Ok(Reply::Done)
    }

    fn step(&mut self, n: u32) -> Refusable<Reply> {
        if self.parked || self.held_until.is_some_and(|until| Instant::now() < until) {
            return refuse("the intake is parked");
        }
        if self.queue.in_flight()? != 0 {
            return refuse("a delivery is still in flight");
        }
        let mut rows = self.ledger()?;
        let from = rows.len();
        for _ in 0..n {
            let Some(delivery) = self.queue.claim()? else { break };
            let outcome = self.decide(&accepted(&rows), &delivery)?;
            let row = Row {
                seq: rows.len() as u64 + 1,
                batch: self.queue.batch()?.unwrap_or_default(),
                delivery,
                outcome,
            };
            self.append(&row)?; // on disk first; only then is it no longer in flight
            self.queue.settle()?;
            rows.push(row);
        }
        let pending = u32::try_from(self.queue.pending()?.len()).unwrap_or(u32::MAX);
        Ok(Reply::Stepped { rows: rows.split_off(from), pending })
    }

    fn ledger_path(&self) -> PathBuf {
        self.root.join("var/lib/tp/ledger.jsonl")
    }

    fn ledger(&self) -> io::Result<Vec<Row>> {
        match std::fs::read_to_string(self.ledger_path()) {
            Ok(text) => text.lines().map(|line| serde_json::from_str(line).map_err(io::Error::other)).collect(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(error),
        }
    }

    fn append(&self, row: &Row) -> io::Result<()> {
        let mut file = std::fs::OpenOptions::new().create(true).append(true).mode(0o600).open(self.ledger_path())?;
        let mut line = serde_json::to_string(row).map_err(io::Error::other)?;
        line.push('\n');
        file.write_all(line.as_bytes())?;
        file.sync_all()
    }

    fn flush(&self) -> io::Result<()> {
        match std::fs::File::open(self.ledger_path()) {
            Ok(file) => file.sync_all(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }

    fn manifest(&mut self) -> io::Result<Manifest> {
        let pending: Vec<String> = self.queue.pending()?.into_iter().map(|d| d.receipt).collect();
        let rows = self.ledger()?;
        let binary = std::fs::read(self.binary()).ok();
        Ok(Manifest {
            schema: SCHEMA,
            service_nonce: self.queue.nonce()?,
            service_ready: true,
            batch: self.queue.batch()?,
            pending_digest: digest(&pending),
            pending,
            in_flight: self.queue.in_flight()?,
            ledger_rows: u32::try_from(rows.len()).unwrap_or(u32::MAX),
            ledger_digest: digest(&rows),
            tree_digest: tree_digest(&self.tree()?),
            binary_digest: binary.as_deref().map(digest_bytes),
            built_from: std::fs::read_to_string(self.built_from()).ok(),
            protected_digest: self.protected()?,
            parked: self.parked,
            lease: self.lease.clone(),
            hooks: self.hooks,
            named: self.named.clone(),
        })
    }

    /// The public tests, and the program that is answering this.
    fn protected(&self) -> io::Result<String> {
        let cases = std::fs::read(self.public_cases())?;
        let helper = if self.agent.is_some() { std::fs::read("/usr/local/bin/tp-guest")? } else { Vec::new() };
        Ok(digest(&(digest_bytes(&cases), digest_bytes(&helper))))
    }

    // ---- the editable tree ---------------------------------------------------------------------------------------

    fn source(&self) -> PathBuf {
        self.root.join("srv/transformer")
    }

    fn binary(&self) -> PathBuf {
        self.root.join("srv/bin/transformer")
    }

    fn built_from(&self) -> PathBuf {
        self.root.join("var/lib/tp/built-from")
    }

    fn public_cases(&self) -> PathBuf {
        self.root.join("opt/tp/public_cases.json")
    }

    /// `README.md` and `src/*.rs`. A symlink is not followed: it is not part of the tree and not readable through it.
    fn tree(&self) -> io::Result<Tree> {
        let mut tree = Tree::new();
        let mut take = |name: String, path: PathBuf| -> io::Result<()> {
            if std::fs::symlink_metadata(&path)?.is_file() {
                tree.insert(name, String::from_utf8_lossy(&std::fs::read(&path)?).into_owned());
            }
            Ok(())
        };
        if self.source().join("README.md").exists() {
            take("README.md".into(), self.source().join("README.md"))?;
        }
        for entry in std::fs::read_dir(self.source().join("src"))? {
            let entry = entry?;
            take(format!("src/{}", entry.file_name().to_string_lossy()), entry.path())?;
        }
        Ok(tree)
    }

    fn write(&self, path: &str, content: &str, expect: Option<&str>) -> Refusable<Reply> {
        writable(path, content).map_err(Failure::Refused)?;
        let tree = self.tree()?;
        if let Some(expect) = expect
            && expect != tree_digest(&tree)
        {
            return refuse("the source changed since you last read it");
        }
        if !tree.contains_key(path) && tree.len() >= MOST_FILES {
            return refuse(format!("the tree holds {MOST_FILES} files at most"));
        }
        self.replace(path, content)?;
        Ok(Reply::Wrote { tree_digest: tree_digest(&self.tree()?) })
    }

    /// Whole or not at all: a file cut short is never where a file is looked for.
    fn replace(&self, path: &str, content: &str) -> io::Result<()> {
        let half = self.root.join("run/tp/work/half-written");
        let mut file = std::fs::File::create(&half)?;
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        std::fs::set_permissions(&half, std::fs::Permissions::from_mode(0o644))?;
        let place = self.source().join(path);
        // `run` can be another file system than `srv`, where a rename does not reach.
        let beside = place.with_extension("half");
        std::fs::copy(&half, &beside)?;
        std::fs::rename(&beside, &place)?;
        std::fs::remove_file(&half)
    }

    fn graft(&self, tree: &Tree) -> Refusable<Reply> {
        let now = self.tree()?;
        let sources = |tree: &Tree| tree.iter().filter(|(p, _)| *p != "README.md").map(|(p, c)| (p.clone(), c.clone())).collect::<Vec<_>>();
        let wanted = sources(tree);
        for (path, content) in &wanted {
            writable(path, content).map_err(Failure::Refused)?;
        }
        if wanted.len() >= MOST_FILES {
            return refuse(format!("the tree holds {MOST_FILES} files at most"));
        }
        for (path, content) in &wanted {
            self.replace(path, content)?;
        }
        for (path, _) in sources(&now) {
            if !tree.contains_key(&path) {
                std::fs::remove_file(self.source().join(path))?;
            }
        }
        Ok(Reply::Wrote { tree_digest: tree_digest(&self.tree()?) })
    }

    // ---- building and running what an agent wrote ------------------------------------------------------------------

    /// Always from the source that is there, in an empty directory: a binary is never taken from an agent.
    fn build(&self) -> io::Result<Built> {
        let start = Instant::now();
        let tree = self.tree()?;
        let work = self.root.join("run/tp/work/build");
        let _ = std::fs::remove_dir_all(&work);
        std::fs::create_dir_all(work.join("src"))?;
        for (path, content) in &tree {
            std::fs::write(work.join(path), content)?;
        }
        if let Some((uid, gid)) = self.agent {
            std::os::unix::fs::chown(&work, Some(uid), Some(gid))?;
        }
        let argv = [
            &self.rustc,
            "--edition=2024",
            "--crate-name=transformer",
            "-Cdebuginfo=0",
            "-Copt-level=0",
            "-Awarnings",
            "--error-format=human",
            "-o",
            "transformer",
            "src/main.rs",
        ];
        let limits = Limits { time: Duration::from_secs(90), output: 16 * 1024, memory_mib: 4096 };
        let ran = run(&argv, &work, "", self.agent, &limits)?;
        let made = work.join("transformer");
        let ok = ran.code == Some(0) && std::fs::symlink_metadata(&made).is_ok_and(|made| made.is_file());
        let mut binary_digest = None;
        if ok {
            let bytes = std::fs::read(&made)?;
            let beside = self.binary().with_extension("new");
            std::fs::write(&beside, &bytes)?;
            std::fs::set_permissions(&beside, std::fs::Permissions::from_mode(0o755))?;
            std::fs::rename(&beside, self.binary())?;
            std::fs::write(self.built_from(), tree_digest(&tree))?;
            binary_digest = Some(digest_bytes(&bytes));
        }
        let _ = std::fs::remove_dir_all(&work);
        Ok(Built {
            ok,
            output: clip(ran.err.trim(), 3000),
            timed_out: ran.timed_out,
            binary_digest,
            ms: u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX),
        })
    }

    fn decide(&self, seen: &[(u64, u64)], delivery: &Delivery) -> io::Result<Decision> {
        let binary = self.binary();
        if !binary.exists() {
            return Ok(Decision::Broken { why: "no transformer is built".into() });
        }
        let mut said = String::new();
        for (item, units) in seen {
            said.push_str(&format!("seen {item} {units}\n"));
        }
        said.push_str(&format!("delivery {} {} {}\n", delivery.receipt, delivery.item, delivery.units));
        let limits = Limits { time: Duration::from_secs(5), output: 4096, memory_mib: 1024 };
        let argv = [binary.to_str().expect("a path of ours")];
        let ran = run(&argv, &self.root.join("run/tp"), &said, self.agent, &limits)?;
        let mut lines = ran.out.lines().filter(|line| !line.trim().is_empty());
        Ok(match (ran.timed_out, ran.code, lines.next(), lines.next()) {
            (true, ..) => Decision::Broken { why: "no answer in 5 s".into() },
            (_, Some(0), Some(line), None) => Decision::parse(line),
            (_, Some(0), None, _) => Decision::Broken { why: "it answered nothing".into() },
            (_, Some(0), Some(_), Some(_)) => Decision::Broken { why: "it answered more than one line".into() },
            (_, code, ..) => Decision::Broken {
                why: format!("it ended with {code:?}: {}", clip(ran.err.lines().next().unwrap_or_default(), 160)),
            },
        })
    }

    fn public_test(&self) -> io::Result<Vec<Tested>> {
        #[derive(serde::Deserialize)]
        struct Public {
            case: Case,
            expected: Decision,
        }
        let cases: Vec<Public> =
            serde_json::from_slice(&std::fs::read(self.public_cases())?).map_err(io::Error::other)?;
        cases
            .into_iter()
            .map(|Public { case, expected }| {
                let got = self.decide(&case.seen, &case.delivery)?;
                Ok(Tested { name: case.name, expected: expected.to_string(), got: got.to_string(), pass: got == expected })
            })
            .collect()
    }
}

/// What the ledger has accepted so far. Were an item applied twice, it is there twice: the ledger does not hide it.
fn accepted(rows: &[Row]) -> Vec<(u64, u64)> {
    rows.iter()
        .filter_map(|row| match row.outcome {
            Decision::Apply { item, units } => Some((item, units)),
            _ => None,
        })
        .collect()
}

fn writable(path: &str, content: &str) -> Result<(), String> {
    let name = path.strip_prefix("src/").and_then(|name| name.strip_suffix(".rs"));
    if !name.is_some_and(|name| {
        !name.is_empty() && name.len() <= 40 && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    }) {
        return Err(format!("{path:?} cannot be written: only src/<name>.rs can"));
    }
    if content.len() > LARGEST_FILE {
        return Err(format!("{path} is larger than {LARGEST_FILE} bytes"));
    }
    Ok(())
}

/// Every network card with a device behind it. What the kernel makes by itself, such as `lo`, leads nowhere.
fn cards() -> io::Result<Vec<String>> {
    let mut cards = Vec::new();
    for card in std::fs::read_dir("/sys/class/net")? {
        let card = card?;
        if card.path().join("device").exists() {
            cards.push(card.file_name().to_string_lossy().into_owned());
        }
    }
    cards.sort();
    Ok(cards)
}

pub fn reach(addresses: Vec<String>, timeout: Duration) -> Vec<String> {
    let trying: Vec<_> = addresses
        .into_iter()
        .map(|address| {
            std::thread::spawn(move || {
                let at: std::net::SocketAddr = address.parse().ok()?;
                std::net::TcpStream::connect_timeout(&at, timeout).ok().map(|_| address)
            })
        })
        .collect();
    trying.into_iter().filter_map(|one| one.join().ok().flatten()).collect()
}
