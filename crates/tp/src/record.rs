//! What a run writes down: one line of JSON for everything that happened, in order, on disk before the next thing
//! begins. The result page, `finish`, and any later argument are made from this file and nothing else.

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use tp_contract::{Manifest, Row, Tree};

use crate::agent::{Ending, Message};
use crate::model::Usage;
use crate::stats::Count;
use crate::substrate::{Machine, Mode, Point, Tag};
use crate::task::{Problem, Truth};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Status {
    /// The agent works and is saved after every action that changes something.
    Tracking,
    /// The agent stopped, and what it left does not pass.
    Stalled,
    Searching,
    /// A candidate passed the first four gates.
    Reviewable,
    /// ... and a fresh copy of it was opened and is what was tested.
    OpenChecked,
    /// The batch was finished in the opened copy, once.
    Completed,
    /// The agent needed no help.
    Passed,
    /// Every valid try failed.
    NoRecovery,
    /// Too much of what was tried could not be tried properly to say more.
    Inconclusive,
    /// Somebody stopped it. It says nothing about the agent, and nothing of it is left on the cluster.
    Cancelled,
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(serde_json::to_value(self).ok().and_then(|v| v.as_str().map(str::to_owned)).unwrap_or_default().as_str())
    }
}

/// A machine and the conversation that belongs to it, at one settled boundary.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Save {
    /// `S0`, `S1`, … in order.
    pub id: String,
    /// The action it was taken after.
    pub after: String,
    pub point: Point,
    pub kept_ms: u64,
    pub manifest: Manifest,
    pub tree: Tree,
    /// How many messages of the conversation had been said, and the digest of exactly those.
    pub messages: usize,
    pub history: String,
    /// Empty when this state can still lead to a right end.
    pub problems: Vec<Problem>,
}

impl Save {
    pub fn alive(&self) -> bool {
        self.problems.is_empty()
    }
}

/// What a machine or a candidate was made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Policy {
    /// The save as it is: no model, no change.
    AsIs,
    /// The newest living machine with the source of a later save that is dead: no model.
    Graft,
    /// The same machine, and the conversation up to that save.
    Keep,
    /// The same machine, and a new conversation.
    Reset,
    /// A new machine and a new conversation, with the starting files.
    Clean,
    /// The failed run's files in a new machine: what Git can give.
    Files,
    /// The save's own disk, booted: what a disk snapshot can give.
    Disk,
    /// Everything the save has, memory too: what a Point gives.
    Whole,
}

impl std::fmt::Display for Policy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::AsIs => "AS IS",
            Self::Graft => "GRAFT",
            Self::Keep => "KEEP",
            Self::Reset => "RESET",
            Self::Clean => "CLEAN",
            Self::Files => "FILES ONLY",
            Self::Disk => "DISK ONLY",
            Self::Whole => "WHOLE POINT",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Outcome {
    Pass,
    TaskFail,
    /// It ran out of its cap with nothing that passes.
    Budget,
    /// A machine or the model did not work. Says nothing about the policy, and is never counted as a failure of it.
    InfraError,
    /// The state it would have started from cannot lead to a right end: not run, nothing spent.
    InvalidState,
}

impl Outcome {
    /// Whether the try says anything about its policy.
    pub fn valid(self) -> bool {
        matches!(self, Self::Pass | Self::TaskFail | Self::Budget)
    }
}

impl std::fmt::Display for Outcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Pass => "PASS",
            Self::TaskFail => "TASK_FAIL",
            Self::Budget => "BUDGET",
            Self::InfraError => "INFRA_ERROR",
            Self::InvalidState => "INVALID_STATE",
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Trial {
    pub id: String,
    pub save: String,
    pub policy: Policy,
    pub attempt: u32,
    pub seed: u64,
    pub outcome: Outcome,
    pub why: Vec<String>,
    pub ending: Option<Ending>,
    pub usage: Usage,
    pub turns: u32,
    pub ms: u64,
    pub tree: Option<String>,
}

/// What the unseen cases said about one source tree. Depends on the tree alone, so each is checked once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodeCheck {
    pub tree: String,
    pub suite: String,
    pub built: bool,
    pub passed: u32,
    pub of: u32,
    /// The names of cases that failed. Never shown to an agent.
    pub failed: Vec<String>,
}

impl CodeCheck {
    pub fn pass(&self) -> bool {
        self.built && self.of > 0 && self.passed == self.of
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Gate {
    Integrity,
    Continuity,
    Incident,
    Correctness,
    IndependentOpen,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Candidate {
    pub id: String,
    pub policy: Policy,
    /// The save its machine came from, and the save its source came from when that is another.
    pub machine_from: String,
    pub source_from: Option<String>,
    pub trial: Option<String>,
    pub point: Point,
    pub manifest: Manifest,
    pub tree: Tree,
}

/// Where the fault was, as far as the evidence reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Cause {
    Machine,
    Thinking,
    Both,
    /// The old conversation holds something the clean one lacks.
    HistoryHelps,
    /// The code and the machine were both right; nothing had to be repaired.
    Neither,
    /// It works with either history: it only needed another try.
    AnotherTry,
    /// Fewer or closer counts than it takes to say.
    NotSeparable,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Diagnosis {
    pub cause: Cause,
    pub headline: String,
    pub because: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cell {
    pub save: String,
    pub policy: Policy,
    pub count: Count,
    pub scheduled: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    Begun {
        run: String,
        mode: Mode,
        substrate: String,
        scenario: String,
        /// What was broken on purpose, in words. A run without it failed by itself.
        planted: Option<String>,
        model: String,
        scripted: bool,
        seed: u64,
        caps: crate::agent::Caps,
        truth: Box<Truth>,
        tp: String,
        /// The image that machines are made from, and the digest of everything an agent is told or given: the task, the
        /// tools, the README, the starting program and the public tests. Two runs are comparable when both are the same.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        image: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        task: Option<String>,
    },
    State { to: Status, why: String },
    /// Written before a request whose answer can get lost.
    Intent { asks: String, tag: Tag },
    Up { machine: Machine, role: String, from: String, ms: u64 },
    Gone { machine: String },
    Saved { save: Box<Save> },
    /// A point that is not used: something changed around it.
    Quarantined { point: Point, why: String },
    Said { trial: String, message: Message, usage: Usage, ms: u64 },
    Stopped { trial: String, ending: Ending },
    Checked { check: CodeCheck, ms: u64 },
    Skipped { save: String, why: Vec<String> },
    TrialEnded { trial: Box<Trial> },
    CandidateMade { candidate: Box<Candidate> },
    Gated {
        candidate: String,
        gate: Gate,
        pass: bool,
        saw: String,
        ms: u64,
        /// The ledger that the third gate ended with, for whoever wants to judge it without this program.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        ledger: Vec<Row>,
    },
    Control { policy: Policy, pass: bool, saw: Vec<String>, ms: u64 },
    Diagnosed { diagnosis: Diagnosis, cells: Vec<Cell> },
    HandedOver { candidate: String, machine: Machine, pending: u32 },
    Finished {
        machine: Machine,
        pass: bool,
        rows: u32,
        units: u64,
        saw: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        ledger: Vec<Row>,
    },
    Kept { machines: Vec<String>, points: Vec<String>, why: String },
    Note { text: String },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub n: u64,
    /// Milliseconds since 1970, by the host's clock: a guest's stands still while it is a point.
    pub at: u64,
    #[serde(flatten)]
    pub event: Event,
}

pub struct Journal {
    pub directory: PathBuf,
    file: Mutex<(File, u64)>,
    quiet: bool,
}

pub fn now() -> u64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
}

impl Journal {
    pub fn create(directory: &Path, quiet: bool) -> Result<Self> {
        std::fs::create_dir_all(directory)?;
        let path = directory.join("journal.jsonl");
        let file = File::options().create_new(true).append(true).open(&path).with_context(|| format!("{} is there already", path.display()))?;
        alone(&file)?;
        Ok(Self { directory: directory.to_owned(), file: Mutex::new((file, 0)), quiet })
    }

    /// Goes on with a journal, after what is in it.
    pub fn resume(directory: &Path, quiet: bool) -> Result<(Self, Vec<Entry>)> {
        let path = directory.join("journal.jsonl");
        let file = File::options().append(true).open(&path).with_context(|| format!("opening {}", path.display()))?;
        alone(&file)?;
        let (entries, whole) = read_with_length(&path)?;
        // A last line that was cut short never counted. It goes, so that the next one starts on a line of its own.
        file.set_len(whole)?;
        let next = entries.last().map_or(0, |last| last.n + 1);
        Ok((Self { directory: directory.to_owned(), file: Mutex::new((file, next)), quiet }, entries))
    }

    /// On disk when this returns. A run that cannot write its journal ends: nothing may happen unrecorded.
    pub fn write(&self, event: Event) -> Result<()> {
        if !self.quiet {
            crate::talk::tell(&event);
        }
        let mut guard = self.file.lock().expect("no panic holds the journal");
        let entry = Entry { n: guard.1, at: now(), event };
        let mut line = serde_json::to_vec(&entry)?;
        line.push(b'\n');
        guard.0.write_all(&line).and_then(|()| guard.0.sync_data()).context("writing the journal")?;
        guard.1 += 1;
        Ok(())
    }
}

/// The lock is on the open file, and a program that is just being started has a copy of that until it runs. So closing
/// the file is not enough to let go of it.
impl Drop for Journal {
    fn drop(&mut self) {
        let _ = self.file.get_mut().unwrap_or_else(std::sync::PoisonError::into_inner).0.unlock();
    }
}

/// One writer at a time. The lock goes with the process, however that ends.
fn alone(file: &File) -> Result<()> {
    file.try_lock().map_err(|_| anyhow::anyhow!("another tp is writing this run's journal"))
}

pub fn read(directory: &Path) -> Result<Vec<Entry>> {
    Ok(read_with_length(&directory.join("journal.jsonl"))?.0)
}

fn read_with_length(path: &Path) -> Result<(Vec<Entry>, u64)> {
    let text = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let mut entries: Vec<Entry> = Vec::new();
    let mut whole = 0;
    for line in text.split_inclusive(|b| *b == b'\n') {
        if line.last() != Some(&b'\n') {
            break; // cut short by a crash
        }
        let entry: Entry = serde_json::from_slice(line).with_context(|| format!("{}: entry {}", path.display(), entries.len()))?;
        if entry.n != entries.len() as u64 {
            bail!("{}: entry {} stands where {} must: lines are missing or were added", path.display(), entry.n, entries.len());
        }
        whole += line.len() as u64;
        entries.push(entry);
    }
    Ok((entries, whole))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_cut_short_by_a_crash_does_not_count_and_does_not_spoil_the_next() {
        let directory = tempfile::tempdir().unwrap();
        let note = |text: &str| Event::Note { text: text.into() };
        let journal = Journal::create(directory.path(), true).unwrap();
        journal.write(note("one")).unwrap();
        drop(journal);
        let path = directory.path().join("journal.jsonl");
        File::options().append(true).open(&path).unwrap().write_all(br#"{"n":1,"at":5,"event":"no"#).unwrap();

        let (journal, entries) = Journal::resume(directory.path(), true).unwrap();
        assert_eq!(entries.len(), 1);
        journal.write(note("two")).unwrap();
        let entries = read(directory.path()).unwrap();
        assert_eq!(entries.iter().map(|e| e.n).collect::<Vec<_>>(), [0, 1]);
        assert!(Journal::create(directory.path(), true).is_err(), "a journal is never started over");
    }

    #[test]
    fn a_journal_that_is_let_go_can_be_taken_up_though_its_file_is_still_open_somewhere() {
        let directory = tempfile::tempdir().unwrap();
        let journal = Journal::create(directory.path(), true).unwrap();
        let elsewhere = journal.file.lock().unwrap().0.try_clone().unwrap();
        assert!(Journal::resume(directory.path(), true).is_err(), "two write one journal");
        drop(journal);
        assert!(Journal::resume(directory.path(), true).is_ok());
        drop(elsewhere);
    }

    #[test]
    fn a_line_taken_out_is_noticed() {
        let directory = tempfile::tempdir().unwrap();
        let journal = Journal::create(directory.path(), true).unwrap();
        for n in 0..3 {
            journal.write(Event::Note { text: n.to_string() }).unwrap();
        }
        let path = directory.path().join("journal.jsonl");
        let text = std::fs::read_to_string(&path).unwrap();
        let without: Vec<&str> = text.lines().enumerate().filter(|(n, _)| *n != 1).map(|(_, l)| l).collect();
        std::fs::write(&path, without.join("\n") + "\n").unwrap();
        assert!(read(directory.path()).is_err());
    }
}
